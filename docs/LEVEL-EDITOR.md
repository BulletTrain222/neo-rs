# The level editor

This build's own feature, asked for by the user on 2026-12-08 ("I want to start on a full level
editor for the game"). It is not in the original game and follows no spec. It edits the levels
in play, with keyboard and mouse.

## What the user chose (2026-12-08)

- **All four parts:**
  - change what's in a level;
  - place new things from anywhere on the disc;
  - add floors, walls and events;
  - make brand-new levels.
- **One private copy.** Edits are kept in `private/levels/`, always on, and are not shared as a
  mod.
- **Keyboard and mouse.** No gamepad controls.
- **Single player first.** Co-op and online come later.

## Rules it keeps

- **ISO-only.** A level file holds only the user's own choices and numbers that name things on
  the player's disc: a pack, a placed object's index, a character's region and record, an item
  id. Nothing read from the disc is written into it.
- **The level's own story keeps working.** The original levels' scripts are code in
  `neopets-sim/src/level.rs`, not data, so the editor can't rewrite them. It also never
  renumbers anything of the disc:
  - an edit names a placed object by its index;
  - a scenery piece is named by its tree, its leaf's byte offset and its number in the leaf,
    which don't change when the story shows or hides other leaves;
  - a hidden object keeps its slot;
  - added things have ids of their own.
- **Kept apart for checks.** `--no-edits` (or `NEOPETS_NO_EDITS=1`) starts a run with no edits.
  A `--play-trace` run leaves them out too, unless `NEOPETS_LEVELS_DIR` names a folder of test
  levels. So traces, scenarios and bug-report replays see the disc's levels. `scripts/scenarios.py`
  also sets `NEOPETS_NO_EDITS` for its window runs, and writes its own test levels under
  `private/scen_levels/`.

## The file

`private/levels/<pack>.txt` is plain text, one thing per line. The format and its rules are in
`crates/neopets-sim/src/level_edit.rs`, which reads and writes it, with tests on made-up text. An
example:

```text
neo-rs level 1
object 12 at 10.5 0 -3.25 turn 90 0 0
object 13 hide
scenery 0 494352 0 at -1848.4 39.4 1126.6 turn 30 0 0
scenery 0 1614368 0 hide
add 1 model 909 4 at 1 2 3 size 2 2 2
add 2 character 910 3 at 4 0 4 hide
solid 3 ramp at 0 0 8 turn 90 0 0 size 4 2 6
event 4 box at 5 1 5 size 2 2 2 once if flag 300 off do show 2; flag 300 on; text "Look out!"
```

A world of the user's own (pack 91000 and up) has its settings first, and a quest is events:

```text
neo-rs level 1
name "Quest test"
ground grass
sky 1
music 1207
start at 0 0 0
add 2 character 914 0 at 2.5 0 5 turn -90 0 0 walks 8
name 2 "Lucy"
add 3 item 135 at 0 0 10
point 4 at 0 0 30 turn 180 0 0
path 8 dirt width 3 at 0 0 15 points 0 0 -6 0 0 0 4 0 6
event 6 talk 2 at 2.5 0 5 if quest "Coins" new do say "Lucy" "Please find 3 coins for me!"; quest "Coins" "Collect coins: {coins}/3"
event 7 pickup 3 do add coins 1
event 10 when if value coins >= 3 and quest "Coins" active do done "Coins"; money 100; text "You found all the coins! +100 NP"
savepoint 11 at 6 0 6
door 12 go 91001 1 at 0 0 40 turn 180 0 0 size 3 4 1
chest 13 757 1 money 50 at -6 0 12 turn 90 0 0
breakable 14 732 3 money 20 once at 6 0 -6
hill 15 flat at 20 0 20 turn 45 0 0 size 30 6 20
hill 16 pit at -20 0 0 size 16 3 12
water 17 deep back 4 at -20 -1 0 size 12 1 8
camera 18 at 0 6 -12 turn 0 20 0
camera 19 fov 30 at 14 3 10 turn -90 0 0
event 20 enter do camera 18; wait 1.5; line 909 4; glide 19 2; camera 18 look; wait 1.5; camera off; movie 4
```

