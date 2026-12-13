# The level editor roadmap

The user's request of 2026-12-09: "Can we make a super long plan for the editor i want a lot of features in it and
ai want to be able to recreate most of the game within the editor if I wanted to." They chose all four areas
(gameplay systems, world building, story tools, the editor's own workflow), and to have the main session build the
parts one after another rather than helper agents ("just you do it yourself"), without stopping between parts.

This is the checklist. Each part becomes the next numbered part of docs/LEVEL-EDITOR.md when it lands, with its
STATUS entry; its status line here says when, and what of it waits on an answer (specs/REQUESTS.md).

## How each part is built

1. Read the spec sections it rests on. Where a piece copies a game system it runs that system's own sim code and
   rules; where the specs don't say how the original does something, a question goes to specs/REQUESTS.md, the rest
   of the part is built, and what waits is marked. The editor's own features are labelled this build's own.
2. The format (`neopets-sim/src/level_edit.rs`), the editor (`level_editor.rs`, `editor_ui.rs`, `level_add.rs`), the
   game (`play/quests.rs`, the view files), the tools (`level_tools.rs`), docs/LEVEL-AI.md.
3. Unit tests (round trip, checker, the guide test), `--level-check`, hidden-window pictures looked at, a named check
   in scripts/scenarios.py, Check.cmd.
4. Docs (STATUS, LEVEL-EDITOR, this file), then a commit. Nothing is pushed unless the user asks.

ISO-only as everywhere: textures, models, effects, sounds and foliage are read from the disc at run time; only what
the user makes (heightmaps, prefabs, dialogue, levels) is saved, under private/.

## The parts, in order

Each part says what it adds, what it rests on, and how it's checked. "Build's own" means it isn't in the original game. "The user's worlds" are the editor's own worlds (91000 to 91999).

### 26. Worlds built on the game's land, and bringing a disc world's things in (world building)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 26). The import brings the characters and items; the land's save
points and breakables come with the land; its chests and doors wait (doors with part 51's ways between worlds).

- **The land.** A new world line, `base PACK`: the user's world uses a disc world's land:
  - its ground, scenery, floors and walls, and navigation mesh;
  - its foliage, lights, sky and music.
  It doesn't bring any of its characters, scripts, items or doors. This gives the user the game's real terrain to build on, and walkers route on its mesh.
- **The things.** `--level-import PACK`, and Import in the editor: the world's characters, items, chests, breakables, doors and save points are written into the user's world as editable pieces.
- **Rests on:** SPEC-0006, SPEC-0018 and SPEC-0028, using how the game already loads a world.
- **Cleanup:** the lists every new piece and action bumps become growable: `PIECE_WORDS` and `DoKind::ALL` slices, the guide test counting its examples, and one `CREATE_MENU` table for the + menu, its close check and its hover check.
- **Checked by:** a picture of Meridell's land as a user world with its villagers imported; the hero walks it; a walker routes round a house.

### 27. Dialogue trees (story)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 27: `talk` and `node` lines, the game's question with the user's labels, a list of three or four, the Inspector's Talk section). Not verified: the emotes seen playing, `once` on a talk, `talk town`.

- **The piece.** A `talk` piece owned by a character: nodes of lines in the user's own words, each with a speaker.
- **Choices:** Yes/No uses the game's own prompt (SPEC-0022 G7); 3 or 4 choices are this build's own.
- **What a choice does:** it branches, and it can set flags, values and quests or give items and money. It can also play the line's emote or voice clip (SPEC-0022, tables 7 and 8).
- **The character's own talk:** the tree replaces what the character normally says.
- **Editing:** a node panel in the Inspector.
- **Checked by:** a script that talks, picks each choice, and checks the flag, value or item each one gives.

### 28. Enemy encounters (gameplay)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 28: `spawner` with waves, the FIGHT words on spawners and added characters, `cleared`, `alive`, `hp`, `spawn`, the kill memory). Not verified: the alarm group in play, the kill memory through a real save, the game's limit on active enemies with many spawned.

- **Spawners and waves:** a `spawner` piece with counts, delay, an area and a most-alive-at-once (SPEC-0029 B14/B31, summon by key, SetMaxActiveAI).
- **Per enemy:**
  - drops (an item or money table);
  - an alarm group;
  - "stays dead" kill memory, kept in the save's progress.
- **New tests:** living count, an enemy's HP.
- **New trigger:** a wave is cleared.
- **Checked by:** a trace that clears three waves, gets the drops, leaves and comes back, and the dead stay dead.

### 29. Snapping, grids and transform tools (workflow)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 29). Drop to the ground was there already (G).

- **Grid and snapping:**
  - a visible grid the user can set the size of;
  - angle snapping;
  - drop to the ground.
- **Arranging:**
  - align and spread out the selection;
  - duplicate along a line or into an array;
  - 90-degree turn keys.
- **Measuring:** a measuring tool.
- **Multi-select in the Inspector:** edit the fields the selected pieces share.
- **Checked by:** pictures with the grid shown, and script moves that land on the grid.

### 30. Shops (gameplay)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 30). Items for sale carry their price and stock; the `shop` box
gives the multiplier and the keeper.

- **The piece.** A `shop` piece: item placements with prices and stock, using the game's Buy prompt and rules (SPEC-0050, shop.rs).
- **Options:** a price multiplier, and a shopkeeper character linked to it.
- **New trigger:** something is bought.
- **Checked by:** a trace that buys with and without enough Neopoints; the coins and items change.

### 31. Cutscene timeline (story)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 31). The Timeline tab (keys in time, scrubbing, Play, keys
dragged, a preview of the shot, the characters, the fade, the bars and the words); `fade`, `letterbox`, `shake`,
`track`, `look ID` and `animname`. Not verified: a key dragged with the real mouse, Play in real time.

- **The panel.** A timeline with one track each for actors, the camera, sound, effects and text. Keys on each track, scrubbing, and a preview in the editor. It saves as an event's action list, so the game runs it as now.
- **New in a cutscene:**
  - letterbox and screen fades;
  - camera shake;
  - cameras that look at an object or character;
  - hand-keyed camera tracks;
  - animations under names the user gives them, with a preview of each.
- **Rests on:** SPEC-0052, SPEC-0027 and SPEC-0030.
- **Checked by:** pictures at set moments of a three-actor scene.

### 32. Terrain sculpting (world building)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 32). `terrain CELL` and the `PACK.land` file; Raise, Lower,
Smooth, Flatten and Noise brushes (the Inspector's Terrain section, T); the hero held at slopes over about 35 degrees.
Not verified: sculpting by hand with the real mouse.

- **The user's worlds get real terrain.** A heightmap over the world, with brushes: raise, lower, smooth, flatten and noise. It's saved beside the level file.
- **The game walks it:** the hero and the ground probe use it, and hills and water sit on it.
- **Checked by:** pictures of a sculpted valley; the hero walks up and down it, and can't climb a slope that's too steep.

### 33. Prefabs and the clipboard (workflow)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 33). Ctrl+C, Ctrl+X and Ctrl+V through a clipboard file; prefabs
in the levels folder's prefabs folder, placed from the Project panel; Export world and the World files folder
(`--level-export`, `--level-import FILE.world`). The prefabs live in the levels folder (private/levels/prefabs), not
private/prefabs, so a test folder keeps its own. Not verified: the keys and buttons pressed by hand.

- **Prefabs:** save the selection as a prefab, kept in private/prefabs. A Prefabs folder in the Project panel lets the user places one.
- **The clipboard:** copy and paste between worlds, as level text.
- **Whole worlds:** export and import a world file.
- **Checked by:** a script that saves, places and pastes into a second world, and compares the files.

### 34. Hazards and the hero (gameplay)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 34). The `hazard` piece (hurt, knock, status, kill, kill and
move, deadly ground with its respawn, drop into a long fall, wait or once, cycle, swing with a carried model, off);
the actions `hurt`, `heal N`, `status`, `kill`, `control`, `checkpoint`, `drop`, `hazard`; the `died` and `died
spare` triggers. Not verified: control off with a real pad, the swing's look with a real model played by hand.

- **Hazard zones:**
  - damage zones;
  - poison and fire status zones;
  - kill volumes;
  - long falls;
  - timed vents and swinging hazards.
  All from SPEC-0057's patterns and status.rs.
- **New actions:** damage, heal, knockback, lock and unlock control, and a checkpoint (SetHeroStartPos).
- **New trigger:** the hero died.
- **Checked by:** traces of each zone's damage and status, and a respawn at the checkpoint.

### 35. Script logic (story)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 35: `if`/`else`/`end`, `repeat`, `meanwhile` lanes, the tests `hp hero`, `near`, `hero`, `chance`, `time`, `movie`, `{money}` and the game's other numbers in text, the triggers `leave`, `enters`, `hit`; alive and an enemy's HP were part 28's). Not verified: a shot or Mote power on a hit area, `enters` on a chasing enemy.

- **In events:**
  - else branches;
  - repeat loops;
  - parallel sequences.
- **New tests:** alive, HP, position, which hero, random, the time, and a movie played.
- **Text:** values inside text ("You have {coins}").
- **New triggers:** leaving an area, a character in an area, a shot or hit on an area.
- **Checked by:** unit tests of the event runner, and a trace of each.

### 36. Foliage painting (world building)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 36: the `plants` piece of any disc world's foliage keys, spots and a fill; the plant brush B with size, density, spacing and scales, Shift to take away; the Project panel's Plants folder; `--level-catalog foliage`; the racetrack's pines made by the same code). Not verified: painting by hand with the mouse, the reeds' bend in play, plants on a sculpted slope.

- **The tool.** Paint any disc world's foliage (SPEC-0060 keys and families) with a brush the user sets: density, size range and spacing. Trunks are solid as SPEC-0018 says.
- **Reuse:** the racetrack's pine code becomes this tool.
- **Checked by:** pictures of a painted wood; the hero is stopped by the trunks.

### 37. Play-testing and the debug panel (workflow)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 37: Play here and Play from this point; the test panel's live watch of values, quests, timers, counters, spawners and the story flags changed, its event list with Fire, its log of events, actions and ifs, God, Fly, Reset level and Editor; ` frees the mouse for it; the script words). Not verified: the panel clicked by hand in a shown window, fly with a pad by hand, Reset level in a disc world.

- **Starting a test:** play from where the camera is, or from a point.
- **While playing:** fly mode, and god mode toggles.
- **A debug panel:**
  - watch flags, values, quests and counters live;
  - an event log;
  - fire an event by hand;
  - reset the world's state.
- **Checked by:** pictures of the panel during a play-test.

### 38. Placed effects (world building)
Status: built 2026-12-09 (docs/LEVEL-EDITOR.md part 38: the `effect` piece of any of the game's 666 effects, running or `once`, `off`, scaled and turned; `effect ID start|stop` and `move`; the effects playing in the editor's view; the Project panel's Effects folder with a picture of each; `--level-catalog effect`). Not verified: a turned effect in play, the near and far emitters and the cull with the camera's distance, the folder's tiles dragged by hand.

- **The piece.** An `effect` piece: any of the disc's effects (fire, smoke, sparkles, splashes), looping or once.
- **New actions:** start, stop and move an effect.
- **Browsing:** a catalogue with pictures of each effect.
- **Rests on:** SPEC-0034 and SPEC-0028 §9 (type 39).
- **Checked by:** pictures of each kind; a trace of start and stop.

### 39. Minigames kit (gameplay)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 39: the `wheel` piece of the game's three wheels, `trial` with the HUD clock, `find`, `targets`, `delivery`; `won`, `lost`, `clock`, `score`, `game ID start|stop`, `{clock}`; arena waves as part 28's spawner with `clock`). Not verified: a wheel loss through `lost`, the clock's time-outs, `game` actions. Not built: the Whinny race as a piece.

- **The prize wheel** piece (wheel.rs, SPEC-0059 §2).
- **Time trials:** start and finish gates with the game's countdown HUD (SPEC-0023 §31).
- **Find games:** hidden items, counted.
- **Delivery tasks.**
- **Target practice:** targets that count hits.
- **Arena waves,** using part 28.
- **The Whinny race,** as a piece.
- **Checked by:** a trace of each, from start to prize.

### 40. Ground textures (world building)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 40: `layer N LOOK` and the texture brush L painting the six looks or any disc world's ground texture onto the terrain with soft edges; `paint ... texture PACK G [repeat S] [soft E]`; the Project panel's Ground textures folder; `--level-catalog texture`). Not verified: painting by hand with the mouse, layers on hills, painted ground under a Light. Not built: textures on rock and on disc worlds' own ground.

- **The tool.** Paint any texture from any disc world's ground onto the user's terrain and paint, with soft edges between layers.
- **Browsing:** a texture catalogue (`--level-catalog texture`).
- **Checked by:** pictures of blended edges.

### 41. Music and sound (story)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 41: `musiczone`; `music KEY|off|back`, `sting N`, `sound ... [bank B] [loop|stop]`; points' and falls' `bank B`; the Project panel's Sounds folder with the user's names in sounds.txt and a preview; `--level-catalog bank`; `NEOPETS_TRACE_MUSIC`). Not verified: anything by ear (the user listens by hand), an off zone's fade length, other banks with every creature slot taken.

- **New actions:** change the music, and play the game's stings.
- **Music zones.**
- **Looping sounds:** start and stop them from events.
- **The sound list:** the user's own names for sounds, and play one in the editor to hear it.
- **More banks:** sounds from banks other than the main one.
- **Rests on:** SPEC-0009 and SPEC-0031.
- **Checked by:** traces of the music changing and sounds starting and stopping; the user listens once by hand.

### 42. Navigation mesh for the user's worlds (world building)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 42: the user's flat world's walking meshes made from its floor, hills, sculpted ground, rocks, solids and ramps whenever they change, walked by the game's navigation step; the Scene bar's Nav; `--level-check` of walks with no way; the `nav` script words). Not verified: worlds on a disc world's land (they keep its meshes), added models' walls, flyers' meshes, enemies traced on a user's mesh.

- **The mesh.** The user's flat or sculpted world gets a navigation mesh, built when the user saves from:
  - its floor and terrain;
  - the user's solids and steps.
- **What it gives:** townsfolk and enemies route round walls and stand on solids. They also walk over rock and cut floors.
- **Checked by:** a trace of a walker routing through a maze of solids.

### 43. Hierarchy groups and layers (workflow)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 43: `group` and `editor` lines; the Hierarchy's tree with eye, lock and fold, rows dragged into groups, renames in place, Ctrl+G, a search by words; the Scene bar's Layers menu). Not verified: by hand with the mouse. Copies, prefabs and paste don't carry groups.

- **Groups:** folders of pieces, renamed in place, dragged into groups.
- **Per item:** lock and hide.
- **Layers:** show or hide every piece of a kind.
- **Search:** filter the Hierarchy.
- **Format:** this adds `group` lines to the level format.
- **Checked by:** pictures, and a round trip of the format.

### 44. Asset browser, second round (workflow)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 44: All folders, Solid and World on the Project bar; the Recent folder kept in the editor's settings; a bigger turning preview on a tile rested on; a see-through ghost while dragging and stamping; Stamp; the folder tree scrolls). Not verified: by hand with the mouse, the preview and ghost of characters, items, effects and textures.

- **Finding things:**
  - search across every folder;
  - filters (solid only, by world);
  - a recent list.
- **Seeing them:**
  - a bigger turning preview when the pointer is over a tile;
  - a see-through ghost of the thing while it is dragged in.
- **Placing many:** a stamp mode that keeps placing the same thing.
- **Checked by:** pictures.

### 45. Moving and animated objects (world building)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 45: the `mover` piece sliding, turning or swinging its things, the hero carried on moving things, `mover ID start|stop|back`, `animate` playing disc objects' own clips, `clip S` in the model catalogue). Not verified: `animate object` on a disc world, the hero's drift on a rising clip platform.

- **Disc objects' own animations:** play, loop and set time (SPEC-0028 §7.1, PlayAnim/LoopAnim).
- **Moving models carry the hero,** sideways too (ride.rs).
- **Moving pieces:** elevators, rotating or swinging platforms, and doors that open on a trigger.
- **Checked by:** a trace of the hero riding a sliding platform.

### 46. Climbing (world building)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 46: `ladder`, `climbwall` (and `ceiling`), `ledge`, `grabline` and `anchor` pieces given to the game's own climbing as the disc worlds' records). Not verified: climbing down, wall corners in play, zip lines, disc worlds. Open: letting go of a ceiling.

- **The pieces:** ladders, climb panels, ledges, grab lines and Rope Gun anchors, on the game's own code (SPEC-0033 §9, §13, §22; ladder.rs, climb.rs, ledge.rs, grab.rs, rope.rs).
- **Checked by:** a trace of a climb up, a shimmy, and a rope swing across.

### 47. Hero, party and Motes (gameplay)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 47: `switch`, `swap`, `equip` and `charge` actions, the `used` trigger, the `mote` test, element gates on breakables). Not verified: Roberta's shot and Mote powers at a gate, the sounds. Not built: barriers a Mote opens (events with `mote` do it).

- **New test:** which hero is active.
- **New actions:**
  - switch hero, and set the swap mode (SPEC-0053);
  - equip an item;
  - set a status;
  - charge a Mote.
- **New triggers:** an item is used.
- **Element gates:** barriers that need a Mote's element.
- **Checked by:** traces of each.

### 48. Items and treasure (gameplay)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 48: `dig` sites dug by the game's rules, Treasure Maps, the `dug` trigger, `dig` test and `map` action, the game's vetoes for placed items, pickups kept gone in the saved game, clover beds everywhere, item models from their home world). Not verified: by hand, a save and load, land worlds. Not built: the clover rustle, map page and journal rows for a user's maps.

- **Buried treasure:** treasure maps and dig sites (SPEC-0051 §10).
- **Placements:** clover patches, coin bushes and stat-up placements.
- **Item models everywhere:** an item's model is loaded from its own world, so story items show in the user's worlds.
- **Pickups that stay picked up,** kept in the save's progress.
- **Checked by:** a trace of a dig and pickups across visits.

### 49. Quests and the journal (story)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 49: `quest` and `step` lines with markers and rewards, the `step` action and test, the user's quests in the journal and their markers on the map page, the Flags tab with notes). Not verified: the Inspector's rows by hand, quests across worlds, a real save slot. Markers in flat user worlds wait for part 51's map areas.

- **Quest steps:** objectives with markers.
- **The journal:** the user's own text in it.
- **Map markers** for quests.
- **Rewards.**
- **A flag browser** with the user's notes on each flag.
- **Checked by:** pictures of the journal and map; a trace of a three-step quest.

### 50. HUD, signs and books (story)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 50: `book` stations and `sign` pieces, the `press` trigger, the `bar`, `message` and `prompt` actions and the clock's colour; questions on the prompt icons' order and the screen message's place are in STATUS).

- **On screen:**
  - the countdown timer;
  - button prompts;
  - a boss HP bar for fights in the user's worlds;
  - screen messages.
- **Book stations** (SPEC-0035 §6.1).
- **Signs with the user's own text** (the sign mod, as a piece).
- **Checked by:** pictures.

### 51. Campaign and the world map (story)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 51: `campaign.txt`, the title's campaign line, walk-in area exits, `exit` and `credits`, map pictures and `mapicon`s on a user's map page; part 49's quest markers aren't on a user's map yet).

- **A campaign:** a set of the user's worlds, with the new game starting in one of them.
- **Its start:** start items and act setup.
- **Its end:** a credits roll.
- **The user's worlds on the map page** (SPEC-0051): an area picture made from a top-down shot of the user's world, icons, and the hero's marker.
- **Links between worlds:** area exits with the game's fades.
- **Checked by:** a new game from the title starting in the user's world.

### 52. Skies, lights and water, second round (world building)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 52: `sky PACK`, `sun` and `ambient`, light zones, flowing water; the sun's shading of ground and models is this build's own).

- **Skies:** any disc world's sky.
- **Lights:**
  - the sun's direction and the ambient light;
  - lights on the ground and models, not only on characters (a known limit today);
  - light sets per zone.
- **Water:** looks that flow.
- **Checked by:** pictures.

### 53. Puzzles (gameplay)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 53: push blocks, pressure plates, hit switches, turning statues, gates and reaction objects, the `switched` trigger, three tests and five actions; not built: the proximity fuse and a disc block mesh as a block's look).

- **Movable blocks** (block.rs, SPEC-0048).
- **Switches:** hit switches and pressure plates.
- **Reaction objects and fuses.**
- **Statues that turn.**
- **Gates** that switches open.
- **Waiting on:** the game's block puzzles still wait on R-0063, so blocks may land partly. What's waiting gets marked.
- **Checked by:** traces.

### 54. Petpets (gameplay)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 54: wild petpets fed and joining by the game's rule and coming back once the hero's is gone, the `petpet` trigger and test, and the Petpet shrine's Mortog yard as a minigame; asked: R-0358).

- **Wild petpets:** placed, and fed by the game's rule.
- **New test:** which petpet the hero has.
- **Shrines** (SPEC-0047).
- **Checked by:** a trace.

### 55. Bosses, second round (gameplay)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 55: the ten fights each lost and won from a user's world, and the Darkest Faerie, Queen Fyora's chamber, the five arena rounds and the Cloud Beast, who is fought in the user's own world; asked: R-0359).

- **Test all ten fights.**
- **New fights:** the Cloud Beast, the Darkest Faerie, Fyora's duel and the arena fighters (SPEC-0010, SPEC-0054, SPEC-0063).
- **A boss in the user's own world,** where its rules allow.
- **Checked by:** traces of each fight's win and loss.

### 56. Building kits (world building)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 56: each disc world's walls, floors, roofs, fences and stairs found by their shapes, solid by their box, snapping corner to corner; asked: R-0360).

- **The kits:** the disc's walls, roofs, fences, stairs and floors, gathered into kits with snap points, so houses and rooms click together. They're solid by their box.
- **Checked by:** pictures of a house built from a kit; the hero walks inside.

### 57. Co-op and online with edits (workflow)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 57: the host's level files go to joiners and are the ones played, events count every player's walk, talk and hits and run once on the host, and the test `players`; not built: player 2 opening chests, hazards on players 2 to 4, minigame panels on a joiner).

- **The same edits for everyone:** the host's level files go to joiners.
- **Events for any player,** not only player 1.
- **Rests on:** docs/MULTIPLAYER.md.
- **Checked by:** a two-window test.

### 58. Rebuild a world: the check (all)
Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 58: Meridell Village rebuilt on its land with the editor's files alone, played through in scripts/scenarios.py "rebuild a world"; fixed on the way: the editor opening on a world built on a disc world's land, a spawner's enemies off the walking mesh, `--level-check` of a `base` world's walks and spawners against the land's meshes, and its warning of a quest moved on by each wave; what it couldn't do is the next roadmap below).

- **The test:** I rebuild one small part of the game end to end, using only the editor: land, townsfolk, a shop, a quest, a cutscene and a fight.
- **The result:** I list what's still missing, and that list becomes the next roadmap.

## What part 58 found: the next roadmap (proposed 2026-12-10, approved 2026-12-10)

Part 58 rebuilt a small piece of the game with only the editor's files and tools: Meridell Village (world 1023) as a
user's world on its land, its townsfolk brought in, a stall, a quest of three steps, a conversation with a choice, an
arrival cutscene and a fight of two bandit waves (scripts/scenarios.py "rebuild a world"). It all plays through. It
found and fixed four things (docs/LEVEL-EDITOR.md part 58): the editor showed play instead of opening on a world built
on a disc world's land; a spawner's enemies came off the land's walking mesh and stood still (the first bandits came
in the village's river, where the hero drowned even in god mode, and the level's events waited while he was down);
`--level-check` didn't check a `base` world against its land's meshes; and `cleared ID` without a wave moved the
quest on after the first of two waves. What it couldn't do, or did only by hand, is below: each a part to build. The
user approved parts 59 to 63 on 2026-12-10 ("Approve 59 to 63, keep going").

