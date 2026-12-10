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