The game's own pieces: `savepoint ID at ...`; `door ID go PACK POINT [exit] at ... turn ... size W H D` (or `warp PACK
ENTRY`: an entry record of a disc world); `chest ID PACK GROUP [item N COUNT | money N] at ... turn ...` (it looks like
chest GROUP, a script group of kind 1, of world PACK on the disc; its turn is the way the hero faces to open it);
`breakable ID PACK INDEX [item N COUNT | money N] [once] at ... turn ...` (breakable INDEX of world PACK on the disc).
Ground and water: `hill ID round|flat|dip|pit at X 0 Z turn ... size WIDTH HEIGHT DEPTH` (a user's world; its y is
ignored); `water ID wade|deep [back N] at ... turn ... size W 1 D` (`back N`, deep water only: the entry point it sends
the hero back to, 0 the world's start; left out, falling in ends the game).
Cameras: `camera ID [fov DEGREES] at X Y Z turn YAW PITCH ROLL` (where it is and the way it looks; the field of view
is the picture's height, 10 to 120 degrees, 50 when left out, about the game's own).

Event lines: `event ID TRIGGER [at ... turn ... size ...] [once [ever]] [if TEST and TEST ...] do ACTION; ACTION ...`.
- Triggers: `box`, `cylinder` (walk in), `talk N`, `pickup N`, `defeat N` (an added thing's id), `enter`
  (arriving in the world), `when` (its tests come true).
- Tests: `flag N on|off`, `value NAME OP N`, `item ID OP N`, `money OP N`, `quest "Name" new|active|done`;
  OP is one of `= != < <= > >=`.
- Actions: `text "..."`, `say "Who" "..."`, `show ID`, `hide ID`, `flag N on|off`, `set NAME N`,
  `add NAME N`, `give ITEM N`, `take ITEM N`, `money N`, `heal`, `quest "Name" "step"`, `done "Name"`,
  `wait SECONDS`, `warp PACK ENTRY`, `go PACK POINT`, `save`, `line PACK N` (line N of world PACK's own text),
  `camera ID [look]` (cut to a camera; `look`: it turns to keep the hero in the middle), `glide ID SECONDS` (the
  view moves to a camera; the next action waits for it), `camera off`, `movie N` (one of the disc's 92 movies,
  0 to 91). `{name}` in a text is the value's number.

Path lines: `path ID LOOK width W [loop] [at ... turn ... size ...] points X Y Z X Y Z ...` (2 to 64 points, in the
path's own frame; the width 0.25 to 40). Looks: `dirt`, `gravel`, `sand`, `stone`, `cobbles`, `planks`, `grass`,
`snow`. `walks ID` after an added character's place sets it walking a path. `name ID "..."` (after the piece's line)
names a piece. `music KEY` (a user's world) is a disc world's music record's key.

## The parts, in the order they're built

1. **The editor and the level's own things** (built 2026-12-08):
   - open and close, the game paused, and the free camera (not over a movie);
   - pick a placed object or a piece of the level's scenery mesh with the mouse, and move, turn,
     resize or hide it (with Unity-style handles since the same day; see Controls);
   - Shift+click picks more things, which move, turn and hide together (a tree is several
     pieces: its trunk and each layer of branches);
   - undo and redo, and save.
2. **Solids** (built 2026-12-08). Boxes and ramps that the hero stands on and walks into, and the
   camera keeps out of. They show in play as plain stone blocks (this build's own look).
3. **Placing things from the disc** (built 2026-12-08; since the same day the Project panel, see
   "Unity's layout"). Three lists are read from the disc when the editor first opens:
   - **Characters:** the developer spawner's list (each named record once: region and record),
     in the folders Enemies, NPCs and Bosses and others;
   - **Models:** every world's placed objects that have a model, named by the object's number and
     the world's area, with its rough size (This world, or All worlds with this one first);
   - **Items:** every named item.

   A tile double-clicked (or Enter in the Project's search) goes ahead of the camera on the floor,
   facing it; a tile dragged into the scene goes where the mouse points at the floor. Either way
   it is picked, so the handles move it at once. A model comes at the size it has in its own
   level, with its box's middle on the spot and its bottom on the floor. An item whose model isn't
   in this world isn't added (the Project says so): most items' models come with the levels that
   use them, and only the coins, potions and a few others are everywhere.
4. **Events** (built 2026-12-08, after the user's "Continue"; more triggers, tests and actions
   came with part 6). An event area is a box or a cylinder (the Hierarchy's + menu), drawn in the editor as a green outline, as Unity draws a
   trigger, and not drawn in play. When the hero walks in, its actions run in order:
   - **Text:** a text box with the user's words, with no speaker. Letters outside plain ASCII
     show as "?". The next action waits until the box is closed.
   - **Show** or **Hide** a thing added, by its id.
   - **Flag:** set or clear a story flag.
   - **Warp:** to an entry record of a world. In the same world the hero is put on it. Another
     world is reached as the developer menu's warp reaches it (the game is made again there,
     keeping the story flags, items, Neopoints and the heroes' health), then the entry record. A
     warp ends the list.

   An event runs when the hero walks in, and not again until he has left it. "Only once a visit"
   runs it only the first time each time the world is entered. "Only while flag N is set (or
   clear)" holds it until the flag fits, even while he stands in it. Standing in an area when the
   world starts is an arrival, not a walk in, so a warp onto another event area doesn't run it.
   Things shown or hidden by events go back to the file's choice when the world is entered again.
   A new flag test or flag action starts on flag 742, the last one a save keeps, which no level of
   this build reads or sets; any other number can be typed, and changes the story as the level's
   own scripts would.

   The user's solids also push the current world's characters (enemies and townsfolk) out
   sideways: they walk on the level's own paths, so to them a solid is a wall, never a floor.
5. **The user's own worlds** (built 2026-12-08, after "Continue until you have a fully working
   editor ... several kinds of quests and different worlds"). The + menu's **New world** makes the
   next free pack from 91000 ("World 1", "World 2" ...), saves it and goes there with the editor
   open. With nothing picked, the Inspector's **World** section sets:
   - **Name** (shown in the Hierarchy);
   - **Ground:** stone, grass, sand, snow, dirt or dark (a made-up pattern, this build's own look;
     a flat floor 1,200 units across);
   - **Sky:** 1 to 3 (the reed field's skies);
   - **Start here:** the camera's spot on the floor is where the hero arrives.

   A world is reached by a warp or go event, or the developer menu's warp, and is entered in place,
   keeping the game (story flags, items, Neopoints, health and quests). **Entry points** (+ menu,
   a post with an arrow) are where a `go` event puts the hero, in this world or another. A game
   saved in one of these worlds is loaded back into it.
6. **Quests** (built 2026-12-08, the same request). Events now have:
   - **Set off by:** walking in (box or cylinder), **talking to** an added character (Square within
     4 units, in front of the hero; the two turn to each other), **picking up** an added item,
     **defeating** an added character, **entering** the world, or **its tests coming true**.
   - **Which:** the added thing a talk, pickup or defeat event is about (the one picked when the
     event was made, else the first that fits; typed as its id).
   - **Runs:** every time, once a visit, or once in the game (kept with the save).
   - **Only if (all of these):** up to 4 tests: a flag; a quest value (`=`, `!=`, `<`, `<=`, `>`,
     `>=` a number); how many of an item the hero has; the Neopoints; a quest not started, under
     way or done. A quest test on an event that starts that quest begins as "not started".
   - **Then, in order:** up to 8 actions: Text, Say (a name over the box), Show, Hide, Flag, Set or
     Add a value, Give or Take items, NP (add or take Neopoints), Heal, Quest (start it, or set its
     step's text), Done, Wait (seconds), Warp (world and entry record), Go (world and entry point),
     Save (the game's save screen).
     `{name}` in a text, say or quest step is the value's number ("Coins: {coins}/3").

   Values and quests are the game's: a value is a named number (0 until set), a quest has a name,
   its step's text and whether it's done. The quest list shows at the top right in play (the five
   started last; one done shows "[done]" for 8 seconds), and "New quest: X" or "Quest complete: X"
   at the top for 4 seconds (counted while no text box covers it). They're kept with each save in
   `<save file>.quests.txt` (one block per save slot, found by its bytes, the last 200 kept),
   written when the game is saved and read when it's loaded.

   Kinds of quest this makes: fetch (pickups add to a value, a `when` event finishes it), talk
   chains (each talk tests the quest's state), defeat a number of enemies, reach a place (an area
   with a quest test), bring an item (a talk with an item test, then Take), rewards (Give, NP,
   Heal), a journey through several worlds (Go to an entry point), and timed scenes (Wait between
   texts).
7. **Walking paths, names and music** (built 2026-12-08, after "Add more and polish what we have. Like can we make
   walking paths too?"):
   - **Walking paths** (+ menu, Walking path): a strip of ground laid along a smooth curve through its points, in
     one of eight looks (this build's own pictures): dirt, gravel, sand and grass and snow worn into the ground with
     ragged sides; stone flags, cobbles and wooden planks with straight sides. It lies on the ground under it (the
     level's floor, hills included; not on the solids), drawn in play as in the editor. A new path has three points
     running away from the camera, 3 wide. The handles move, turn and size the whole path; while it is picked its
     points show as white squares over everything, and a click on one picks that point (its Move handle moves it,
     G drops it to the floor, Delete takes it away; a path keeps two). The Inspector's **Walking path** section:
     Look (a click steps through them), Width (typed), Ends (open, or joined in a loop), how many points, and **Add
     point** (after the picked point, halfway to the next; after the last, on along the last two) and **Remove
     point**. A path is picked in the scene by clicking on its strip.
   - **Characters walking a path:** an added character's **Character** section has **Walks along** (stands still,
     then each path in turn). In play it walks from the point of the path nearest it to the end and back (a loop:
     round and round), at its own walk. Townsfolk stop for the hero in front of them as on the game's scripted
     walks, and everyone stands while a text box is open. An enemy patrols the path with its own patrol state
     (SPEC-0038 state 6: it leaves the path to fight and goes back).
   - **Names:** the Inspector's name is a field: click it and type to rename what you added (Enter sets it; emptied,
     it goes back to its own name). The Hierarchy, the event rows' "Which" and the Walks along button show names.
     A copy (Ctrl+D) is named as Unity names one: "Lucy (1)". A new Say action on a talk event takes the name of
     the character talked to.
   - **Music** (a user's world, World section): the game's default, then each disc world's music in turn, named "Like"
     the first world found playing it (read with the Project's lists). It plays at once, as in that world (its
     variant test left out).
   - **Save** (a new action): opens the game's own save screen, as a save point does (the user's worlds have none
     of the disc's save points), so a world can have a save spot: a talk to a character, or an area walked into.
     The game saved there loads back into that world, at that place, with its quests and values.
   - **Fixed on the way:** a defeat event waited for the enemy's body to be taken away, so a Dumb Skeleton (which
     lies in a heap and gets up again) never set it off; a defeat now counts when the game's own dead test says so
     (each time it falls). An enemy given a path, or losing it, while it is in the world is brought in again, and a
     changed path changes its patrol at once (it was taken only when the world loaded). A path's point has no
     Rotation and Scale rows in the Inspector (a point has a place only).
8. **Invisible walls** (built 2026-12-08, after "I want to be able to make invisible Collision blocks or walls"): any
   box or ramp can be left undrawn in the game (the Inspector's Solid section, "Drawn in the game"; the file's
   `invisible`), and the + menu's **Invisible wall** makes one 8 wide, 4 high and half a unit thick. It is met as any
   solid: the hero stands on it and is stopped by it, characters are pushed out of it, and the camera meets it, as
   the game's camera meets the level's own walls (all but one kind of them). The editor shows it as see-through
   blue.
9. **The game's own pieces** (built 2026-12-08, the first step of "Toward the whole game"; the user's "Yes continue"):
   - **Save point** (+ menu): the world's own save point list gets it (after the disc's, the game's limit of 8), so
     the game's save-point step runs it unchanged (SPEC-0025): its glow (effects 400 and 404 at the nearest one), cue
     0xA8 within 15 units, "Save Game" within 5, and Square opens the save screen and makes it the restart point.
     The editor draws a post and the 5-unit ring.
   - **Door** (+ menu): a rectangle tested with the game's door test (SPEC-0018 door use: the slab with margins 1.5
     and 3 times the hero's radius) after the level's own doors; the game's door prompt, "Enter" (label 13) or "Exit"
     (26), until Square sets the door-confirm flag (SPEC-0022, SPEC-0006), then a 6-frame fade-out to black, about 7
     dark passes, the trip (as a `go` or `warp` action makes it) and a 5-frame fade-in (the lengths of the game's door
     replacement, SPEC-0026). Inspector: goes to an entry point (the editor's) or an entry record (the game's), the
     world, the point or entry, the prompt. It isn't drawn in play: a model put on it gives its look.
   - **Chest** (+ menu): the look of one of the disc's chests (every world's script groups of kind 1 with a model,
     listed as the Project panel reads the worlds; the Inspector's Look steps through them), read from its own world
     at run time: its placed objects, object 0 on its open clip (its motion stream), breakable 0's cylinder as the
     body that stops characters (met as the game's breakable cylinders, SPEC-0018), locator 0 as the hero's place and
     trigger 0's sphere as the press area. It opens by the game's press rule (SPEC-0048 Lock chests, without a lock):
     in the sphere, no Square caption set before it in the pass, the hero not busy, "Open" (label 6); Square with the
     hero on the floor: the hero to the locator facing the chest, the open clip, effect 790 and cue 142, the hero's
     animation 162, then the reward dropped at the drop point (A = X + 2.4 d + 0.4 up) flying back toward the hero,
     coins 0.4 s apart, as the game drops a chest's. Opened once in the saved game (kept with the save's quest
     progress); an opened chest loads open. Its rewards are the user's (an item and how many, or NeoPoints) in place
     of the disc chest's placement. Its cameras aren't played (they belong to its world).
10. **Breakables, hills and water** (built 2026-12-09, the user's "Do both"):
   - **Breakable** (+ menu): one of the disc's breakables (every world's with a body and pieces that isn't part of
     a chest's or a switch's group, listed as the Project panel reads the worlds; the Inspector's Look steps through
     them), read from its own world at run time. It joins the world's breakables after its own, so the game's rules
     run it as they run the level's (SPEC-0048): it breaks to a swing, a landing or a shot as the disc one does (its
     element gate too), with its effect, sound and its own pieces flying; whole, its body stops characters (the
     breakables' cylinders, SPEC-0018). The disc one's script, drop and spawn are left out; what it gives is the
     user's (an item and how many, or NeoPoints), dropped where it stood as an enemy drops its NeoPoints. **Once**:
     broken, it stays broken in the saved game; otherwise it is whole again the next time the world is entered (Play
     from the editor carries on the game, so what was broken stays broken until then).
   - **Hill** (+ menu, a user's world): a round hill, a flat-topped hill, a dip or a pit; Scale's x and z are its
     width, y its height or depth; hills add up where they meet. Everyone walks over them, the camera and shadows
     follow the ground, paths lie on them. This build's own shapes (the disc's worlds bring their own ground).
   - **Water** (+ menu): a sheet of water (this build's own look, see-through with its ripples drifting, or a disc
     world's water, the Inspector's "Looks like": part 19). **Wade**: walked
     through; where it is over 2.3 deeper than the hero he drowns and the game is over, the game's deep pool rule
     (SPEC-0055 section 9). **Deep**: the game's deadly water (SPEC-0055 8A): the hero falls in with the game's drown
     animation and splash and comes back at the entry point the Inspector's "Back at" names (the start, or one of
     the user's points) with 5 health less; with none, the game is over. Put it in a dip or a pit for a pond.
   - **Cut out floors and walls** (+ menu, part 20): a box in a world of the disc inside which the level's own
     floors and walls are gone; the Inspector's Cut section names where a hero falling into its pit comes back.
11. **The game's text, camera shots and movies** (built 2026-12-09, the user's "Yes continue"):
   - **Camera** (+ menu): a view for cutscenes, put where the editor's view is and looking the same way. The
     Inspector's Camera section: Field of view (10 to 120 degrees high), **Align with view** (Ctrl+Shift+F, Unity's
     key) moves it to the view, **View through it** puts the view where it is. Drawn as Unity draws one: lines to
     the corners of what it sees (4 by 3, the game's screen) and a little roof on its top edge.
   - Event actions **Camera** (cut to a camera; click its second value to have it turn to keep the hero in the
     middle), **Glide** (the view moves from where it is to a camera over the seconds given; the next action waits
     for it), **Cam off** (back to the hero's camera) and **Line** (line N of any world's own text, as the game shows
     it: its speaker, its box and colour; the Inspector shows the line's words). A shot is played as the game plays
     a level's scripted camera (SPEC-0027: a camera track of the world, end mode 1 so the last pose holds) with the
     hero held and the HUD down; it ends with the event's actions (none left, no text up, no wait running) or a Cam
     off, and the view goes back to the hero's camera as after the game's own cutscenes.
   - **Movie**: one of the disc's 92 movies (SPEC-0026), played as the game plays one (it goes on the game's movie
     list and on the movie viewer's list as seen); the Inspector names it by its file.
12. **Made for AIs too** (built 2026-12-09, the user's "make it ai friendly where a ai could use this editor to make a
   new level super easily"): everything the editor does can be done by writing the file and running the tools, with
   no mouse. `docs/LEVEL-AI.md` is the guide (the way to work, units and axes, every kind of line, recipes, scripts,
   a checklist; a test fails if it misses a kind of line or action), printed by `neopets-app --level-help`. The
   tools (`level_tools.rs`):
   - `--level-new "NAME"`: the next free world of the user's, with a name and a start; prints its number and file.
   - `--level-check WORLD|FILE`: each problem as `FILE:LINE: error|warning: ...`, saying what to write instead, then a
     summary of what the level has; exit code 1 on errors. Beyond the lines that can't be read
     (`level_edit::check`): ids used twice; a talk, pickup or defeat that doesn't name an added character or item;
     show and hide of something that isn't added; cameras, points, paths and water's way back that aren't there;
     quests tested or finished that nothing starts, values tested or shown that nothing sets; events with nothing to
     do; pieces off a user's world's floor; hills in a disc world. Against the disc (the catalogue): characters,
     models, items, chests, breakables, music, worlds, lines of text, points in other user worlds, and items whose
     model is their own world's (not seen in the user's worlds).
   - `--level-catalog [KIND] [WORDS]`: what the disc has, with the numbers a file uses: worlds (with their names),
     the user's worlds, characters (enemy, townsfolk or other), items (and whether they are seen in every world),
     models (with their sizes), chests, breakables (a look-alike says which it looks like), music, every world's
     lines of text, the 92 movies, and the grounds, skies, path looks and hill shapes. Read from the disc once (about
     two seconds) and kept in the levels folder as `catalog.txt`; `--level-catalog rebuild` reads it again.
   - `--level-script FILE [--show]`: the game run (a hidden window unless `--show`; Dev mode on for the run, not
     saved) with a script's commands: open a world, open the editor, play, press or hold the pad's buttons and
     sticks (walking, the camera), press keys, set the editor's view (`view top`, `view all`, `view camera ID`, from
     a point at a point), write the ids, take pictures, and the editor's own test commands. Commands that load a
     world wait for it; the game ends after the last one.
   - `--level-shot WORLD [top|all|camera ID|X Y Z X Y Z] OUT.png`: a picture of a world (from above unless asked),
     the level filling the scene between the panels, with each piece's id and kind written over it.
   - In the editor: **Piece ids** on the scene bar writes each piece's id and kind over it (and "start" over the
     start), and the file is read again when another program changes it (a text editor or an AI; looked at twice a
     second while the editor is open, with an undo step and a note).
   - Tried from the guide alone (2026-12-09): two new worlds (a quest giver, three motes, one on a platform up a
     ramp, a reward, an arrival cutscene with a cut and a glide, doors both ways, a chest), checked, pictured and
     played by script through the cutscene, the talk, the quest's start and the door.
13. **Townsfolk in events; locked and sealed chests** (built 2026-12-09, the user's "Sure do both."):
   - `talk town "NAME"`: an event set off by talking to one of a disc world's own characters, by its name. While
     such an event can run (its tests hold, and a `once` one hasn't run), the character offers "Talk" through the
     editor's chooser and Square runs the event instead of its own talk; otherwise the game's talk is untouched. The
     Inspector's trigger list has "Talk to townsfolk" (the name is typed in the target field). The catalogue lists
     each disc world's own characters (`townsfolk PACK NAME`, from the world's embedded region: characters streamed in
     from other regions aren't there), and the script command `townsfolk` prints who is really standing in the
     current world. The checker warns when a name isn't among a disc world's own (it may be streamed) and when a user's
     world has the trigger (they have no townsfolk).
   - `key ITEM` on a chest: locked as LockChest locks the game's chests (SPEC-0048 Press rule, step 4): Square opens
     it only when the hero carries the key, and takes all of it. Without it the chest's `locked ID` events run (a new
     trigger, "Chest locked" in the Inspector); with none, a short note names the key (this build's own words).
   - A chest copied from one of the disc's 39 element-sealed chests (script group kind 2; the catalogue lists them as
     `sealed, opened by element E`, 185 chests in all now) keeps its seal (SPEC-0048 Element gate): the seal is the
     disc's breakable 1 of the group, joined to the world's breakables at its place on the chest, so the game's break
     routes meet it. The hero's blade with a Mote of the seal's element (or Nova) breaks it; any other Mote makes Tor
     recoil. The open then follows the game's order from step 2 (holster, cue 182, effect 791, the hero's animations
     192 and 186), and the reward flies from X + 2.2 d. Near it, context prompt 29 or 30 shows instead of "Open";
     object 1 stands until the seal breaks and object 2 shows once open. Opened chests stay open in the saved game.
   Verified in hidden windows on the disc: a locked chest (the `locked` event's text and give, then the open taking
   the key and paying 25 NP), a sealed chest of world 757 hit with the wrong Mote (recoil, shut) and the right one
   (seal broken, open, 30 NP), and world 750's Chelsie talked to through an event, her own "Talk" back afterwards.
14. **Cutscenes that move people** (built 2026-12-09, after the user's "Continue."): three event actions, also in the
   Inspector's action list (Walk, Place, Face; "hero" or a character's id is typed as the first value):
   - `walk ID|hero POINT [wait]`: an added character walks to a point of this world as the game's WalkEntity walks
     one (SPEC-0030: its script walk, held, stop distance 1.0, turned to the point's facing at the end), or the hero
     as WalkHero walks him (held while he walks; the hold ends with the walk unless a camera shot holds him). With
     `wait` the next actions wait until the walk is over, at most 20 s.
   - `place ID POINT`: an added character put on a point at once, facing its way (as MoveEntity, SPEC-0030 row 112).
   - `face ID|hero ID|hero`: one turns to face the other at once.
   A character an event walked or placed stands where it was sent for the rest of the visit (its path stops walking
   it). Verified in a hidden window on the disc: a camera shot, Lucy walking to a point and turning to the hero, her
   line, the hero walking up and turning to her, the camera back; and `place` with `face`.
15. **Solid disc models** (built 2026-12-09, after the user's "Continue."): an added disc model now brings the
   walls and floors of its own placed object, posed where it was put. Its header's pushing boxes and spheres (kinds
   4/7 and 1, by the rules the play uses for the world's own placed objects, SPEC-0028) and its upright cylinders
   stop the hero; its inline model set's height patches (SPEC-0018) are floors he stands on, tested directly
   rather than through a world's grid cells. A model resized from its own size, or hidden, is only drawn. The
   catalogue marks the 575 of 3,305 disc models that have such parts `solid`; the others still need a solid box to
   stand in. A `hero` script command prints where the hero is. Verified in a hidden window on the disc: the hero
   stops against a chest model (699 0) and slides along it when it is turned, and stands on a swamp lily pad
   (735 28) on the ground and raised by 0.5.
16. **Sounds, lights, haze and moving models** (built 2026-12-09, after the user's "Do both"):
   - Event actions `sound CUE [POINT]` (one of the game's 192 sound effects, its main bank's cues, played as the
     game plays a cue, heard from a point or everywhere), `haze off|PACK|R G B STRENGTH [depth D] [tint R G B
     STRENGTH]` (the world's haze for the rest of the visit) and `move ID POINT [SECONDS] [wait]` (an added model
     glides to a point's place and turn; a solid one takes its walls and floors along, and a floor rising under the
     hero lifts him).
   - World lines `light PACK` (the characters lit with disc world PACK's light sets) and `haze ...` (the world's
     haze), with Light and Haze rows in the World section next to Music.
   - A haze is the game's own atmosphere zone record: a whole-world zone (no outline, no gate) with the depth haze's
     colour and weight and the picture's tint, chosen by the game's zone rules (SPEC-0028 section 11) and drawn by
     haze.rs. `haze PACK` takes a disc world's own (its first such zone). The world-change crossfade is reset when a
     world's own haze is put on: it only ends when the eye moves 50 away, and a user's world often starts where the
     last eye was, which left the haze faded to a tenth.
   - The catalogue lists `sound 0 to 191`, the 140 worlds with character lights (`light PACK`) and the 126 with a
     whole-world haze (`haze PACK is ...`); the checker reports a world with none named, and a sound past the last.
   - Test script commands `haze` (the haze the game chose) and `hero` (where the hero is).
   Verified on the disc: Black Keep's white mist on a user's world and an event's dark swamp haze with an orange
   tint (pictures), a lily pad rising 2 and turning 45 degrees over 2 s with the hero carried up on it, the swamp's
   lights changing the hero's colours (part 23 found this may have been the last world's lights left over), and both sounds starting in a visible window (a hidden window has its
   sound off, so a cue never starts there).
17. **Looping sounds and a camera on a path** (built 2026-12-09, after the user's "Do both"):
   - A point can carry a looping sound, as an Audio Source on an empty object in Unity: `point ID at ... sound CUE
     radius R [inner R0] [volume V]`, and a Sound row in the point's Inspector section. The points' sounds join the
     world's own placed sound emitters (World `ambients`, after `own_ambients`) and are played by the game's rules
     (SPEC-0031 Placed sound emitters): the area bank the world's music brings, heard within R, full within R0,
     kept alive while the listener is in range.
   - The catalogue lists each disc world's looping sounds with the music that brings their bank
     (`ambience PACK CUE radius R volume F (Area; with music KEY)`, 312 of them).
   - Event action `ride PATH SECONDS [up H] [look]`: the camera rides along a path's curve (the same curve the ground
     strip follows), evenly by distance, H above it, facing the way it goes or at the hero, as a keyed camera track
     (SPEC-0027 Scripted cameras), the next actions waiting until it ends. Ride in the Inspector's action list.
   - Test script commands `eye` (where the camera is) and `sounds` (the area bank, the listener, each point's sound
     with its tries and whether it plays).
   Verified on the disc: a 12 s ride round a four-point path (start, corners, end and timing; pictures), `look`
   facing the hero's head, and Western Brightvale's cue 3 starting and playing on in a user's world with its music.
   Found: the user's saved Sound settings have Ambience at Off, which silences every placed sound, the disc's own
   too; and some catalogue cues are empty in their bank (Bogshot's 2 and 6, Brightvale's 1), refused by the cue
   engine, so the disc worlds' own emitters with them are silent in this build as well (R-0337).
18. **Character animations, timers and counters** (built 2026-12-09, after the user's "Do both"):
   - Event action `anim ID|hero NUMBER [loop] [wait]` / `anim ID|hero stop`: an added character plays one of its
     own animations as the game's scripts play one (PlayEntityAnim / LoopEntityAnim: held meanwhile, a
     once-through freed at its end; `stop` as ReleaseEntityControl, back to its idle); the hero as PlayHeroAnim, or
     LoopHeroAnim for up to 10 minutes with control back after. `wait` holds the next actions until a once-through
     ends (as the game's wait for an entity's clip; 20 s at most). The numbers have no names: the test script
     command `anims ID|hero` lists the ones a character has (Oscar 120, the hero 170).
   - Event action `timer NAME SECONDS [repeat]` / `timer NAME off` and trigger `timer NAME` (Timer runs out, the
     tenth trigger kind): the visit's timers count down while no text box is up, and set off their events as they
     run out (le::Happening::Timer, matched by EventRun::step like a talk).
   - Event action `counter NAME "LABEL" [of N]` / `counter NAME off`: a value (or a running timer's time left, m:ss)
     shown at the top of the quest list for the visit, as `Coins: 2 / 3`.
   - The checker reports a `timer NAME` event no action starts and an `anim` naming something not a character.
   Verified on the disc (a user's world, pictures): a 3 s timer then a repeating 2 s one adding a coin each time
   (exact ticks), the counters on the screen, Oscar's animations 12 (waited through, 1.6 s) and 30 (a loop, then
   `stop` back to his idle), and the hero's 162 waited through. Not verified: the Inspector's new trigger and
   actions by hand.
19. **The journal lists the user's quests; water looks** (built 2026-12-09, after the user's "Do both"):
   - The pause menu's journal (the game's quest page) lists the user's quests after the game's own, as its rows
     look: a quest being done in gold with its step under it, a done one grey with "Done" (menus.rs; no map marks;
     a letter past the game's 256-character set shows as ?).
   - `water ... look PACK` and the Inspector's "Looks like" row: placed water takes disc world PACK's water (SPEC-0046
     level water: the world's biggest flat, textured part that scrolls, with its normals up): its picture, repeating
     as often a unit as on the disc, its vertex colour's mean as a tint, its blend, and its scroll. The catalogue
     lists the 73 worlds with water (`water look PACK (Area)`; the catalogue file is now `neo-rs catalog 3`, so an
     older one is read again) and the checker reports a look naming a world without water.
   Verified on the disc (pictures): the journal with a quest being done and a done one, opened by the D-pad's
   right; Brightvale Coast's (772) blue rippling water and the Ancient Sewers' (1077) murky water beside this
   build's own. Not verified: those looks beside the worlds' own water (neither start spot shows it), the scroll's
   speed against them, and the Inspector's row by hand.
20. **Cuts in a disc level's floors and walls; enemies that come up from the ground** (built 2026-12-09, after the
    user's "Continue"):
   - `cut ID [back POINT] at ... size W H D` and the + menu's **Cut out floors and walls**: inside the box a world
     of the disc loses its own floors (the ground grid's height patches of its own model set, SPEC-0018 Ground
     probe) and walls (its own frame records, whose middle is inside), for the hero, the enemies and the camera
     alike. The scenery stays drawn (hide its pieces as before) and the placed objects keep their floors and walls.
     Where nothing at all is under it, its bottom is the game's deadly ground with no surface word (SPEC-0055 8A:
     the fall death, clip 136) and the hero comes back at the start, an entry point or nowhere (the Inspector's Cut
     section, "Falls back to"), with 5 health less. Drawn in the editor as a red box, crossed.
   - `emerge D` on an added enemy and the Character section's **Comes up** (No, 5, 10, 15, 20): it waits hidden in
     the game's state 8 and comes up as the hero comes within D (SPEC-0038 Behavior 40), with its record's own hide
     and rise animations when the disc has that record come up, else the first pair it has (9 and 10, or 127 + s
     and 132 + s for selector s). A character without such a pair stands (the editor's message says so); not with
     a walking path. The checker refuses `emerge` on a character the catalogue doesn't list as an enemy.
   Verified on the disc (pictures): in the Ancient Sewers (1077) a cut over the edge wall the hero stopped at lets
   him walk on through the slime curtain to the next wall; a cut under the start drops him from the walkway to the
   floor below; one with nothing under it drops him onto its bottom, where he dies the fall death and comes back
   at the start. In a user's world a Dumb Skeleton and a Swamp Tentacle stay hidden until the hero comes near, then
   come up (the skeleton through the dirt); a Thug, which has no hiding animations, stands. Not verified: the
   Inspector's new rows by hand; the enemies' own walking over a cut floor (their navigation mesh isn't cut).
21. **The game's boss fights** (built 2026-12-09 by a parallel agent, after the user's "Can you just do everything
    else"):
   - `boss ID FIGHT [near D] [back POINT] [kit] at ... turn ... [hide]` and the + menu's **Boss fight**: one of the
     disc's ten boss fights (juppie1, gnarfas, serpent, knight, juppie3, ixi, king, gelert, draik, sisters) stands
     in the world as an added character of the boss's own look record, held in his action 0 idle (SPEC-0012,
     SPEC-0019; R-0339 for the other eight) and not hit. Walking within `near` (8 by default, up to 50; 0 means only
     an action starts it) or an event's new **Fight** action (`fight ID`, which ends the action list like a warp)
     fades out into the developer menu's fight in the boss's own arena (SPEC-0062): its scene, floors, walls,
     cameras, script and flags, and with `kit` the game's kit for it; without `kit` the hero takes his own things in
     and keeps what he wins. The user's world waits meanwhile (main.rs, the boss trip).
   - The win is the first tick an arena boss that isn't inactive is beaten with none still fighting; the fight is
     over at the arena's own travel out, or after 180 quiet ticks (no fade, held hero, camera play, text, movie,
     script thread or dying boss), or at most 60 s after the win (this build's rule, R-0338; R-0340 asks about the
     multi-phase fights). Back home the boss is gone, the world's `defeat ID` events run, and the hero stands at
     `back` (a point or the start) or where he was. Leaving before a win comes back with no win.
   - The Inspector's **Boss fight** section: the boss, where it starts (8, 12, 20, 30, only a Fight action, 4), where
     he comes back to, and what he fights with. `--level-check` makes sure each boss's record and arena are on the
     disc; script commands `defeat` (the developer kill) and `fight` (the trip's state).
   Verified on the disc (pictures): the Black Knight walked up to, fought in arena 989 with the game's kit, won (by
   the developer kill), back at a point with the defeat event's text and pay; the Werelupe King started by an
   event's Fight action, fought with the hero's own things, the arena's own ending (Tor gives Illusen's Charm) played
   before the trip home, the charm kept. Not verified: winning by fighting, losing, leaving early; the other eight
   bosses; saving during a fight; co-op; movies on; the Inspector by hand.
22. **Breakables in a chain, a chest's own cameras, and the game's loading on trips** (built 2026-12-09 by a parallel
    agent, after the user's "Can you just do everything else"):
   - `after ID2` on a breakable and the Breakable section's **After** row make it the next stage of a chain, as the
     game's switch groups chain theirs (SPEC-0048 Switch groups): it isn't there (state 0) until the stage before
     breaks, then shows at once (state 3) and can be broken 24 ticks later; a stage that another comes after breaks
     the chain hook's way, with no cue and no push. A new trigger **Breakable broken** (`broken ID`, any break: a
     hit, a blast, its chain or an action) and action **Break** (`break ID`, a level script's Break: state 1 only,
     with its pieces, drop and cue, no push; R-0347 for whether it arms the next stage, which this build does). The
     picked breakable's chain is drawn as arrows. The checker refuses a chain that comes back round, a breakable
     after itself or after nothing, and `broken`/`break` naming what isn't a breakable.
   - `camera own|off|CAM [CAM2]` on a chest and the Chest section's **Camera** and **Then** rows. Own (the default,
     not written) plays the disc chest's script-group cameras 0 and 1, moved and turned with the chest (this build's
     choice; the game's chests never move); the user's cameras are held still. They play at SPEC-0048's steps: a
     lock chest's camera 0 at the open and camera 1 after the reward and a second; a sealed chest's camera 0 after
     0.3 s (waited for) and camera 1 before animation 186.
   - A door, `warp` or `go` to another world of the disc loads as the game's door replacement does (SPEC-0026): a
     6-frame fade-out with flag A, the load at the 0.1 s gate, flag B's six settle passes, then the 5-frame fade-in;
     the game's loading spinner (SPEC-0023 section 35, drawn for every load now) shows over the fade. An interior
     gets the exterior its cells name loaded beside it (this build's choice; R-0346 asks whether disc doors take the
     same fade-out).
   Verified on the disc (pictures): three Rathbone urns in one spot broken in turn with a `broken` event at the end;
   `break` breaking an urn and its event paying; a 757 chest's own two shots moved with it; two user cameras; a door
   from a user world to the Ancient Sewers, stepped tick by tick (spinner over the fade-out, black, fade-in). Not
   verified: sealed-chest shots, a trip to an interior or by `go` to a point, the spinner over a long load, the
   rows by hand.
23. **Lamps, haze zones and falls** (built 2026-12-09 by a parallel agent, after the user's "Can you just do
    everything else"):
   - `lamp ID [colour R G B] [strength S] [radius R] [off] at X Y Z` and the + menu's **Lamp**: a point light.
     Characters take it as the game's own type-3 point lights (SPEC-0046 Character lights): the lamps that are on
     are one ungated record walked before the world's own, with zone key 255 (outside the disc's 0 to 44). It lights
     fully out to half its radius and nothing past 0.9 of it. The ground, the scenery, placed objects, a user's
     world's floor, hills, solids and paths, and added models, chests and breakables are shaded at their corners by
     the same rule (this build's own: the game's world geometry is unlit, R-0355); a user's world's land grid lies
     under each lamp too. An event's `show`/`hide` turns it on and off; the checker warns about one that starts off
     with no `show`. In a user's world the character light walk now runs (the game skips it off a ground entry, so
     the characters there used to keep the last world's lights: part 16's "the swamp's lights changing the hero's
     colours" may have been that; the agent found `light PACK` gives only the default lights for 713, 732 and 1077
     in this build, their light sets being all gated).
   - `hazezone ID haze off|PACK|R G B STRENGTH [depth D] [tint R G B STRENGTH] [fade F] [hero] at ... size W H D` and
     **Haze zone**: while the camera (with `hero`, the hero) is in the box, the haze is its own; within F of the box
     (50 if left out) it comes in by the game's zone rule (SPEC-0028 section 11, weight 1 - (g - 1)/(F - 1)), laid
     over the game's haze in id order. Where one side has no haze only the weight fades (this build's choice).
   - `fall ID [look PACK] [speed S] [sound CUE radius R [inner R0] [volume V]] at ... size W H D` and **Falls**: a
     straight, unlit sheet from the top of the box's back to the bottom of its front, in disc world PACK's water
     look or this build's own white water, flowing down at S units a second (8 if left out); its sound joins the
     points' looping sounds. A look only (R-0354 asks how the game draws its falls): put water at its foot and a
     solid behind it.
   - The Inspector's **Looks** section: the settings typed as the file has them (bad words refused with a help line),
     and the Looks like row for falls. A picked lamp shows its reach as rings. Script command `lights`.
   Verified on the disc (pictures): lamps in a user's world (floor, hill, solid, an added model and the hero dark
   without, coloured with) and in the Ancient Sewers, an event's `show` turning one on; an own haze zone inside,
   fading at its edge and gone outside, with weights as the rule says; a zone with Black Keep's haze; falls in
   Brightvale Coast's water and white water, flowing down. Not verified: the Inspector rows and + menu by hand, a
   fall's sound heard, a lamp's `hide` in the game, many lamps' cost (moving meshes are shaded again each frame).
24. **More shapes, rock and ground paint; cuts that take the objects' floors and the level's boxes** (built
    2026-12-09 by a parallel agent, after the user's "Can you just do everything else"):
   - `solid ID cylinder|steps ...`, the + menu's **Cylinder (a solid)** and **Steps (a solid)**, and the Solid
     section's **Shape** row (Box, Ramp, Cylinder, Steps). A cylinder stands on its oval (Scale x and z), y high;
     pitched 90 it is a log. It is met as 24 push boxes, from each side in to its middle, and its top is the exact
     oval. Steps rise along their Z arrow, a tread to about every 0.4 of height, drawn as treads and met as the ramp
     under them, as the disc's own stairs (SPEC-0018 Pack 1056, G-124); the checker warns past 25.8 degrees.
   - The hero walks onto a user solid or rock whose top is under 0.55 over his feet (this build's own, after G-002's
     wall lines walked over below 0.55), so a ramp or steps lead onto a box as high as their top. Before this, the
     ramp's own back block stopped him on a ramp 2 high and 6 deep. This changes every user solid: a box under 0.55
     is now stepped onto rather than pushed against.
   - Rock: `hill ID cliff|cave|tunnel|steps ...` and the + menu's **Cliff, cave or tunnel** (the Hill section's
     Shape goes on to cave, tunnel and ground steps). It stands on the land under its middle, its sides reaching
     under the lowest ground beneath it. Its blocks are push boxes for the hero, the characters and the camera, and
     the ground probe finds their tops. Caves and tunnels have an opening about 0.4 of the width wide (the checker
     warns under 4 high); ground steps are walked as steps are. Drawn with its tops in the world's ground look and
     its sides in this build's own banded stone. Only in the user's worlds.
   - Ground paint: `paint ID LOOK [square] ...`, the + menu's **Ground paint**, and the Paint section (Looks like,
     Edge). The floor's picture in another look, on an oval or rectangle, draped on whatever ground lies under it up
     to Scale's y above (land, rock tops, a disc world's floors), cut along a ragged edge; later paint is drawn over
     earlier.
   - Cuts: `cut ... [objects] [boxes]` and the Cut section's **Objects** and **Boxes** rows. `objects` also takes the
     placed objects' own floors (their model sets' height patches) and walls (frame records whose middle is inside);
     `boxes` also takes the level's push boxes, pushing spheres and solid and camera primitives (flat walls, posts)
     whose middle is inside.
   - Test script commands: `cylinder`, `steps`, `solid shape K`, `rock`, `paint`, `paint look K`, `paint square`,
     `cut objects`, `cut boxes`, `hero to X Y Z` and `near R`.
   Verified (pictures and the hero's positions): cylinders, steps onto a box, paint, a cliff climbed by ground steps,
   a tunnel walked through and a cave walked into in a user's world. In the Ancient Sewers (1077) a cut with
   `objects` dropped the hero through a placed object's floor to its pit, and one with `boxes` let him fall straight
   down inside a push box he was pushed out of before. Not verified: the new Inspector and + menu rows by hand;
   enemies over rock, paint or cut object floors; paint on a disc world's floor; standing on a lying cylinder.
25. **Pictures in the asset list, favourites, a model's Solid setting, Undo and Redo buttons** (built 2026-12-09
   by a helper agent from the user's reports 372 to 374: "I want you to have pictures of the models or maybe renders
   of them in the asset list ... I also want the ability to favorite items and for there to be a factorited tab"; "I
   would like the ability to change things in the inspector about a model maybe like collision"; "I want a undo and
   redo buttons").
   - **Pictures** (asset_pics.rs): each disc model, character and item in the Project panel gets a 56-pixel picture,
     drawn on the processor (not with a second Bevy camera: many of the game's systems take the first 3D camera they
     find, or set every camera). Two worker threads, each with its own handle on the disc, draw the tiles in view and
     the next two rows, up to 4 at a time; up to 600 are kept, and nothing is written to disk. A character is posed
     in its action 0, frame 1, in its own colours under the scene's default lights. A tile keeps its letter until its
     picture comes, and when nothing can be drawn.
   - **Favourites:** a star on each tile (gold when it is one, faint on hover); clicking it, or right-clicking the
     tile, adds or takes it away. A Favourites folder is first in the tree. They are kept in
     private/level-editor.txt as `favourite model P O`, `favourite character R O` and `favourite item I`, and since
     report 405 `favourite scenery P T L N` and `favourite near P X Z R`. Since report 405 the Inspector's Model section
     also has a Favourite button, for anything picked that is a model, scenery piece, character or item, the level's
     own placed objects and scenery included (a script's run keeps its favourites beside its own levels).
   - **Solid** (the Inspector's Model section, for an added model or scenery copy): its own walls and floors (only
     offered when it has any), a box round what it draws, or none. The level line ends with `solid box` or `solid
     off`; left out it is `solid own`, so older files read as before. In play a box is built from the drawn bounds
     (`Play::drawn_boxes`) and kept after the user's solids. The help says when a resized model has none of its own.
   - **Undo and Redo** on the toolbar after Center/Global, greyed when there is nothing to undo or redo; they do
     what Ctrl+Z and Ctrl+Y do.
   - Test script commands: `add pick K`, `add fav`, `solid own|box|off|next`, `redo`.
   Verified (pictures): the pictures of characters, items and models, and the faint models falling back to their
   letter; the star, the Favourites folder and favourites kept to the next run; the Model section in each state;
   Undo and Redo greyed and lit. The hero dropped on a chest stands on its own floor, on a box's top (also at size
   2), and falls through with none. Not verified: a right-click on a tile; box solids on scenery copies in play;
   window sizes other than 1000 by 600; from a 30-unit drop the hero ended beside a box, not on it.
26. **Worlds built on the game's land, and bringing a world's characters in** (roadmap part 26, built 2026-12-09;
   docs/EDITOR-ROADMAP.md, from the user's request "I want to be able to recreate most of the game within the
   editor").
   - **`base PACK`** (a user's world's setting): the world is loaded as disc world PACK is (`Play::load_land`, the
     game's own load), so its ground, scenery, floors and walls, navigation meshes, plants, lights, sky, haze, save
     points and breakables are there. Its level script never runs: `World.land_of` names the user's world, and
     `Play::script_pack` sends every level hook of that world to the user's world's number, which has no module, so
     each hook keeps its default (no Init, no entity setup, no triggers). It brings no characters (its embedded
     region isn't asked for), no other world (none at load, and `pending_step` streams in no neighbours), and its own
     doors go nowhere (`door_step`). `enter_land` then puts the user's world's file on it: its pieces and events, its
     start (the land's entry 0 otherwise) and its music.
   - **The trip:** `enter_user_world` of a world with a base asks for a `LandTrip`; main.rs loads the land as a warp
     loads a world (the game carried over: `carry_over`, shared with `warp`), in the window, in traces and when a
     saved game is loaded in such a world (the hero back at his saved place). The editor, the save's progress (events
     run, chests opened, breakables broken, bosses beaten) and `user_world_place` use the user's world's number
     (`Play::edit_pack`).
   - **Import:** `Play::import_pieces` writes each character the game has put in the current disc world and shown
     (its region and record, where it stands, its facing) and each item lying there for good (not a shop's) as pieces.
     The + menu's **New world on this land** (in a world of the disc) makes a new world on that land holding them, its
     start where the hero stands, named after the area, with the land's music; in a world already on a land it makes
     another on the same land, empty. `--level-import WORLD` does the same from the command line (a hidden game warps
     there, waits 10 seconds for the regions, and runs `world land`).
   - **`own`** (an added character's option): it keeps its record's own behaviour, talk, alarm and drop, so a
     guard walks his round and villagers wander the land's walking ways; without it an added character stands, as
     before. The import writes it for every character.
   - **The editor:** a world on a land shows "World N's land" as its Ground; clicking it says the ground, sky and
     lights are the land's. The checker: `base` only in a user's world, and only a disc world (`--level-check`, from
     the catalogue); hills and ground paint warn (made only on a flat floor); cuts and places far out don't.
   - **Cleanup:** `PIECE_WORDS` and `DoKind::ALL` are slices, the guide test counts its examples, and the + menu is
     one table (`CREATE_MENU`) that the menu, the check that keeps it open and its hover colour read.
   - Test script commands: `world land`, `characters` (every character standing in the world, the added ones
     marked, after the added pieces by state).
   Verified (pictures and traces): Meridell Village (1023) imported as world 91000 with its nine townsfolk (the same
   nine `townsfolk` lists in 1023) and three items; in the land world the nine stand where they stood, and Guardsmen
   Wade, Hector and Ulfric, Sir Aldwin and Sir Luthor walk their rounds (10 seconds apart, they had moved 10 to 50
   units); none of the village's own characters and no neighbour come; the hero walks 40 units down into the square
   past the village's save point; the editor's top view shows the pieces on the village. scripts/scenarios.py
   "Village's land": a trace sent into a land world by an enter event has one guardsman, who walks. Not verified: a
   save and load inside a land world; the land's chests (script groups, which its script would set up) and doors
   (part 51 brings the ways between worlds); the land's edges where the game would stream in the next world (open
   now: the user puts invisible walls there); talk with an imported villager.
27. **Conversations** (roadmap part 27, built 2026-12-09; this build's own, the game's own talks being its level
   scripts).
   - **The pieces:** `talk ID CHARACTER [at X Y Z] [once [ever]] [if TEST and ...]` (or `talk ID town "NAME"`, one
     of a disc world's own characters) and its `node TALK N SPEAKER "WORDS" [emote E] [hero E] [then M | ask "A" M
     "B" M ...] [do ACTION; ...]` lines, after the talk's line. SPEAKER is a name in quotes, `hero` or `none`; empty
     words show no box (the node only runs its actions).
   - **In the game:** Square on the character, while a talk's tests hold, starts its lowest-id talk at its lowest
     node in place of the character's own words (a talk event of the same character still runs). Each node's box
     has its speaker (a name in the character's colour, the hero's name and colour, or none) and its emotes (pushed
     onto the box's emotes, SPEC-0022 kinds 0x10 and 0x17, so they play as the game's do); its actions run once the
     box closes, and the next node comes when they are done. Two choices are the game's own question with the
     user's labels (SPEC-0022 G7: Circle the first, Triangle the second; `Play.choice_labels`); three or four are a
     list under the line with a dash (the game's font has no ">"), moved by the left stick, picked with Square.
   - **The editor:** the + menu's "Conversation (talk)" (for the picked character, with one line); the Inspector's
     Talk section: With (a character's id, or a townsfolk's name), Runs, and up to 10 lines, each typed whole as the
     file has it after its number, + (after the last, which then goes on to it) and - (lines that went to it end).
     Script commands `talk new`, `talk add`, `talk del K`, `talk line K WORDS`.
   - **The checker:** a node going to one its talk lacks is an error; nodes never reached from the first and a talk
     with no nodes are warnings; the owner and every node's actions are checked as a talk event's are.
   Verified: a guard's talk in a hidden window (Circle and Triangle on the game's question, the stick and Square on a
   list of three; the item and values each choice gives), pictures of both kinds of choice and of the Talk section,
   an editor script that made and typed one; scripts/scenarios.py "conversation of the level editor's". Not
   verified: the emotes seen playing; `once` on a talk; `talk town`; a talk's tests in play.
28. **Enemy encounters** (roadmap part 28, built 2026-12-09; this build's own, its enemies the game's own characters).
   - **The pieces:** `spawner ID character REGION RECORD [count N] [alive M] [every S] [waves W] [rest S] [off]
     [FIGHT] at ... size ...` (3 to a wave, all standing at once, 2 s apart, 1 wave, 3 s between waves, a 10 by 4 by
     10 box when left out). FIGHT, on a spawner or an added character: `drop ITEM [CHANCE]` (again for more),
     `money N`, `alarm G`, `stays`. The trigger `cleared ID [WAVE]`, the tests `alive ID OP N` and `hp ID OP N`, and
     the action `spawn ID [off]`.
   - **In the game:** walking into the box starts it (once a visit; `off`: only `spawn ID`); its record's copies
     come at random places in the box, on the ground, and straight at the hero, one each `every` seconds while
     fewer than `alive` stand. A wave all down sets off `cleared`, and the next comes after `rest`. Each fallen
     enemy drops its items (each by its chance) and its NeoPoints as coins where it fell. `stays`: an added
     character defeated, or a spawner's last wave cleared, is gone for good in that saved game (kept in the
     progress file as `dead WORLD ID`).
   - **The editor:** the + menu's "Enemy spawner"; the Inspector's Settings (a spawner's whole line after its id,
     typed) and "When it's defeated" (an added character's FIGHT words); "Wave cleared" on the trigger button, the
     test kinds Alive and HP, and the action Spawn. The script command `god` for watching a fight.
   - **The checker:** `cleared`, `spawn` and `alive` name a spawner (`alive` may name an added character), `hp` an
     added character; a wave the spawner doesn't have is a warning; `--level-check` checks the record and the items.
   Verified: scripts/scenarios.py "an arena of the user's" (three waves cleared in turn with their drops, the events
   and the `alive` test, and nothing back after leaving and returning), a trace of `spawn` and `spawn off`, pictures
   in the editor and in play. Not verified: the alarm group in play; the kill memory through a real save; many
   spawned at once against the game's own limit on active enemies.
29. **Snapping, grids and transform tools** (roadmap part 29, built 2026-12-09; this build's own, as Unity's grid
   snapping, Align and the Inspector's editing of several objects).
   - **The grid:** the Scene bar's Grid draws one flat at the picked thing's height (else where the view looks), every
     tenth line brighter; Step goes 0.1, 0.25, 0.5, 1, 2, 5, 10; Snap makes handle moves land the thing's own point
     on the grid (a move along a turned axis goes whole steps) and turns go in Turns' step (5, 15, 30, 45, 90), with
     Ctrl letting them go free (with Snap off, Ctrl snaps, as before). New things are placed on the grid while it
     snaps. Kept in private/level-editor.txt (`grid_step`, `grid_angle`, `grid_snap`, `grid_shown`; the favourites'
     lines kept); a script's run neither reads nor writes it.
   - **Keys:** `[` and `]` turn what is picked a quarter round the up axis; M (or the Measure button) measures: two
     clicks in the view set the ends on the floor or a solid, the line drawn yellow and its length, across the
     ground and up, in the note.
   - **Several picked:** the Transform shows `--` where their numbers differ, and a number typed sets it on all of
     them (each keeps its others). The Inspector's Arrange: Line up X Y Z (each to the first picked's), Space out
     X Y Z (evenly between the two at the ends, three or more); with one piece picked, Copies `N X Y Z` (N copies in
     a row, each X Y Z on from the one before, named "NAME (k)"), one undo step each.
   - **Scripts:** `grid`, `snap`, `angle`, `quarter`, `fields`, `align`, `spread`, `copies`, `measure`, `pick also`,
     and the mouse (`at`, `down`, `up`) in level scripts too (docs/LEVEL-AI.md).
   Verified: unit tests (a move landing on the grid along each axis and a turned one, the settings read and written
   back keeping other lines, the measured text), scripts/scenarios.py "editor grid" (a dragged box landing on whole
   numbers along x and on the ground plane, a quarter turn, y set on three at once, lined up, spaced out, three
   copies, a measurement), pictures of the grid, the Arrange section, `--` fields and a measured line. Not verified:
   the buttons and keys pressed by hand; the settings file written by the buttons (scripts skip it); the grid at
   large steps far from the picked thing.
30. **Shops** (roadmap part 30, built 2026-12-09; the selling is the game's own, SPEC-0050; the shop box, stock and
   keeper are this build's own).
   - **Items for sale:** `price P|never [stock N]` on an added item's line. It is one of the game's shop items (a
     world item with flag byte 1, its price the record's fixed count): it isn't picked up by walking into it; facing
     it within 4 shows the game's "Buy NAME" prompt with the price over the wallet, and Square buys it by the game's
     rules (not enough NeoPoints: "I need another N$!"; `never`: "I could never afford that!"; the carry limit;
     equipment, stat-up items and maps taken from the counter, the rest left to be bought again). `stock N`: once N
     are bought in the saved game it is gone (kept in the progress file as `sold WORLD ID N`).
   - **The shop:** `shop ID [times F] [keeper ID] [off] at ... size ...` (8 by 4 by 8 when no size is given): the
     items for sale in its box are its stock; `times` multiplies their prices as the game's price multiplier does
     (cut to a whole number, at most 32767); while its `keeper` (an added character) is down or hidden, or it is
     `off`, there is no Buy prompt. The trigger `bought [ID]` (anything, an item for sale, or anything from a shop)
     and the action `shop ID [off]`.
   - **The editor:** the + menu's Shop; the Inspector's Shop settings (typed) and an item's For sale settings
     (empty: not for sale); "Something bought" on the trigger button and the action Shop (opens or shuts).
   - **The checker:** `bought` names an item for sale or a shop (an item with no price is an error: it is picked
     up, not bought), `shop` a shop, a keeper an added character; a shop with nothing for sale in its box is a
     warning.
   Verified: unit tests (the lines, the settings, the events' matching, the progress lines, the checker; the
   multiplier's arithmetic), scripts/scenarios.py "a shop of the user's" (two buys at twice the price, a refusal
   for want of 20 NeoPoints, the stock of two sold out without counting as a pickup, the next potion then up for
   sale, the bought events, and no Buy prompt once the keeper fell), pictures of the shop and an item's For sale
   settings in the editor and the Buy prompt with its price caption in play. Not verified: equipment or a map
   bought from a user's shop (the take rule); the stock kept through a real save; `times` with prices over 32767.
31. **Cutscene timeline** (roadmap part 31, built 2026-12-09; the fades, the bars, the shake and the camera tracks
   are the game's own, SPEC-0052 and SPEC-0027; the Timeline, looking at added things, hand-keyed tracks and
   animation names are this build's own).
   - **New actions:** `fade out|in [S] [white|black|rgb R G B] [wait]` (the screen effect's fade, SPEC-0052; 0.5 s
     and black when not given), `letterbox on|off [S] [wait]` (the game's bars, 32 of 448 lines each; taken away
     when the hero leaves the world), `shake S [STRENGTH]` (the game's camera shake, mode 0), `track C S C [S C ...]
     [look [ID]]` (a camera track keyed by hand through the world's cameras: a Catmull-Rom curve through their
     places, turns and lenses at 15 keys a second, held at the last; the next actions wait for it), and `look ID`
     after `camera ID look` or a `ride`: the shot turns to added model or character ID instead of the hero.
   - **Animation names:** `animname hero|ID NAME N` lines (at the file's end; a removed character's go with it) name
     a character's or the hero's animation N, and `anim WHO NAME` plays it by that name.
   - **The Timeline:** a tab beside the Project's. It lays the picked event's actions out in time on rows (the
     camera, the hero, each added thing, sounds, the screen, text), starting each when the event runner would: a
     `wait` spaces them, and an action that holds (a text box, given 2 s; a glide, ride or track; a fade, the bars,
     a walk, a move or a once-through animation with `wait`) holds the rest until it ends. A once-through
     animation's key is as long as its clip. The ruler and the lanes scrub the playhead; Play plays it in real time;
     a key dragged along its row starts its action there (to 1/20 s; the waits written again, one undo step; one
     dropped inside a hold starts when the hold ends); a key clicked puts the playhead at its start. While it
     previews, the view looks through the shot up at that time (the same tracks the game plays), the added
     characters stand where the event's `place`, `walk` and `face` have them (walking their walk clip) and play the
     animations its `anim`s give them, and the fade, the bars and the text box's words show over the view. Stop
     gives the view and the characters back.
   - **The Inspector:** the actions Fade, Letterbox, Shake and Track (typed as the file has them); a Camera's and a
     Ride's second field takes `look [ID]`; an Anim's takes a name. A character's Animations (its names, typed "wave
     12, bow 7"), Try (a name or number: it plays on the character in the view until the box is emptied or something
     else is picked) and Has (its numbers); the World section's the same for the hero.
   - **The checker:** an unknown animation name, a look at something that isn't an added model or character, a track
     through a missing camera, an `animname` for a piece that isn't a character.
   - **Level script commands:** `timeline`, `timeline off`, `timeline at S`, `timeline play`, `timeline stop`,
     `timeline move I S`, `timeline keys` (docs/LEVEL-AI.md).
   Verified: unit tests (the actions and names read, written and checked; the keys' times, a moved and an inserted
   key, the screen at a time), scripts/scenarios.py "a cutscene of the user's" (in the game: each action on the tick
   the runner lets it, the first camera looking at character 3, the track two seconds in at camera 6 looking at
   character 2) and "editor timeline" (the keys, the preview at 2 and 6.5 s, a key moved), pictures of a three-actor
   scene at 0.25, 1, 2, 3, 6.5 and 9 seconds and after Stop, the Try box playing an animation, a name typed into the
   Animations box. Not verified: a key dragged with the real mouse (the script moves it the same way), Play in real
   time, more rows or keys than fit (8 rows, 48 keys), the hero's Try box.
32. **Terrain sculpting** (roadmap part 32, built 2026-12-09; this build's own, as Unity's Terrain and its Paint
   Terrain tools; the slope the hero walks up is SPEC-0033 Behavior 50's walkable ground).
   - **The terrain:** a user's flat world can have sculpted ground: heights on points 1, 2, 4 or 8 units apart over
     the whole floor (`terrain CELL` in the level file; the heights in `PACK.land` beside it, kept in blocks of 40
     units, only those sculpted). Hills add to it; rocks, water, paint, paths and anything dropped to the floor
     stand on it.
   - **Sculpting:** the Inspector's Terrain section (nothing picked) and the Scene bar's Sculpt button (T): with it
     on, dragging in the view sculpts the ground under the brush (a ring on the land, orange while sculpting; a
     stroke is one undo step). Brushes: Raise, Lower (Shift turns one into the other), Smooth, Flatten (to the
     height where the stroke began) and Noise. Size (1 to 64) and Strength (0.25 to 16): click for more, Shift+click
     less. Spacing respaces the points keeping the ground; Flatten all takes the sculpted ground away.
   - **In the game:** the hero and the ground probe walk it; ground steeper than about 35 degrees (its normal under
     0.82, where the game no longer lets the hero jump) can't be walked up: a step up it is turned along it.
   - **Drawn** as 900 squares of 40 units over the floor, each built again only when its heights, the hills over it
     or the lamps over it change, so a stroke rebuilds only the squares round the brush.
   - **Level script commands:** `sculpt on|off`, `sculpt BRUSH`, `sculpt size R`, `sculpt strength S`, `sculpt
     spacing CELL`, `sculpt at X Z [SECONDS]`, `sculpt clear`, `land X Z` (docs/LEVEL-AI.md).
   Verified: sim tests (each brush, blocks shared until changed, the land file read back, respacing; the `terrain`
   line, the land's height with hills and terrain, a rock on it, the hold up a steep wall and not down it, along it
   or over it in the air; the checker), scripts/scenarios.py "editor terrain" (strokes of each brush where held, a
   rock on raised ground, the last stroke undone and done again and read back from the land file; in play the hero
   up a gentle rise and held at a steep ridge's foot), pictures of a sculpted vale (ridges, a lowered valley with
   wading water, smoothing, noise, a steep ridge, a cliff on raised ground, paint on the slope), the brush ring and
   a stroke made with the mouse. Not verified: sculpting by hand with the real mouse (the script drives it), the
   frame rate while sculpting a large brush on 1-unit points, the Spacing and Flatten all buttons pressed by hand.
33. **Prefabs and the clipboard** (roadmap part 33, built 2026-12-09; this build's own, as Unity's copy and paste,
   prefabs and exported packages).
   - **The clipboard:** Ctrl+C copies the pieces picked (the Inspector's Copy), Ctrl+X cuts them (Cut: taken away as
     one undo step), Ctrl+V pastes them where they were copied, in this world or another, picked and as one undo step
     (also the Hierarchy's + menu, Paste). The clipboard is a text file, `clipboard.txt` in the levels folder, so it
     lasts to the next run and can be read or written by hand (docs/LEVEL-AI.md). Since report 405 the level's own
     placed objects and scenery pieces picked are copied too, as the user's own copies of their looks where they
     stand (`model P O` and `scenery P T L N` pieces; a kit piece of the scenery solid by its box); Cut leaves the
     level's own things where they are. Duplicate (Ctrl+D) of one of the level's own puts such a copy beside it.
   - **Prefabs:** the Inspector's Save as prefab writes the pieces picked (since report 405 with copies of the
     level's own objects and scenery picked with them), about their middle (across, the middle of
     their places; up, the lowest), to the levels folder's `prefabs` folder, named after the main piece's name (or
     Prefab N). The Project panel's Prefabs folder lists them, with the picture of the first thing added in each (a
     green P otherwise): double-clicked, one goes ahead of the camera on the floor; dragged, where it is let go.
   - **Pieces that name each other stay together:** each piece put in gets the next free id, and the ids they name
     among themselves change to match: a talk's character, a walk's point, a track's cameras, a breakable's chain, a
     shop's keeper, an event's trigger and tests, and a `go` to a point among them (which goes to the new point in
     the world it is put in). Ids of pieces that weren't copied stay as they are: in the same world they are the same
     pieces; in another the checker says what's missing. Names and animation names come with them (the hero's only
     where the world hasn't given that name yet).
   - **Whole worlds:** the World section's Export world writes the world as one file in the levels folder's `worlds`
     folder (its level file, and its land file in base64 with sculpted ground), named after it. The Project panel's
     World files folder lists those files; one double-clicked becomes a new world of the user's (the first free
     number), its `go`s and `warp`s to itself sent there, and the editor opens on it. On the command line:
     `--level-export WORLD [FILE.world]` and `--level-import FILE.world`.
   - **Level script commands:** `clip copy|cut|paste [X Y Z]|print`, `prefab save [NAME]`, `prefab place NAME X Y
     Z`, `world export`, `world import NAME|FILE.world` (docs/LEVEL-AI.md); since report 405 `pick object N`, `pick
     scenery T L P` (and `pick also ...`), `favourite` and `model print`.
   Verified: sim tests (the copied text read back, a paste into another world and its own with each id named among
   them changed, a `go` to a point not copied kept, the hero's animation names, a prefab about its middle, bad text
   refused, base64, the world file with its land read back, a world given a new number), scripts/scenarios.py
   "editor prefabs" (a character, its talk, a point and an area copied, pasted into another world and placed there as
   a prefab, each copy naming its own pieces in the file; a box cut and pasted with its middle elsewhere; the world
   exported and brought in again, the same but its `go` home), the command-line export and import (a world of the
   disc refused), pictures of the Inspector's buttons, the pasted and placed camp, the Prefabs and World files
   folders and Export world. Not verified: the keys and buttons pressed by hand (the script calls what they call),
   dragging a prefab from the Project panel into the scene.
34. **Hazards and the hero** (roadmap part 34, built 2026-12-09; the runs are SPEC-0057 Behavior 1A's trigger
   callbacks, the vents SPEC-0057 5A and 5B, deadly ground and the death callback SPEC-0055 sections 5 and 8A, the
   statuses SPEC-0036's; the hazard box, its cycle and swing are this build's own).
   - **The hazard piece:** `hazard ID ... at ... size ...` (the + menu's Hazard; red in the editor). Where the hero's
     feet are in its box (or its upright cylinder) it works as a trigger's callback runs: `hurt N` (the game's hit,
     no attacker), `knock K` (pushed from its middle), `status NAME [SECONDS]` (the hero's own status method, with
     his immunities), then `kill` (the game's death), `kill POINT` (down for a second, then stood on the point, his
     health as it was), `drop POINT` (put on the point, falling) or `deadly hot|water|plain [POINT]` (the game's
     deadly ground: its death animation and effect, then the respawn 1.5 s later at the point or the checkpoint, up
     to 5 HP lost). A run waits `wait` seconds (0.5, the game's damage zones' wait) before the next can start, or
     with `once` until the hero leaves. `cycle ON OFF [START]` times it; `swing DEGREES SECONDS` swings it from the
     middle of its top, and `model ID` is an added model it carries, shown while it works; `off` until a `hazard ID`
     action. The Inspector says what it does; the Settings line takes its words. In the editor the swing's two ends
     are drawn as lines from its pivot.
   - **New actions:** `hurt N [knock K] [from ID]`, `heal N`, `status NAME [SECONDS]`, `kill`, `control on|off` (the
     player's hold on the hero, as GrabHeroControl; it ends when he leaves the world; a scripted `walk hero` still
     walks him), `checkpoint POINT` (SetHeroStartPos: where a deadly hazard with no point sends him back; until
     then, where he came in), `drop POINT`, `hazard ID [off]`. The event panel lists them (Hurt, Heal+, Status,
     Kill, Control, Checkpoint, Drop, Hazard) with their words typed as on the line.
   - **New trigger:** `died` and `died spare` (the Inspector's Hero died and Hero died (spared)): the hero's death
     from a hit, a hazard's hurt, deadly ground or deep water runs them as a world's own death callback runs, after
     the disc world's own; their actions run while he is down. `spare` is the callback's flag 1: no death and no
     game over (he stands at 0 HP until healed). While one's actions run no other starts, but it still spares him.
     A `kill` (a hazard's or the action) doesn't run them, as the game's KillCurrentHero skips the callback (SPEC-0055 Behavior 2).
   - **The checker:** a hazard that does nothing, a knock with no hurt, an `off` hazard no event switches on, a model
     that isn't a model, points that aren't points; actions naming a missing hazard, point or piece; `died spare`
     with no heal.
   Verified: sim tests (hazards read, written and checked; a hazard's runs against SPEC-0057's timings: 2 HP every 31
   ticks, `wait 0` every tick, `once` until he leaves, `kill POINT`'s move 60 ticks on, a vent's bursts; the swing from
   the middle of its top; died events started by the death hook, sparing him while they run, once a visit), scripts/
   scenarios.py "hazards of the user's" (in play: spikes every 31 ticks, the poison cloud once and its poison, the
   vent's hits only in its on time, the lava's death with its died event and the respawn 1.5 s later on the
   checkpoint, the kill and the hero stood on point 7 a second later with his health as it was and no died event,
   a 999 HP blow spared by `died spare` which healed and dropped him, the swinging log's hit once a pass), pictures of
   the editor's red hazard outlines and the swing's ends, the Inspector's description, the died event's actions, the
   log carrying object 13 of world 909 into the hero and the rescue's text after lava. Not verified: `control off`
   with a real pad (a scripted walk still walks), Hurt, Heal+ and the other new kinds made in the event panel by
   hand, a hazard in a world of the disc.
35. **Script logic** (roadmap part 35, built 2026-12-09; this build's own: the game's events have no blocks; `hero`
   tests SPEC-0053's active hero, `movie` SPEC-0026's HasMoviePlayed, a melee `hit` the hero's strike window).
   - **Blocks among an event's actions:** `if TEST [and TEST ...]` ... `[else` ...`]` `end` (an `if` can stand inside
     another), `repeat N` ... `end` (1 to 100 times) and `meanwhile` ... `end` (its actions run on their own beside
     the rest, which goes on at once: a `wait` or `walk ... wait` inside holds only them; a warp, a `go` to another
     world or a `fight` ends them all). A missing `end` is put at the end of the actions; a stray `else` or `end` is
     left out. A text box holds every block until it closes. The event panel lists If, Else, End, Repeat and
     Meanwhile, and shows a `>` before an action for each block it stands in.
   - **New tests:** `hp hero OP N`, `near ID R` (the hero's feet within R of a point or added thing, where it stands
     now), `hero tor|roberta`, `chance N` (rolled each time it is looked at), `time OP S` (whole seconds in the world),
     `movie N seen|unseen`. The Inspector's kinds Life, Near, Hero, Odds, Time and Movie.
   - **Text values:** `{money}`, `{hp}`, `{maxhp}` and `{time}` show the game's own numbers in a text, a say, a
     node's line and the quest page (the checker warns when a level names its own value so).
   - **New triggers:** `leave SHAPE` (the hero walks out: not when a warp, a `go` or a `drop` takes him), `enters ID
     SHAPE` (added character ID walks in; its Which row names it) and `hit SHAPE` (the hero's blow meets the area: a
     swing's edges, a shot's path or a Mote power's reach; one swing runs it once, however it goes in and out).
   - **The checker:** blocks (two elses, an else or end with nothing to close, a block with no end), `enters` and
     `near` naming what isn't there, a `chance` test on an event that waits (it rolls again each tick).
   Verified: sim tests (the words read, written and checked; the blocks unfolded as the game runs them; leave,
   enters and hit run when they should, a hit once a blow), scripts/scenarios.py "script logic of the user's" (two
   lanes beside the main actions, a repeat, ifs on the new tests, chance 0 and 100, leave walked and lunged out of but
   not by a drop, the guard's enters, one hit for each of two attacks, the numbers in the text), the guide's recipe
   checked with no warnings, pictures of the panel's blocks, the Which row, the Hierarchy's labels and the text in
   play. Not verified: a shot or Mote power on a hit area, `enters` on a chasing enemy, Roberta's test in play, the
   new kinds made in the panel by hand.
36. **Foliage painting** (roadmap part 36, built 2026-12-09; the plants are the game's own (SPEC-0060's keys,
   families and placement, SPEC-0018's trunks for the key-4 trees); the brush is this build's own, as Unity's Paint
   Trees).
   - **The piece:** `plants ID world PACK key KEY [shade R G B A] [fill N [apart D]] at ... turn ... size ... [spots X
     Y Z YAW SCALE ...]`: a disc world's own foliage in any world. Each spot is a plant in the piece's frame; `fill N`
     spreads N more over its box, D apart, the same ones each load. In play each stands on the ground under it (the
     highest ground at or below 8 above its spot), its up the ground's slope for the families that lean with it,
     and they are the game's plants there: bushes cut with a blow and drop as the game's, reeds bend and are cut,
     the trees of key 4 have trunks that stop the hero, grass sways. A world has only the models of its own plants,
     so the piece names the world it takes them from (the racetrack's pines are the Farm Road's, made the same way).
   - **The brush:** B (or the Scene bar's "Plants  B", or the Inspector's Plants section with nothing picked)
     paints: dragging in the view fills the brush's circle to its density (plants on each 100 square units), each
     plant its spacing or more from the others, with a yaw and a scale in its range; Shift+drag takes the brush's
     plants away (a piece left with none goes). A stroke paints into the picked plants piece, else the nearest of the
     same plant it reaches, else a new one, and is one undo step. The world takes the plants a few times a second
     while a stroke goes on. Size, Density, Apart and Scale step through their lists (Shift+click back). Works in
     every world: on a user's flat world's land, and on a disc world's ground and the solids.
   - **The Project panel's Plants folder:** every disc world's plants (the keys whose model it has), named by the
     world and the kind ("Meridell Village: trees (solid trunks)"), each with its model's picture; double-clicking
     one picks it for the brush (its scales the key's own) and turns the brush on.
   - **Tools:** `--level-catalog foliage [PACK]` (`foliage PACK KEY NAME (N plants there; Area)`; the catalogue file
     is now `neo-rs catalog 4`); `--level-check` reports a key the world doesn't have, the checker plants of a user's
     world, a piece with no plants and one with more than 5000. Test scripts: `plants on|off`, `plants world PACK key
     KEY`, `plants size|density|apart R`, `plants scale LO HI`, `plants at X Z [SECONDS]`, `plants erase X Z
     [SECONDS]`, and `project NAME` (the Project panel's folder NAME shown).
   Verified: sim tests (level_edit.rs: the piece read, written and checked, a fill the same each load and apart, a
   dab filling its circle to its density and no more on the ground it is given, the area growing, erasing, the
   Settings line keeping the spots; the guide), scripts/scenarios.py "editor plants" (6 plants in a circle 10 across
   at density 2, none more where it is held again, all taken away with their piece, the world's file keeping one piece
   of the Farm Road's pines with 6 spots), "the trunk of a pine the level editor painted stops the hero" (stopped at z
   13.325, the trunk's 5.5 and his 1.175 short of it; 39 with no tree) and "a coin bush the level editor painted is
   cut by a sword swing and drops" (four coins), `--level-catalog foliage` (81 worlds), `--level-check` of the guide's
   recipe (no warnings) and of a key a world lacks (an error), pictures of a painted wood in the editor (drawn as it
   is painted) and in play, the Plants folder's tiles (grass blended), and bushes and coin bushes painted by the
   farm's barn in the editor.
   Not verified: painting with the mouse by hand (the scripts hold the brush at a place), the reeds' bend in play,
   plants on a sculpted slope or a solid's top, a fill in a turned piece in play, the grass tiles' colour (the game
   tints grass with each record's shade).
37. **Play-testing and the debug panel** (roadmap part 37, built 2026-12-09; this build's own tool, as Unity's Play
   mode with a debug window: nothing of it is the game's).
   - **Starting a test:** the Scene bar's "Play here" plays from where the camera looks: the hero stands on the
     ground there, facing the camera's way, the game's camera behind him. A picked entry point's "Play from this
     point" (its Inspector section) stands him on the ground under it, facing its way. Play (Ctrl+P) plays from where
     the hero stood, as before.
   - **The test panel:** while a play from the editor runs, a panel on the right shows, live: the world and how long
     the hero has been in it, where he is, his HP and Neopoints; the level's values, quests (started or done),
     timers, counters, spawners (waiting, the wave and how many stand, cleared) and the actions waiting; and the
     story flags turned on and off since the test began. Its Events list has each of the world's events with its
     trigger, "(spent)" once a `once` has run, and a Fire button that runs its actions now, whatever its trigger,
     tests and `once` (Prev and Next page through more than 8). Its Log has what ran since the test began, with the
     seconds: each event and its trigger (or "fired by hand"), its actions in the file's words, each `if` and how it
     came out, and the panel's own doings.
   - **Its buttons:** God (the hero takes no harm), Fly (the stick moves him through the air and through walls the
     way the camera looks, jump held rises, Square held sinks, R1 held is three times faster; with it off he falls),
     Reset level (the story flags put back as they were when the test began; every value and quest, this world's
     `once ever` events, stay-dead enemies and stock sold forgotten; the actions running stopped; then the world
     entered again at its start: a user's world's start, a disc world's entry 0), Editor (back to the editor, as
     Ctrl+P) and Hide (` shows it again).
   - **The mouse:** ` (the key under Esc) frees the mouse to click the panel, and gives it back to the game; while
     the panel has it the hero waits (the world goes on).
   - **Scripts:** `play here`, `play point ID`, `fly [on|off]`, `god [on|off]`, `fire ID`, `reset level`, `test
     watch`, `test log`, `test panel on|off`, `test mouse on|off`; `NEOPETS_TRACE_CHEATS` takes `fly`.
   Verified: sim test (level_edit.rs: the guide has the play-test's script words), scripts/scenarios.py "editor play-test" (Play here from a camera at 30 6 0 looking at 30 0 20 stands the hero at 30 0 18.75; the watch shows the enter event's value, started quest, bell timer and counter; `fire 3` runs its actions and the when after it, coins 4, rang 1, the quest done, story flag 300 on; a click at God's place on the panel turns god mode on; fly carries the hero 6 up in half a second and 12 ahead in a second, and with it off he comes down to the ground; Reset level puts flag 300 back, forgets the values and enters the world again at 0 0 0, where the enter event runs again; Play from point 1 stands him at 20 0 10; each test's log has what ran in it and the second's is begun again), pictures of the point's "Play from this point" and the Scene bar's "Play here" in the editor, the panel during a play-test (watch, events with "(spent)", the log), with the mouse on it (God hovered) and while flying.
   Not verified: the panel's buttons clicked by hand in a shown window (the script clicks God through the same hit test), Fire and Reset level by their buttons (the script's `fire` and `reset level` call what they call), fly with a pad's stick and the keyboard by hand, fly over a disc world's ground and into its walls, Reset level in a disc world (warped to its entry 0), a play-test whose hero leaves the world (the test ends, as Play always did).
38. **Placed effects** (roadmap part 38, built 2026-12-09; the effects are the game's own, played as its worlds' placed
   records are, SPEC-0034 section 6 and SPEC-0028 section 9; the piece and its actions are this build's own).
   - **The piece:** `effect ID EFFECT [scale S] [once] [off] at X Y Z turn YAW PITCH ROLL`: any of the game's 666
     effects (one table for every world), turned with the piece. Running, it starts again each time its emitters run
     out; `once` plays it through when the hero comes in and at each start; `off` starts it off. `scale` (0.1 to 10)
     sizes its sprites and its particles' travel.
   - **Actions:** `effect ID start`, `effect ID stop` (its particles live out their lives); `move ID POINT` moves an
     effect as it moves a model.
   - **In the editor:** the + menu's Effect; the Project panel's Effects folder, a picture of each effect (run for two
     seconds, its fullest moment drawn), those the disc's worlds place first with where; a tile places it. Effects
     play in the editor's view while the game waits. The Inspector's Settings line, an orange cross with an arrow up
     its up, the action kind Effect.
   - **Tools:** `--level-catalog effect`, `--level-check` (an effect the table doesn't have); the script word
     `effects`.
   Verified: sim tests (level_edit.rs: the piece and the actions read, written and checked, the Settings line typed with the place kept, a scale past 10 and a missing effect refused, an off effect no event starts warned, start or move of a non-effect an error; the guide's action examples), scripts/scenarios.py "effects of the user's" (a running fire, effect 113 at 0 0 20, plays in the editor's view and in play, 15 particles about 0 20; the off effect 131 has none; event 5 stops the fire, starts 131 (its particles about 5 20) and plays the once burst 127 through once, the particles alive falling from 25 to 12 in the next 3 seconds as the fire's and the burst's live out; event 6 starts the fire again and moves it to point 1, its particles about 10.5 29.6), `--level-catalog effect` (666 definitions, 117 placed by the disc's worlds), `--level-check` of eight placed effects (no warnings), pictures of eight of the most-placed effects (fires, smoke, embers, sparkles) in the editor's view and in play, and the Project panel's Effects folder (fires, smoke puffs, sparkles, a fountain, bursts; a models-only effect shows its letter).
   Not verified: an effect turned (pitched or rolled) in play, the near and far emitters swapping with the camera's distance and the cull past an effect's distance (the game's own code, used as the placed records use it), a light effect's light on the characters, the tiles of effects whose sprites the run of two seconds leaves empty (they show dark), the + menu's Effect and the folder's tiles clicked and dragged by hand, the timeline's effect rows by hand.
39. **Minigames kit** (roadmap part 39, built 2026-12-10; the prize wheel is the game's own, SPEC-0059 section 2, the
   trial's clock the game's HUD timer, SPEC-0023 section 31; the find game, targets and deliveries are this build's
   own).
   - **The pieces:** `wheel ID [copy 1023|758|1358] [model ID]`: one of the game's three wheels, its fee, lines,
     pay-outs and rules; Square in its area plays it, and an added model turns and lights. `trial ID [limit S] [down]
     [finish POINT]`: a gate that starts the HUD clock, won at the finish gate. `find ID things ... [spots ...]
     [limit S]`: things set out at random spots, found by a pickup or a talk. `targets ID things ... [hits N]
     [limit S]`: things knocked down after N blows. `delivery ID ITEM [count N] [from ID] to ID`: an item carried
     from one character to another, kept in the saved game. Each takes `off`, ends `won` or `lost` and has a score.
   - **Actions:** `clock up [S]|down S|stop|go|off`, `game ID start|stop`; the triggers `won ID`, `lost ID`; the tests
     `clock OP S`, `score ID OP N`; `{clock}` in texts. Arena waves are part 28's spawner with `clock` and `cleared`.
   - **In the editor:** the + menu's Prize wheel, Time trial, Find game, Targets and Delivery; magenta outlines; the
     Inspector's help; the trigger, action and test kinds.
   - **Tools:** `--level-check` (a delivery's item); the script word `games`; the trace's `NEOPETS_TRACE_NO`.
   Verified: sim tests (the pieces, triggers, tests and actions read, written and checked; the wheel's steps for a cash-out, five wins, a loss and a decline), scripts/scenarios.py "minigames of the user's" (the 758 wheel won and cashed out for 45 NP, a trial won at its finish, a find game's three things found, two targets of two blows each, a delivery given and taken, a timed arena's prize), `--level-check` of the guide's recipe, pictures of the 1023 wheel's prompt, lights, spin and win, the HUD clock during a trial and the editor's outlines.
   Not verified: a wheel loss through `lost`, five wins and copy 1358 in play, the clock's time-outs and red blink, `game` actions, the editor's menu by hand. Not built: the Whinny race as a piece, the wheel's music, its sounds outside its copy's world.
40. **Ground textures** (roadmap part 40, built 2026-12-10; the textures are the disc worlds' own, read from the disc as
   you play, SPEC-0003 and SPEC-0004's material groups; which are ground, how often they repeat, the layers and the
   brush are this build's own, as Unity's terrain Paint Texture).
   - **Layers:** `layer N LOOK [repeat S]` after `terrain` (N 1 to 8): a floor look or `texture PACK G` (disc world
     PACK's ground texture G), one copy of its picture every S units (0.25 to 256; 16 for a look, 8 for a texture).
     Where each lies, and how much (0 to 1, so the edges are soft), is in the land file beside the level's. Higher
     layers are drawn over lower ones, all over the floor's own look.
   - **Paint:** `paint ID texture PACK G [square] [repeat S] [soft E] at ...` paints a disc world's ground texture;
     `repeat` works for looks too; `soft E` (0 to 1) fades it in from its edge over that share of the way to its middle.
   - **In the editor:** the texture brush (L, the Scene bar's Textures, the Inspector's Textures section: Paint, Look
     and Floor, Repeat, Size, Strength; a pink ring). Drag paints, Shift+drag takes the brush's look away, Floor takes
     every layer away; each stroke is one undo step; it works where sculpting does. The Project panel's Ground
     textures folder has each world's ground textures (up to 24, the most ground first), each with its picture; a
     tile, double-clicked or dragged, gives the picked paint its texture, else the brush.
   - **Tools:** `--level-catalog texture [PACK]`, `--level-check` (a world not on the disc is an error, a texture the
     catalogue doesn't list a warning); the script words `texture ...`, `paint texture|repeat|soft`.
   Verified: sim and app tests; scripts/scenarios.py "ground textures of the user's" (sand 0.98 where painted, Ellis Family Farm's dirt 0.98 over it with 0.64 of each halfway, erase and undo, the floor taking the sand away, the textures read, everything read back after a reload); `--level-catalog texture` (2830 textures of 190 worlds); `--level-check`; pictures of soft edges between sand, Ellis Family Farm's dirt and Farm Road's ground on grass, a plank path crossing sand, soft and cut textured paints, the Ground textures folder, and the paints in play.
   Not verified: painting by hand with the mouse, layers on hills, 8 layers at once, painted ground under a Light, haze or water reflection, performance with many painted blocks; textures on rock and on disc worlds' own ground aren't built.
41. **Music and sound** (roadmap part 41, built 2026-12-10; the music, stingers and sounds are the game's own, played
   by SPEC-0009's and SPEC-0031's rules; the zones, the actions, the Sounds folder and the names are this build's own).
   - **The piece:** `musiczone ID KEY|off at X Y Z size W H D`: while the hero is inside, the music is disc world
     music KEY with its area sounds; `off` is no music (the bank fades out). Where zones overlap the smallest wins;
     the level's own music comes back when he leaves. Points and falls take `bank B` for a looping sound of another
     bank.
   - **Actions:** `music KEY`, `music off`, `music back` (for the rest of the visit; back gives the level's own music
     and its zones back); `sting N` (the game's stingers 0 to 18, one at a time); `sound CUE [POINT] [bank B]`;
     `sound CUE [POINT] [bank B] loop` and `... stop` (a loop until its stop; a point's own sound stopped and brought
     back).
   - **In the editor:** the + menu's Music zone (a purple box); the action kinds Music, Sting, Loop and Sound with a
     bank. The Project panel's Sounds folder holds every sound of every bank (347 to 490): a double-click plays one, a
     right click names it, and dragging one into the scene makes a point that loops it. The names are the user's own,
     kept in sounds.txt beside the levels, and are shown wherever the sound is.
   - **Tools:** `--level-catalog bank` (each bank, what it holds and the music that brings it), `--level-check`
     (banks, cues and music keys); the script words `musiczone`, `sound name`, `sound names`, `sound play`;
     `NEOPETS_TRACE_MUSIC`.
   Verified: sim tests (the zone and the actions read, written and checked, the names file, the guide's examples), scripts/scenarios.py "music and sounds of the user's" (the world's music, a zone's music 18 and an off zone's fade as the hero is put in them, the world's back, an event's music 6 and `music back`; stingers 2 and 7 asked for, 5 refused while 2 plays; a main-bank sound and one of bank 416; loop 4 of bank 426 on and stopped, and point 1's waterfall stopped and brought back, as the cue engine's voices show), "editor sound list" (names given, removed and kept; the Sounds folder's named tiles first; one renamed from the search box; a sound's bank read for the preview; the music the sounds report shows), pictures of the naming, the Sounds folder, an event's sound actions and a music zone, `--level-catalog bank` (144 banks), `--level-check` of good and broken levels.
   Not verified: anything by ear (the hidden windows are silent; the user listens by hand), an off zone's fade length (about 4.7 s here against the stop row's 3.6 s), stinger 4's 40 s from an event, other banks when a world's creatures fill every slot, talk-node music and sound actions in play, the folder's tiles named, played and dragged by hand.
42. **Navigation mesh** (roadmap part 42, built 2026-12-10; the mesh is this build's own, made from the user's pieces,
   not the disc's; the walking on it is the game's, SPEC-0056 on meshes of SPEC-0018's form).
   - **What makes it:** in a user's flat world, whenever its pieces change: the floor, hills and sculpted ground (up
     to about 30 degrees), rocks (their tops and tunnels), and the tops of solids and steps reached by ramps, steps or
     a rise under 0.55; less a unit round walls, half a unit back from drops, steep slopes and deep water, and
     anywhere with under 3.5 of headroom. A box top with no way up is a mesh of its own. It is made on a thread
     (milliseconds for a small world, about a second at most) and shared by the editor and play.
   - **What it gives:** townsfolk and enemies walk by it as on a disc world's mesh: round walls, through gaps, over
     hills and up ramps onto solids; a scripted `walk` gets there.
   - **In the editor:** the Scene bar's Nav draws the meshes, a colour each.
   - **Tools:** `--level-check` warns of a walk or walking path with no way to its point; the script words `nav`,
     `nav on|off`, `nav at`, `nav route`, `nav walkers`.
   Verified: sim tests (navbuild.rs, 15, among them a walker routed through a maze and a rock tunnel walked through), scripts/scenarios.py "navigation mesh of the user's" (Lucy routed through both gaps of a walled maze, over a hill, never in a wall, up a ramp onto a box top at 2.00), `--level-check` warnings for unreachable and in-wall points, and pictures of the mesh and the walk.
   Not verified: worlds on a disc world's land (they keep its meshes, without the user's solids, rocks or cuts); added models' walls and floors; flying meshes; stacked floors in play; ways under 4 to 5 wide; enemies traced in a user's world; Nav clicked by hand.
43. **Hierarchy groups and layers** (roadmap part 43, built 2026-12-10; this build's own, as Unity's Hierarchy and
   Layers; the game never reads any of it and plays the same whatever is grouped, hidden or locked).
   - **The file:** `group ID "Name" [in GROUP] [hide] [lock]` is a folder of the Hierarchy; its id is one of the
     pieces' numbers. `editor ID [in GROUP] [hide] [lock]` comes after piece ID's line. `hide` leaves the piece, or
     all a group holds, out of the editor's view; `lock` keeps the Scene view from picking or moving it (the
     Hierarchy still picks it). A group that isn't there, or groups inside each other, is a warning, and the editor
     shows those at the top.
   - **The Hierarchy:** groups are folders with `-`/`+` to fold them, what they hold set in under them. At each row's
     left `H` is the eye and `L` the lock: bright for the row's own, dim when it comes from a group or its kind's
     layer; a click sets it, as an undo step. A group's row picks its pieces, moved together. Rows dragged onto a
     group go in it, onto a piece beside it, onto the world's row to the top. F2, or a double click on a group,
     renames in place; Ctrl+G or the + menu's "Group the picked" makes a group of the pick; Delete with a group picked
     removes it with what it holds. The search takes words: a name, a kind, `group`, `hidden`, `locked`.
   - **Layers:** the Scene bar's Layers lists each kind of piece the level has, with how many; untick one to hide them
     all in the view, or Show every kind. Kept in the editor's settings file; no undo.
   - **Tools:** the script words `hierarchy`, `search`, `group new|put|pick`, `ungroup`, `rename`, `hide`, `lock`,
     `fold`, `layer hide|show`, `layers`, `layers menu on|off`.
   Verified: sim tests (the round trip, old files unchanged, bad lines refused, the warnings), scripts/scenarios.py "editor groups and layers" (14 Hierarchy prints exactly: rows dragged in and out by the mouse, an eye clicked, searches, groups made, deleted and taken away with undo, renames, a lock, a layer, a fold; the hidden character still there in play; the file's lines), `--level-check` of the result, pictures of the tree, a search, a rename in place and the Layers menu.
   Not verified: by hand with the mouse; the layers kept across a real run; copies, prefabs and paste don't carry groups.
44. **The asset browser, second round** (roadmap part 44, built 2026-12-10; this build's own, as Unity's Project
   window search; no spec covers it).
   - **Finding things:** All folders makes the search look in every folder at once (each tile says its folder);
     Solid keeps the models with solid parts; World keeps one disc world's models, plants, ground textures,
     characters and effects (picked from a list of the worlds). The Recent folder lists the things last placed or
     picked, the latest first, kept in the editor's settings file.
   - **Seeing them:** a tile the pointer rests on shows its thing bigger and turning, with its name; a tile dragged
     into the scene shows a see-through ghost where it will stand (a ring for an effect, a sound or a prefab).
   - **Placing many:** Stamp places the picked tile's thing at each click in the view until Stamp or Esc stops it.
   - **Tools:** the script words `add everywhere`, `add solid`, `add world`, `add recent`, `add hover`, `add drag` and
     `add drop`, `add stamp`; the folder tree scrolls with the wheel.
   Verified: app tests (the search across folders and the filters, the recent list kept and read back, what Stamp and the ghost take, a turn's frames), scripts/scenarios.py "editor asset browser" (a search in every folder, Solid with a world, the Recent folder and its file, a drop where it was let go, three stamped copies at three spots), pictures of each.
   Not verified: by hand with the mouse; Recent in a normal run; the preview and ghost of characters, items, effects and textures; stamping effects, sounds and prefabs; other window sizes.
45. **Moving and animated objects** (roadmap part 45, built 2026-12-10; the clips are the disc objects' own, played by
   SPEC-0028 section 7.1's object states and ridden by SPEC-0018's carry with SPEC-0040 item 6b's platform
   constraint; the movers, their motions, the rigid carry round a turn and the words are this build's own).
   - **The piece:** `mover ID slide X Y Z S | turn D S | swing D S [loop|once] [pause P] [smooth] things ID ... [off]
     at ... turn ...` carries its things (added models and scenery, solids, effects) along its own frame from where
     their lines put them. A slide is a lift (`slide 0 6 0 3`), a turn is about its up axis through its middle (a
     turntable), a swing about its x axis (a pendulum). It goes back and forth with a pause at each end; `loop`
     starts again at its start, `once` goes to its end and stays (a door), `smooth` eases, `off` waits for an event.
   - **Riding:** the hero standing on a moving thing rides it, sideways and round too, his facing turned with it. A
     model only its own clip moves carries him by the game's carry, as the disc's moving objects do.
   - **Actions:** `mover ID start|stop|back [wait]`; `animate [object] ID play [SPEED] [wait] | loop [SPEED] | time S |
     stop | first | last` drives an added model's own clip, or the world's own placed object's.
   - **In the editor:** the + menu's Mover makes the picked thing a lift, or a new sliding platform; a cyan outline
     shows its way with lines to its things; the Inspector's description and Settings; the action kinds Mover and
     Animate.
   - **Tools:** `--level-catalog model` says `clip S` after models their own clip moves; `--level-check` flags an
     animate on a model with no clip; the script word `movers`; `NEOPETS_TRACE_MOVERS`.
   Verified: sim and app tests, scripts/scenarios.py "movers of the user's" (the hero carried on a sliding platform, a lift up and down, a turntable and a swinging plank, and a gate an event opens) and "animated models of the user's" (a lily pad's own clip carrying the hero over a loop), pictures of the outlines and of each in play.
   Not verified: `animate object` on a disc world; the fields by hand; effects and walled models carried; the hero's drift on a rising clip platform.
46. **Climbing** (roadmap part 46, built 2026-12-10; the climbing is the game's own, given the pieces as the disc
   worlds' records; the records' layout, links and plain looks are this build's own).
   - **The pieces:** `ladder ID [solid] [model ID] ... size W H D` is climbed 0.8 in from its -x side; make it 4.75
     high or more, its top about 1.2 above the floor it leads onto. `climbwall ID [solid] [model ID]`: its front is
     climbed and its top climbed onto; walls side by side, or one on another, are climbed across. `climbwall ID
     ceiling` is hung from and crossed hand over hand. `ledge ID [solid] [model ID]` is the top edge of its front:
     jump to hang, shimmy (onto a ledge whose end meets it), pull up, Square lets go; a slow walk off its top drops
     into the hang. `grabline ID [model ID] ... size T T L` runs along its own +z. `anchor ID [model ID] at X Y Z` is a
     Rope Gun target.
   - **In the editor:** the + menu's six entries; plain looks or an added model's; yellow outlines with an arrow out of
     the climbed side; the Inspector's Climbing help.
   - **Tools:** `--level-check`'s warnings; the script word `climb WHICH`.
   Verified: sim tests; scripts/scenarios.py "climbing of the user's" (a ladder climbed onto a box, a ledge hung from, shimmied along onto the next and pulled up onto, a slow walk off a ledge into the hang, a climb wall climbed over, a grab line slid down, the Rope Gun across a gap, a ceiling crossed and let go); pictures in the editor and in play.
   Not verified: model looks, solid ladders, climbing down, wall corners in play, grab-line jumps and zip lines, disc worlds, prefabs. Letting go of a ceiling later than 2 s after a move is an open question.
47. **The hero, the party and Motes** (roadmap part 47, built 2026-12-10; the switch, swap modes, Mote equip and charge,
   the use hook and the element gate are the game's own, SPEC-0053, SPEC-0021, SPEC-0036 and SPEC-0048; the words are
   this build's own).
   - **Actions:** `switch tor|roberta [effects] [fade]` asks the game to switch heroes: the swap mode or a downed
     partner can refuse it, and a switch to the hero played makes no request; the sword is put away either way, and
     the actions after it wait until the switch is done. `swap tor|roberta|free|locked` sets the swap mode (a new game
     is in `tor`). `equip MOTE|none [WORD] [HERO]` equips as the Mote picker does. `charge MOTE|WORD N` adds charge, or
     uses it as attacks do; using it all up takes the Mote away. part 34's `status NAME [SECONDS]` sets a status.
   - **Trigger and test:** `used [ITEM]` runs after the game's use; `used [ITEM] instead` takes the use while the
     event can run, so nothing is used. `mote [WORD] ELEMENT|none` tests the played hero's Mote word; part 35's `hero
     tor|roberta` tests which hero is played.
   - **Element gates:** `breakable ... element E`: only an attack with that element's Mote breaks it; with another,
     Tor's sword bounces off.
   - **In the editor:** the triggers Item used and Item used instead, the actions Switch, Swap, Equip and Charge, the
     test Mote, and the breakable's Element row.
   - **Tools:** `--level-check`; the script words `use ITEM [screen]` and `party`.
   Verified: sim and app tests; scripts/scenarios.py "the hero, the party and Motes of the user's" (equips and refusals, the Mote tests, charges, a switch waited for, uses taken and let through) and "element gates of the user's" (a Rock Mote bounces off a water gate, a Water Mote breaks it); pictures.
   Not verified: Roberta's shot and the Mote powers at a gate, the sounds, the editor rows by hand. Not built: barriers a Mote opens or lets the hero through (use events with `mote`), a handled-0 use hook, charms-only blocking.
48. **Items and treasure** (roadmap part 48, built 2026-12-10; the dig is the game's own, SPEC-0051 section 10, the
   vetoes and clover beds SPEC-0021, the bed gates SPEC-0060; pickups staying gone are this build's own).
   - **The pieces:** `dig ID PACK GROUP [item ITEM COUNT | money N] [map ITEM]`: one of the disc's dig sites
     (`--level-catalog dig`), buried as the game's are. Once its map is held its sparkle shows, and walking into it
     digs it up as the game does; it is dug once in the saved game. A Treasure Map (`add ID item 175`) named by `map
     ITEM` gives its map, as does the `map [WORLD] ID` action.
   - **Placing rules:** added items keep the game's region-load vetoes (once-per-area Neggs and clovers, held
     equipment, a held map, the carry limit). Items picked up stay gone in the saved game until a new game. Clover
     beds give their find everywhere. Story items show in any world, with their home world's model.
   - **In the editor:** the + menu's Dig site; the Inspector's Look, Gives and Map; the trigger Dig dug, the action
     Map, the test Dig; the sphere's ring and the dig arrow, always shown.
   - **Tools:** `--level-catalog dig`, item lines saying whose model shows; `--level-check` for digs, maps and unseen
     items; the script word `digs`.
   Verified: sim tests (`digs_read_write_and_check`), `the_catalogue_checks_dig_sites_and_items_seen_nowhere`, scripts/scenarios.py "treasure of the user's" (map, dig in 510 ticks, 37 NP, pickups gone on return, a Red Negg vetoed, all back after a new game), clover traces, pictures of the marker, the chest rising and opening, and the editor's ring.
   Not verified: by hand; a save and load; land worlds; item rewards; sites other than 880's group 0; a bought map. Not built: the clover rustle, map page and journal rows for a user's maps.
49. **Quests and the journal** (roadmap part 49, built 2026-12-10; this build's own quests, shown where the game shows its
   own, SPEC-0035 section 14.3 and SPEC-0051 section 2; flag glosses from SPEC-0049's quest rows on the disc).
   - **The piece:** `quest ID "NAME" [side] [about "WORDS"] [reward ...] [at X Y Z]` with `step QUEST N "WORDS" [marker
     ID] [reward ...]` lines. Rewards are `money N`, `item ID [N]` or `flag N`. A step's marker is a point or another
     piece: its place is the marker on the map. In the journal the quest's row comes after the game's: gold for a
     main quest, grey for a side or finished one.
   - **Action and test:** `step "NAME" 1` starts a quest; `step "NAME" next` (or N) moves it on, giving the passed
     step's rewards; past the last step it is done and gives the quest's. `step "NAME" OP N` tests where it is.
   - **In the editor:** + then Quest (journal); the Inspector's settings line (a name another quest has is refused)
     and its Quest steps list (type, - and +); a picked quest's lines to its markers. The Flags tab beside Project and
     Timeline lists story flags (used or noted, on now, all) and the level's values, with their uses, the disc's
     glosses and your notes, kept in `flags.txt` beside the levels.
   - **Tools:** `--level-check` (markers, names, steps, starts, reward items); script words `quest new|add|del K|step K
     WORDS`, `flags ...`, `flag note N WORDS`, `value note NAME WORDS`, `quests`.
   Verified: scripts/scenarios.py "quests of the user's" (a three-step quest from start to reward, the journal's rows and the map's markers, a side quest, the flag browser's lists and notes, a quest made in the editor); pictures of the Inspector, the Flags tab, the journal and the map.
   Not verified: the Inspector's rows clicked and typed by hand, quests across worlds, journal scrolling, a real save slot, markers in flat user worlds.
50. **HUD, signs and books** (roadmap part 50, built 2026-12-10; the monster bar, prompt captions and icons, clock colour,
   message font and colour, book stations and reader and the Examine prompt are the game's own (SPEC-0023 sections 10,
   30, 31 and 33, SPEC-0030 row 97, SPEC-0035 section 6.1); the words, the plain board, the message's place and the
   one-prompt-a-row rule are this build's own).
   - **The pieces:** `book ID BOOK at ...` is one of the game's book stations: standing in it shows Read Book, and
     Square opens book BOOK (1 to 88) in the game's reader. `sign ID "WORDS" [on ID] [reach R] at ... turn ...` is a
     plain board on a post with the words on both faces, or with `on` the words go on a disc signpost's board; within
     its reach, facing it, Examine shows and Square shows the words in the text box.
   - **Trigger:** `press "WORDS" box|cylinder`: the words are the Square prompt while the hero stands in it, and Square
     runs the event.
   - **Actions:** `message "WORDS" [S]` on screen; `prompt BUTTON "WORDS" [S]` beside the HUD's L1, L2, R1, R2, Square
     or Cross icon (one a row shows); `bar ID ["NAME"]` the game's monster bar on an added character; `clock colour R G
     B`; each with `off`.
   - **In the editor:** the + menu's Book station and Sign; their outlines, Inspector descriptions and Settings; the
     trigger "Square pressed in area"; the action kinds Bar, Message and Prompt.
   - **Tools:** `--level-catalog book` lists the books; `--level-check` flags a book the disc lacks; the script word
     `story`.
   Verified: sim and app tests, scripts/scenarios.py "HUD, signs and books of the user's" (message, prompts, clock, bar,
   signs examined, a book read, a press area run, each taken off), pictures of each in play and in the editor.
   Not verified: wrapped messages, bar on a boss, signs on added models, cylinder press areas, stations in disc worlds,
   the fields typed by hand, co-op and gamepad icons.
51. **Campaign and the world map** (roadmap part 51, built 2026-12-10; the map page is SPEC-0051's, the title's New Game SPEC-0035 section 5, the door fades SPEC-0006, the credits roll SPEC-0026; the campaign, its file, the map pictures and the walk-in exits are this build's own).
   - **The campaign:** `campaign.txt` in the levels folder names its worlds, where its new game starts (`start N [point P]`), the game's start index and act start to apply first, the kit, and the flags, values, items and Neopoints it begins with. The title shows a line under its items, and Left or Right on New Game chooses the campaign or the game's own new game (which is unchanged). `--campaign` starts it at once.
   - **Its end:** an event's `credits` action rolls the game's credits with the campaign's `credit` lines before them, after them, or in their place (`title` in the title colour, `heading` in the headings', the rest in the names').
   - **Links between worlds:** a door ending in `touch` is an area exit: walking into it fades out and arrives at the named point, with the game's door fades. The `exit PACK POINT` action takes the same trip from an event.
   - **The map page:** the app takes a picture of the world from straight above in play (`mapshot`, or the + menu's Map picture) and keeps it beside the level file. View Map then shows it with the hero's marker, the world's name and its `mapicon`s (main, side or treasure art, the label over the one the cursor is on).
   - **In the editor:** the + menu's Area exit, Map icon, Campaign: start in this world (at the picked point), Campaign: add this world, and Map picture of this world; the door's prompt cycles Enter, Exit, Walk in.
   - **Tools:** `--campaign-check`; the script words `title`, `campaign on|off|new`, `campaign`, `mapshot`, `page`.
   Verified: sim and app tests, scripts/scenarios.py "a campaign of the user's" (the map picture and page, the title's New Game starting the campaign with its things, a walk-in exit to the second world, the credits with the campaign's lines first), pictures of the map page, the title line, the credits and the editor.
52. **Skies, lights and water, second round** (roadmap part 52, built 2026-12-10; the borrowed sky and the character light slots are SPEC-0046's, the flow SPEC-0003's arithmetic; light zones and the sun's shading of ground and models are this build's own).
   - **Skies:** the World section's Sky button goes through the three domes and then every disc world with a haze ("Like Fyora's Palace"): that world's dome and the colour its haze gives the sky (`sky PACK`; `--level-catalog sky` lists them).
   - **The sun and ambient:** the Sun field takes `sun YAW PITCH [colour R G B] [strength S]` and/or `ambient R G B` (empty: the game's own light). They light the hero (his light slots, eased in as the game's lights are) and shade your ground, boxes and paths, the side facing the sun brighter.
   - **Light zones** (+ menu): a box with its own sun, ambient and/or a disc world's character lights (`light PACK`); inside it characters, the ground and models take its light, fading in over its fade. It also works in a disc world through your level file for it (a cave's dark, a lit hall, a sunny clearing).
   - **Water:** the Flows button (still, 2, 6, 12 units a second) moves its picture along the sheet's forward; type `flow S D` for another speed or direction.
   - **Tools:** the script words `world sky K`, `world sun ...|off`, `world ambient ...|off`, `water flow S [D]|off`, `lightzone`, `sky`, and `lights`; `--level-check` warns of sun, ambient or `sky PACK` lines in a disc world's file (use a light zone there).
   Verified: sim and app tests, scripts/scenarios.py "skies, lights and water of the user's" (the borrowed sky's dome and colour, the light slots in and out of a zone), pictures of the sky, a lit zone and flowing water.
53. **Puzzles** (roadmap part 53, built 2026-12-10; blocks, plates, statues and reactions are the game's own, SPEC-0048 and SPEC-0041 1353; the pieces, gates, hit switches and words are this build's own).
   - **Pieces:** `block` (push and pull it with Square and the stick, 1 a time; `room W D` keeps it in); `plate` (on while the hero or a block stands on it; `hero` or `blocks` for only one of them; `stays`); `hitswitch` (a blow flips it; `stays`); `statue` (Square turns it `step` degrees, 45 by default; on while it faces as placed; `start`); `gate` (sinks, `slide`s or `swing`s open over `seconds`, opened by its `by` switches all being on); `reaction` (idle model looped; a blow plays the react model once).
   - **Trigger, tests and actions:** `switched ID [on|off]`; `switch ID on|off`, `gate ID open|shut`, `facing ID D`; `block ID home|to POINT|off|on`, `gate ID open|shut|toggle [wait]`, `flip ID on|off|toggle`, `turn ID [by D|to D] [wait]`, `react ID [wait]`.
   - **In the editor:** six + menu entries with plain looks and pink outlines; the trigger Puzzle piece switched; the tests Switch, Gate and Facing; the actions Block, Gate, Flip, Turn and React.
   - **Tools:** `--level-check`; the script words `puzzle WORD` and `puzzles`.
   Verified: sim tests; scripts/scenarios.py "puzzles of the user's" (block onto plate, switch struck, statue turned, gate walked through); pictures.
54. **Petpets** (roadmap part 54, built 2026-12-10; feeding and joining are the game's own, SPEC-0047; the shrine is the Petpet shrine's Mortog yard, SPEC-0041 module 1363; the come-back, the trigger, the test and the words are this build's own).
   - **Wild petpets:** `add ID character 534|535|537|540|541 0`, fed with a petpet food (Square in front of it), joins the hero as in the game. While a petpet of its kind is his it stays away; once that one is gone it is back where it ate.
   - **Trigger and test:** `petpet [KIND]` runs when a petpet joins; `petpet none|any|KIND` asks which petpet the hero has.
   - **The shrine:** `shrine` is the Mortog yard: the world's Mortogs (`add ID character 539 0`) flee the hero, and one that flees into its disc holds for 25 to 30 s, every odd rise adding 5 s. When `need` (4) hold at once the game is won and `won ID` runs.
   - **In the editor:** the trigger Petpet joins, the test Petpet, and the + menu's Petpet shrine (Mortog yard).
   - **Tools:** the script words `petpet` and `give ITEM [N]`; `games` shows the shrine.
   Verified: sim and app tests; scripts/scenarios.py "petpets of the user's" (fed, joined, taken away and back, the shrine won); pictures.
55. **Bosses, second round** (roadmap part 55, built 2026-12-10; the fights are the game's own, run by their arenas' scripts, SPEC-0062, SPEC-0054, SPEC-0058, SPEC-0063 and SPEC-0041; the Cloud Beast's controller is SPEC-0010's; its stand-in body, its win and loss, and a game over in a fight being a lost fight are this build's own).
   - **New fights:** `darkest` (the Darkest Faerie's final fight, won by its finale), `fyora` (Queen Fyora's chamber: the trap, the duel and the switch puzzle, won by walking out of the solved hall), `arena1` to `arena5` (the Meridell arena's Rogue, Ixi Henchman, Sludgy, Skeleton Fighter and Werelupe Elite, won and lost by the arena's own result; he comes back with full health) and `cloud` (the Cloud Beast).
   - **Which can stand in a user's world:** only the Cloud Beast is fought there, on the point pieces 101 to 106 or a ring of six ahead of it; one to a world, and `kit` does nothing for it. Every other boss only stands, still, and its fight is a visit to its own arena.
   - **Lost:** a game over in an arena brings the hero back as the fight began (no reload) and runs the `lost` events. In a Cloud Beast fight his death is no game over: he is back where and as he was when it began, it stands again, and the `lost` events run. `won ID` and `lost ID` name a boss.
   - **In the editor:** the Boss row's new fights; the Cloud Beast's six points outlined; its own Inspector sentence.
   - **Tools:** `--level-check` (a second Cloud Beast, its kit); NEOPETS_TRACE_FIGHT for traces.
   Verified: sim and app tests; scripts/scenarios.py "boss fights of the user's" (18 fights, each lost then won from a user's world, its events run and the hero back home); pictures.
56. **Building kits** (roadmap part 56, built 2026-12-10; the pieces are the disc worlds' own scenery and objects; their kinds, the kits and the snapping are this build's own, since the disc names none of its pieces).
   - **The kits:** each disc world's walls, floors, roofs, fences and stairs, and since reports 395 and 402 its rocks and boulders, found by their shapes (rocks also by their pictures) when the editor reads the worlds, at most 12 of each kind, the most used first. Shapes can mislead: a banner or a drape can be a wall, a bush's leaves a roof, a stump a rock.
   - **Placing:** the Project's Kits folder (Walls, Floors, Roofs, Fences, Stairs, Rocks) with pictures. A piece put in is solid by its box, square to the world, and snapped to the kit piece beside it (a rock is not snapped, and nothing snaps to it). Moved on an axis or plane, or turned a quarter with [ and ], a kit piece snaps its nearest corner, edge middle or top or bottom middle onto another's within 1.25. The Inspector's Kit row turns snapping off.
   - **Tools:** `--level-catalog kit`, `--level-scenery PACK kits`, `--level-check`'s warning of a kit piece that stops nothing; the script words `kits` and `kit snap [on|off]`.
   Verified: sim and app tests; scripts/scenarios.py "building kits of the user's" and "building kits in the editor"; pictures of the house outside and inside, the snapped walls and four worlds' Kits folders.
   Not verified: by hand; kit models in play; stairs, fences and roofs walked on; the house in a window; undo, copies and prefabs of kit pieces. Not built: a piece's own collision instead of its box.
57. **Co-op and online with edits** (roadmap part 57, built 2026-12-10; this build's own).
   - **Online:** the host's level files are the ones played. They go to each joiner over the connection before its game loads, and the joiner keeps them in memory while in the host's game (its own aren't read or changed, and its editor stays shut). The welcome brings the level progress and what the events have done this visit.
   - **Events for any player:** box, cylinder and leave events count each player's own walk; talk, hit and used events count any player. The rest happen to the shared world, or are player 1's (locked and chests, bought, died). The actions run once on the host, and a joiner sees pieces shown, hidden, moved and animated, movers, effects, hazards, counters, the clock, values and quests.
   - **In the editor:** the test Players (`players OP N`) and `{players}` in texts.
   - **Tools:** `--level-check` for `players`; the scenario "co-op and online with edits" runs a host and a joiner on this computer.
   Verified: sim and app tests; scripts/scenarios.py "co-op and online with edits" (a host and a joiner in hidden windows: the host's files across, player 2 sets off the host's events and the joiner sees what they did).
58. **Rebuild a world** (roadmap part 58, built 2026-12-10; the land, characters, Buy prompt, two-choice question and enemies are the game's own; the rebuild, its fixes and checks are this build's own).
   - **The rebuild:** Meridell Village (world 1023) made with the editor's files alone: a user's world on its land (`base 1023`); its townsfolk brought in by `--level-import 1023` (Sir Aldwin without `own`, so he stands); a stall (a counter, a shop with a keeper and four priced items, one of a single stock); a quest of three steps with markers and rewards; Sir Aldwin's conversation with a Yes/No choice and a second one that takes the sword's three pieces and starts the fight; an arrival cutscene (letterbox, two cameras, a glide, a look and a line); and two waves of three bandits on the road north of the river that end the quest.
   - **Fixed:** `world open` and `--level-shot` of a world built on a disc world's land opened play, not the editor (the editor now waits for the land to arrive). A spawner's enemies come where the world's walking mesh reaches in its box (the first bandits came in the village's river and stood still). `--level-check` checks a `base` world's walks and spawners against its land's meshes, read from the disc, and warns of a spawner box no mesh reaches. It also warns of `cleared ID` without a wave moving a quest on at each of a spawner's waves.
   - **Tools:** NEOPETS_TRACE_EVENTS prints a running spawner's SPAWNER line (its wave, how many came and stand, and when the next may come) every 2 seconds.
   Verified: sim and app tests; scripts/scenarios.py "rebuild a world" (the editor opens on 91000, then the cutscene, the talk's Yes, the three pieces, the second talk, a Red Juppie bought for 25, two waves of three bandits come and fall, and the quest's end with its 100 NP), "an arena of the user's" and "navigation mesh of the user's"; pictures.
   Not verified: by hand; walked between places (the script puts the hero there); in a window with sound; online. What the rebuild couldn't do is docs/EDITOR-ROADMAP.md's next roadmap (parts 59 to 63, approved 2026-12-10).
59. **Doors and entries brought in** (roadmap part 59, built 2026-12-10; the doors, their scripts, prompts, interiors and entry records are the game's own (SPEC-0006 Doors and Interior entry); the door pieces, the import, the catalogue lines and coming back out at the land's door are this build's own).
   - **Format:** `door ID land N [exit] [touch] at ... size W H 1` and the action `landdoor N` (a world with `base PACK` only; `--level-check` says when there is no base, and when the land has no door N).
   - **Game:** the land's door N is taken as the game takes that door: its world's door script with the story's flags (`on_teleport`) when its doors have one, else the default rule; its prompt is the door's own (walk-in, Enter or Exit). Into an interior, the interior loads as the game's do; the land's own script, which puts the hero back at the door of the interior he leaves, doesn't run in a user's world, so leaving the interior brings him back out at the land's door he went in by (its landing), in the user's world, and no transition is reloaded beside it.
   - **Editor:** the Inspector's door "Goes to" button steps on to "The land's own door" in a world on a land, its number in the Door field; the event action Land door; the script word `door land N`; the script's `hero` says which world he is in.
   - **Import:** `--level-import` and the editor's "world land" bring the land's upright doors as `door ID land N` pieces (their rectangles, prompts and number), and entry 0 and the entry records just outside a door facing out of it (where the game puts the hero arriving there) as points named "Entry N". Meridell Village: 11 doors and 17 entry points (entry 0 and 16 at its doors). Chests, save points and breakables come with the land itself.
   - **Tools:** `--level-catalog door PACK` (each door's place as a door piece takes it, its prompt, and the worlds it can lead to by the story's flags: the door script tried with 64 random sets of flags) and `--level-catalog entry PACK` (each entry record's place and facing); the catalogue is "neo-rs catalog 14".
   Verified: sim and app tests (`land_doors_read_write_and_check`, `a_disc_door_becomes_a_door_piece_and_back`); `--level-check` of a land door out of range; scripts/scenarios.py "the land's doors" (flag 136: the door piece of Meridell Village's door 1 into the inn 1150 and back out at door 1 in world 91000; an event's `landdoor 8` into the house 1140 and back out at door 8); the import of 1023; pictures.
   Not verified: by hand; a land whose doors take the default rule (none tried); doors to other outdoor worlds (they leave the user's world for the disc's, and the way back is the disc's); the disc's arrivals at the user's world (a disc door leads to the disc world, never to the user's).
60. **Shops brought in** (roadmap part 60, built 2026-12-10; the stock (a shop's stock is its world's items for sale, SPEC-0050 section 8), the prices and the Buy prompt are the game's own; the shop pieces round them and their keepers are this build's own).
   - **Import:** `--level-import` and the editor's "world land" bring each item the game has put out for sale in the world (flag byte 1) as an added item with `price P` (the price it asks at that moment), and a `shop` piece named "Shop N" round each group of them (items within 10 of each other, chained): its box their ground extent and 2 to spare each way, from 1 under the lowest to 4 over the highest; its keeper the character brought in that stands nearest its box (within 10).
   - **Not brought:** what the game doesn't put out at the import (equipment no better than the hero's, an item at its carry limit, a once-per-area item already gained here, a map already held); a price the game raised (the x4 of five Meridell interiors before the Black Knight, SPEC-0050 section 5) comes as it stands, with the shop's `times` left at 1.
   Verified: app test `items_for_sale_fall_into_shops`; scripts/scenarios.py "shops brought in" (Fyora's Palace Gardens, 1300, into an empty folder: its eight stall items at 500, 150, 150, 25, 60, 20, 40 and 75 in two shops, the first kept by the potionmaker; played, a Red Juppie bought, 500 to 475 NP); a picture of the Buy prompt.
   Not verified: by hand; the Meridell interiors' shops (855 to 859, 984 and the act 1 houses); a shop with no keeper standing near (Fyora's second stall has none at the import).
61. **Enemies on a land, second round, and god mode against deadly ground** (roadmap part 61, built 2026-12-10; the enemies, their sight and walk and the land are the game's own; where they come, their way off the mesh and god mode's dry ground are this build's own).
   - **Where they come:** a spawner's enemies come at the best of up to 24 places in its box: open ground (not a roof, not water, not deadly or hurting ground) where the hero can see them, on the walking mesh first; then open ground out of his sight; then the mesh alone. So a box over a house brings them in its yard, not inside its walls, and one on a land's grass brings them on the grass.
   - **Off the mesh:** on a disc world's land the meshes are its roads and paths. An enemy off them comes straight at the hero; with a wall or a tree in the way it walks to the nearest road first and comes round by it (or stands, when that way is blocked too). An enemy that loses sight of the hero looks where it last saw him for 2 seconds, then gives up, as the game's do.
   - **God mode:** the play-test's God (and the script word `god`) now also keeps the hero out of deadly ground and deep water: he is put back where he last stood on dry ground.
   Verified: app test `spawn_places_put_sight_before_the_mesh`; scripts/scenarios.py "enemies on a land's open ground" (Meridell Village's land: two bandits off the mesh on the grass reach the hero; four from a box over the inn all reach him in its yard; the river with God on puts him back on the road).
   Not verified: by hand; a box over a two-storey house; flyers off the mesh.
62. **Townsfolk who stay put but keep their own talk** (roadmap part 62, built 2026-12-10; the townsfolk's standing, greeting, wander and talk are the game's own; `own stay` and `home` are this build's own).
   - **Own ways** (the Character section): No (it stands, with no talk, alarm or drop of its own); the game's (`own`: its own talk and ways, so a villager may wander off); standing (`own stay`: its own talk and looks, but it stands where it is put, greeting the hero and turning back to its way); within 5, 10 or 20 (`own stay R`: its own ways, and it walks back to its place when it strays further than R). A character that walks a path has no stays.
   - **Home** (an action): `home ID [wait]` walks added character ID back to its place and lets it go its own ways again (after a `walk` or a `place`, or to take a path walker back to its path).
   - **Own talk on a land:** a character with `own` on a disc world's land talks as the land's script has it (Square beside it). Meridell Village's townsfolk have no talk in this build yet; Bogshot Village's do.
   Verified: scripts/scenarios.py "townsfolk who stay" (Sir Aldwin on Meridell Village's land: standing for 15 seconds; within 7 for 25 seconds with `own stay 5`; walked off by an event and sent home; Oscar on Bogshot Village's land standing with his own talk); level_edit tests.
   Not verified: by hand; a walk back with something in the way; own talk in your file of a disc world itself.
63. **Wave events said plainly** (roadmap part 63, built 2026-12-10; this build's own).
   - **The trigger button** has two wave choices: "Each wave cleared" runs the event after every wave of the spawner (`cleared ID`); "One wave cleared" runs it after one wave only (`cleared ID W`), at first the spawner's last, so the fight's end is the plain choice. Type another wave after the spawner's id in the target to pick it.
   - **The target** says which: "each of its 3 waves", "wave 3, its last", "wave 1 of 3".
   Verified: app test `the_wave_triggers_are_each_wave_and_one_wave_at_first_the_last`; scripts/scenarios.py "wave events said plainly" (the Hierarchy names the event by each choice; the file says `cleared 4 3`).
   Not verified: by hand.
64. **Saving and opening: the File menu** (roadmap part 64, built 2026-12-10, after the user's "can you continue making the editor better. is there the ability to save and load levels yet?"; this build's own, as Unity's File menu).
   - **Each change is still written as it is made** (part 1), so nothing is lost if the game shuts. What Save adds is a version to come back to.
   - **The File menu** is the toolbar's first button:
     - New world and New world on this land (as the + menu's);
     - Open world (Ctrl+O): the Project panel's Worlds folders;
     - Save (Ctrl+S);
     - Save as new world (Ctrl+Shift+S);
     - Revert to saved;
     - Saved versions;
     - Export world file (as the World section's Export) and Import world file (the World files folder).
   - **Versions** are kept in the levels folder's `versions/<world>/` folder:
     - `<seconds>-saved.txt` by Save;
     - `<seconds>-opened.txt` of the world as the editor first finds it in a run, when it has anything of the user's in it;
     - a `.land` beside one with sculpted ground.
     A version is only kept when it differs from the newest. The newest 40 are kept.
   - **The changed mark:** while the world differs from its last save (or from how the editor found it), the Hierarchy's world row ends with `*` and the status line says "changed since the last save (Ctrl+S)".
   - **Revert to saved** puts the last save back, and a version double-clicked in Saved versions puts that one back. Either is one undo step (Ctrl+Z undoes it).
   - **Save as new world** copies one of the user's worlds as the next free world, named "<name> copy", the way a world file is brought in (its `go`s and `warp`s to itself go to the copy), and opens the editor on it. The game's own worlds keep the user's changes in one file each; the menu says so, and points to New world on this land.
   - **The Project panel's Worlds folder** (after Kits) has:
     - **Your worlds:** each with its number and when it last changed.
     - **Game worlds:** every disc world the panel has read, by area name and number.
     - **Saved versions:** the open world's versions, the newest first.
     Double-clicking a world goes there (a warp for the game's, entered in place for the user's) and the editor opens on arrival.
   - Level script commands: `file save`, `file saveas`, `file revert`, `file open WORLD`, `file versions` (prints them and whether the world has changed), `file version K` (the K-th newest put back), `filemenu [on|off]`.
   Verified: app tests `versions_are_named_by_time_and_kind_and_times_said_plainly` and `the_worlds_folders_follow_the_kits`; scripts/scenarios.py "the File menu", in a test world 91000:
   - the version as found, a box marking the world changed, Save keeping a version;
   - two boxes taken away by Revert, the version as found brought back and saved;
   - the Saved versions folder newest first;
   - Save as making "Files copy" (91001) and opening it, Your worlds listing both;
   - Open going to Meridell Village (1023) with the editor open there and no version kept of it, and Game worlds listing the game's worlds;
   - a picture of the menu.
   The groups, asset browser, prefabs, kits, rocks and favourites scenarios still pass.
   Not verified: by hand with the mouse and keys; Save as and versions of a world with sculpted ground (the land is kept and put back by the same code as Undo's, but no scenario sculpts and then reverts).

65. **Answers as data** (roadmap part 65, built 2026-12-10; this build's own).
    - `--json` on `--level-catalog`, `--level-check`, `--level-script` and `--level-shot`: one JSON object a line, nothing else on standard output. A catalogue entry gives its numbers by the file's words; a problem is `{file, line, level, message, fix}` and ends with `{errors, warnings, summary}`; a script step is `{step, line, result, pictures}`.
    - `--level-schema [TABLE [WORD]]`: the level format as JSON, from the tables the parser reads (LINE_FORMS, TRIGGER_FORMS, TEST_FORMS, ACTION_FORMS, CAMPAIGN_FORMS in level_edit.rs). The parser refuses a word not in them, and `the_schema_has_every_kind_the_parser_reads` fails if a kind has no form or a form's example doesn't read. A new line kind, trigger, test or action needs its form.
    Verified: unit tests; scenario "level tools json"; every scenario level and the user's own levels read with the stricter parser.
66. **The MCP server** (roadmap part 66, built 2026-12-10; this build's own). `neopets-app --mcp [--root DIR]` answers the Model Context Protocol on standard input and output (newline-separated JSON-RPC 2.0), finding the game's folder from the exe when started elsewhere. Tools (one `Tool` entry each in mcp.rs): world_new, catalog, schema, world_read, world_write, check, picture, run_script, import, export, names_find, names_unnamed, name_set, name_clear. Resources neopets://guide and neopets://schema. Pictures come back as images. Tools that need the renderer run the same exe hidden as a child.
    Verified: protocol unit tests; scenario "mcp server" (initialize, the tool list, a world made, checked, written good and bad, a picture decoded as PNG, names set, found and cleared). Not verified: with a real AI client; on Linux.

67. **Changes as operations** (roadmap part 67, built 2026-12-10; this build's own). Typed operations (add, set, move, turn, delete, add_event, add_action, add_quest, add_step, add_node, rename; neopets-sim level_ops.rs) change a world's level text the way the editor would. A batch is all or none, keeps a version first, and is one undo step in an open editor. `--level-op WORLD [FILE.json|-]` answers one JSON line per operation and a summary; script commands `op {JSON}` and `history`; MCP tool `world_change`. Past 40 kept versions, opened ones go before saved ones.
    Verified: unit tests; scenario "level operations"; the "mcp server" scenario's world_change rows.
68. **Where things are** (roadmap part 68, built 2026-12-10; this build's own; play/query.rs). Questions about a world answered from the game's own ground probe, death rules, route search and walking mesh, loaded headless: `height X Z`, `walk X Y Z X Y Z`, `free X Y Z SIZE [RADIUS]`, `near X Y Z R`, `line X Y Z X Y Z`. `--level-query WORLD QUERY... [--json]` or `--from FILE|-`; script command `query`; MCP tool `world_query` (keeps the last world loaded until its files change).
    Verified: unit tests on a synthetic stage; scenario "where things are" (a house wall blocks the line and the route goes round it; the river is deep; the free spot is outside); the "mcp server" rows.
69. **Pictures for AIs** (roadmap part 69, built 2026-12-10; this build's own; ai_pics.rs). `--level-shot WORLD grid [X0 Z0 X1 Z1]` (a labelled top-view grid with north, scale, the start, and each piece's id and name), `--level-shot WORLD piece ID` (four sides), `--before FILE.png` (a before/after pair), `--level-sheet KIND [PACK|all] OUT.png [--page N]` (numbered contact sheets, 48 a page, numbered as part 71 numbers them). With `--json` the answer gives the world-to-pixel mapping and each piece's pixel. Script commands `gridshot`, `pieceshot`, `pair`; MCP tools `picture_grid`, `picture_piece`, `contact_sheet` and `picture`'s `before`.
    Verified: unit tests; scenario "pictures for AIs" (sizes, labels, a dot where the mapping says, grid lines read from the pixels, sheet order); pictures looked at.
70. **The live link** (roadmap part 70, built 2026-12-10; this build's own; live_link.rs). File > AI live link (saved as `live_link on|off` in private/level-editor.txt) opens a 127.0.0.1-only port with a new random key written to `live-link.txt` in the levels folder; requests are JSON lines after the key. MCP tools `live_state`, `live_picture`, `live_select`, `live_play`, `live_stop`, `live_read`; command line `--level-live`; script commands `link on|off`, `play at X Y Z [YAW]`.
    Verified: unit tests (key check on a real socket); scenario "live link" with the game open. Not verified: a real AI client; the user's visible game.
71. **Names for the disc's things** (roadmap part 71, built 2026-12-10, roadmap 2 approved by the user the same day; this build's own).
    - **names.txt** in the levels folder holds the user's names and tags for things the disc doesn't name: `model 909 3 "stone well" tags well, stone, village`. Kinds: model, scenery, character, effect, chest, breakable, dig, foliage, texture, world, music, movie. `#` notes and lines it can't read are kept when it is written again.
    - **`--level-name`** sets, changes (`tags` alone takes the tags away) or clears (`--clear`) a name, only for a thing the catalogue has; `--level-name check` lists the file's problems.
    - **`--level-catalog`** shows the names on every listing; `--find WORDS` keeps what has every word in its name or tags (any case, a plural `s` matches without it); the `find` kind looks through every kind; `--unnamed` lists what has none, with its sheet, page and tile (48 tiles a page, in catalogue order, counting every line).
    - **The Project panel** shows a name in gold on its tile, finds names and tags in its search, and reads names.txt again when it changes, so names an AI sets show while the editor is open. A right click on a nameable tile starts naming it in the search box: Enter keeps it, an empty box clears it, Esc leaves it. An item's right click is still a favourite.
    - Level script commands: `names find [WORDS]`, `names set KIND NUMBERS NAME [tags A, B]`, `names clear KIND NUMBERS`; `add name WORDS` and `add enter` name the picked tile, and `add print` shows its name.
    Verified: neopets-sim names tests (round trip, each kind of bad line, search) and app tests; scripts/scenarios.py "names for things": names set through `--level-name` (one as JSON) and a missing thing refused, a name cleared, found by tag and across kinds as JSON, the unnamed models of 909 with their pages, and in the editor the search, a rename from the search box and a name set by a script showing within a second, with names.txt's contents checked at the end; pictures looked at.
    Not verified: with the real mouse; the pages against part 69's sheets; scenery piece numbers against the disc (only their world is checked).