59. **Doors and entries brought in (world building).** `--level-import` brings a world's characters and loose items,
    but not its doors, chests or the entries other worlds arrive at (part 26 planned them). A rebuilt village has no
    way into its houses and shops or out to the next area, and the author can't find a disc world's doors and entry
    numbers to write `door ... warp PACK ENTRY` by hand. Bring the doors and chests in as pieces, and add
    `--level-catalog door PACK` and `entry PACK`.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 59: `door ID land N` and `landdoor N` take the land's own
    door by the game's rule and flags, the import brings the doors and the arrival entries as named points, the
    catalogue lists each world's doors with where they lead and its entry records; chests already come with the land;
    leaving an interior brings the hero back out at the land's door he went in by, in the user's world).
60. **Shops brought in (gameplay).** The import leaves out items for sale, so a disc shop's land (the Meridell
    village interiors, packs 855 to 859 and 984) comes empty. Bring a shop's stock in as `price`d items inside a
    `shop` piece, with its keeper, so its stock and prices are the game's (SPEC-0050 section 10).
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 60: the import brings the items the game has put out for sale
    at the prices it asks, a shop piece round each group of them, kept by the nearest character brought in; what the
    game doesn't put out at the import isn't brought, and a raised price comes as it stands).
61. **Enemies on a disc world's land, second round (gameplay).** Part 58 brings a spawner's enemies where the land's
    walking mesh reaches in its box. But a disc world's meshes are its walkers' roads and paths, not all its floor:
    on open ground off them enemies still stand where they come, and a box over a house can bring one inside its
    walls. Place them only on open ground the hero can reach (the land's floors and walls too), and give them a way
    to come at the hero off the mesh. The play-test's God on keeps the hero's health full but doesn't keep him out
    of deadly water; it could.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 61: spawn places ranked, open ground in the hero's sight
    first (on the mesh, then off it), never a roof, water or deadly ground when better is found;
    in a user's world an enemy no mesh holds goes straight at the hero, and with a wall or trunk in the way walks to
    the nearest mesh triangle first; god mode puts the hero back on his last dry ground from deadly ground and deep
    water).
