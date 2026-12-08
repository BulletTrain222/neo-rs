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
3. **Placing things from the disc** (built 2026-12-08). A (or the panel's Add button) opens the
   Add window on the right, with three lists read from the disc when it first opens:
   - **Characters:** the developer spawner's list (each named record once: region and record);
   - **Models:** every world's placed objects that have a model, named by the world's area and
     the object's number, with its rough size (this world's first);
   - **Items:** every named item.

   Type to search (names and the grey details, so "909" finds that world's models), Tab or the
   tabs to switch lists, Up/Down, Page Up/Down or the wheel to move, Enter or a click to add, Esc
   or a click outside to close. The thing goes ahead of the camera on the floor, facing it, and
   is picked, so the handles move it at once. A model comes at the size it has in its own level,
   with its box's middle on the spot and its bottom on the floor. An item whose model isn't in
   this world isn't added (the window says so): most items' models come with the levels that use
   them, and only the coins, potions and a few others are everywhere.
4. **Events.** An area (box or cylinder) whose actions run when the hero walks in:
   - warp to a level and entry;
   - a text box;
   - show or hide an added thing;
   - set or clear a story flag.

   An event can run once, or only while a story flag is set or clear. Enemies also get pushed
   by the user's walls.
5. **Brand-new levels.**
   - An empty world (pack numbers from 91000), like the flat test worlds, with:
     - a name;
     - a start point;
     - its solids and things.
   - It's reached from the developer menu and by warp events, and left by them.
   - Sky, light and music choices come after.
6. **Later:**
   - chests;
   - effects and lights;
   - turning off pieces of the level's own floors and walls (so a hidden fence stops blocking);
   - co-op and online (every player needs the same edits).

## Controls (like Unity's, the user's request of 2026-12-08)

- **Handles.** The main thing picked gets Unity-style handles in its middle (the middle of its
  box: a scenery piece's own point is the bottom of its box, often under the ground). They're
  drawn over everything, about 100 pixels long whatever the distance. X is red, Y green, Z blue,
  and the handle under the mouse turns yellow.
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
  - The others picked with it move, turn and size the same way about the same middle.
- **Dragging the thing itself** moves it across the floor. Nothing changes until the mouse has
  moved 3 pixels, so a click only picks. A drag keeps going over the panel, and ends wherever
  the button comes up.
- **Camera.** Hold the right mouse button to look; WASD and E/Q fly only while it's held (W, E
  and R pick the tools otherwise). The arrow keys always move. The wheel zooms (Shift faster),
  and F looks at the picked thing from far enough off to see all of it.
- **Numbers.** Click one in the panel to type it, or turn the wheel over it (Alt: finer).
- **A** opens the Add window (part 3). While it's up it has the keys, and the view can't be
  picked.
- Not like Unity: there's no handle for turning about the view's direction, no grid snapping
  of the place itself (Ctrl snaps the change), and no Pivot/Center switch (always Center).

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
- **Events** are tested once per tick against the hero's feet, after the level's own triggers.

## Known limits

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
- **Enemies and townsfolk.** They walk on the level's navigation mesh. Until part 4 they don't
  see the user's solids.
- **Added models are looks only.** They have no floors or walls; a solid can stand in. Some
  draw darker than in their own level (their light is the world's they're put in).
- **Added characters and items come back each visit.** A character killed or an item picked up
  is there again the next time the world loads, as the file still has it.
- **Added characters stand still in the editor.** They show in their rest pose until the game
  runs (a character's pose comes from its animation's next tick). Some wait hidden until the
  hero comes near (the Flower Monsters), as in their own levels.
- **A model's place can read far off.** Many objects' own centre is far from their mesh, so the
  At numbers of an added model can be large; the handles are on its box's middle.
