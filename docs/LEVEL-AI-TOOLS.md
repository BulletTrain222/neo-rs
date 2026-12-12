# The MCP tools

Made from the tool list by `neopets-app --level-tools` (part 72; `--level-tools --json` gives the same as JSON lines): the 54 tools of
`neopets-app --mcp`, in the order `tools/list` gives them, each with what it does and its arguments. docs/LEVEL-AI.md
says how to use them (Start here, and The MCP server). Don't change this file by hand: write it again with
`neopets-app --level-tools > docs/LEVEL-AI-TOOLS.md`.

- [`world_new`](#world_new)
- [`catalog`](#catalog)
- [`schema`](#schema)
- [`world_read`](#world_read)
- [`world_write`](#world_write)
- [`world_change`](#world_change)
- [`check`](#check)
- [`picture`](#picture)
- [`run_script`](#run_script)
- [`import`](#import)
- [`export`](#export)
- [`names_find`](#names_find)
- [`names_unnamed`](#names_unnamed)
- [`name_set`](#name_set)
- [`name_clear`](#name_clear)
- [`solve`](#solve)
- [`picture_grid`](#picture_grid)
- [`picture_piece`](#picture_piece)
- [`contact_sheet`](#contact_sheet)
- [`world_query`](#world_query)
- [`live_state`](#live_state)
- [`live_picture`](#live_picture)
- [`live_select`](#live_select)
- [`live_play`](#live_play)
- [`live_stop`](#live_stop)
- [`live_read`](#live_read)
- [`text_fit`](#text_fit)
- [`fonts`](#fonts)
- [`playtest`](#playtest)
- [`balance`](#balance)
- [`quest_read`](#quest_read)
- [`quest_write`](#quest_write)
- [`world_reach`](#world_reach)
- [`world_place`](#world_place)
- [`report`](#report)
- [`world_test`](#world_test)
- [`template_list`](#template_list)
- [`template_make`](#template_make)
- [`notes_read`](#notes_read)
- [`notes_write`](#notes_write)
- [`talk_read`](#talk_read)
- [`talk_write`](#talk_write)
- [`world_layout`](#world_layout)
- [`world_interior`](#world_interior)
- [`world_propose`](#world_propose)
- [`proposal_read`](#proposal_read)
- [`proposal_clear`](#proposal_clear)
- [`world_copy`](#world_copy)
- [`script_info`](#script_info)
- [`world_style`](#world_style)
- [`world_dress`](#world_dress)
- [`world_looks`](#world_looks)
- [`game_quests`](#game_quests)
- [`quest_map`](#quest_map)

## world_new

Make a new world of the user's: a flat floor 1200 by 1200 round 0 0, a start at 0 0 0 and a name. Returns {world, file}: its number (91000 to 91999) and its level file. Then build it with world_change's operations, or write its whole file with world_write.

Arguments:

- `name` (string): the world's name (left out: World N)

## catalog

What the disc has to put in a level, with the numbers a level file uses: worlds, models, scenery kits, characters, items, music, sounds and banks, effects, chests, doors, entries, digs, foliage, textures, lights, hazes, skies, townsfolk, breakables, lines of text, books, movies, grounds and path looks. With no kind: each kind and how many it has. With a kind (one of those; all for every kind) and words: its entries whose line has every word, one JSON object a line ({kind, its numbers by the file's words (world, object, region, record, item, ...), name or about, area, line}), at most limit of them, then {shown, of}.

Arguments:

- `kind` (string): model, character, item, music, world, sound, bank, effect, ... or all
- `limit` (integer): the most entries (default 100)
- `rebuild` (boolean): read the disc again instead of the kept catalogue (slow)
- `words` (string): words each entry's line must have, parted by spaces (a name, a world's number, an area)

## schema

The level file's format as data, from the tables the game's parser reads by: every kind of line, trigger, test and action, each with its syntax, fields (type, range, default, words, optional), keywords and an example. All of it is large: give table (lines, triggers, tests, actions or campaign) and word (a line's, trigger's, test's or action's first word) to get less.

Arguments:

- `table` (string: one of `lines`, `triggers`, `tests`, `actions`, `campaign`): one table
- `word` (string): only the forms starting with this word (with table)

## world_read

A level's file as it is now. Returns {world, file, lines}, then the file's text.

Arguments:

- `world` (integer, needed): the world's number

## world_write

Write a level's whole file: text replaces it. It is checked first; with errors it is not written and its problems come back (unless force). The file as it was is kept as a version first (the editor's File > Saved versions brings it back). Only the user's worlds (91000 to 91999), unless allow_disc (a file for a world of the disc changes that world when it is played). Returns each problem left (warnings), then {written, version, errors, warnings, summary}.

Arguments:

- `world` (integer, needed): the world's number
- `text` (string, needed): the whole level file, its first line neo-rs level 1
- `allow_disc` (boolean): allow a world of the disc's file
- `force` (boolean): write it even with errors

## world_change

The preferred way to change a world: typed operations instead of writing its whole file again. ops is one operation or a list of them, a batch that goes in all or none: each is checked as it comes (its line read back, and the level checked as the check tool checks it, but not the walks), and when one is refused nothing is written. The file is written once, its other lines and comments kept as they were; a version of it as it was is kept first (the editor's File > Saved versions brings it back), and an editor open on the world takes the whole batch as one undo step (Ctrl+Z). An operation is {"op": NAME, ...}; field names are the level file's own keywords, values as the file writes them after the keyword (at, turn and size as [x, y, z]; true or false for a word that stands alone; null takes a field away). The operations: add (line: a piece's line as the file writes it, _ for the next free id; or kind with its fields, and name), set (id, field, value; with step or node, a quest's step or a talk's node; with no id, the world's settings), move (id, to or by), turn (id, yaw, pitch, roll, or by), delete (id; strict refuses while anything names it), add_event (trigger, at, size, once, if, do; or line), add_action (id, action, at, node), add_quest (name, side, about, reward, steps), add_step (id, text, marker, reward), add_node (id, speaker, text, then, ask, do), rename (id, name). Read the guide's section "Changing a world by operations" (resources/read neopets://guide) for each operation's fields. An add, a move or a turn may carry place instead of coordinates, to put the piece by something: {"near": ID, "side": "front", "gap": 2}, {"wall": true}, {"ring": 8, "round": ID, "radius": 6}, {"along": PATH, "every": 5}, with "facing" (world_place says where it would go without writing; its answer adds placed, each piece's at and turn). Only the user's worlds (91000 to 91999), unless allow_disc. With propose: true the batch is kept as a proposal for the user to look at first instead of being written (as world_propose does). Returns one JSON object a line for each operation, {ok, op, id, line (the piece's lines as the file now has them), warnings} or {error, fix, op (its index)}, then {summary, ok, written, file, version, errors, warnings}.

Arguments:

- `world` (integer, needed): the world's number
- `ops` (any, needed): one operation ({"op": "add", "line": "point _ at 3 0 3"}), or a list of them done in order, all or none
- `about` (string): with propose: what the changes are for, in a few words, shown above them
- `allow_disc` (boolean): allow a world of the disc's file of changes
- `propose` (boolean): keep the batch as a proposal for the user to accept or reject in the editor, nothing written (world_propose)

## check

Check a level's file: each problem one JSON object a line, {file, line, level (error or warning), message, fix}, then {errors, warnings, summary, notes}. Give world (its file as it is), or world and text (the text checked as that world's file, not written).

Arguments:

- `world` (integer, needed): the world's number
- `text` (string): a level file's text to check instead of the world's file

## picture

A picture of a world in the editor, each piece's id written on it: the game runs hidden and takes it (about 15 to 40 seconds). view: top (the default: the whole world from above), all, camera ID (a camera piece's view), or X Y Z X Y Z (an eye, then the point it looks at). With before (an earlier picture's .png file, kept with file), the two side by side, labelled before and after: to see what a change did. Returns the image and {world, view, picture, width, height, kind}. For places to read off a picture, picture_grid is better.

Arguments:

- `world` (integer, needed): the world's number
- `before` (string): an earlier picture's .png file (taken with file to keep it): the new picture is put beside it, labelled before and after
- `file` (string): keep the picture in this .png file (left out: not kept)
- `show` (boolean): show the game's window while it runs
- `view` (string): top, all, camera ID, or X Y Z X Y Z

## run_script

Run the game with a script, hidden: the guide's Scripts section has its commands (world open N, play, hero, walk and key presses, wait S, log, shot FILE.png, and the editor's commands). Returns one JSON object a line of the script, {step (its line number), line, result (what it printed), pictures}, then {exit, steps, pictures}, and each picture it took.

Arguments:

- `script` (string, needed): the script, one command a line
- `show` (boolean): show the game's window while it runs
- `timeout` (integer): seconds before it is stopped (default 600)

## import

Bring a world in as a new world of the user's: file, a .world file (one export wrote), or world, a world of the disc (its land, with the characters and items the game puts there as pieces; the game runs hidden for about 20 seconds). Returns {world, file, pieces}.

Arguments:

- `file` (string): a .world file
- `show` (boolean): show the game's window while it runs
- `world` (integer): a world of the disc (--level-catalog world)

## export

Write one of the user's worlds as one .world file (its level file and its sculpted ground), to share or keep. Returns {world, file}.

Arguments:

- `world` (integer, needed): the world's number (91000 to 91999)
- `file` (string): the .world file (left out: the levels folder's worlds folder, by its name)

## names_find

The disc's things the user (or you) named, found by their names and tags: each a catalogue entry (as the catalog tool gives it) with its key (the kind and numbers name_set takes, as model 909 3), name and tags, then {shown, of}. kind narrows it to one kind (model, scenery, character, effect, chest, breakable, dig, foliage, texture, world, music, movie; left out: every kind); words are what the names and tags must hold (any case; left out: every named thing). Use it to find a thing to put in a level by what it is (a well, a fence, a cart) instead of by its numbers.

Arguments:

- `kind` (string: one of `model`, `scenery`, `character`, `effect`, `chest`, `breakable`, `dig`, `foliage`, `texture`, `world`, `music`, `movie`): the kind (left out: every kind)
- `limit` (integer): the most things (default 100)
- `words` (string): words the names and tags must all hold, parted by spaces or commas

## names_unnamed

The disc's things not named yet (the disc names few: a model is only object 12 of world 909), each a catalogue entry with its key and the contact sheet tile it is on: sheet (its world's sheet, as model 909, for the kinds whose first number is a world; else its whole kind's, as character all), page and tile (48 tiles a page in catalogue order, both counted from 1), and sheet_all, page_all and tile_all on its whole kind's sheet; then {shown, of}. To name them: look at that page of the contact sheet (a picture of the tiles, each with its number), and call name_set for each tile with what you see. kind and words (words its catalogue line must hold, as a world's number) narrow it; left out, every kind.

Arguments:

- `kind` (string: one of `model`, `scenery`, `character`, `effect`, `chest`, `breakable`, `dig`, `foliage`, `texture`, `world`, `music`, `movie`): the kind (left out: every kind)
- `limit` (integer): the most things (default 100)
- `words` (string): words each thing's catalogue line must hold, parted by spaces (a world's number, an area)

## name_set

Name one of the disc's things, or rename it, by what it is ("stone well", "wooden cart"), with tags to find it by (well, stone, village): kept in names.txt beside the levels, shown in the editor's Project panel within a second and searched by the catalog and names_find. kind and numbers say which thing (as names_unnamed's key: model 909 3 is kind model, numbers [909, 3]; scenery takes WORLD TREE LEAF PIECE, character REGION RECORD, model, chest, breakable, dig, foliage and texture WORLD and one more, effect, world, music and movie one). name left out keeps the name it has; tags left out keep the tags it has, an empty list takes them away. The thing must be in the catalogue. Returns {key, kind, numbers, name, tags, line, file}.

Arguments:

- `kind` (string: one of `model`, `scenery`, `character`, `effect`, `chest`, `breakable`, `dig`, `foliage`, `texture`, `world`, `music`, `movie`, needed): the thing's kind
- `numbers` (a list of integers, needed): its numbers, as its key has them
- `name` (string): what it is, a few words
- `tags` (a list of strings): words to find it by (lower case; at most a few)

## name_clear

Take a thing's name and tags away (kind and numbers as name_set takes them). Returns {key, kind, numbers, cleared (whether it had a name), file}.

Arguments:

- `kind` (string: one of `model`, `scenery`, `character`, `effect`, `chest`, `breakable`, `dig`, `foliage`, `texture`, `world`, `music`, `movie`, needed): the thing's kind
- `numbers` (a list of integers, needed): its numbers, as its key has them

## solve

Can a world's quests be finished from its start, and how: a search over every order the hero could do things in (talk to someone and pick each answer, pick up, open, break, dig, buy, defeat, clear a wave, win or lose a game, go through a door) as the game runs them. Run it after any change to a world's quests, steps, talks or events (after world_write), and fix what it finds before playing. Every place counts as reachable for now (part 74 will check that a place can be walked to), so a quest it finishes may still need its places checked by playing. Give world (one of the user's worlds, its file as it is), or campaign: true for the user's campaign's worlds together from its start. Returns one JSON object a line: first {solve (the worlds), start, finished, goals, states, most, bound (true: it stopped at most states, and what it didn't reach may still be reachable)}; then the way through, one {step, world, id, text} a step (who to talk to and which answer, what to pick up, and what each does to the quests); each quest {quest, world, id, steps, reached, started, done, way}; each finding {finding (step, start, lock, flag, item, shop, way or bound), world, id (the piece to change), message (what can't be done and why), fix (what to write)}; and each note {note, world, id} (what it took for granted).

Arguments:

- `campaign` (boolean): solve the user's campaign (the levels folder's campaign.txt) instead of one world
- `most` (integer): the most states to look at before it stops (default 100000)
- `world` (integer): the world's number

## picture_grid

A world from straight above with a coordinate grid, to read places off and to see where things are: lines every 10, 25, 50 or 100 units labelled x=... along the top and z=... down the left, a north arrow (north is up the picture, -z; east is right, +x), a scale bar, the start, area outlines, and each piece as a dot labelled with its id and name. The game runs hidden (about 15 to 30 seconds). box [x0, z0, x1, z1] shows that part of the world (left out: all the pieces). The JSON line has grid.origin_px and grid.units_per_pixel: pixel (px, py) is at x = (px - origin_px[0]) * units_per_pixel, z = (py - origin_px[1]) * units_per_pixel, and pieces lists each piece's id, name, at and px. With before (an earlier picture's .png, kept with file), the two side by side, labelled before and after, the after's grid as it lies in the pair in after_grid. Returns the image and its JSON line.

Arguments:

- `world` (integer, needed): the world's number
- `before` (string): an earlier picture's .png file (taken with file to keep it): the new picture is put beside it, labelled before and after
- `box` (a list of numbers): x0, z0, x1, z1: the part of the world to show (left out: all its pieces)
- `file` (string): keep the picture in this .png file (left out: not kept)
- `show` (boolean): show the game's window while it runs

## picture_piece

One piece of a world close up, to see what it looks like and which way it faces: four views in one picture, its front (the way its turn faces), right, back and left, each from 25 degrees above and as far off as frames it, each labelled with the side and the direction it is seen from. The game runs hidden (about 15 to 30 seconds). With before (an earlier picture's .png, kept with file), the two side by side. Returns the image and its JSON line {world, piece, name, views: [{side, seen, eye, looking_at, box}], width, height}.

Arguments:

- `world` (integer, needed): the world's number
- `piece` (integer, needed): the piece's id (picture_grid or world_read gives them)
- `before` (string): an earlier picture's .png file (taken with file to keep it): the new picture is put beside it, labelled before and after
- `file` (string): keep the picture in this .png file (left out: not kept)
- `show` (boolean): show the game's window while it runs

## contact_sheet

A page of the disc's things of one kind as numbered tiles, to choose a model, scenery piece, character, item, effect, ground texture or plant by its looks, or to name things (names_unnamed says which sheet, page and tile each unnamed thing is on; name_set names it). 48 tiles a page (8 by 6) in the catalogue's order; each tile has its tile number in its corner, its picture (as the editor's Project panel draws it, or no picture), the numbers a level file uses for it in yellow (909 4 is add ID model 909 4), and its words or the name it was given. kind: model, kit (or scenery), character, item, effect, texture, foliage (or plant), or another catalogue kind (chest, breakable, dig, world, music, movie: tiles of numbers and words). pack: a world (for model, kit, chest, breakable, dig, foliage and texture: that world's sheet) or a region (character); left out or all: every one. Takes a few seconds; no game window. Returns the image and {sheet: {of, pack, page, pages, entries, level_file, tiles: [{tile, numbers, name, key, box, picture}]}, width, height}.

Arguments:

- `kind` (string, needed): model, kit, character, item, effect, texture, foliage, or another catalogue kind
- `file` (string): keep the picture in this .png file (left out: not kept)
- `pack` (integer or string): a world's number (a region's for character), or all (the default)
- `page` (integer): the page, from 1 (the default)

## world_query

Ask where things are in a world, as you can't see it: before putting a piece somewhere, to see whether the hero can get from one place to another, or what a line of sight meets. Coordinates are the level file's (X and Z across, Y up; the hero's feet on the ground, his eyes 1.5 above). Each query is words ("height 10 -20"), a list of them (["height", 10, -20]) or an object ({"query": "line", "from": [X, Y, Z], "to": [X, Y, Z]}):
- height X Z: every floor at X Z from the top down, each a floor, water (wading or deep), deadly ground or nothing, with its slope and whether it is too steep to walk up. Example: height 10 -20
- walk X Y Z X Y Z: whether the hero can walk from the first point to the second (the game's autopilot route search: walls, solids, steps up of at most 1.5, no deep water or deadly ground), with the distance, the straight distance and the route's points on the ground. Example: walk 0 0 0 40 0 25
- free X Y Z SIZE [RADIUS]: the nearest spot within RADIUS (default 20) where a thing SIZE across stands on dry ground clear of walls, solids, the file's pieces and water. Example: free 12 0 8 3
- near X Y Z R: everything within R, nearest first: the file's pieces (id, kind, name) and, in a world of the disc or one of yours on a disc world's land, the land's doors, chests, objects and characters. Example: near 0 0 0 30
- line X Y Z X Y Z: whether the straight line is clear, else the first thing it meets (ground, wall, object, piece with its id, ...) and where. Example: line 0 1.5 0 30 1.5 0
The world is loaded once (some seconds) and kept for the next call until its level or land file changes, so ask many queries at once or call again freely. Returns one JSON object a line for each query, in order (one that can't be answered is {error, fix}), then {world, answered, errors, loaded} (loaded: whether this call loaded the world). The guide's "Where things are" section has every field.

Arguments:

- `world` (integer, needed): the world's number (one of yours, or a world of the disc)
- `queries` (a list, needed): the queries, each one item: words, a list of words and numbers, or an object

## live_state

See the game the user has open now, through its live link (the user turns it on in the level editor: File > AI live link): the world open (world, name, user_world), whether the editor is open (editor) or a play-test runs (playtest), what is selected in the editor (selected: each {piece, kind, name, at, turn, size}, the main one first; a world's own placed things as {object} or {scenery}), where the editor's view is (camera: eye, looking (a unit direction) and at, the point it turns about) and where the hero is (hero). Use it first when working with the user in their editor, and when they say 'this' or 'the selected'. When the game isn't open or its link is off it says so: the other tools still work on the world files.

No arguments.

## live_picture

A picture of the game's window as it is now, as the user sees it (the editor with its panels and view, or the play-test), through the live link. Returns the image and {world, editor, playtest, width, height}. Use it to see what the user sees, after live_select or live_play, or to check a change in the open editor (the editor reads a world's file again within a second of world_write).

No arguments.

## live_select

Select a piece in the user's open level editor, as a click on it in the Hierarchy does, and with frame: true frame the view on it (the editor's F), so the user sees it too. piece is its id (live_state and world_read give the ids); also selects more pieces with it; frame: true alone frames what is selected. The editor must be open, not a play-test (live_stop first). Returns the state as live_state gives it.

Arguments:

- `also` (a list of integers): more pieces selected with it
- `frame` (boolean): frame the view on what is selected
- `piece` (integer): the piece's id

## live_play

Start a play-test in the user's open level editor while they watch, as the editor's Play buttons do: from where the hero stood (the default, Play), from: camera (Play here: the ground where the editor's view looks), point (an entry point piece's id: Play from this point), or at [x, y, z] with turn (the heading in degrees: 0 faces +z, 90 faces +x). The world plays as the editor has it (write it first with world_write; the editor reads the file again within a second). The play-test panel shows its watch and log on the screen. Returns the state once it runs (playtest true, hero). Then read flags, values and quest steps with live_read, look with live_picture, and stop with live_stop.

Arguments:

- `at` (a list of numbers): a spot [x, y, z] to start at (the hero stands on the ground there)
- `from` (string: one of `hero`, `camera`): hero (the default) or camera
- `point` (integer): an entry point piece's id to start at
- `turn` (number): the heading at the spot, in degrees (with at)

## live_stop

Stop the play-test in the user's game and go back to the level editor, as the play-test panel's Editor button does (the view comes back where it was; what is selected is not kept). Returns the state as live_state gives it.

No arguments.

## live_read

Read the game's state in the user's open game, during a play-test or at any time: the story flags on (flags_on), each story flag asked for (flags: their numbers; answered in flags as number: true or false), those turned on and off since the play-test began (flags_changed: on, off), the values (values: name: number), the quests started with their step and its words (quests: name, step, done, objective), the hero (hero: at, hp, max, np), the play-test panel's watch lines (watch: timers, counters, spawners, games) and the end of its log (log: each event that ran, why, and its actions). Use it to check that an event, a quest step or a value worked while the world is played.

Arguments:

- `flags` (a list of integers): story flags' numbers to say on or off

## text_fit

Measure words before you write them into a level: they are laid out with the game's own fonts and boxes, as the game draws them, and the answer says whether they fit where they are shown. where (default dialogue): dialogue (a say, text or conversation node: the box wraps at 410 pixels and shows at most 7 lines; with more its bottom runs off the screen), sign (read in the same box, 7 lines; its board shrinks the letters to fit), message (wraps at 448 pixels; the first 3 lines show and the rest is cut), journal (a quest's words, or a step as the journal shows it with the quest's about and rewards: wraps at 316 pixels; at most 18 lines show, fewer lower down the page, the rest is cut), title (a quest's name: one line, 320 pixels), prompt (a button prompt: one line, 72 pixels for l1 and l2, 185 for r1, r2, square and cross; button picks it, default square), choice (one of a question's two choices: one line, 168 pixels for circle, the first, and 149 for triangle, the second; button picks it, default circle), name (a speaker's name over the box: one line, 406 pixels), counter (a counter's label as the quest list shows it, LABEL: 99 / 99: 29 letters a line). Write the words as the level file has them (\n a new line; each {NAME} is measured as 999). The box, message, prompts and signs show plain ASCII only (anything else shows as ?). Returns one JSON object: {where, fits, lines (as the game breaks them), widths (pixels), line_count, room, most_lines, pages, what_happens, empty, missing ([{char, shows, write}]: characters the font doesn't draw as written, and what to write instead)}, and when it doesn't fit too_long and either split (the words cut into pieces that each fit, at sentence ends where it can: put each in its own say, node or message) or shorten (a one-line place's words cut back to what fits); with speaker, speaker (the name measured as name); for a sign, board ({lines, letter_height}).

Arguments:

- `text` (string, needed): the words, as the level file has them
- `button` (string: one of `l1`, `l2`, `r1`, `r2`, `square`, `cross`, `circle`, `triangle`): a prompt's button (l1 to cross) or a choice's (circle or triangle)
- `speaker` (string): the speaker's name, measured over the box too
- `where` (string: one of `dialogue`, `prompt`, `choice`, `sign`, `message`, `journal`, `title`, `counter`, `name`): where the game shows them (default dialogue)

## fonts

What each of the game's three fonts can draw, read from the disc: one JSON object a font, {font, used_for, line_height, draws (the plain letters and marks it has), lacks (those it hasn't: they draw nothing), latin1 (letters and marks past ASCII it has a glyph for), composites (the accented vowels the game builds from a vowel and an accent; this build doesn't draw them yet), icons ([{char, draws}])}. Font 0 is the dialogue box's, the speaker's name's, the message's and the signs'; in it @ # ^ ~ _ = $ are the Triangle, Circle, Cross, Square, SELECT and START buttons' icons and NeoPoints'. Font 1 is the prompts' and choices' (it has no ( ) / & # @ and more); font 2 the journal's. Look here before writing marks other than letters, digits and . , ! ? ' " - : ; (text_fit's missing says the same for one text).

No arguments.

## playtest

Play one of the user's worlds with a bot to see that a player can do what the world asks: the game runs headless at full speed (no window; ten minutes of game time takes about 10 to 40 seconds) from a new game's kit, the bot walking, talking (Square; a question's first answer), picking up, opening, pressing and fighting as a player would. Use it after writing a quest (and after solve says it can be finished) to check that its places can be walked to and its fights won. goals, each one string, worked in order: "quest NAME" or "quest ID" (finish the quest: the bot works out each step from the world's events and conversations), "reach ID" or "reach X Y Z", "fight ID" (a spawner's waves cleared, or an added character defeated), "chests", "items", "talks". The hero has no weapon unless give names one (give [98]: a Wooden Sword; potions such as 58 keep it alive). solve: true follows the solve tool's way through instead of its own plan. Returns one JSON object a line: with solve first {way (the steps handed on), left (steps the bot doesn't do), finished, steps}; what it did in order, {did (target, fight, talk, pickup, door, quest, chest, died, goal or way), tick, seconds, at [x, y, z], ...}; each time it got stuck, {stuck (no route, blocked, same spot, nothing to do, dead, no progress or out of time), why (what it was doing and why it couldn't, for nothing to do what the step waits for), at (where the hero stood), to (where it was going), goal, picture (a file)}; each goal {goal, reached, tick, seconds}; and last {world, goals, reached, ended (all goals reached, stuck, dead or out of time), ticks, seconds, deaths, fights, talks, pickups}. Then a picture from above each place it got stuck, the pieces' ids written on it.

Arguments:

- `world` (integer, needed): one of the user's worlds (91000 to 91999)
- `goals` (a list of strings, needed): the goals, each one string: quest NAME, quest ID, reach ID, reach X Y Z, fight ID, chests, items or talks
- `give` (a list of integers): items the hero starts with besides the kit, by number (the catalog's items; a weapon is put in hand)
- `solve` (boolean): follow the solve tool's way through for its quest goals instead of its own plan
- `ticks` (integer): the most game time it has, 60 ticks a second (default 36000, ten minutes)

## balance

Are a world's fights fair and its prices payable, for what the hero is likely to have by then: each fight (a spawner's waves, placed enemies together by alarm group or nearness, a boss) judged by the game's own numbers (the enemies' health, defence and strikes against the hero's weapon, armour, health and healing items from the start, the worlds before it in the campaign and what lies about before the fight), each price against the NeoPoints there are to find by then, and each time trial against the player bot's own time through it (part 75: a headless run of the game for each trial with a finish point, some seconds each; bot: false skips them). Run it after adding or changing enemies, spawners, bosses, shops or prizes, and fix its warnings before playing; the model leaves out dodging, blocking and Mote powers, so only fights far beyond what the hero has warn. Give world (one of the user's worlds, its file as it is; judged in the campaign's order when the user's campaign holds it, else from a new game), or campaign: true for the campaign's worlds in order. Returns one JSON object a line: first {balance (the worlds), start (what the hero starts with), fights, warnings}; each fight {fight (spawner, enemy, group or boss), world, id, ids, what, kit (what he has then), health, heals, seconds (to defeat them), damage (he would take meanwhile), verdict (fair, hard, too strong, weak or not judged), why, enemies (the numbers it went by: each kind's health, defence, weight and strikes)}; each price {price, world, id, item, name, when (the point by which there are that many NeoPoints to find; null: never), money}; each trial {trial, world, limit, bot (the player bot's seconds from its gate to its finish; null: not judged, why says why), verdict, why}; each warning {finding (fight, weak, price, shop or trial), world, id (the piece to change), message, fix (what to write)}; and each note {note, world, id}.

Arguments:

- `bot` (boolean): run the player bot through the time trials to judge their clocks (default true; false: the trials aren't judged)
- `campaign` (boolean): judge the user's campaign (the levels folder's campaign.txt), its worlds in order, instead of one world
- `world` (integer): the world's number

## quest_read

Read one of a world's quests as an outline: its name, about and reward, who gives it (giver: what sets it off in needs, what is said in say and ask, actions in do and after), and its steps in order (each: text, marker, reward, needs: one of talk, pickup, defeat, cleared, reach or on, with if, bring, count and once; and what is said when it is done). The outline is what quest_write takes: change it and write it back. Lines of the quest's own that an outline can't say are in kept, as the file writes them; they are written back as they are. Pieces are named by id; from (not read back) gives the world, the quest's id, each part's piece ids, and each named piece's line and name. A quest across worlds (given in one world, its steps done in others: part 124): give campaign: true (the campaign's worlds) or worlds: [...] instead of world, and the outline is the whole quest, its home (the world whose level holds its quest line), the giver and each step with its world, and kept lines as {world, lines}; from then has by_world, each world's parts, kept pieces and refs. Read the guide's sections Quests as outlines and Quests across worlds (resources/read neopets://guide). Returns one JSON object: the outline.

Arguments:

- `name` (string, needed): the quest's name, exactly as its quest line has it
- `campaign` (boolean): read the quest across the user's campaign's worlds (campaign.txt), as one outline
- `world` (integer): the world's number (or give campaign or worlds)
- `worlds` (a list of integers): read the quest across these worlds, as one outline

## quest_write

The preferred way to make or change a quest: write it as an outline, and it is compiled into the world's ordinary lines (its quest and steps, a talk with its nodes for each conversation, events for pickups, defeats, cleared waves, places reached and counts). outline is an object: {quest (its name), side, about, reward, at, make (pieces to make first, each part 67's add operation with a name: the outline names them by it; one of that name already there is used, not made again), giver {needs, speaker, say, ask, do, after}, steps [{text, marker, reward, needs {talk | pickup | defeat | cleared (+ wave) | reach (a piece or [x, y, z], + size) | on (any trigger's words) | if alone; if: [tests], bring: [[item, n]], count: a value to count pickups or defeats in, need, once}, speaker, say, ask, do, after}], kept}. A line said is "words" (the speaker's), ["hero" or "none" or a name, "words"], or {speaker, text, emote, hero, do}; a choice is {choice, say, ask, accept: true for the one that starts the quest or does the step}. Pieces are named by id or by their name in the Hierarchy. Writing over a quest of the same name replaces that quest's own lines (each part keeps its piece's id) and leaves the rest of the world alone. All or none: an outline with a mistake is refused with each {error, fix, part} and nothing is written. Only the user's worlds (91000 to 91999), unless allow_disc. Read the guide's section Quests as outlines first. Returns one JSON object a line: {outline, ok, world, written, replaced, id (the quest's), giver, steps [{step, id, counts}], made, reused, kept, removed, warnings, errors, finished (whether the solver finishes the world's quests), file, version}, then the solve tool's lines on the world as written. A quest across worlds (part 124; the guide's Quests across worlds): give campaign: true or worlds: [...] instead of world, and in the outline home (the world that holds the quest line; else the giver's), world on the giver, on each step and on each make (where its pieces are, its marker a piece there, named or by id), kept lines as {world, lines}. Its quest and step lines go in the home (a step done elsewhere says in WORLD), each talk and event in the world where it happens. All or none across the files: a mistake in any world's part is refused with {error, fix, part, world} and no file is written; else each file is written through a temporary file once all are ready, a version of each kept. Then {outline, ok, home, id, worlds, written, replaced, files [{world, file, written, version, giver, steps, made, reused, kept, removed, errors}], warnings, errors, finished}, and the solver's lines across the worlds (the campaign from its start, worlds from the first given).

Arguments:

- `outline` (object, needed): the quest as an outline (quest_read gives one to start from; the guide's Quests as outlines has a full example, Quests across worlds one across worlds)
- `allow_disc` (boolean): allow a world of the disc's file of changes
- `campaign` (boolean): write the quest across the user's campaign's worlds (campaign.txt)
- `world` (integer): the world's number (or give campaign or worlds)
- `worlds` (a list of integers): write the quest across these worlds

## world_reach

Where the hero can go in a world, as you can't play it: which places he gets to from its start (and the points other worlds send him to) by walking, jumping (the game's running jump: 3.2 up, 14 across), climbing (ladders, climbing walls and ceilings, ledges, grab lines, Rope Gun anchors), riding movers and taking doors or go actions within the world; which pieces he has to get to but can't (items, characters he talks to or fights, chests, dig sites, doors, event areas he walks into, bosses, breakables and spawners the story waits on), each with why and a fix ("lower piece 10 to the ground at X Y Z, or give him a way up...", "join it to where he goes (a bridge... from X Y Z)..."); and places he falls into and can't get back out of. Use it after building or moving things, before solve (solve and check use the same map: a quest step waiting on a piece out of reach says so). The world is loaded once (some seconds) and kept until its files change. With picture (or file or box), also a picture from straight above (the game run hidden, about a minute) with picture_grid's grid: green where he gets to, red ground he can stand on but can't get to, orange where he can't get back out, red rings on the pieces out of reach. Returns {reach: WORLD, from: [{name, at}], places, area, bounds, jump: {height, distance}, ways: {walk, drop, jump, climb, ride, door, rope}, pieces, reached: [ids], unreached: [ids], traps}, then one {problem: "unreached", id, kind, need, at, message, fix, to, nearest, distance} for each piece he can't get to (to: where to move it) and one {problem: "trap", at, area, box, in: {way, from, to}, pieces, message, fix} for each trap; with a picture, the image and its JSON line (kind reach, the grid's mapping, unreached: [{id, at, px}]).

Arguments:

- `world` (integer, needed): the world's number (one of yours, or a world of the disc)
- `box` (a list of numbers): the picture's x0, z0, x1, z1 (left out: round the level's pieces)
- `file` (string): keep the picture in this .png file (left out: not kept)
- `picture` (boolean): also take the picture (about a minute)
- `show` (boolean): show the game's window while the picture is taken

## world_place

Where a piece would go if you put it by something instead of by coordinates, without changing the world (a dry run: world_change with the same operations writes it). Each operation is world_change's add, move or turn with "place": {"near": ID or [x, y, z] or "start", "side": "front" (its own front: the way its turn faces), "behind", "left", "right" or "top", "gap": between their sides (default 1)}; {"wall": true (the nearest wall to where it is) or [x, y, z], "reach": how far to look (default 20)}: its back against the wall, facing out; {"ring": N, "round": ID or [x, y, z] or "start", "radius": R, "angle": the first's direction in degrees (0 is +z, 90 is +x)}: an add makes N of it; {"along": a path's id or [[x, y, z], ...], "every": N, "from": D, "count": N, "side": "left" or "right" (beside it, else on it)}: an add makes one every N units; {"at": [x, y, z]}; or no where at all (where it is). Any of them may add "facing": a piece's id, [x, y, z], "start" (the hero's start), "out" or "in" (away from or toward what it is put by: the ring's middle, the piece, the wall, the path), "along" or "back" (the way a path or ring runs), "same" (as the piece it is by); "within": how far it may be moved (default 20); "strict": true to refuse a spot that isn't free; "index": which of a ring's or path's spots a move takes. A thing that stands (a character, an item, a model, a chest, a lamp, ...) is set on the ground there, on dry ground that is level enough, clear of walls, solids and the other pieces (sizes from the level and the catalogue); when the spot asked for isn't, it goes to the nearest one that is and says so (moved: asked, distance, why), and whether the hero can get to it is said (reaches: false comes with a warning; the same map world_reach makes). An object without "op" is an add when it has kind or line, else a move of its id. The world and its map are made once (some seconds) and kept, as for world_query and world_reach. Returns world_change's answers, each operation's with placed: [{id, at, turn, facing, against, on, moved, reaches}] (ids when it made several), each "written": false, then {summary, ok, dry: true}.

Arguments:

- `world` (integer, needed): the world's number
- `ops` (any, needed): one operation with place ({"op": "add", "kind": "lamp", "place": {"ring": 8, "round": 3, "radius": 6, "facing": "out"}}), or a list of them tried in order, all or none
- `allow_disc` (boolean): allow a world of the disc's file of changes

## report

One report of a world (or of the user's campaign's worlds) that brings together what the other tools find, each run once: its pieces by kind, its quests and their steps (with how far the solver gets in each), the story flags and values it sets, tests and shows (with the game's own words for a story flag and the user's notes), check's problems (each with from: file, walk, text, solve or balance), the text that doesn't fit, solve's answer, balance's verdicts (the player bot through the time trials unless bot: false), where the hero can go (world_reach's map: the pieces he can't get to and the places that trap him, each with its fix; check and solve are given it too), a grid picture and world_reach's picture from above (picture: false skips them; a minute or so) and the tests the world keeps (tests: true runs them, as world_test does). Use it to see a world whole before and after a round of changes. It is written as a Markdown file for people and a JSON file beside it (in the levels folder's reports folder, or out). Give world, or campaign: true. Returns one JSON object a line: first {report (the worlds), of (world or campaign), name, summary {pieces, quests, errors, warnings, text_warnings, finished, solver_findings, fights (how many by verdict), balance_warnings, unreached, traps, tests, tests_passed, tests_failed}, markdown, json, pictures (files)}; then each section {section, ...}: for each world world {world, name, file, base, start, summary}, pieces {count, kinds {kind: n}, pieces [{id, kind, name, at}]}, quests {quests [{id, name, side, about, reward, steps [{step, text, marker, reward}], started, done, reached}]}, flags {flags [{flag, uses, set, cleared, tested, game, note, meaning}], values [{value, uses, set, tested, shown, note, meaning}]}, check {errors, warnings, summary, notes, problems [check's, + from: file, walk, text, reach, solve or balance]}, text {warnings}, reach {checked, from, places, area, ways, pieces, reached, unreached, traps, problems [world_reach's unreached and trap lines], picture {file, width, height, grid, unreached}} (checked: false and why when the world couldn't be loaded), picture {world, file, width, height, grid, pieces} (as the picture tool's grid view), tests {file, kept, tests, unreadable, ran, passed, failed, results}; then solve {solve, start, finished, goals, states, most, bound, way, quests, findings, notes} and balance {worlds, start, fights, prices, trials, findings, notes} for them all. Then each world's grid picture and its picture of where the hero can go.

Arguments:

- `bot` (boolean): run the player bot through the time trials (default true)
- `campaign` (boolean): report the user's campaign (the levels folder's campaign.txt), its worlds in order, instead of one world
- `out` (string): the folder to write the report's files in (default the levels folder's reports folder)
- `picture` (boolean): take a grid picture and a picture of where the hero can go of each world (default true; a minute or so each)
- `tests` (boolean): run the tests the world keeps (default false: they are listed)
- `world` (integer): the world's number

## world_test

Run the tests a world keeps beside its level file (WORLD.tests.txt in the levels folder), each answered pass or fail with what happened; with text, write the tests file first (refused, and nothing written, when a line can't be read). Keep a test for each thing a world must go on doing, and run them after every round of changes: they say at once what a change broke. The file: its first line `neo-rs tests 1`, then a test a line (# lines are notes), what to run, =>, and what should come of it, a name in quotes and a colon first if wanted: `playtest GOAL... [give ID...] [ticks N] [solve] => reached [within SECONDS] | not reached | stuck [WHY]` (the playtest tool's bot, headless; goals as playtest's, a quest's name in quotes), `solve [most N] => finished | not finished | quest "NAME" done | not done | started | not started | finding KIND | no finding KIND | no findings` (the solve tool), `script STEP; STEP; ... => TEST [and TEST...]` (the game run hidden with the world open: run_script's commands, play first to play it, then the level's tests as an event's if has them, such as flag 300 on and value gongs >= 3, looked at), `check => no errors | no warnings` (the check tool), `reach => everything | ID... | not ID... | no traps` (world_reach: he gets to every piece he has to, to these pieces, to none of them, or nothing traps him). Read the guide's section Tests kept with a world. Returns one JSON object a line: with text first {written (the file), tests, unreadable}; then each test {line, test, name, kind, expect, pass, got (what happened in words), seconds, ...: a playtest's ended, reached, goals, game_seconds, stuck; a solve's finished, findings; a script's holds [{test, holds, now}], exit; a check's errors, warnings; a reach's reached, unreached, traps}, a line that can't be read {line, test, pass: false, error, fix}; and last {world, file, tests, passed, failed, unreadable, seconds}.

Arguments:

- `world` (integer, needed): the world's number
- `run` (boolean): run the tests (default true; false with text only writes them)
- `text` (string): the tests file's whole text to write first (its first line neo-rs tests 1)

## template_list

List the templates: ready-made sets of pieces with blanks to fill in (a fetch quest, an escort, an arena of waves, a shop with its keeper, a village square, a time trial, a treasure hunt, a locked door with its key, and any the user or an AI wrote). Use it before template_make to see each template's blanks. Returns one JSON object a line: {template (its name), file, about (what it makes), blanks: [{name, type (whole, number, text, piece, or a catalogue kind: character, item, model, chest, effect, music, world, ...), needed (true: no default, it must be given), default, min, max, piece (the template's own piece id that a piece already in the world may stand in for), about}]}; a template that can't be read is {template, file, error, fix, line}.

No arguments.

## template_make

Fill in a template (template_list lists them) and put it into a world: the quickest way to add a whole working quest, fight, shop or place. Its pieces go about the point at (the template's 0 0 0), turned by turn degrees, with new ids (the world's next free ones); values gives the blanks (by name; a blank left out takes its default): a number, words, a catalogue thing's numbers ("914 0" or [914, 0]) or its name (the catalogue's or the user's own, part 71), or a piece already in the world by its id or Hierarchy name ("piece 12", or a name) for a blank that may stand in for one of the template's pieces (that piece isn't made, the template's lines name the world's). All or none: a missing blank, a value of the wrong type, a name that names nothing or two things, or a line the level checker refuses is answered with each {error, fix, blank, line} and nothing is written. Only the user's worlds (91000 to 91999), unless allow_disc. Read the guide's section Templates. Returns one JSON object a line: {template, ok, world, written, at, turn, ids (the new pieces), made [{id, piece (its id in the template), kind, name}], stand_ins [{piece, id, blank}], blanks {name: value as filled in}, warnings, errors (the world's error count after it), finished (whether the solver finishes the world's quests), file, version}, then the solve tool's lines on the world as written. A quest across worlds (part 125: a template template_list marks outline: true, such as errand, gather, favours, opening and reply, shaped as the game's own quests are): give campaign: true (the user's campaign's worlds) or worlds: [...] instead of world and at; its outline is filled in (its world blanks name the worlds each part is in) and written over those worlds as quest_write writes one, all or none across the files, and the answer is {template, ok, worlds, outline (the quest's name), home, blanks, written, errors, finished (the solver finishes this quest), all_finished (one way finishes every quest of the worlds; with several that search may stop at its bound)}, then quest_write's lines (its files and the solver's lines across the worlds); refused, quest_write's refusals {error, fix, part, world} or the template's {error, fix, blank, line}, then {template, ok: false, worlds, written: false}.

Arguments:

- `template` (string, needed): the template's name, as template_list gives it
- `allow_disc` (boolean): allow a world of the disc's file of changes
- `at` (a list of numbers): [x, y, z]: where the template's 0 0 0 goes (world_query's height gives the ground's y)
- `campaign` (boolean): a quest across worlds (an outline template): written over the user's campaign's worlds
- `turn` (number): degrees the template is turned about the up axis (0 when left out)
- `values` (object): the blanks' values by name: {"giver": "Lucy", "count": 4, "item": [153]}
- `world` (integer): the world's number (a template of pieces)
- `worlds` (a list of integers): a quest across worlds (an outline template): written over these worlds (the first holds the quest's line unless the outline says)

## notes_read

Read the story notes before writing a world's quests, characters or lines, so that they fit the rest of the user's story: the notes of the user's campaign (campaign: true), or of a world (the campaign's notes when the campaign holds it, else the world's own). Returns one JSON object: {notes (campaign or the world), of (campaign or world), file, exists (false: there are none yet, and what follows is empty), worlds (the worlds they are about), title, story (the story so far, free text), places [{world, name, line}], characters [{name, line, who, talks, knows, lives}] (each with their sheet: who they are, how they talk, what they know, the world they live in), flags [{flag, meaning}], values [{value, meaning}], style (how names and lines are written), sections [{heading, text}] (the user's own), unreadable [{line, text, why, fix}] (lines of the file that couldn't be read), unnoted {flags, values} (what the worlds' levels use that the notes give no meaning: add them with notes_write)}.

Arguments:

- `campaign` (boolean): the user's campaign's notes
- `world` (integer): a world's number: the notes it is in

## notes_write

Add to or change the story notes after writing: a story flag's or value's meaning for each one the world now sets or tests (check warns of a flag set or tested with no meaning, once there are notes), a character and their line, a world's line among the places, a paragraph added to the story so far, the style. changes is a list, all made or none (the first refused is said, with its index as change): each {"story": TEXT, "add": true} (add false or left out: the story so far replaced), {"style": TEXT, "add": true}, {"title": TEXT}, {"place": WORLD, "line": TEXT}, {"character": NAME, "line": TEXT} (and their sheet's "who", "talks", "knows": TEXT and "lives": WORLD, any of them), {"character": NAME, "remove": true}, {"flag": N, "meaning": TEXT}, {"value": NAME, "meaning": TEXT}, {"section": HEADING, "text": TEXT} (a section of the user's own), or one string of --level-notes' words ("set flag 300 the sword is mended"); an empty text, or remove: true, takes an entry away. Or text: the whole file at once (Markdown; notes_read's fields are its sections). The file is made when there is none. Give world or campaign: true as notes_read does. Returns {notes, ok, file, written (false: nothing changed), made, done (what each change did)} then the notes as notes_read gives them; refused: {error, fix, change} and {ok: false}.

Arguments:

- `campaign` (boolean): the user's campaign's notes
- `changes` (a list): the changes, in order, all or none
- `text` (string): instead of changes: the notes file's whole text
- `world` (integer): a world's number: the notes it is in

## talk_read

Read a character's conversation back as an outline (the same JSON talk_write takes: change it and write it back), with the character's sheet from the story notes (who they are, how they talk, what they know, where they live) when the notes have one. character is the character's id or name in the Hierarchy, "talk ID", or "town NAME" for a disc world's townsfolk. Returns one JSON object a line, one for each of the character's talks: {talk (the character), id, if, once, at, speaker, say, ask, go, do, parts, from: {world, id, nodes, character: {id, name}}, sheet: {name, line, who, talks, knows, lives}}; or {error, fix}.

Arguments:

- `world` (integer, needed): the world's number
- `character` (string, needed): the character: its id or Hierarchy name, "talk ID", or "town NAME"

## talk_write

The preferred way to give a character something to say: write the conversation as an outline, and it is compiled into the world's talk and its nodes. outline is an object: {talk (the character: its id or Hierarchy name, or "town NAME"), id (a talk to write over; left out: the character's talk with the same if, else a new one), if [tests], once (true, or "ever"), at [x, y, z] (where the hero talks from; left out: before the character), speaker (the name over the box; left out: the character's), say [lines], ask [choices], go (a part's name, or "end"), do [effects], parts [{part (a name), say, ask, go, do}], split}. A line is "words" (the speaker's), ["hero" or "none" or a name, "words"], or {speaker, text, emote, hero, do}; a choice is {choice (its words), say, ask, go, do}: two choices are the game's question (Circle, Triangle), three or four a list under the last line. An effect is {"flag": N} (or "on": false), {"set": NAME, "to": N}, {"add": NAME, "by": N}, {"give": ITEM, "count": N}, {"take": ITEM}, {"money": N}, {"quest": NAME} (starts it), {"quest": NAME, "step": N|"next"}, {"quest": NAME, "done": true}, or an action as the file writes it. Every line is measured as the game draws it: a line too long for the dialogue box is refused with its pieces that fit as the fix (or split into them with split: true), a choice or a name too long with what fits. All or none: an outline with a mistake is refused with each {error, fix, part, line} and nothing is written. Only the user's worlds (91000 to 91999), unless allow_disc. Read the guide's section Characters with a voice first. Returns {talk (its id), ok, world, written (false: it was already so), replaced, nodes, parts [{part, node}], split [{part, line, into}], warnings, errors (the world's error count after it), file, version}; refused: each {error, fix, part, line}, then {talk, ok: false, world, written: false}.

Arguments:

- `world` (integer, needed): the world's number
- `outline` (object, needed): the conversation as an outline (talk_read gives one to start from; the guide's Characters with a voice has a full example)
- `allow_disc` (boolean): allow a world of the disc's file of changes

## world_layout

Lay out a place in one of the user's worlds in a few big steps instead of piece by piece, all or none: each step's pieces go in through world_change's operations (each checked) on the world as the steps before left it, and nothing is written unless every step goes in. steps is a list, each {"step": ...}: ground {describe: words from a small fixed vocabulary, a comma between shapes ("valley north-south, river in it, hills east"; shapes valley, hill, hills, ridge, plateau, river, lake, flat; a line runs north-south, east-west, northeast-southwest or northwest-southeast; where: north, south, east, west, the corners, middle, "in it" (in the shape before), "at X Z"; small, medium, large; low, high; deep, shallow; width, radius, length, height, depth N), or shapes: [{shape, run, where, at [x, z], size, count, width, radius, length, height, depth, deep}]; area [x0, z0, x1, z1] (default -150 -150 150 150; north is -z, east +x), cell (1, 2, 4 or 8), base (the ground's height elsewhere, 0), keep (add to the heights there are), names (the rivers' and lakes' names)}: the world's sculpted ground made by the guide's rules, a sheet of water in each river and lake (deep water kills: a river is waded unless deep), the hero's start set on the new ground. Lay the ground first. sketch {grid: rows of characters, the first row the north ('-' a street east-west, '|' north-south, '+' a crossing, '#' a room, 'D' its door, 'P' a plot, '.' open), cell (units a character, 4), at [x, z] (the grid's middle); or rooms [{at [x, z], size [w, d] or rect [x0, z0, x1, z1], door: a side}], streets [{points [[x, z], ...], width, look}], plots: [{at, size, facing}] or a rule along the streets {size [w, d], gap, every, side: both, left or right, most}; street {look, width}; kit: a disc world's number (its building kit's wall, floor and roof, --level-catalog kits) or {pack, wall, floor, roof}; roof: true; mark: paint (each plot painted) or point; level: false to leave sculpted ground under rooms and plots as it is}: rooms of kit walls (a door gap on the side nearest a street) and a floor, each with a point outside its door named "Room N"; streets as paths named "Street N"; plots for houses facing their streets, each with a point at its middle named "Plot N". path {from, to, via [...]: each [x, z], [x, y, z], a piece's id, "start" or a piece's name ("Plot 2", "Room 1"); width (2), look (dirt, gravel, sand, stone, cobbles, planks, grass, snow), name, step (the grid it is found on, 1)}: a path on the ground round walls, solids, deep water and steep ground, kept half its width clear of them (tight: true when only a way the hero fits along was found), gentle and dry ground taken first. scatter {thing: an add operation's keys without its place ({"kind": "lamp"}, {"kind": "scenery", "scenery": [PACK, TREE, LEAF, PIECE], "solid": "box"}, {"kind": "model", "model": [PACK, OBJECT]}, or foliage {"kind": "plants", "world": PACK, "key": KEY}: one plants piece), count, area [x0, z0, x1, z1] or {round [x, z], radius}, seed (the same seed and rules give the same places), apart (least distance between them; default its size), size (its footprint, 1), paths (off (default) or any), path_gap, water {near: D} or {away: D}, slope (steepest degrees), near / away [[a piece's id, a name or [x, z], distance], ...], turn ("random" or a yaw), scale [least, most], lift (height over the ground; a lamp's light 3), tries, keep_out (false: also in the layout's rooms and plots)}: as many as keep to the rules, each where a thing stands (dry, level enough, clear). Read the guide's section Laying out a place. Returns one JSON object a line: each step's {step, kind, ok, ids, ...} (ground: cell, area, shapes as worked out, water [{id, name, at, size, turn, deep}], lowest, highest, start; sketch: rooms [{room, rect, door, door_at, y, ids}], streets [{street, id, from, to, width, length}], plots [{plot, id, ground, at, size, facing, street}], levelled; path: id, points, ends [from, to], length, steepest, wading, tight, moved; scatter: placed, asked, tried, refused {rule: n}, at [...]), then {summary, ok, world, steps, written, dry, file, land, version, ids, errors, warnings, plots [{plot, id, at, reached}] (part 74: whether the hero gets to each plot from his start), unreached_plots}; a step that fails is {error, fix, step, op}. dry: true tries it without writing. Some seconds (the world is loaded; the reach of the plots is worked out).

Arguments:

- `world` (integer, needed): one of the user's worlds (91000 to 91999)
- `steps` (any, needed): the steps in order: [{"step": "ground", "describe": "valley north-south, river in it, hills east"}, {"step": "sketch", "grid": [...], "kit": 684}, {"step": "path", "from": "Plot 1", "to": "Plot 4"}, {"step": "scatter", "thing": {"kind": "lamp"}, "count": 8, "area": [-40, -40, 40, 40], "apart": 10}]
- `dry` (boolean): try it without writing anything
- `reach` (boolean): whether to work out if the hero gets to each plot (default: when plots are made)

## world_interior

Make an interior for a house's door in one of the user's worlds, linked both ways, all or none: a new world of the user's with the interior line (entered through the door as the game enters its interiors: an 18-frame fade to black, the hero held, the interior camera inside, an 18-frame fade-in; leaving by its door out brings him back out in front of the door he went in by, facing away), its walls of a building kit's walls in rows up to its ceiling, its floor and a ceiling of the kit's floor, a dim warm ambient and warm lamps under the ceiling, the door out (exit) in a gap of its front wall with an invisible wall behind, and a point named Entry 5 inside facing in (its start). The outside door is sent to Entry, and a point 5 out from the door on the side away from the house ("Back from NAME") is added for the door out. The size is size [width along the door, depth, height] when given, else like's (a game interior measured from its scenery), else the house's (the floor or model behind the door, measured with the catalogue's sizes), else 16 x 12 x 8; held to 6..80 across and 7..16 high. The kit is kit's (a disc world with a kit, --level-catalog kits), else like's, else the catalogue's first. like also takes the game interior's light and haze. into sends the door to an interior made already (its point named Entry) instead: several doors, even of different worlds, may share one interior, and each comes back out at its own door. Read the guide's section Houses you can enter. Returns one JSON object: {ok, outside, door, interior, made, entry, way_out, back, back_at, size, size_from (size, like, house or default), house {id, width, depth, height} or null, kit, like, light, haze, lamps, pieces, dry, written, files, version (the outside's version kept), errors, warnings, notes}; with into: {ok, outside, door, interior, made: false, entry, ...}. dry: true says what it would make without writing.

Arguments:

- `world` (integer, needed): the outside world, one of the user's (91000 to 91999), with the house's door
- `door` (integer, needed): the id of the door piece the house is entered by (door ID go ... at X Y Z turn YAW 0 0 size 3 4 1; where it goes now is replaced)
- `dry` (boolean): say what it would make without writing anything
- `into` (integer): an interior made already to send the door into, instead of making one
- `kit` (integer): the disc world whose building kit it is built of (--level-catalog kits)
- `like` (integer): a game interior (a disc world, --level-catalog world) whose size, light, haze and kit it takes
- `name` (string): the interior's name
- `size` (a list of numbers): [width along the door, depth, height]

## world_propose

Propose changes to a world instead of making them: world_change's operations (the same ops, places included) checked as a dry run and kept beside the level as a proposal (WORLD.proposal.json), nothing written into it. The user sees the proposal over the world in the level editor (new pieces see-through in green, changed ones outlined in orange with a moved one's old place faint, removed ones crossed out in red) and accepts or rejects each change in its Proposal panel; what is accepted is written as one batch (one undo step), what is rejected dropped. Use it for changes the user should look at first: a big round of changes, ones you aren't sure of, or when asked to. Each operation is one change; a change that needs another (a talk on a character another change adds, a node on a new talk) is accepted with it, and rejecting one rejects the changes that need it. A new proposal replaces the one waiting. With the live link on (live_state) the open editor shows it at once, else when it next looks (at most a moment). There is no tool to accept: the user decides; proposal_read says what is still waiting and the world's file what went in. Returns world_change's answers for each operation (each "written": false) with its change: {change (its number), what (in words), adds, changes, removes (piece ids), settings (it changes the world's settings), needs [{change, why}], ops (what accepting it writes)}, then {summary, ok, written: false, proposed, proposal (its file), changes, replaced (how many changes the proposal it replaced had), shown (whether the editor shows it now; null without the live link), errors, warnings}.

Arguments:

- `world` (integer, needed): the world's number
- `ops` (any, needed): one operation, or a list of them, as world_change takes them: each one change of the proposal
- `about` (string): what the changes are for, in a few words, shown above them
- `allow_disc` (boolean): allow a world of the disc's file of changes

## proposal_read

The proposal waiting for a world (world_propose made it; the user accepts or rejects its changes in the editor): what is still waiting. Returns one JSON object a line: {world, proposal (its file, or null when none is waiting), by, about, made (seconds since 1970), changes (how many)}, then each change {change, what, adds, changes, removes, settings, needs [{change, why}], asked (the operation as given), ops (what accepting it writes), lines (its pieces' lines as they would be)}.

Arguments:

- `world` (integer, needed): the world's number

## proposal_clear

Take back the proposal waiting for a world (world_propose's) whole: none of its changes go in, its file is removed and the editor stops showing it. Returns {world, cleared (how many changes it had)}.

Arguments:

- `world` (integer, needed): the world's number

## world_copy

Make a new world of the user's that is an editable copy of a world of the disc: the world's land with its own level script kept (base PACK script), so its characters talk, its doors open and its story events and flags run as in the game, and the user's pieces and events run beside them. land: the world of the disc (catalog world; 1023 is Meridell Village). world: the new world's number (left out: the first free). import: bring the land's own characters standing there in as pieces that stand in for them (moved, renamed or taken out by the user, the script still drives them by their entity, as own) and its entries as points; the game runs hidden for about 20 seconds. Without import it is written at once (no window). Then script_info lists the script, its file's script trigger N off and script character REGION RECORD off lines switch parts of it off, and check warns where the user's changes and the script clash. Returns {world, land, name, file, kept, pieces, characters, points}.

Arguments:

- `land` (integer, needed): the world of the disc to copy (catalog world)
- `import` (boolean): bring the land's characters in as pieces that stand in for them (the game runs hidden)
- `show` (boolean): show the game's window while it runs (with import)
- `world` (integer): the new world's number (91000 and up; left out: the first free)

## script_info

What a world of the game's own level script does, for an editable copy of it (world_copy) or a world of the disc itself: found by running the script with many sets of story flags (what a flag set only in a state those don't make isn't listed). world: one of the user's worlds on a disc world's land (what of the script it keeps, switches off and stands in for is said) or a world of the disc. Takes a few seconds; no window. Returns one JSON object a line: {world, land, area, kept, samples, triggers, characters, objects, flags, doors, found}, then each trigger {trigger, routine, at, shape, size, does (in words), reads, sets, clears (story flags), characters (entity ids), objects, lines [{line, speaker, text}], scene, hero_to, off}, each door and other hook {door|hook, does, reads, sets, clears, characters, objects, lines, scene}, each character {character (its entity), region, record, name, at, talk (its talk routine), says (lines), used_by [{by, how}], off, taken_by (the piece that stands in for it)}, each placed object it acts on {object, at, used_by, hidden, moved}, each story flag {flag, read_by, set_by, cleared_by}.

Arguments:

- `world` (integer, needed): one of the user's worlds on a disc world's land, or a world of the disc

## world_style

How a world of the disc is dressed, measured from the user's disc (this build's own measure, not the game's): the things it stands about its ground (its foliage, placed objects and the pieces of its scene that stand on the ground, and its point lights), each kind with how many there are on each 1000 square units of open ground within 10 of its things (its dressed part), how far each stands from the next of its kind (least, quarter, middle, three_quarters, most, mean; even: their spread over their mean), spread (the mean nearest distance over a random scatter's: under 0.7 in clumps, over 1.4 evenly spaced) and its clumps, what they stand by (shares: path, wall, water, open), the slope under them, how they are turned (along a path, square to a wall, square to the world, random; for placed objects) and how high they stand over the ground (lift: a light's height); its buildings (the ground its walls close in) and their doors, what stands round them (in groups by their doors, at their corners, along their walls) and its fences in runs. Kept beside the levels once measured (styles/PACK.txt); again: true measures it again. picture: true (or file) measures it again and returns the grid picture from above of the 120 by 120 square round its thickest dressing (or of area), its buildings framed red, their doors blue, its fence runs yellow and each thing a dot of its class's colour (the game runs hidden, about 15 to 30 seconds). Read the guide's section Dressed like the game. Returns one JSON object a line: {style: PACK, world (its name), area, box, paths, path_length, dressing_apart, left_out, thickest}, a line for each class {class: tree, plant, grass, light, fence, rock or prop, count, kinds, per_1000, apart, spread, spread_words, clumps, stands}, a line for each kind kept (the six of each class there are most of) {thing: its add operation's keys, name, class, count, per_1000, size, apart, spread, spread_words, clumps {count, mean, radius, alone}, stands {path, wall, water, open}, slope [middle, most], turn, turned, lift, long}, then {buildings: {count, size [long, short], apart, doors}}, {groups: {buildings, outline, door, corner, wall, size, single, same, gap, kinds [[kind, n], ...]}}, {fences: {runs, pieces, step, alone, house, path}}, then {summary, ok, style, classes, kinds, kept, file; with a picture picture, picture_file, grid}. A few seconds the first time (the world is loaded and read); at once after.

Arguments:

- `world` (integer, needed): a disc world's pack (Meridell Village is 1023; catalog kind world lists them)
- `again` (boolean): measure it again instead of using the kept measurement
- `area` (a list of numbers): [x0, z0, x1, z1]: the part the picture shows (left out: 60 each way round its thickest dressing)
- `file` (string): a .png to keep that picture in
- `picture` (boolean): measure it again and return the grid picture round its thickest dressing, its buildings, doors, fence runs and things marked

## world_dress

Dress one of the user's worlds in the style of a world of the disc (world_style's measure of it): first the world's sky, haze, character lights and music from the style world where the world still has the defaults (settings: false leaves them), then a building of the style world copied whole onto each of its empty plots (its scene round the building's middle, turned square with the plot and shrunk no more than it must; a room of a building kit when the style has no building to copy; houses: false leaves the plots empty), the style's fences in runs (end to end, turned along the run) round the plots with a gate at the front and beside the paths, and groups of the style's things round each building (by its doors, at its corners, along its walls) as the style's stand round its buildings; then for each kind the style keeps (grass left out; fences laid in runs left out), as many as its density gives on the place's ground (as the style's densities are of: dry ground within 10 of its paths, rooms, plots and things, or the area's open ground when that is more; the area left out: the box round the world's pieces), shared out as the style's stand: beside the world's paths (by their length), round its houses and plots (rooms and plots a layout made), by its water, and on its open ground, in clumps where the style's stand in clumps; each put by part 83's scatter rules (on ground it stands on, off paths, rooms and plots, kept apart as the style's are, and from what the other kinds put down), turned as the style's are (along the path, facing out from the house, square, or random), a light as high over the ground as the style's; then each bare patch left (farther than 10 from everything) gets a plant of the style's commonest kind, and (with no area) a belt of the style's commonest tree in rows round the place (belt: false leaves it out). All of it goes in through world_change's operations, all or none (dry: tried without writing; propose: kept as a proposal for the user to accept, as world_propose). Then look at it with world_looks or picture. Read the guide's section Dressed like the game. Returns one JSON object a line: the settings {order, settings, from, ops, ids}, each house copied {order, house, on, copy, reach, size, turn, footprint, high, ops, ids} (or of a kit {order, house, on, box, size, door, door_at, kit, interior (how to go in, part 104), ops, ids}), each run of fences and each order {order, thing, name, class, where, asked, placed, apart, turned, ops, ids, short (when fewer found room)}, each building's groups {order, where, groups, asked, placed, things, ops, ids}, an operation's {error, fix, op} when one failed, then the batch's summary {summary, ok, world, ops, written, file, version, errors, warnings, like, dressed, houses, orders, area, open, basis} (proposed, proposal, changes with propose).

Arguments:

- `world` (integer, needed): one of the user's worlds (91000 to 91999)
- `like` (integer, needed): the disc world whose style it takes (Meridell Village is 1023)
- `about` (string): a proposal's words ("dressed like world PACK")
- `again` (boolean): measure the style again first
- `area` (a list of numbers): [x0, z0, x1, z1]: the part of the world to dress (left out: round its pieces)
- `belt` (boolean): a belt of the style's trees round the place (true; false leaves it out)
- `density` (number): times the style's density (1; 0.05 to 4)
- `dry` (boolean): try it without writing anything
- `houses` (boolean): put a house on each empty plot (true; false leaves the plots empty)
- `most` (integer): the most things it puts down (400)
- `propose` (boolean): keep it as a proposal for the user to look at first (world_propose)
- `seed` (integer): the same seed, style and world give the same places (1)
- `settings` (boolean): the world's sky, haze, lights and music from the style world where it has the defaults (true; false leaves them)

## world_looks

How one of the user's worlds looks (this build's own rules): bare patches (open ground farther than a gap from everything: 12 units, or with like 10, the reach the style's densities were measured within), pieces floating over the ground or sunk into it (by the ground under them as part 68's height reads it), solids inside each other (their boxes going into each other more than a corner's), things of one kind in grid rows (too evenly spaced: placed by a program), and dark patches where the hero walks (within 10 of a path, a house or a plot, beyond 0.9 of every light's radius; only when the world has lights). Each finding says where and how to put it right (an operation to send when there is one). picture: true (or file) marks them on the grid picture from above (bare orange, dark blue, rows violet, floating, sunken and inside ringed red; the game runs hidden, about 15 to 30 seconds), which comes back as an image. Read the guide's section Dressed like the game. Returns one JSON object a line: each finding {finding: bare, floating, sunken, inside, too_even or dark, at, ids, about, fix, box, op; a bare patch's square_units}, then {summary, ok, world, findings, counts, bare_area, box, like, picture, file, grid}.

Arguments:

- `world` (integer, needed): one of the user's worlds (91000 to 91999)
- `area` (a list of numbers): [x0, z0, x1, z1]: the part to look at (left out: round its pieces)
- `file` (string): a .png to keep the marked picture in
- `like` (integer): a disc world whose style the bare patches are judged by
- `picture` (boolean): mark the findings on the grid picture and return it

## game_quests

The game's own quests, read from the disc's quest table, to learn how they are shaped before writing quests in their spirit (read the guide's How the game's quests are shaped first; never copy the game's quests, names or words into a world). Each quest is the rows that share a title: its steps in the journal's words, each with its kind (this build's reading of the words: talk, fetch, deliver, defeat, reach, find, rescue, task, cutscene, other), its start and done flags, its map marker and the area it shows in with the disc's worlds of that area; the flags that start, move on and finish the quest; its areas, how often it moves between them and whether it comes back; the characters and items its words name; and the quests it follows, starts during, leads to and opens with. side: true lists side quests only, false story quests only; words: only quests whose name has them all; summary: true only the last line. Returns one JSON object a quest, {quest, side, act, rows, shape (one step, chain, parallel or mixed), flags {start, advance, finish}, steps [{row, text, kind, start, done, listed, marker (story, side or null), area, area_name, map [x, z], worlds, characters, items}], areas, area_changes, returns, worlds, characters, hand_ons, items [{item, name}], money, gives (null: not known), after, during, leads_to, opened_with}, then the summary {quests, story, side, steps, of, survey {all, story, side: steps_per_quest, areas_per_quest, shapes, acts, step_kinds, markers, returning, after_another, during_another, opened_together, leading_on, with_characters, with_hand_ons, with_items, with_money, title_words, step_words}, lines (the game's talk lines' words: median, most, count), known, unknown (what the disc's data doesn't say: rewards, which world sets each flag), notes}.

Arguments:

- `side` (boolean): true: side quests only; false: story quests only; left out: both
- `summary` (boolean): only the summary line (the survey), no quest lines
- `words` (string): only quests whose name has all these words (any case)

## quest_map

The quest map of the campaign (campaign: true) or of worlds (worlds: [...]): one graph of how its story hangs together, and its picture. Nodes: each world (an interior with the world it is inside), each quest and its steps (each step in the world it is done in), each event and talk that touches the story (its trigger, tests and actions in short), each story flag and value (with what the story notes say it means), and the game's own script hooks that set or read them in a world of the disc or a copy that keeps its script. Edges: doors, trips and joins between worlds; each step to the next; what starts each quest and moves each step on; what sets, clears and reads each flag and value. Problems, each with a fix and, where it is plain, the operations that make it (each with its world, for world_change): a flag tested on that nothing sets, a flag or value set that nothing reads, a step whose world no door, trip or join reaches from the world of the step before, a step nothing moves on, a quest nothing starts, a step the solver finds no way to. quest narrows it to one quest and what touches it; flag to one flag (its number) or value (its name). Look at it after writing a quest across worlds. Returns {graph, name, worlds, start, quest, flag, nodes, edges, problems, errors, solved, picture}, then each node {node, kind, label, world, id, step, detail, meaning, game, inside, reached}, each edge {edge, from, to, label}, each problem {problem, node, world, id, level, message, fix, ops}; then the picture (worlds side by side, flags as circles between them, arrows coloured by kind, problems in red).

Arguments:

- `campaign` (boolean): the campaign's worlds (the levels folder's campaign.txt)
- `file` (string): keep the picture in this .png file (default: the reports folder's quest-map.png)
- `flag` (integer or string): only this story flag (a number) or value (a name) and what touches it
- `picture` (boolean): give the picture back (default true)
- `quest` (string): only this quest and what touches it
- `solve` (boolean): run the solver to mark the steps it reaches (default true)
- `worlds` (a list of integers): these worlds instead