62. **Townsfolk who stay put but keep their own talk (story).** An imported villager keeps the game's own behaviour
    (`own`): it wanders the land's ways, so a quest giver walks off (Sir Aldwin went 56 units in 13 seconds). Without
    `own` it stands but loses its own talk and alarm. Add `own stay` (its own talk and looks, standing where put, or
    within a radius), and a `home` action that sends it back.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 62: `own stay` keeps a character's own talk, looks, alarm and
    drop but stands it where it is put (the game's standing code); `own stay R` keeps its own ways within R, walking
    back when it strays; `home ID [wait]` walks it back and frees it; the Inspector's Own ways cycles them; an `own`
    character on a land now reaches the land's talk routine: Bogshot's villagers talk, Meridell Village's have none
    in this build).
63. **Wave events said plainly (workflow).** `cleared ID` without a wave runs after every wave, so the rebuild's
    quest ended after the first of two (`--level-check` warns of it now, part 58). The Inspector's trigger list could
    offer "each wave" and "the last wave" as two choices.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 63: "Each wave cleared" and "One wave cleared", the second
    starting at the spawner's last wave; the target says "wave 3, its last" or "wave 1 of 3").

## After the roadmap: the user's asks

64. **Saving and opening (workflow).** The user, 2026-12-10: "can you continue making the editor better. is there
    the ability to save and load levels yet?" Each change was already written as it was made, and worlds could be
    exported and imported as files, but there was no Save, Save as, Open or way back to a save, as Unity's File menu
    has.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 64: the toolbar's File menu, Ctrl+S, Ctrl+Shift+S and Ctrl+O;
    versions kept in `versions/<world>/`; Revert to saved; the changed mark; the Project panel's Worlds folders).