73. **Can it be finished** (roadmap part 73, built 2026-12-10; this build's own). A solver (neopets-sim level_solve.rs) plays a world's or a campaign's events, talks and quests through every order the hero could do them in, within a bound, and answers with a way through or the first step that can't be reached and why, with a fix. `--level-solve WORLD|FILE|campaign [--json] [--most N]`; its findings also come out of `--level-check` as warnings; script command `solve`; MCP tool `solve`. Places all count as reachable until part 74.
    Verified: unit tests on synthetic quest sets; scenario "can it be finished" (the part 58 rebuild finished; a broken copy reported at the right event with the right fix); the "mcp server" scenario's solve rows.
74. **Where the hero can go** (roadmap part 74, built 2026-12-10; this build's own; play/reach.rs). A map of what the hero can reach from the start and from every way in, by walking, dropping, the spec's running jump, climbing, ropes, movers and doors; pieces he must reach but can't, with fixes; places that trap him; a tinted grid picture. Part 73's solver uses it (`Atlas::unreached`). `--level-reach WORLD [--json] [--picture OUT.png]`, `--level-shot WORLD reach`; script commands `reach`, `reachshot`; MCP `world_reach`. Open question R-0362 (jump and reach distances).
    Verified: unit tests; scenario "where the hero can go" (an island out of reach, then reached by a bridge and a platform; the rebuild's swords named by the solver).
75. **A player bot** (roadmap part 75, built 2026-12-10; this build's own; neopets-sim playbot.rs, play/autopilot/playbot.rs). The autopilot given goals (`quest`, `reach`, `fight`, `chests`, `items`, `talks`) plays a world headless and answers with what it did, where it got stuck and why, and pictures of those places; `--solve` follows part 73's way through. `--level-playtest WORLD GOAL... [--ticks N] [--give ID]... [--solve] [--json]`; script commands `playtest`; MCP tool `playtest`.
    Verified: unit tests; scenario "player bot" (the rebuild's quest finished, an impossible copy reported stuck with pictures).
76. **Text that fits** (roadmap part 76, built 2026-12-10; this build's own; text_fit.rs). Words measured with the disc's fonts where the game shows them (dialogue box 7 lines, prompts, choices, signs, messages, the journal, titles, counters, names): lines past the box, characters the fonts lack, missing speakers, empty lines and choices that lead nowhere, each with a fix. `--level-text-fit`, `--fonts`; script commands `textbox`, `textfit`; MCP tools `text_fit`, `fonts`; warnings in `--level-check`.
    Verified: unit tests; scenario "text that fits"; pictures of the box wrapping where the check says.
77. **Fair fights and prices** (roadmap part 77, built 2026-12-10; this build's own judgement on the game's numbers; neopets-sim level_balance.rs). Fights judged against what the hero likely has by then (SPEC-0036 combo time against SPEC-0038 attack slots), prices against the money there is by when, and time trials against the player bot's time. `--level-balance WORLD|campaign [--json] [--no-bot]`; warnings in `--level-check`; script command `balance`; MCP tool `balance`. Open question R-0361 (enemy attack timing).
    Verified: unit tests; scenario "fair fights" (a too-strong wave, an unaffordable shop, a balanced world, a time trial).
78. **The level report, and tests kept with a world** (roadmap part 78, built 2026-12-10; this build's own; level_report.rs, world_tests.rs). One report per world or campaign from every tool: pieces, quests, flags and values, check problems, the solver, balance, text, reach, and pictures. `--level-report WORLD|campaign [--json] [--out DIR]`; MCP `report`. A world's own tests in `WORLD.tests.txt` (bot goals, solver answers, scripts that should hold, check, reach), run by `--level-test WORLD`, MCP `world_test`, or File > Run this world's tests.
    Verified: unit tests; scenario "level report" (a report checked section by section; a tests file that fails after a breaking change and passes after the fix).
79. **Put it by something** (roadmap part 79, built 2026-12-10; this build's own; neopets-sim level_place.rs, play/place.rs). A `place` field on part 67's add, move and turn operations: beside (front, behind, left, right, top) a piece, point or the start; against the nearest wall; a ring of N round something; along a path every N; facing something. Each piece is set on the ground, moved to the nearest free spot when the one asked for isn't, and checked against part 74's map. `world_change` takes it; `world_place`, `--level-place` and script `place` are dry runs.
    Verified: unit tests; scenario "put it by something" (a ring of lamps round a well, a chest against a box, a lamp moved out of a pond, one flagged in a shut pen); the grid picture.
80. **Templates** (roadmap part 80, built 2026-12-10; this build's own; neopets-sim template.rs, templates.rs). Prefabs with named, typed blanks, filled by `--level-make TEMPLATE WORLD at X Y Z [turn T] with NAME=VALUE ...`, all-or-none, checked and solved. The eight first templates ship in `templates/`. `--level-templates`; script `template`; MCP `template_list`, `template_make`; a Templates folder in the Project panel.
    Verified: unit tests; scenarios "templates" (all eight made and checked, quests solved, fetch and hunt played by the bot).
81. **Quests as outlines** (roadmap part 81, built 2026-12-10; this build's own; neopets-sim quest_outline.rs). A quest written as a JSON outline (giver, steps with needs and gives, what is said, choices) is compiled into ordinary quest, talk and event lines through part 67's operations, then solved by part 73's solver; a quest is read back as an outline, with lines it can't express kept as they are. `--level-quest WORLD read NAME [--json]`, `--level-quest WORLD write FILE.json|-`; script `quest read|write`; MCP tools `quest_read`, `quest_write`.
    Verified: unit tests; scenario "quests as outlines" (the rebuild's quest read and written back byte for byte, compiled into a fresh world and finished by the solver).
82. **Characters with a voice** (roadmap part 82, built 2026-12-11; this build's own; neopets-sim talk_outline.rs). Character sheets in the story notes (who, how they talk, what they know, where they live); conversation outlines in JSON compiled into talk trees that fit the dialogue box, and read back. `--level-talk WORLD read|write`; MCP `talk_read`, `talk_write`; script `talk`.
    Verified: unit tests; scenario "characters with a voice" (a three-choice conversation compiled and talked through, each choice's effect checked).
83. **Laying out a place** (roadmap part 83, built 2026-12-11; this build's own; neopets-sim level_layout.rs, play/layout.rs). Ground from a short description, rooms and streets from a sketch, paths that follow the ground, and scattering by rules, as steps of `--level-layout WORLD FILE.json [--dry]`; MCP `world_layout`; script `layout`.
    Verified: unit tests; scenario "laying out a place" (a village laid out; every plot reached; the bot walks every path).
84. **The story notes** (roadmap part 84, built 2026-12-11; this build's own; neopets-sim story_notes.rs). A notes file per campaign or world: the story so far, places, characters, flag and value meanings, style. `--level-notes`; MCP `notes_read`, `notes_write`; script `notes`. Meanings show in the flag browser, the level report and the check.
    Verified: unit tests; scenario "story notes"; the flag browser's picture.
85. **Changes to look at first** (roadmap part 85, built 2026-12-11; this build's own; neopets-sim proposal.rs, proposal.rs, proposal_view.rs). An AI's op batch kept as `WORLD.proposal.json` and shown over the world (new see-through, changed outlined, removed crossed out), with a Proposal panel to accept or reject each change or all; what is accepted is one undo step. `--level-op ... --propose`, `--level-proposal`; MCP `world_propose`, `proposal_read`, `proposal_clear`; script `propose`, `proposal`.
    Verified: unit tests; scenario "changes to look at first" (some accepted, some rejected, one Undo); pictures.
87. **Buttons and modes** (roadmap part 87, built 2026-12-10; this build's own). The trigger `button BUTTON [hold SECONDS] [mode MODE]` (the game's action names, through the player's bindings) and the `mode` piece, switched by `mode ID on|off`, which takes over the camera (fixed, above, side, follow), the controls (move, aim, none) and optionally the hero (hide, hold) until it ends, then gives them back. Script commands `pad`, `mode`.
    Verified: unit tests; scenario "buttons and modes"; pictures of each camera kind.
88. **Score and lives** (roadmap part 88, built 2026-12-10; this build's own; score_view.rs). `counter NAME "LABEL" [score|lives]` shown big on the HUD; a mode's `lives NAME [hit]`; the trigger `out NAME`; best scores kept in the save (`best NAME`, the test `best NAME OP N|beaten`); `random`, `choose ... or ... end`; the `list` piece and `pick ID`.
    Verified: unit tests; scenario "score and lives"; pictures of the HUD.
89. **Things that come and go** (roadmap part 89, built 2026-12-11; this build's own; neopets-sim spawned.rs, play/spawns.rs). `spawn ID ... [for SECONDS] [fall|bounce|chase|flee|follow]`, `despawn`, the trigger `gone ID`, the test `spawned`; copies clear on a retry.
    Verified: unit tests; scenario "things that come and go".
90. **Hits and touches** (roadmap part 90, built 2026-12-11; this build's own; neopets-sim touch.rs, play/touches.rs). The triggers `touch A B [within R]` and `hit PIECE [times N]`, the test `hits PIECE OP N`, on the same blows as part 39's targets and part 53's switches.
    Verified: unit tests; scenario "hits and touches" (a target hit three times; falling things caught for points).
91. **Winning and losing** (roadmap part 91, built 2026-12-10; this build's own). A mode's `score NAME` and `prize LEAST ...`; the action `mode ID win|lose`; an end screen with the score, the best, the prizes, Retry and Done, and the game's stingers. Open question R-0364 (the original's results screen).
    Verified: unit tests; scenarios "winning and losing" (a win, a loss, a retry, a best kept across a save and load); pictures of both screens.
92. **Minigame templates** (roadmap part 92, built 2026-12-11; this build's own). Eight templates in `templates/` (whack-a-mole, catching what falls, target shooting, a maze, following a pattern, hide and seek, a race, defending a post), each a mode with a camera, score, timer, win and loss, prizes and retry, with blanks for speed, counts, time and prizes. The guide lists the words they were missing.
    Verified: unit test; scenario "minigame templates" (each made, checked, and played to a win and a loss).
104. **Houses you can enter** (roadmap part 104, built 2026-12-11; mostly this build's own; neopets-sim level_house.rs, play/houses.rs, level_interior.rs). A world marked `interior` entered by a door of an outside world, with the game's fade, and left at the door used; `--level-interior OUTSIDE DOOR [like PACK] [size W D H]` makes one in a step, sized from the house, with kit walls, floor, ceiling and lamps; MCP `world_interior`; script `interior`. `join WORLD EDGE` walks from one flat world into the next.
    Verified: unit tests; scenario "houses you can enter" (in and out of three doors, a save inside, a joined edge); pictures.
124. **Quests across worlds** (roadmap part 124, built 2026-12-11; this build's own; neopets-sim quest_span.rs, app quest_outline.rs). A quest declared once in its home world, with steps `in WORLD` elsewhere; `--level-quest campaign|W1,W2 read|write` reads and writes it across the worlds, all or none; the journal and map markers follow it from world to world; MCP `quest_read`/`quest_write` with `campaign` or `worlds`.
    Verified: unit tests; scenario "quests across worlds" (three worlds, played through the doors with a save and a load); map pictures.
102. **An editable copy of a game world** (roadmap part 102, built 2026-12-11; this build's own, running the specs' level scripts; neopets-sim land_script.rs, app script_info.rs). `base PACK script` keeps a disc world's own script in a user's world, with `script trigger N off` and `script character REGION RECORD off`; `--level-copy PACK [--import]`, "Editable copy of this world" in the editor, `--level-script-info`, MCP `world_copy` and `script_info`; check warnings where the user's changes clash with the script.
    Verified: unit tests; scenarios "an editable copy of a game world" and "the doors of an editable copy"; pictures.
125. **How the game's own quests are shaped** (roadmap part 125, built 2026-12-11; the survey is read from the disc at run time, the templates are this build's own; neopets-sim game_quests.rs and template.rs, app game_quests.rs and templates.rs). `--level-game-quests` surveys the game's 117 quests (kinds of step, moves between areas, hand-ons, rewards); MCP `game_quests`; five quest templates across worlds (`errand`, `gather`, `favours`, `opening`, `reply`) made with `--level-template NAME campaign|W1,W2` and written all or none, then solved.
    Verified: unit tests; scenarios "the game's quests" and "quest templates across worlds" (each template finished by the solver).
86. **A quest map across a campaign** (roadmap part 86, scope changed 2026-12-11, built 2026-12-12; this build's own, not the game's; neopets-sim quest_map.rs, app quest_map.rs and quest_map_view.rs). One graph of a campaign's story across its worlds: worlds (an interior under its outside), quests, steps, events, talks, flags and values (with part 84's meanings) and the game's own script hooks; edges for doors, trips, joins, next steps, sets, clears, reads, starts and moves; problems (a flag tested that nothing sets, set but never read, a quest never started, a step that never moves on, a world no way reaches, a step the solver doesn't reach), each with part 67 operations as its fix. `--level-graph campaign|W1,W2 [--quest NAME] [--flag N] [--json] [--markdown] [--picture OUT.png]`, script `graph`, MCP `quest_map`, the level report's Quest map section, and File > Quest map in the editor (read-only; a click picks the piece in its world).
    Verified: unit tests; scenarios "a quest map across a campaign" (part 124's worlds with a step in a world no door reaches and a flag nothing sets: both listed with their fixes, none once the fixes are made; pictures of the map and the editor's page) and "mcp server" (rows 230 to 236).
- **Fixes from the Castle Town build** (2026-12-12): copied houses take their walls (`scenery PACK near X Z R walls W D YAW`), a dressing's area limits it, a name beside an add's line is kept, a quest choice runs its own `do`, the walking mesh may have 12000 triangles (a big town's streets held), and scripts' `hero to ... look X Z` aims pictures and closes a conversation left open. See STATUS.
- **Houses without walls, round 2** (2026-12-13): the measure keeps only buildings standing on the ground with walls of their own (no dormers, bay windows, porches, stairs or posts; `neo-rs style 5`), and what a copy takes of bigger pieces is cut to its box. See STATUS.

110. **Rebuild a region** (roadmap part 110, built 2026-12-12; the test, its worlds this build's own). Ellis Farm, Farm Road and Meridell Village rebuilt from nothing with the level tools only (scripts/rebuild_region.py): laid out, dressed like 909, 934 and 1023, joined both ways in a campaign, the game's "Deliver Package" rewritten across them (the package and a sword from Dad, two thieves on the road, the recruiter in the village). What it found missing is in STATUS and in the roadmap as proposed parts 127 to 135.
    Verified: scenario "rebuild a region" (0 errors, no fight too strong, solved with no lock, played to done by a script, both thieves beaten by the bot, the pictures taken). Not verified: a measured comparison with the game's places.

72. **The guide, second edition** (roadmap part 72, scope changed 2026-12-11, built 2026-12-12; this build's own). docs/LEVEL-AI.md starts with Start here: the loop and a table of every tool by step, as commands and MCP tools. `--level-tools [--json]` prints the MCP tool reference made from the tool list (docs/LEVEL-AI-TOOLS.md is its Markdown, kept equal by a test). Two worked examples at the guide's end, a quest across worlds and a dressed village, written as fenced blocks named by info string (```text 91000.txt, ```json mayor.json, ```powershell commands, ```text outputs, ```text now FILE) that scripts/guide_examples.py runs as they stand. docs/level-skill/SKILL.md is a Claude Code skill for the user to add.
    Verified: unit tests (the reference, the guide naming every tool, the skill file); scenario "the guide's worked examples" (both examples from an empty levels folder, every shown output printed, the pictures taken). Not verified: an AI building from the guide alone (part 110).

126. **Dressed like the game** (roadmap part 126, built 2026-12-11 and 2026-12-12; the measure is read from the disc at run time, the rules and numbers are this build's own; neopets-sim level_style.rs, app play/style.rs). `--level-style PACK` measures how a disc world is dressed (its foliage, still objects, scene pieces on the ground, point lights; its buildings, the groups round them and its fences), kept in `styles/PACK.txt`; `--level-dress WORLD like PACK` dresses one of the user's worlds the same way (a house on each empty plot, fences in runs, groups round the buildings, then the rest by part 83's scatter rules, the bare patches filled), all or none, dry or as a proposal; `--level-looks` finds bare patches, floating or sunken pieces, pieces inside each other, spacing too even and dark spots, each with a fix, also in the level report. MCP `world_style`, `world_dress`, `world_looks`; script `dress` and `looks`.
    Verified: unit tests; scenarios "dressed like the game" (a laid-out village found bare, dressed like Meridell Village, fewer findings after; pictures beside the game's village) and its editor scenario, "level report", "mcp server" (rows 190 to 198).
    Round 3 (2026-12-12): the plots get the style world's own buildings copied whole (`scenery PACK near X Z R`, solid by an invisible box of the footprint), a belt of its commonest tree round the place, and its sky, haze, lights and music (`--no-belt`, `--no-settings`; MCP `belt`, `settings`). Verified: unit tests; "dressed like the game" (5 houses copied from Meridell Village, the belt, the settings), "mcp server", "level report"; play pictures beside Meridell Village.

## Toward the whole game

The user's goal (2026-12-08): "I want everything to work like the original game ... If I wanted to I would want to be
able to recreate the whole game within the editor." What the editor has, against what the disc's worlds are made of
(as this build reads and runs them), and what it would take:

| A disc world has | The editor now | Still to build |
|---|---|---|
| Its scenery (one big model) | moves and hides pieces of a disc world's own; places any disc model (solid when it has walls and floors of its own); hills, dips, pits and water in the user's worlds; cliffs, caves, tunnels and ground steps there; ground paint and layers in six looks or any disc world's ground textures, blended | rock only in the user's own worlds; textures on rock and on disc worlds' own ground |
| Floors and walls (its ground grid and wall lines) | boxes, ramps, cylinders and steps, drawn or invisible; cuts that take out a disc level's own floors and walls, and with options its placed objects' and its boxes and flat walls (a pit where nothing is under) | in a world on a disc level's land, walking over the user's solids, rock and cut floors (they walk the level's own mesh); flyers' meshes |
| Characters on placements (townsfolk, enemies, bosses) with the game's AI | any character from the disc, the game's own AI and patrols, walking paths; the level's own townsfolk talked to from events (by name); enemies that wait underground and come up (the game's emerge); the disc's ten boss fights, each in its own arena (a boss piece) | the eight bosses not tried yet; a boss fought in the user's own scenery (now the fight is in its arena) |
| Items, chests, breakables | item pickups; chests (any of the disc's, opened by the game's rule), locked with a key item or sealed by an element as the game's are; breakables (any of the disc's, broken by the game's rules), chained as the game's switch groups are; a chest's own cameras, or the user's | sealed-chest cameras tried on the disc |
| Doors and travel between worlds, entry records | doors (the game's prompt, fade and trip); warp and go events; trips to the disc's worlds load as the game's door replacement does, spinner and all | a trip to an interior tried |
| Save points | save points (the game's own, glow and all); a Save action | nothing known |
| Level scripts (story flags, the game's text, cutscenes, camera moves) | events: 11 triggers, 5 tests, 34 actions, quests; the game's lines of text from any world; cameras, cuts and glides; characters and the hero walking, placed and turned; models moving; sounds; haze changes; a camera riding a path | nothing known |
| Music, sound, sky, light, haze, water | one disc world's music, music zones and music changed by events, the game's stingers; four skies; the game's sound effects of any bank from events, loops started and stopped; a disc world's character lights; a disc world's haze or the file's own, changed by events; looping sounds at points; a disc world's water look on placed water; lamps lighting characters (as the game's point lights), the ground and models; haze zones; falls | how the game draws its own falls and spray (R-0354) |
| Movies | playing any of the disc's 92 movies from an event | nothing known |

Everything placed from the disc already behaves as in the game (the same records, models, animations, AI and
items); what isn't the game's is the editor itself, the user's flat worlds, the path looks, the solids' plain look,
and the quests (this build's own, from no spec: the game's quests are its level scripts). Where a piece has to work
"like the original" and this build doesn't yet know how the original does it, a question goes to specs/REQUESTS.md
first. Co-op and online (every player needs the same edits) come after.

## Kept off GitHub, then public

From 2026-12-08 the editor was kept off GitHub (the user: "If I say push exclude the editor and
everything with it"). A script, `scripts/public_tree.py`, made a copy of a commit with the editor
taken out and checked that it built. It left out the editor's own files, and in shared files the
lines marked `editor:begin`, `editor:end` and `editor:line`, with `public:` comment lines giving the
copy's own code where the editor had changed a line. Check.cmd ran its leak check. No such copy was
ever pushed.

On 2026-12-09 the user let the editor go up ("I feel like we could push the editor too honestly ...
its somewhat complete now"). It went up with its history (parts 1 to 24, commit 01c9ed7). The
script, the leak check and the markers were removed the same day. A new editor feature needs no
markers, and a push is the GitHub clone's `pull --ff-only` from this folder again.

## Unity's layout (the user's request of 2026-12-08, "make it more like Unity")

The editor's panels are laid out as Unity's editor, in its dark colours (`editor_ui.rs`, a child
module of `level_editor.rs`; the Project is `level_add.rs`). The level shows in the middle, under
a Scene tab; the game's HUD is hidden while the editor is up, as Unity's Scene view shows no game
UI. The panels are hit-tested from their laid-out boxes rather than by Bevy's buttons, so the
test cursor (NEOPETS_EDITOR_TEST) clicks them as the mouse does.

- **Toolbar** (top): Hand (Q), Move (W), Rotate (E), Scale (R); Center or Pivot (Z); Global or
  Local (X); Play (Ctrl+P) and Step; Help (F1) and Close (Insert).
- **Hierarchy** (left): the world, its placed objects that have a model, the scenery pieces
  changed or picked, the things added (named as the Project names them) and the solids. Hidden
  ones are grey. A click picks one, Ctrl+click adds or lets one go, Shift+click picks the run from
  the last one clicked, and a double click frames it (F). The search keeps the rows whose names
  hold its words; + makes a box, a ramp, an invisible wall, a save point, a door, a chest, a walking path, an event area, an event, an entry point or a new world. The wheel scrolls it, and the main pick
  is kept in view.
- **Inspector** (right): a box that shows or hides the thing (Unity's active box; a solid can't be
  hidden), its name and what it is, and the Transform: Position, Rotation and Scale, each X, Y
  and Z. Rotation X is the turn about X (the pitch) and Y about Y (the heading). Click a number
  to type it: the first key replaces it, Enter sets it, Tab sets it and goes to the next
  (Shift+Tab back), Esc leaves it, and a click anywhere else sets it. Drag an X, Y or Z label
  left or right to slide its number (one undo step for the whole drag; Shift faster, Alt finer).
  Reset puts the level's own things back where the level has them. Under it: what the thing is,
  and Drop to floor (G), Duplicate (Ctrl+D) and Delete.

  An event area has an **Event** section under the Transform, laid out as a Unity component with
  an event list:
  - **Shape:** Box or Cylinder (a click changes it).
  - **Only once a visit**, and **Only while flag** [number] **is** [set or clear]: boxes to tick.
    The number is typed like the Transform's.
  - **On walking in ()**: the list of actions ("List is empty" when there are none). Each row has
    a kind button (Text, Show, Hide, Flag, Warp; a click goes to the next kind), its values and −
    to remove it. The first value is clicked to type it: the words, or the world, thing or flag
    number. The second is a warp's entry record (typed), the shown or hidden thing's name, or a
    flag action's set or clear (a click turns it over). The words take what the keyboard types;
    Enter, Tab or a click elsewhere sets them.
  - **+** adds a text with the keys in its words. Eight rows are shown.
- **Project** (bottom): a folder tree (Assets: Characters with Enemies, NPCs and Bosses and
  others; Models with This world and All worlds; Items) and the folder's tiles, coloured by kind
  (C characters, M models, I items). A click picks a tile (the strip under them names it); a
  double click or a drag into the scene adds it. A (or a click) gives its search the keys: type
  to filter, the arrows move among the tiles, Enter adds, Esc lets the keys go.
- **Status bar** (bottom): the last message on the left; what has been changed and the level
  file on the right.
- **Help** (F1): the controls over the scene.
- **Play** (Ctrl+P, or the toolbar): the editor closes and the game runs from where it is; a note
  says so for a few seconds. Ctrl+P (or Insert) comes back with the camera where it was. The
  tools, Pivot or Center, Global or Local and the view's distance are kept between openings.
- **Step:** the game runs one tick while the editor stays up.

## Controls (like Unity's)

- **Camera, as Unity's scene view.** Hold the right mouse button to look, and fly with WASD and
  E/Q (Shift faster) while it's held (W, E and R pick the tools otherwise; a right press on a
  panel doesn't look). The middle button drags the view across (pans); Alt and the left button
  orbit about the point ahead; Alt and the right button, or the wheel, zoom toward it (the wheel
  faster the farther it is; Shift faster still). The Hand tool's left button pans. F frames the
  picked thing, and its distance becomes the point the view orbits about. The arrow keys always
  move.
- **Scene gizmo** (the scene's top right): the world's axes, X red, Y green and Z blue, the other
  way grey. A click on an arm's end turns the view to look along it (from the right, the top, the
  front and the other three), keeping the point it orbits about.
- **Picking, as Unity's.** A click picks the thing under the mouse alone; Shift or Ctrl+click
  adds it or lets it go; a click on nothing lets everything go. Dragging from a press draws a
  box: on release the level's drawn placed objects, the things added and the solids whose middles
  are inside it are picked (Shift adds to what is picked, Ctrl takes away; the scenery's pieces
  are left out, or the ground would come with everything). Picking is on the release, so a press
  that becomes a box doesn't pick first. The picked things are outlined in Unity's orange. An event
  area is picked by its green outline: a press within six pixels of one of its edges picks it,
  and a press inside it goes through to what is there (a box drag picks it too).
- **Handles.** The main thing picked gets Unity-style handles: in its middle (Center: the middle
  of its box; a scenery piece's own point is the bottom of its box, often under the ground) or on
  its own point (Pivot, Z). They're drawn over everything, about 100 pixels long whatever the
  distance. X is red, Y green, Z blue, and the handle under the mouse turns yellow. The Hand tool
  has none.
  - **Move (W):** an arrow moves along its axis; a square moves across the plane its axis stands
    out of (the squares sit on the sides facing the camera).
  - **Rotate (E):** a ring turns about its axis. The drag runs along the ring where it was
    grabbed, and the ring's radius on the screen is one radian.
  - **Scale (R):** a cube on an axis sizes along it; the middle cube sizes all three (right or up
    grows it, 180 pixels doubles it). Sizing is about the middle, along the thing's own axes.
  - **X** switches the Move and Rotate handles between the world's axes and the thing's own.
    Scale always uses its own.
  - **Ctrl** snaps: moves to 0.25, turns to 15 degrees, sizes to tenths of the size the drag
    started at. Without it, moves keep hundredths and turns tenths of a degree.
  - The others picked with it move, turn and size the same way about the same middle; added
    characters and items follow during the drag.
  - A drag keeps going over the panels, and ends wherever the button comes up.
- **Keys:** Delete hides the level's own things (or shows a hidden one again) and removes the
  things added and the solids; G drops to the floor; Ctrl+D duplicates; Ctrl+Z and Ctrl+Y undo
  and redo; H shows hidden things (outlined in red). While a number or a search is typed, the
  editor's keys and the camera's letters wait.
- Not like Unity: there's no handle for turning about the view's direction, no grid snapping of
  the place itself (Ctrl snaps the change), no parenting in the Hierarchy, no renaming of the
  level's own things (only what was added), no orthographic view (the scene gizmo's views stay in perspective), and the 3D view still fills
  the window behind the panels (the camera isn't narrowed to the Scene area).

## How it hooks into the game

- **Placed objects.** `Play::object_matrix` composes the editor's change over the disc's
  placement: the new place times the inverse of the rest matrix, times the motion. So an
  animated object keeps its motion around its new place, and its panels and header solids
  follow it. A hidden object returns no matrix, so it's neither drawn nor solid.
- **Scenery.** The level's static scene is one model, drawn merged into batches, so its pieces
  aren't entities. A piece is a connected run of one part's triangles (they share a corner
  position). The disc's model is kept (`SceneStore`), and the drawn one is made from it with the
  edits:
  - a hidden piece's triangles are taken out of its part;
  - a moved piece's triangles are taken out, and added again as a new part after the disc's,
    with their corners moved.

  The world counts each change to its scenery edits, and `sync_worlds` makes the scene again and
  spawns it in the same frame (30 to 60 ms in the worlds tried). While a piece is dragged this
  happens five times a second; its outline follows the mouse.
- **Solids.** A level's solids become push boxes, added after the world's own boxes whenever the
  collision mask filters them (`World::set_collis_mask`). This covers:
  - the hero's pushes, and standing on tops;
  - the camera's sight line and eye push;
  - the debug lines.

  `World::probe` also returns the highest solid top at or under its ceiling, so the hero's
  ground and the camera's ground clearance see them.
- **Added things.** The world keeps its added things (`World::added`), and `Play::sync_added`
  brings them in, moves them and takes them out whenever the edits change, and on every tick:
  - a model is drawn by `added_view` (its parts read from its own world's pack and built as the
    worlds build their blocks), at its place's matrix;
  - a character's region is loaded as the developer spawner's are (slot 249), and the record
    bound at its place without its home world (no entity number, patrol, alarm group or drop);
  - an item is put in the world's item pool as a placed pickup.

  A moved character or item is moved in place (the region isn't read again), so a drag is
  smooth. A character made while the game is paused is skinned on its next frame, and again
  when it moves, so the editor shows it.
- **Events** (`Play::events_step`): tested once per tick against player 1's feet
  (`level_edit::EventRun`), after the level's own triggers, and not while a world loads or the
  hero is down. Their actions wait in a queue, and an open text box holds the rest until it
  closes. A warp sets `Play::edit_warp`, which main.rs's step carries out: `arrive_entry` in the
  same world, or the developer menu's warp and then `arrive_entry`.
- **Characters and solids:** `Play::user_solid_push_characters` runs each tick after the
  breakable posts' push (`level_edit::push_out_sideways`, a body 1 unit round and 3.5 high).
- **Quests and worlds** (`play/quests.rs`): `events_step` takes the tick's happenings (talks from
  `edit_talk_step`, which comes before the game's own talk in the Square chooser; pickups and
  defeats from `sync_added`, when an added thing goes) and `EventRun::step`; `event_action` runs
  the queue. `Play::progress` (`level_edit::Progress`) holds the values, quests, the `once ever`
  events and the user's world the game was saved in. main.rs: `load_game_from` reads it
  (`progress_for`) and goes back to that world (`return_to_user_world`), `warp` keeps it, the save
  menu's Rebuild writes it (`keep_progress`), and step_sim carries out warp and go events and the
  developer menu's warp to a user's world (`enter_user_world`). The flat world is `enter_flat`;
  `sync_worlds` draws `WorldPart::UserFloor` (`quest_view::spawn_floor`) and the chosen sky;
  `quest_view::show_quests` draws the list and the note.
- **Paths and walkers:** `World::user_paths` (from `apply_edits`); `level_editor::sync_paths` builds each path's strip
  (`path_mesh`, five corners across every half unit of `Path::curve`, each on `World::probe_level`) with
  `quest_view::path_material`. `Play::path_walk_step` (play/quests.rs, after the solids' push each tick) drives the
  walkers that aren't enemies by script walks to the samples of `level_edit::PathWalker`, taking the next before
  arrival; `added_loaded` gives an enemy state 6 and a `Patrol` of the samples (`quests::patrol_on`), and
  `path_walk_step` keeps `Play::enemy_paths` in step with the file. Defeats: `sync_added` tells one when the enemy
  is down (`Play::added_down`), else when it leaves the play. `enter_flat` sets a user's world's
  music (`World::music`, selector 0), and `Editor::apply` keeps it in step while editing.

- **Breakables, hills and water** (`play/quests.rs`, `added_view`, `quest_view`): `apply_edits` fills
  `World::user_breaks`, `user_hills` (bumping `land_gen` when they change) and `user_waters`, and appends each deep
  water's back point to `World::entries` (after the world's own). `added_view::sync_user_breakables` reads each disc
  breakable (`neopets_data::world::breakables`, its model by `build_tree`) into `Play::break_sources` and draws it;
  `Play::user_break_step` (each tick, in `events_step`) appends copies to `World::breakables` with the matrix of
  `break_matrix` (the user's place times the disc one's scale), the volume moved with it, script, drop and spawn
  key cleared and number 0xFFFF; `break_one_with` calls `user_break_broken` (the reward, "Once"). The pieces are
  read from the disc world through `World::debris_source` and `debris_packs` (`debris_view`). `World::probe` asks
  `probe_land` (the hills' `land_height` and `land_normal` in a user's world) before the solids, then deep water
  (kind 2, surface 8, respawn the back point's entry); the hero's step adds `wade_over` to the deep overlay test.
  `quest_view::sync_land` builds the floor with holes and the land over the hills; `sync_water` the sheets.

- **Text, cameras and movies** (`play/quests.rs`, `added_view`): `apply_edits` fills `World::user_cameras` and
  `line_packs` (the other worlds the events' Line actions name). `added_view::sync_line_sources` reads those worlds'
  line tables (`neopets_data::dialogue::LineTable`) into `Play::line_sources`; a Line waits up to 5 seconds for its
  world. `event_action`'s Line opens the record with `Play::open_line_record` (the game's speaker rules, shared
  with `open_line`). Camera and Glide build a `neopets_sim::scene::Track` (`camera_key`: the place's axes as the
  key's rows; `glide_keys`: 15 keys a second from the current `Play::camera` view, read back as a place by
  `view_place`, to the camera, turn, pitch and roll blended apart and eased) and `user_shot_play` puts it after the world's own
  tracks (`World::user_track`) and starts `Play::cut` on it (end mode 1, `held`, `hud_reset`); look sets
  `cut_target` to the hero. `events_step` ends the shot (`end_user_shot`) when the actions are done, or forgets it
  when the level's own script has cut elsewhere. Movie pushes onto `GameState::movie_queue` and `movies`.

## Known limits

- **Cutscene walks are the game's script walks.** A walk goes straight for its point (no route around walls), a
  `wait` gives up after 20 s, and a character an event moved stays held where it was sent until the world is left.
  An `anim` picks a character's animation by its number or by a name an `animname` line gives it: the disc's
  numbers have no names of their own (`anims` lists them; the Inspector's Try box plays one).
- **The Timeline estimates two lengths.** A text box is given 2 seconds (the game waits for the player) and a walk 2
  seconds (the game walks until it gets there), so keys after a box or a walk that waits may start later in the
  game than on the Timeline. The preview walks a character in a straight line at an even pace, doesn't move the
  hero or models, doesn't shake the view, and shows a shot through the editor's own lens (not the camera's field of
  view).
- **Moving models don't carry the hero sideways.** A rising floor lifts him, but one sliding along leaves him where
  he stands. A move lasts for the visit; the file keeps the model where it was put.
- **Sounds have no names.** An event plays the main bank's 192 effects by number; a point's looping sound is a cue
  of the bank the world's music brings, so a world has only its music's looping sounds, and some catalogue cues are
  empty there and never start (R-0337). They play in the Ambience group: with Ambience at Off in the Sound settings
  nothing placed is heard. A hidden test window has its sound off, so a script there can't hear one start.
- **A ride faces the way the path goes** (or the hero); it can't yet look at a point of its own or change speed along
  the way.
- **Lights only light characters.** `light PACK` gives the characters a disc world's light sets; the ground and the
  models keep the colours they were made with.

- **Sealed chests leave out their world's parts.** The disc chest's cameras, its world display mask steps (kept as
  waits) and object 2's loop aren't used, the chest body's own hook (Tor's recoil on hitting the body) isn't there,
  prompts 29 and 30 aren't put away after a Square press, and the seal's place ignores a chest's `size`.
- **`talk town` takes the character's talk while its event can run.** Give it `once` or a test, or the character's
  own lines never come back. Townsfolk walk about (SPEC-0056), so a picture or script that needs one beside the hero
  is best done with one that stands still (the `townsfolk` command shows who moves).

- **Scripts are timed, not watched.** A script's commands run a moment apart (a world's load is waited for); one that
  depends on the game (a text box being up, the hero having arrived) needs a `wait` long enough. The left stick walks
  the way the camera looks, so a walk to a spot is a guess to check with a picture.
- **The file read again while the editor is open** drops lines it can't read (the note says how many); the next
  change made in the editor writes the file without them. Check a file before the editor is open on it.
- **Items in the user's worlds.** An item whose model is its own world's (most story items) isn't seen in the user's
  worlds; the catalogue marks the ones seen everywhere and the checker warns.
- **Floors and walls that move with an object.** A placed object's floors and walls inside the
  level's ground grid follow it only within the grid cells that list them. Moved far, the
  object keeps its look but loses that floor. The editor doesn't warn about this yet.
- **Scenery has no collision of its own.** The level's floors and walls are a separate grid, so a
  moved or hidden scenery piece leaves them where the disc has them. A hidden fence still stops
  the hero, and a moved rock can be walked through. Solids can stand in for them.
- **Pieces follow the mesh, not the object.** A tree, a house or a fence is often several pieces
  (one per texture, and each loose card), so Shift+click is how to move one whole thing.
- **Objects that aren't drawn.** Many placed objects aren't drawn until the level's script turns
  them on (SPEC-0028 Draw gate). The editor can only pick what is drawn.
- **Ramps.** A ramp steeper than about 25.8 degrees can't be walked up; its top is a wall.
- **Enemies and townsfolk.** They walk on the level's navigation mesh. The user's solids push
  them out sideways, but they don't find a way round one, and can't stand on one.
- **Events are set off by player 1 only**, by the hero's feet and his Square.
- **Only added characters can be talked to by an event**; the level's own townsfolk keep their own
  talks.
- **A shot holds the hero** until its event's actions are done; an event whose last action is a Wait keeps it up
  for that wait. A Glide is the editor's own move (eased, its turn and pitch blended apart so the view never
  leans; the game's tracks are keyed by hand); a camera can't yet follow a path or a character other than the hero.
- **Hills are for the user's worlds.** A disc world's ground is its own grid: a hill placed there is kept in the
  file but not made (the editor says so).
- **Values and quests belong to the save.** A new game starts with none; a save made before this
  part has none.
- **The user's worlds' ground** is their floor, raised and lowered by their hills and sculpted terrain, with solids
  and added models for the rest. Their music is a disc world's.
- **Sculpted ground is one height over each place**: no overhangs or caves (rock pieces make those); its steep
  sides stretch the floor's picture; the ground's mesh is drawn on the terrain's points (hills between them are
  cut short as they were). Walkers other than the hero (townsfolk, enemies) aren't held off steep ground. A
  terrain made only of 1-unit points over a large area makes a large land file (about 3.2 KB a 40-unit square).
- **Paths are looks.** A path has no floor or wall of its own and isn't a navigation mesh: the hero walks over it as
  over the ground. It lies on the level's floor, not on the user's solids (a box on a path stands on it). A very
  sharp bend folds its inner side.
- **Walkers go straight between the curve's samples** (2 units apart) and don't steer round things; a solid in the
  way pushes them aside. In a level of the disc a townsfolk's walk keeps to the level's navigation mesh, so a path
  off it isn't followed. An enemy given a path or losing one is brought in again where it was placed.
- **Test windows:** a hidden window counts as in the background, which mutes the controller and
  keyboard for the hero; tests pass NEOPETS_BACKGROUND_INPUT=1 and press Square with
  NEOPETS_DEV_KEYS.
- **A warp to another world isn't the game's own travel.** It makes the game again there, as the
  developer menu's warp does: no door, no fade, and the worlds paired with it aren't loaded the
  way a door loads them. It is meant for the user's own levels and tests.
- **Shown and hidden things, and "once", last for the visit.** Entering the world again starts
  from the file. A flag keeps something for good (flags 0 to 742 are saved).
- **Most added models are looks only.** Only the ones the catalogue marks `solid` have walls and floors (their
  own placed object's), and only at their own size; for the others, or a resized one, a solid can stand in. Much
  of a disc world's scenery is part of its one big ground model rather than a placed object, so many walls and
  floors can't be brought over this way. Some draw darker than in their own level (their light is the world's
  they're put in).
- **Added characters and items come back each visit.** A character killed or an item picked up
  is there again the next time the world loads, as the file still has it.
- **Added characters stand still in the editor.** They show in their rest pose until the game
  runs (a character's pose comes from its animation's next tick). Some wait hidden until the
  hero comes near (the Flower Monsters), as in their own levels.
- **A model's place can read far off.** Many objects' own centre is far from their mesh, so the
  At numbers of an added model can be large; the handles are on its box's middle.