## Roadmap 2: an editor an AI can build the game in (proposed 2026-12-10)

The user, 2026-12-10: "Can you make a super super long plan for the editor and. My goal would be to be able to
recreate the game if I really wanted to within the editor. My actual goal is to have ai tools and other stuff in it,
so I can point a ai model to the editor and it can make quests or whole levels for me or mini games or something like
that."

**Where it starts.** An AI can already make a world without a mouse. It writes the level file and runs `--level-new`,
`--level-catalog`, `--level-check`, `--level-shot`, `--level-script`, `--level-import` and `--level-export`
(docs/LEVEL-AI.md, part 12), and the open editor reloads the file as it changes. What an AI can't do yet:
- **Connect.** There is no MCP server, the protocol AI clients use to call tools, and every answer is text written
  for people, not data.
- **Know where things are.** It can't ask for the ground's height, whether a place can be reached, or where there is
  room. The pictures carry no coordinates.
- **Know whether what it made works.** The checker checks lines, not whether a quest can be finished or a fight won.
- **Build in big steps.** Everything is written piece by piece and line by line. There are no templates, quest
  outlines or placing by relation ("in front of the well").
- **Make new minigames.** The kit's minigames (part 39) are fixed. Events have no button triggers or touch rules,
  spawn only enemies (other pieces are placed beforehand and shown or hidden), and there are no lives, best scores or
  end screens (counters do show on screen).
- **Recreate the whole game.** The game's level scripts (neopets-sim level.rs) use 202 kinds of action; the editor's
  events have 79 (its pieces cover more). Some of the game's systems have no piece: the story's acts, interiors,
  regions and the one-off minigames.

The plan is 59 parts in 8 phases, the AI connection first. After part 66 the user can point Claude Code, or any other
MCP client, at the editor. Each later part gives an AI more to work with. Each part gets a Status line when it is
built.

Approved 2026-12-10 for phases 1 to 4 (parts 65 to 94): "Start 1 plug an ai in, 2 let the ai check, 3 building in big
steps, 4 mini games anyone can play. Don't do 5 yet". Phases 5 to 8 wait for the user.

### How these parts are built

The same loop as the parts above: spec, format, editor, game, tools, guide, tests, pictures looked at, a named
scenario, Check.cmd, docs, a commit, no push. And:
- **One set of commands.** Every AI tool is also a command-line flag and a `--level-script` command. A person, a
  script and an AI reach the same code, and every tool is tested without a model.
- **No model in the checks.** The scenarios drive the MCP server with a small scripted client (scripts/scenarios.py
  sends the JSON itself), so no part needs a model call to pass. Trying a real model is done by hand, and only with
  the user's OK, since it spends their usage.
- **Only the user's worlds.** AI tools write only the user's worlds (91000 to 91999) and their prefabs, templates,
  names and notes, all under private/. Changing a world of the disc (an override file) asks first. No tool hands out
  the disc's files, and nothing an AI makes is committed.
- **Every AI change can be undone.** A batch of AI changes is one undo step, with a version kept before it (part 64).
- **Crates.** The JSON uses serde_json, already in Cargo.lock. A crate not in Cargo.lock (an HTTPS client, part 99)
  is the user's decision first (docs/DEPENDENCIES.md).
- **Clean room as everywhere.** The game's systems run their own sim code and specs. Where the specs don't say how
  the original does something, a question goes to specs/REQUESTS.md. What exists only for AIs is this build's own
  and says so in STATUS.
- **Where I stop and ask.** Part 70 (the editor opens a local connection), the vision naming pass of part 71,
  part 99's choices (the HTTPS crate, and running the loop ourselves or on Managed Agents), and every run of part
  100 (it spends model usage).

### Phase 1: plug an AI in (parts 65 to 72)

65. **Answers as data (AI).** `--json` on `--level-catalog`, `--level-check` and `--level-script`: one JSON object
    per answer (a catalogue entry and its fields; a problem with its file, line, level, message and fix; a script
    step and its result). A new `--level-schema` prints the whole level format as JSON: every kind of line with its
    fields, types, ranges and defaults, and every action, test and trigger with its words. It is built from the same
    tables as the parser and the guide test, so it can't drift from the code.
    Checked by: a test that every kind and action the parser knows is in the schema; a scenario that parses each
    JSON answer.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 65; the parser now reads the schema's tables).
66. **The MCP server (AI).** `neopets-app --mcp` speaks the Model Context Protocol (JSON-RPC over stdin and stdout),
    so Claude Code, Claude Desktop or any MCP client can use the editor's tools. One command adds it to Claude Code:
    `claude mcp add neopets -- <path to neopets-app.exe> --mcp`. The first tools wrap what exists: new world,
    catalogue, schema, read a world, write a world, check, picture (sent back as an image the model sees), run a
    script, import and export. The guide is a resource it can read. The server opens the ISO once and keeps the
    catalogue, so calls are quick.
    Checked by: a scenario that starts the server, lists its tools, makes a world, checks it and takes a picture.
    **Milestone:** from here the user can point an AI at the editor.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 66: 14 tools and 2 resources; not yet tried with a real
    AI client).
67. **Changes as operations (AI).** Typed operations instead of writing text: add a piece, change a field, move,
    turn, delete, add an event or an action, add a quest step, rename. Each is checked when it comes in and answers
    with the piece's id, or a plain error and how to fix it. Operations sent together are one transaction: all or
    none, one undo step, a version kept before it. The level file stays the same text, so people and the editor see
    the same world.
    Checked by: unit tests of each operation; a failing transaction leaves the file untouched.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 67: `--level-op`, script `op`, MCP `world_change`).
68. **Where things are (AI).** The questions an AI without eyes needs answered:
    - the ground's height at a point, and what it is (floor, water, deadly ground);
    - whether the hero can walk from A to B, how far it is, and the route as points;
    - the nearest free spot for something of a given size;
    - what is within a radius of a point;
    - whether the line between two points is clear.
    All of them use the game's own ground probe, walking meshes and route search.
    Checked by: unit tests on a synthetic world; a scenario on a land world where a house wall blocks the line and
    the route goes round it.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 68: `--level-query`, script `query`, MCP `world_query`).
69. **Pictures for AIs (AI).** Level pictures with a coordinate grid, a north arrow, a scale and the pieces' ids and
    names. A close-up of one piece from four sides. Before and after pictures of a change. Numbered contact sheets of
    a catalogue kind (models, characters, items, effects), so a model can choose by looks.
    Checked by: pictures looked at; a scenario checks their sizes and labels.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 69: grid and piece shots, before/after pairs, contact sheets
    numbered as part 71 names them; MCP picture_grid, picture_piece, contact_sheet).
70. **The live link (AI).** The MCP server talks to the open editor over a local connection: this computer only, off
    until the user turns it on, with a key kept under private/. Through it an AI can:
    - see what is selected, where the view is, and a picture of the window as it is;
    - select or frame a piece;
    - start and stop a play-test while the user watches;
    - read flags and values during play.
    Without the link every tool still works on the files.
    Checked by: a scenario with the game open and the server connected to it.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 70: File > AI live link, six `live_*` MCP tools; not yet
    tried with a real AI client).
71. **Names for the disc's things (AI).** The disc names few of its models, scenery pieces and characters. A names
    file beside the levels, like sounds.txt (part 41), holds the user's names and tags, for example `model 909 3
    "stone well" tags well, stone, village`. The catalogue searches them, and the Project panel shows and edits them.
    An optional pass has a vision model name things from the contact sheets (part 69), run only when the user asks.
    The file stays under private/.
    Checked by: a catalogue search by name and tag on a test names file.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 71: names.txt with twelve kinds, `--level-name`,
    `--level-catalog --find`, `find` and `--unnamed`, JSON answers, the Project panel's names, naming and search; the
    vision naming pass waits until the user asks).
72. **The AI's guide, second edition (AI, docs).** docs/LEVEL-AI.md split into a short start (the loop: make, look,
    check, play, fix) and the reference. A tool reference generated from the MCP tool list. Three worked examples
    from an empty world to a finished one: a fetch quest, an arena and a small minigame. A Claude Code skill file that
    teaches the loop, for the user to add.
    Checked by: the guide test also covers every MCP tool.

### Phase 2: let the AI check its own work (parts 73 to 78)

73. **Can it be finished? (AI, story).** A solver goes through a world's quests from the start and checks that:
    - every step can be reached;
    - every flag that is tested is set somewhere first;
    - every item asked for can be got;
    - every door leads to a world and an entry that exist;
    - no choice locks a quest for good.
    It answers with a way through, or with the first step that can't be reached and why.
    Checked by: unit tests on small quest sets, one of them impossible to finish.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 73: `--level-solve`, its findings in `--level-check`, the
    MCP `solve` tool; places count as reachable until part 74).
74. **Where the hero can go (AI, world).** A map of what the hero can reach by walking, jumping, climbing and doors.
    It names pieces the hero has to reach but can't, and places that trap him. A picture tints what can be reached.
    Checked by: a world with an island across deep water, then the same world with a platform to the island.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 74: `--level-reach`, MCP `world_reach`; the solver uses it;
    R-0362 asks for the jump and reach distances).
75. **A player bot (AI).** The autopilot (play/autopilot.rs) given goals: finish quest Q, reach point P, win the
    fight at F, open every chest. `--level-playtest WORLD GOAL` plays headless at full speed. It answers with what it
    did, how long it took, where it got stuck, and pictures of that place.
    Checked by: the bot finishes the quest of the part 58 rebuild, and reports being stuck in a world made
    impossible.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 75: `--level-playtest`, `--solve`, MCP `playtest`; it found
    the rebuild's swords out of reach and its bandits too strong for a new hero).
76. **Text that fits (AI, story).** Every line is measured with the game's font against the game's text box. Long
    lines are split or flagged. Speakers must exist, choices must lead somewhere, and no line is left empty.
    Checked by: unit tests with long and short lines.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 76: `--level-text-fit`, `--fonts`, MCP `text_fit` and
    `fonts`, warnings in `--level-check`).
77. **Fair fights and prices (AI, gameplay).** Enemies' strength against what the hero is likely to have by then
    (from the campaign's order and the items on the way). The money there is to find against the prices to pay.
    Time trials against the bot's own time.
    Checked by: warnings on a world with a wave that is too strong and a shop nobody can afford.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 77: `--level-balance`, MCP `balance`; time trials against
    the bot; R-0361 asks about enemy attack timing).
78. **The level report, and tests kept with a world (AI).** One report per world: its pieces and quests, the flags
    it sets and tests, its warnings, the solver's and the bot's answers, and pictures. A world can keep its own tests
    (scripts and goals) beside it, run again after every AI change.
    Checked by: a world whose test fails after a breaking change and passes after the fix.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 78: `--level-report`, `--level-test`, `WORLD.tests.txt`,
    MCP `report` and `world_test`).

### Phase 3: building in big steps (parts 79 to 86)

79. **Put it by something (AI, world).** Placing by relation: in front of, behind, beside, on top of, against the
    nearest wall, in a ring round a point, along a path every N units, facing something. Each answers with where the
    piece went.
    Checked by: unit tests, and pictures of a ring of lamps round a well.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 79: a `place` field on operations, MCP `world_place`).
80. **Templates (AI).** A template is a prefab with blanks (`{giver}`, `{item}`, `{count}`), written by the user or
    an AI. `--level-make TEMPLATE WORLD at X Y Z with name=value ...` fills it in and checks it. The first
    templates: a fetch quest, an escort, an arena of waves, a shop with its keeper, a village square, a time trial, a
    treasure hunt, and a locked door with its key.
    Checked by: each first template made in a test world, checked, and played by the bot.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 80: `--level-make`, `templates/`, MCP `template_make`; the bot
    plays two of the eight, the rest wait on part 75's limits).
81. **Quests as outlines (AI, story).** A quest outline (the steps, who gives it, what each step needs and gives,
    what is said) is compiled into the editor's quest, talk and event lines, and read back from them. An AI can read
    an existing quest as an outline and change it.
    Checked by: a round trip of the part 58 quest; the solver finishes the compiled quest.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 81: `--level-quest`, MCP `quest_read` and `quest_write`).
82. **Characters with a voice (AI, story).** A sheet for each of the user's characters: who they are, how they talk,
    what they know, where they live. Conversation outlines (the branches and what each choice does) are compiled into
    talk trees (part 27) within the text limits of part 76.
    Checked by: a three-branch conversation compiled and talked through by a script.
    Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 82: `--level-talk`, MCP `talk_read` and `talk_write`).
83. **Laying out a place (AI, world).** Paths between points; scattering by rules (not on paths, near water, kept
    apart); rooms and streets from a sketch; and ground from a description ("a valley north to south with a river in
    it") made into a heightmap (part 32).
    Checked by: pictures of a laid-out village; the bot walks every path.
    Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 83: `--level-layout`, MCP `world_layout`).
84. **The story notes (AI, story).** A notes file for each campaign: the story so far, its places and characters,
    its flags and what they mean, and a style for names and lines. An AI reads it before writing and adds to it
    after, so quests in different worlds fit together.
    Checked by: the flag browser (part 49) shows the meanings from the notes.
    Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 84: `--level-notes`, MCP `notes_read` and `notes_write`).
85. **Changes to look at first (AI, workflow).** An AI's changes can come as a proposal: new pieces see-through,
    changed ones outlined, removed ones crossed out, listed in a panel with Accept and Reject for each or for all.
    What is accepted is one undo step.
    Checked by: pictures of a proposal; a scenario that accepts some changes and rejects others.
    Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 85: `--propose`, `--level-proposal`, MCP `world_propose`).
86. **Events as a graph (workflow).** A node view of a world's events and quests: triggers, tests, actions and quest
    steps as boxes joined by arrows, and editable. A person can read and fix what an AI wrote.
    Checked by: pictures of the part 58 world's events; an edit in the graph round-trips to the file.

### Phase 4: minigames anyone can make (parts 87 to 94)

All of this phase is this build's own: the game's minigames are fixed code.

87. **Buttons and modes (gameplay).** Triggers on a button pressed or held. A mode piece takes over the camera
    (fixed, from above, from the side, following) and what the controls do (move only, aim, nothing) until the
    minigame ends, then gives them back.
    Checked by: a script that presses buttons in a mode and checks the camera and the hero.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 87: the `button` trigger, the `mode` piece and action).
88. **Score and lives (gameplay).** Lives, a score (the shown counters of `counter NAME`, made big and kept apart
    from the quest list), best scores kept in the save, random numbers and choices, and lists of pieces to pick from.
    Checked by: unit tests of lives and best scores; pictures of the HUD.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 88).
89. **Things that come and go (gameplay).** Items, models, characters and effects spawned by an event, each with a
    lifetime. Simple movers by rule: fall, bounce, follow a path, chase the hero, run away.
    Checked by: a trace of things spawned, moving and gone after their lifetime.
    Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 89).
90. **Hits and touches (gameplay).** A trigger when one piece touches another (the hero, a thrown thing, a target).
    The hero's attacks and shots are counted on targets.
    Checked by: a trace of a target hit three times.
    Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 90).
91. **Winning and losing (gameplay).** An end screen with the score, a retry, prizes by score and the game's own
    sounds.
    Checked by: pictures of a win and a loss.
    Status: built 2026-12-10 (docs/LEVEL-EDITOR.md part 91; R-0364 asks about the original's results screen).
92. **Minigame templates (AI, gameplay).** Templates (part 80) for whack-a-mole, catching what falls, target
    shooting, a maze against the clock, following a pattern, hide and seek, a race, and defending a post. Each has
    blanks for its speed, counts, time and prizes.
    Checked by: each one made from its template and played by the bot.
    Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 92; played by script, the maze by the bot; the missing words
    are listed in docs/LEVEL-AI.md "Minigame templates").
93. **A minigame bot (AI).** The player bot (part 75) plays a minigame by its rules, both badly and well, to show it
    can be won and lost, and how long it takes.
    Checked by: a win and a loss for each template of part 92.
    Status: dropped 2026-12-11 by the user (a bot can't judge most games well, and minigames aren't the goal).
94. **An arcade (gameplay).** A minigame in a small world of its own, started from an arcade machine piece or a sign.
    The hero comes back where he was.
    Checked by: a trace from the machine to the minigame and back.
    Status: dropped 2026-12-11 by the user (minigames aren't the goal: good-looking levels and quests across worlds
    are).

### Next, from 2026-12-11: levels that look like the game's, and quests across worlds

The user's goal for the AI tools, from 2026-12-11: levels that look good, and quests that span several worlds, as
the original game's quests do. No more minigame work: parts 93 and 94 are dropped. The parts below were approved on
2026-12-11 and are built in this order. Three are new (124 to 126). Four take parts of later phases forward (104,
102, 110). Two approved parts change their scope (86, 72).

124. **Quests across worlds (AI, story).** One quest outline (part 81) whose steps are in different worlds of a
     campaign: the giver in one world, steps in others, the talk lines in each. It is compiled into every world it
     touches, all or none across the files, and read back as one outline. The journal and map markers follow it
     from world to world. Part 73's solver and part 78's report treat it as one quest across the campaign.
     Checked by: a quest over three worlds (a village, a farm, a wood, then back) compiled, solved, and played
     through by script across the worlds, with a save and a load halfway; a round trip of the outline.
     Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 124).
125. **How the game's own quests are shaped (AI, story).** A survey of the original's quests, made from the specs
     and from the quest rows this build reads off the disc: the kinds of step they use, how they move between
     areas, how one character hands on to the next, and what they give. It becomes a guide section the AI follows,
     and templates (part 80) for those shapes across worlds, such as an errand between two villages, gathering from
     three places, a chain of favours, and opening a new area.
     Checked by: each template made over a test campaign and finished by the solver.
     Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 125: the survey, and five quest templates across worlds).
126. **Dressed like the game (AI, world).** The tool measures how a disc world is dressed, at run time from the
     disc. It looks at how much scenery there is and how it is spaced, what stands along paths, by houses and by
     water, and the lights and trees. Then it dresses a user's world in that style (part 83's scatter rules, part
     67's operations, part 85's proposals). A looks check finds bare patches, floating or sunken pieces, pieces
     inside each other, spacing too even, and dark spots, each with a fix; it is in the report.
     Checked by: a village laid out by part 83, dressed like Meridell Village, with the looks check before and after
     and pictures beside the game's own village.
     Status: rounds 1 and 2 built 2026-12-11, landed 2026-12-12; round 3 (the style world's own buildings, a wood round
     the place, its sky and haze) built 2026-12-12 (docs/LEVEL-EDITOR.md part 126). Mixed clumps not done.
104. (From phase 6.) **Houses you can enter.** Insides entered from an outside, as the game swaps them, and big
     worlds loaded in regions.
102. (From phase 6.) **An editable copy of a game world.** A user's world on a disc world's land keeps that world's
     own behaviour, and the user's quests are added on top.
86.  (Scope changed.) **A quest map across a campaign.** The events graph, showing which world each step is in and
     which flags join them.
     Status: built 2026-12-12 (docs/LEVEL-EDITOR.md part 86).
72.  (Scope changed.) **The guide, second edition.** Its worked examples become a quest across worlds and a dressed
     village.
     Status: built 2026-12-12 (docs/LEVEL-EDITOR.md part 72: Start here, `--level-tools`, the two worked examples and
     the skill file).
110. (From phase 6.) **Rebuild a region.** The test of all of it: an AI, given only the tools and the guide,
     rebuilds part of the Meridell region with quests spanning its worlds, checked against the game. What is missing
     becomes the next parts.
     Status: built 2026-12-12 (docs/LEVEL-EDITOR.md part 110: Ellis Farm, Farm Road and Meridell Village with the
     game's "Deliver Package" across them). What it found missing, proposed as parts 127 to 135 below (not approved).

### Found by part 110 (proposed 2026-12-12, not approved)

127. **Cliffs and rock walls.** A layout step for a place walled by cliffs (the Ellis farm's valley, the road's
     edges), from the style world's own rock faces where it has them.
128. **Far land.** Views out past the tree belt: the style world's distant hills and cliffs, or a sculpted rim,
     beyond the playable ground.
129. **Rocks in the dressing.** Boulders, rock piles and stone walls dressed like the style world's (round 3 of part
     126 leaves rock piles out of the copies).
130. **A village's street.** Broadleaf street trees, stone kerbs, a raised plaza with steps and market stalls, as
     Meridell Village has them.
131. **Pens and corrals.** A layout step for a fenced paddock with a gate (the Ellis farm's corral).
132. **Joining worlds.** One operation that joins two of the user's worlds both ways (their points and doors), instead
     of points first in each and doors after.
133. **The bot plays a campaign.** Through doors, so a quest across worlds is played end to end by the bot.
134. **Talk through.** A script command that presses on until a talk or text box ends, instead of a guessed number of
     presses.
135. **Checking one world of a campaign.** `--level-check` of a campaign's world takes the other worlds into account
     (a quest line or an item given in another world). With it: a talk piece follows its character when the character is
     moved (where the editor shows it; in play the talk is the character's wherever its piece stands), and the dressing doesn't write a sky the checker warns about.

### Phase 5: the AI inside the editor (parts 95 to 100)

95. **The assistant panel (AI, workflow).** A panel in the editor with a box to ask in. Its first way of working
    runs the agent the user already has, Claude Code (`claude -p`, without its window), with the editor's MCP server
    and the live link. The game keeps no key, and no new crate is needed. The agent's notes stream into the panel,
    its changes come as proposals (part 85), and a Stop button ends it.
    Checked by: a scenario with a stand-in agent that sends set changes; trying the real one by hand, with the
    user's OK.
96. **Seeing what it built (AI).** At each step the assistant gets the pictures of part 69 and the report of part 78,
    and is told to look at them before it says it is done.
    Checked by: the stand-in agent's log shows the pictures and the report sent.
97. **Asking for a whole thing (AI).** "Make a level about X", "add a quest for Y", "make a minigame where Z" run a
    set path with a stop after each step, where the user can change or reject it: a short brief, a layout picture,
    the land, the pieces, the quests and talk, the checks, the bot's play-test, the report.
    Checked by: the stand-in agent going through every stop.
98. **Limits and a log (AI).** A limit for each ask that the user sets (time and tokens), with what was used shown.
    A log of every ask and change, kept under private/. Only the user's worlds are written.
    Checked by: a stand-in agent stopped at its limit; a write to a disc world refused.
99. **Calling Claude directly (AI).** A second way of working that doesn't need Claude Code: the game calls the
    Claude API itself.
    - Claude Opus 5.5 (`claude-opus-5-5`) by default; the user picks the model.
    - There is no official Anthropic SDK for Rust, so it is plain HTTPS.
    - Streaming, adaptive thinking, and the tool list and the guide cached (prompt caching), so each turn costs less.
    - The sign-in comes from `ant auth login` or ANTHROPIC_API_KEY and is never written to a file.
    Before it starts, the user chooses: a new HTTPS crate (there is none in Cargo.lock) or Windows' own HTTP through
    the windows crate already used; and our own loop, or Managed Agents (Anthropic runs the loop, with the editor's
    tools as custom tools).
    Checked by: a scenario against a local stand-in server; a real call by hand, with the user's OK.
100. **Measuring the tools (AI).** A set of asks ("a fetch quest in Meridell Village", "an arena of three waves", "a
     catch-the-apples minigame") run through the tools and scored by the checker, the solver and the bot. It shows
     where an AI goes wrong and which tool would help. Run only when the user says, since it spends model usage.
     Checked by: the scoring runs on saved answers without a model.

### Phase 6: recreating the game (parts 101 to 112)

101. **What the game does that the editor can't (all).** A survey of each of the 202 kinds of action the game's level
     scripts use, and of their triggers and systems, against the editor's events and pieces: covered, covered by a
     piece, or missing. The table goes in docs/LEVEL-EDITOR.md, and the parts below are corrected by it.
     Checked by: every kind of action is in the table.
102. **Keeping the game's own script (world, story).** A user's world on a disc world's land can keep that world's
     own behaviour (`base PACK script`). Its script runs as in the game, and the editor lists the script's flags,
     triggers and objects, so the user's events can add to it or take parts over. Any disc world becomes an editable
     copy in one step.
     Checked by: Meridell Village as such a copy plays as the game's own, with one event of the user's added.
     Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 102: `base PACK script`, `--level-copy`).
103. **The story's acts (story).** The game's acts and adventure state as tests and actions, so a campaign can
     follow the story, change it or re-order it.
     Checked by: a trace of a campaign that starts in a later act.
104. **Insides and regions (world).** Interiors entered from an outside (the game's interior swap), and big worlds
     loaded in regions, as pieces and actions.
     Checked by: a trace in and out of an interior, and across two regions.
     Status: built 2026-12-11 (docs/LEVEL-EDITOR.md part 104: interiors with `--level-interior`; regions only as
     joined flat worlds so far).
105. **The hero in scripts, third round (story).** Holding, walking and moving the hero, his animations, long falls,
     switching heroes inside a cutscene; the game's fades, tints and letterbox as timeline tracks (part 31).
     Checked by: pictures at set moments of a cutscene that uses each.
106. **Characters' ways (gameplay).** The game's AI behaviours (aggression, behaviour sets, how many attack at once),
     walking ways, grabbing and carrying, and things attached to characters.
     Checked by: traces of each.
107. **The game's one-off systems (gameplay).** The disc's special systems as pieces running their own sim code: the
     Burrows, Mortog, Miamouse, the wheel's lights, digging, pressure plates, the Whinny pen.
     Checked by: a trace of each from start to end.
108. **Items, third round (gameplay).** Word items, items that do something when used, locked chests, borrowed
     slots, and scaled prices.
     Checked by: traces of each.
109. **Bosses as pieces (gameplay).** Each boss fight of the game as a piece with its own rules, in an arena the user
     places (what part 55 couldn't place).
     Checked by: a win and a loss of each in a user's world.
110. **Rebuild a region (all).** The Meridell region (the village, the farms, the castle and the countryside) rebuilt
     end to end by an AI given only the tools and the guide, with me checking against the game. What is missing
     becomes parts.
     Checked by: the bot plays the region's quests through.
111. **Rebuild a dungeon (all).** A dungeon with its puzzles and its boss, rebuilt the same way.
     Checked by: the bot finishes it.
112. **Rebuild an act (all).** One act of the story from start to end, as a campaign.
     Checked by: the bot plays the act through.

### Phase 7: a Unity-grade editor (parts 113 to 119)

113. **Prefabs, second round (workflow).** Prefabs inside prefabs, and variants. Changing a prefab updates every
     copy placed, keeping each copy's own changes.
     Checked by: a prefab changed after three copies are placed, one of them changed.
114. **The console (workflow).** A panel with the checker's problems as you work; clicking one selects its piece. It
     also shows the AI's log.
     Checked by: pictures; a click selects the piece.
115. **The command palette (workflow).** Ctrl+Shift+P lists every command by name, with its keys. They are the same
     commands as the scripts and the MCP tools.
     Checked by: a test that every script command is in the palette.
116. **Play mode, second round (workflow).** Pause, step one frame, and change a value during play, then keep it or
     not.
     Checked by: a script that pauses, steps and changes a value.
117. **More views (workflow).** Views from above, the side and the front beside the main view, and saved camera
     spots.
     Checked by: pictures.
118. **Find and replace (workflow).** Find any flag, value, item or character across all the user's worlds, and
     rename a flag everywhere.
     Checked by: a flag renamed across three worlds.
119. **Big worlds (workflow).** A world of thousands of pieces stays smooth: only what changed is drawn again and
     checked again, and a meter shows what a world costs to draw.
     Checked by: a timed scenario on a world of 5000 pieces.

### Phase 8: sharing (parts 120 to 123)

120. **World packs (workflow).** Several worlds, a campaign, prefabs, templates, names and notes in one file. A check
     makes sure a pack holds only the user's own text and heightmaps, never anything read from the disc.
     Checked by: a round trip, and a pack with disc data refused.
121. **A worlds folder (workflow).** Packs put in a folder show in the game's menu and play on the player's own disc.
     Checked by: a pack started from the menu.
122. **Old files keep working (workflow).** The format's version line; old files are upgraded when opened, never
     lost.
     Checked by: files from part 26 on still open.
123. **Online sharing (workflow).** Parked unless the user asks.
