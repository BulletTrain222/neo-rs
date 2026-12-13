# Making levels: a guide for AIs (and people)

A level is a plain text file, one thing per line. You write the file; the tools check it, show you a picture of it,
and play it. Nothing here needs the mouse. This guide is complete: every kind of line and every command is below.
`neopets-app --level-help` prints it.

## Start here

Work in small pieces, going round five steps: **make** a little, **look** at it, **check** it, **play** it, then
**fix** what you found and go round again. The table gives the tools for each step, as commands
(`neopets-app --level-...`) and as the MCP server's tools (The MCP server, below). `neopets-app --level-tools` prints
every MCP tool with what it does and its arguments; docs/LEVEL-AI-TOOLS.md is the same text. The two worked examples
at the end of this guide go the whole way from nothing: a quest across three worlds, and a village dressed like
Meridell Village.

| Step | Commands | MCP tools |
| --- | --- | --- |
| Learn what there is | `--level-catalog`, `--level-sheet`, `--level-schema`, `--level-name`, `--level-notes`, `--level-game-quests`, `--level-style`, `--level-script-info`, `--level-text-fit`, `--level-templates` | `catalog`, `contact_sheet`, `schema`, `names_find`, `names_unnamed`, `name_set`, `name_clear`, `notes_read`, `game_quests`, `world_style`, `script_info`, `text_fit`, `fonts`, `template_list` |
| Make | `--level-new`, `--level-copy`, `--level-import`, `--level-layout`, `--level-interior`, `--level-dress`, `--level-make`, `--level-quest`, `--level-talk`, `--level-op`, `--level-place`, `--level-proposal`, or write the file | `world_new`, `world_copy`, `import`, `world_layout`, `world_interior`, `world_dress`, `template_make`, `quest_write`, `talk_write`, `world_change`, `world_write`, `world_place`, `world_propose`, `proposal_read`, `proposal_clear`, `notes_write` |
| Look | `--level-shot`, `--level-looks`, `--level-query`, `--level-reach`, or read the file | `picture`, `picture_grid`, `picture_piece`, `world_looks`, `world_query`, `world_reach`, `world_read`, `quest_read`, `talk_read` |
| Check | `--level-check`, `--level-solve`, `--level-balance`, `--level-graph`, `--level-report`, `--level-test`, `--campaign-check` | `check`, `solve`, `balance`, `quest_map`, `report`, `world_test` |
| Play | `--level-script`, `--level-playtest`, `--level-live` | `run_script`, `playtest`, `live_state`, `live_picture`, `live_select`, `live_play`, `live_stop`, `live_read` |
| Keep | `--level-export` | `export` |

Fixing is the same tools again: each problem `--level-check` finds comes with a `fix` line saying what to write
instead, and a picture shows what to move. Read a kind of line's section below before you first write one. Before you
say a level is done, go through Before you say a level is done, below. For Claude Code, docs/level-skill/SKILL.md is
a skill that teaches this loop (copy its folder into `.claude/skills/` to use it).

## The way to work

1. **Make a world**: `neopets-app --level-new "Windy Meadow"` prints its number and file, for example
   `91003 private/levels/91003.txt`. The user's worlds are 91000 to 91999 and start as a flat 1200 by 1200 floor.
   (A file named after a world of the disc, such as `private/levels/909.txt`, changes that world instead.)
2. **Find what to put in it**: `neopets-app --level-catalog` lists the kinds; `--level-catalog item coin`,
   `--level-catalog character enemy`, `--level-catalog line 909` give the numbers the file uses.
   `--level-catalog door 1023` lists a world's doors (`door PACK N at ... size W H 1, PROMPT, to WORLD...`: the
   place a door piece takes, and the worlds it can lead to by the story's flags) and `--level-catalog entry 1023`
   its entry records (`entry PACK N at X Y Z turn YAW 0 0`).
3. **Write the file** (the lines below). Add to it in small steps.
4. **Check it**: `neopets-app --level-check 91003`. Each problem comes as `FILE:LINE: error|warning: what and how to
   fix it`. The exit code is 1 while there are errors. Fix every error; read every warning.
5. **Look at it**: `neopets-app --level-shot 91003 top private/shots/top.png` (a picture from above with each
   piece's id written on it). `all` instead of `top` looks from the side, `camera 5` through camera 5, and
   `X Y Z X Y Z` from a point at a point. Open the picture and look.
6. **Play it**: write a script (below) that opens the world, plays it, presses buttons and takes pictures:
   `neopets-app --level-script private/shots/try.txt`. Add `--show` to watch it in a window.

To build on the game's own land instead of a flat floor: `neopets-app --level-import 1023` makes a new world of
yours on world 1023's land (Meridell Village here: `--level-catalog world` lists the disc's worlds), with the
characters and items the game puts there written into its file as pieces, and prints its number and file. Its
doors come too, as `door ID land N` pieces (the land's own doors, below), and so do its arrival spots: entry 0 and
each entry record standing at a door, as points named "Entry N". Its shops come as the items the game has put out
for sale there, each with the price it asks now (`price P`), and a `shop` piece named "Shop N" round each group of
them, kept by the character brought in that stands nearest it (within 10). What the game doesn't put out at that
moment isn't brought (equipment no better than the hero's, an item he holds as many of as he may), and a price the
game has raised for now (the x4 of some Meridell shops before the Black Knight) is brought as it stands. Its pieces
are yours to move, change or delete like any other. Its chests, save points and breakables come with the land
itself.

To keep the game's own level script too, so its characters talk, its doors open and its story runs as in the game
beside your pieces: `neopets-app --level-copy 1023` (An editable copy of a game world, below).

Pieces to reuse (part 33): a prefab is a file in the levels folder's `prefabs` folder (private/levels/prefabs),
and the editor's clipboard is `clipboard.txt` beside the levels. Both are copied pieces' text: a first line
`neo-rs pieces 1`, then `from WORLD` (the world they were copied from), `middle X Y Z` (a prefab's is 0 0 0, its
pieces placed about it), then the pieces' lines as a level file has them (with their `name`, `node` and `animname`
lines). You can write one by hand: the editor's Project panel lists the prefabs, and putting one in gives each piece
the next free id there, changing the ids they name among themselves to match (a `talk` of its character, a `walk`
to its point, a `go WORLD POINT` to its point goes to the new point in the world it is put in). Ids of pieces that
aren't in it stay as they are.

The game's sounds have no names on the disc; yours (part 41) are kept in `sounds.txt` beside the levels
(private/levels/sounds.txt): a first line `neo-rs sounds 1`, then `sound BANK CUE "NAME"` lines. The editor's
Project panel has a Sounds folder with every sound of every bank (`--level-catalog bank`): a double-click plays one,
a right click names it, and one dragged into the scene is a new point with it as its looping sound. Look the names
up there before writing `sound CUE bank BANK`; the level file itself has only the numbers.

A whole world in one file (to keep or share): `neopets-app --level-export WORLD [FILE.world]` writes one of your
worlds as `neo-rs world 1`, `from WORLD`, `level N` and its level file's N lines, then (with sculpted ground)
`land N` and N lines of its land file in base64. `neopets-app --level-import FILE.world` brings one in as a new
world (the first free number, printed), its `go`s and `warp`s to itself sent to that number.

While the editor is open in the game, it reads the file again whenever the file changes, so a person can watch
what you write. The editor writes the file itself when someone changes the level in it (in its own order and
without `#` comments).

### Answers as data: `--json` and `--level-schema`

Add `--json` to `--level-catalog`, `--level-check`, `--level-script` or `--level-shot` and the answer comes as JSON
Lines: one JSON object a line, nothing else on standard output. A failure is `{"error": "...", "fix": "..."}`; a
place is `[x, y, z]`; ids are numbers; the field names are the level file's own words.

- `--level-catalog --json`: `{"kind": "model", "count": 3110}` for each kind; `--level-catalog KIND [WORDS...]
  --json`: each entry, as `{"kind": "model", "world": 1023, "object": 5, "size": [2.1, 3.0, 2.1], "solid": true,
  "area": "Meridell Village", "line": "model 1023 5 about 2.1 x 3.0 x 2.1 solid (Meridell Village)"}`: its numbers
  by the file's words (`world`, `object`, `group`, `entry`, `region`, `record`, `item`, `music`, `effect`, `bank`,
  ...), its `name` (a world, character, item, movie, book, line of text, townsfolk) or what it is `about`, the
  `area` in brackets at its end (a character's `group`, an item's `seen`), any `at`, `turn` and `size`, and the
  catalogue's `line` itself.
- `--level-check WORLD|FILE --json`: each problem as `{"file": "private/levels/91003.txt", "line": 12, "level":
  "error", "message": "...", "fix": "..."}` (`fix` is null when the message says all there is), then `{"errors": 1,
  "warnings": 2, "summary": "World 91003 ...", "notes": [...]}` (`notes`: what couldn't be checked).
- `--level-script FILE --json`: each line of the script that does something as `{"step": 3, "line": "hero",
  "result": ["hero at 1.00 0.00 -4.50 in world 91003"], "pictures": [{"file": "private/shots/a.png", "width":
  1280, "height": 720}]}` (`step` is its line number; `result` is what it printed), then `{"exit": 0, "steps": 6,
  "pictures": 1}`.
- `--level-shot WORLD [VIEW] OUT.png --json`: `{"world": 91003, "view": "top", "picture": "private/shots/top.png",
  "width": 1280, "height": 720}`.

`neopets-app --level-schema` prints the whole level format as one JSON object, made from the tables the game reads
level files by (so it is always the game's own): `lines` (every kind of line: the world's settings, the disc
world's own things, every piece, `event`, `node`, `step`, the editor's lines), `triggers`, `tests`, `actions` and
`campaign` (a campaign file's lines), with `types`, `conventions` and the file's `format` line. Each form has its
`name`, `word`, `syntax` (lowercase words as they are written, UPPERCASE words its fields, `[ ]` may be left out,
`a|b` one of them), `fields` (each `name`, `type`, `optional`, and `min`, `max`, `default` and `words` where it has
them), `keywords`, an `example` that reads with no error, and what it is `about`. `--level-schema TABLE [WORD]`
gives one table's forms, or one word's: `--level-schema actions fade`.

### The MCP server: `--mcp`

`neopets-app --mcp` is these tools as an MCP server, for an AI's client to call as tools instead of commands. To
add it to Claude Code:

```text
claude mcp add neopets -- "<full path to neopets-app.exe>" --mcp
```

Other MCP clients take the same command and arguments (a stdio server). It finds the game's folder from its own
(the folder neopets-app.exe is in, or the project folder above a build), wherever the client starts it; `--mcp --root
DIR` names the folder. It reads the levels folder as the game does (`NEOPETS_LEVELS_DIR` too) and the disc through
the game's ISO setting, reads the catalogue once and keeps it, and opens no window of its own: a picture or a
script runs the game hidden as a child. It ends when the client closes it.

Its tools (each answer is JSON Lines as above; a failure is `{"error": ..., "fix": ...}` with `isError`): `world_new`
(`name`), `catalog` (`kind`, `words`, `limit`), `schema` (`table`, `word`), `world_read` (`world`: the file's text),
`world_write` (`world`, `text`: the whole file, checked first and refused with its problems while it has errors unless
`force`; the file as it was kept as a version, as the editor's File > Save keeps them; only your worlds unless
`allow_disc`), `world_change` (`world`, `ops`: one operation or a list, all or none, as "Changing a world by
operations" below has them, and `allow_disc`; the way to change a world once it has its first lines: the file's other
lines and comments stay, and an open editor takes the batch as one undo step), `check` (`world`, or `world` and `text`
to check without writing), `picture` (`world`, `view`: the picture as an image, with its line), `run_script`
(`script`: its steps and its pictures), `import` (`file` or `world`) and `export` (`world`, `file`); `solve` (`world`,
or `campaign`, and `most`: can it be finished, below); and for the names of the disc's things (part 71, below):
`names_find` (`kind`, `words`: the things named so, as catalogue entries with their names and tags), `names_unnamed`
(`kind`, `words`: the things not named yet, with the contact sheet page and tile each is on), `name_set` (`kind`,
`numbers`, `name`, `tags`) and `name_clear` (`kind`, `numbers`); and the pictures for AIs (part 69, below):
`picture_grid` (`world`, `box`, `before`, `file`: the top view with the grid, and its mapping), `picture_piece`
(`world`, `piece`, `before`, `file`: one piece from four sides), `before` on `picture` too (a pair), and
`contact_sheet` (`kind`, `pack`, `page`, `file`: a page of 48 numbered tiles); and for where things are (part 68,
below): `world_query` (`world`, `queries`: a list of queries, each answered as `--level-query --json` answers it, then
`{world, answered, errors, loaded}`; the world is kept loaded for the next call until its level or land file changes);
and for the game the user has open, through its live link (below): `live_state`, `live_picture`, `live_select`,
`live_play`, `live_stop` and `live_read`; and for the words a level shows (part 76, Text that fits below): `text_fit`
(`text`, `where`, `button`, `speaker`: the answer `--level-text-fit` gives) and `fonts` (what each of the game's fonts
draws); and the player bot (part 75, below): `playtest` (`world`, `goals`, `ticks`, `give`, `solve`: what the bot did,
the goals it reached, and where it got stuck and why, with a picture of each place it got stuck as an image); and
`balance` (`world`, or `campaign`, and `bot`: fair fights and prices, part 77, below); and quests as outlines (part
81, below): `quest_read` (`world`, `name`: the quest as an outline) and `quest_write` (`world`, `outline`,
`allow_disc`: the outline compiled into the world's lines, all or none, then the solver's answer); and where the hero
can go (part 74, below): `world_reach` (`world`, and `picture`, `box`, `file` and `show` for its picture: the answers
of `--level-reach --json`, and with a picture the image and its JSON line); and for putting a piece by something
(part 79, below): `world_place` (`world`, `ops`, `allow_disc`: where `world_change`'s operations with `"place"` would
put their pieces, nothing written; the world kept loaded as for `world_query`); and part 78's `report` (`world`, or
`campaign`, and `bot`, `picture`, `tests`, `out`: the level report below, written as files, its lines and pictures)
and `world_test` (`world`, `text`, `run`: the tests a world keeps, below, written and run); and templates (part 80,
below): `template_list` (the templates and their blanks) and `template_make` (`world`, `template`, `at`, `turn`,
`values`, `allow_disc`: one filled in and put into the world, all or none, then the solver's answer; part 125's quest
templates across worlds with `campaign` or `worlds` instead of `world` and `at`); and the story
notes (part 84, below): `notes_read` (`world`, or `campaign`: the notes it is in) and `notes_write` (`world` or
`campaign`, `changes` or `text`: entries added or changed, all or none); and characters with a voice (part 82,
below): `talk_read` (`world`, `character`: a character's talks as outlines, with its sheet) and `talk_write`
(`world`, `outline`, `allow_disc`: a conversation compiled into the world's talk, all or none); and laying out a place
(part 83, below): `world_layout` (`world`, `steps`, `dry`, `reach`: the ground from a description, rooms, streets and
plots from a sketch, paths between places and things scattered by rules, all or none); and changes to look at first
(part 85, below): `world_propose` (`world`, `ops`, `about`, `allow_disc`: `world_change`'s operations kept as a
proposal the user accepts or rejects in the editor, nothing written; or `world_change` with `"propose": true`),
`proposal_read` (`world`: what is still waiting) and `proposal_clear` (`world`); and an editable copy of a game
world (part 102, below): `world_copy` (`land`, `world`, `import`, `show`) and `script_info` (`world`); the game's
own quests (part 125, below): `game_quests` (`side`, `words`, `summary`: the game's quests from the disc, as
`--level-game-quests --json`); the quest map (part 86, below): `quest_map` (`campaign` or `worlds`, `quest`,
`flag`, `picture`, `solve`, `file`); and dressed like the game (part 126, below): `world_style` (`world`, `again`,
`picture`, `file`, `area`: how a disc world is dressed, measured, and its picture), `world_dress` (`world`, `like`,
`area`, `seed`, `density`, `most`, `houses`, `dry`, `propose`, `about`: one of your worlds dressed the same way,
all or none) and `world_looks` (`world`, `like`, `area`, `picture`, `file`: what looks wrong, and the picture
marked). Its resources: `neopets://guide` (this guide) and `neopets://schema` (`--level-schema`). Work as above:
make, look, check, play, fix.

### Names for the disc's things (part 71)

The disc names few of its models, scenery pieces and characters (a model is "object 12 of world 909", many
characters "Unnamed, type 102"), so you can't look up "a stone well" in the catalogue until someone has named one.
The user's names and tags (and yours) are kept in `names.txt` beside the levels (private/levels/names.txt; this
build's own file, never shared or committed): a first line `neo-rs names 1`, then one line a thing,
`KIND NUMBERS... "NAME" [tags TAG, TAG...]`, for example `model 909 3 "stone well" tags well, stone, village`.
The kinds and their numbers: `model WORLD OBJECT`, `scenery WORLD TREE LEAF PIECE` (a piece of a world's scenery,
as `--level-scenery` and the kits give it), `character REGION RECORD`, `effect EFFECT`, `chest WORLD GROUP`,
`breakable WORLD N`, `dig WORLD GROUP`, `foliage WORLD KEY`, `texture WORLD GROUP`, `world WORLD`, `music KEY` and
`movie N`. Items have the game's own names and the sounds their own file. Lines starting with `#` are notes; a line
that can't be read is kept as it is and reported with its number.

- **Name a thing**: `neopets-app --level-name model 909 3 "stone well" tags well, stone, village` prints its line
  in the file. A new name keeps the tags it has; `tags` gives new ones (commas between them; with no comma each word
  is a tag; `tags` with nothing after it takes them away). The thing must be in the catalogue (a scenery piece's
  world must be a disc world; the piece itself isn't checked). `--clear` instead of the name takes it away
  (`--level-name model 909 3 --clear`). `--level-name check` lists the file's lines that can't be read.
- **Find by name and tag**: `--find WORDS` after a kind, as `--level-catalog model --find stone well`, lists the
  catalogue's models whose names and tags hold every word (any case; `wells` finds `well`), each line followed by
  its name and tags; `--level-catalog find stone well` looks in every kind (and lists a named scenery piece the
  catalogue has no line for by its numbers alone). The catalogue's own words search the names and tags too
  (`--level-catalog model village`), and every listing shows the names.
- **What isn't named yet**: `--level-catalog model 909 --unnamed` lists world 909's models with no name, each with
  the contact sheet page it is on: `(sheet model 909 page 1 tile 4; model all page 20 tile 7)`, 48 tiles a page in
  the catalogue's order, pages and tiles counted from 1 (`sheet` is the sheet of its world for the kinds whose first
  number is a world: models, kits, chests, breakables, dig sites, plants and ground textures; else of its whole
  kind). Name things by looking at a contact sheet (`--level-sheet`) and calling `--level-name` with what you see.
- `--json` (with `--level-catalog` and `--level-name`): one JSON object a line. A catalogue entry is as `--json`
  gives it above (its numbers by the file's words, its `line`), with `key` (what `--level-name` takes, as `model 909
  3`) for a thing names are kept for, and `name` and `tags` when you have named it (your name stands in for the
  disc's, which stays in `line`); `--unnamed` adds `sheet`, `page`, `tile`, `sheet_all`, `page_all` and
  `tile_all`; a name set is
  `{"key", "kind", "numbers", "name", "tags", "line", "file"}`, a name cleared `{"key", "kind", "numbers", "cleared",
  "file"}`; a failure `{"error", "fix"}`.
- **In the editor**: the Project panel shows a named thing's name on its tile in gold, over its own words (a name
  longer than a tile's line takes both lines). A right click on
  a tile of a model, scenery piece, character, effect, plant or ground texture names it: type the name, then `tags`
  and its tags, in the search box (`stone well tags well, stone`); Enter keeps it (an empty box takes the name
  away), Esc leaves it. Its star still makes it a favourite. The search finds names and tags, and the Hierarchy and
  the Inspector use the names for the things added (a world's own placed objects keep their numbers). The editor reads the file again within a second when it changes, so names you set
  show while the user watches.
- **In a script**: `names find [WORDS]` prints the named things whose names and tags hold the words (none: every
  one) as their lines; `names set KIND NUMBERS NAME [tags A, B]` and `names clear KIND NUMBERS` do what
  `--level-name` does; `add name WORDS` starts naming the tile picked (as a right click and typing do) and `add
  enter` keeps it.

### Can it be finished (--level-solve)

`neopets-app --level-solve 91003` says whether the world's quests can be finished from its start, and how. It reads
the quests, steps, talks, events, chests, shops, spawners and games and tries every order the hero could do things
in (talk to someone and pick each answer, pick up, open, break, dig, buy, defeat, finish a wave or a game, go through
a door), as the game would run them. Where the hero can go comes from the map below ("Where the hero can go"): a
piece he can't get to sets nothing off, and a step that waits on one says so, with the map's fix (`lower piece 10 to
the ground at ...`, `add a ladder ...`). A file named by its path, not by its world's number, isn't mapped: every
piece in it is taken as got to.

- **Can be finished**: it prints `world 91003: can be finished`, then the way through, a step a line
  (`2. talk to Sir Aldwin (id 12), choose "Yes": quest "Bandits" step 1`), then each quest.
- **Can't**: it prints the first step that can't be reached and why, with the fix on the next line, for example

  ```text
  step: quest "Bandits" can't reach step 2 ("Report back"): event 14 (when) would move it on, but its test
  `flag 7 on` never holds then: nothing sets flag 7 on
      fix: set it in event 13's actions (`flag 7 on`)
  ```

- **Locks**: an answer in a talk, or an order of doing things, after which a quest can never be finished
  (`lock: quest "Herbs" can be locked for good: after ... talk to Hermit (id 1), choose "No", ...`).
- **What can't be got**: a flag or value tested that nothing sets (`flag`), an item asked for that nothing gives
  (`item`), a shop's price above all the NeoPoints there are to find (`shop`), a `go`, `warp`, `exit` or `land` to a
  world, point, entry or door that isn't there (`way`), and a quest nothing starts (`start`).
- **Notes**: what it took for granted, such as a flag of the game's own story (a world built on a disc world's land
  with `base`, or a flag the game's quests set) counted as set by the game, a way out of the world taken as coming
  back on a new visit, or a price above the NeoPoints a world on a disc world's land gives (its land's own chests
  and breakables aren't counted).

`--level-solve campaign [FILE]` solves the campaign's worlds together, from its start, with its flags, values, items
and NeoPoints (the levels folder's campaign.txt when no file is named). `--level-solve FILE` takes a level file.
`--most N` sets how many states it looks at before it stops (100000 by default); when it stops it says so, and what
it found until then still holds (`bound`). `--json` prints JSON lines instead: first
`{"solve": [WORLDS], "start": W, "finished": true|false, "goals": [...], "states": N, "most": N, "bound": false}`,
then `{"step": N, "world": W, "id": ID|null, "text": "..."}` for each step of the way through,
`{"quest": "NAME", "world": W, "id": ID, "steps": [...], "reached": [...], "started": B, "done": B, "way": [...]}`,
`{"finding": "step|start|lock|flag|item|shop|way|bound", "world": W, "id": ID|null, "message": "...", "fix": "..."}`
and `{"note": "...", "world": W|null, "id": ID|null}`; a failure is `{"error": "...", "fix": "..."}`. The exit code
is 1 while it can't be finished (or wasn't within the bound), 2 when the world or campaign couldn't be read.

`--level-check` gives the same findings as warnings, each on its piece's line (it looks at fewer states), with its
fix on the next line (`    fix: ...`; in `--level-check --json` and the MCP server's `check`, the problem's
`fix`). The MCP server's `solve` tool takes `world` (or `campaign: true`) and `most`, and answers with the JSON lines
above. In a script (below), `solve` prints the open world's answers as the editor has it now, a `script:` line each.

### Changing a world by operations

Instead of writing the file, you can change a world with operations (part 67): `neopets-app --level-op WORLD
FILE.json` (or `-`, or nothing, for standard input) reads one operation, a JSON list of them, or `{"ops": [...]}`,
and answers one JSON line for each operation, then a summary line; the MCP server's `world_change` tool takes the same
operations (`ops`) and answers the same lines. Field names are the level file's own keywords
(those after a line's kind and id, as in the lines below), and values are written as the file writes them after the
keyword: a number, words (`"walks": 3`, `"character": [910, 3]`, `"do": "text \"Hi\"; heal"`), three numbers as a
list (`"at": [1, 0, 2]`), `true` or `false` for a word that stands alone (`"hide": true`), `null` to take a field
away, and a list of lists (or of several words each) for a keyword written once for each (`"reward": ["money 50",
"item 12 2"]`). A `do` list is the actions (`;` between them) and an `if` list the tests (`and` between them). Text
that isn't one word is quoted for you where the line needs it.

- `{"op": "add", "line": "point _ at 3 0 3"}`: a piece from its line, as the file writes it, with its `node`, `step`
  and `name` lines after it on new lines (`\n`). `_` (or no id) takes the next free id; `"id": N` asks for N.
  `{"op": "add", "kind": "character", "character": [910, 3], "at": [2, 0, 4], "own": true, "name": "Lucy"}`: a piece
  from its kind (`model`, `character`, `item`, `scenery`, or any line's first word: `point`, `solid box`, `door`,
  ...), the kind's own words by its keyword (or `"what"`) and its fields by theirs, in any order: each goes where the
  line takes it. `name` is its name in the editor's Hierarchy. Answers `{"ok": true, "op": "add", "id": N, "line":
  "..."}`: the piece's lines as the file now has them.
- `{"op": "set", "id": 1, "field": "walks", "value": 3}` (or `{"op": "set", "id": 1, "walks": 3}`): one field of a
  piece's line set, written again or (with `null` or `false`) taken away; the line's own words too, by their
  kind's keyword or name (`"character": [910, 5]`, an event's `"trigger"`). With `"step": N` it sets a quest's step
  (`"text"`, `"marker"`, `"reward"`), with `"node": N` a talk's node (`"speaker"`, `"text"`, `"then"`, `"do"`, ...).
  With no id it sets the world's: `name`, `ground`, `sky`, `sun`, `ambient`, `music`, `light`, `haze`, `base`,
  `start` (`null` takes an optional one away).
- `{"op": "move", "id": 2, "to": [1, 0, 1]}` or `"by": [0, 0, -2]`; `{"op": "turn", "id": 2, "yaw": 90}` (and
  `"pitch"`, `"roll"`, or `"to": [yaw, pitch, roll]`), or `"by": 45` (added to its yaw; `[yaw, pitch, roll]` too).
- `{"op": "delete", "id": 5}`: the piece (and its name) taken away; the answer's `"warnings"` name each piece that
  names it (an event, a talk, a walk, a door's `go`, a step's marker), to change or delete too. With `"strict": true`
  it is refused while anything names it. A group's id takes the group away, keeping what is in it.
- `{"op": "add_event", "trigger": "talk 1", "once": true, "if": "flag 300 off", "do": ["text \"Hi\"", "flag 300
  on"]}` (and `"at"`, `"turn"`, `"size"`, `"once": "ever"`), or `"line": "talk 1 once do heal"` (the words after
  its id). Answers its id.
- `{"op": "add_action", "id": 4, "action": "give 12 1", "at": 0}`: actions (several with `;`, or a list) put in an
  event's actions before action `at` (from 0; the end without it); with `"node": N`, in a talk's node's. Answers
  where they went (`"at"`).
- `{"op": "add_quest", "name": "Apples", "side": true, "reward": "money 50", "steps": ["Find 3 apples", {"text":
  "Bring them to Lucy", "marker": 1}]}`: a quest and its steps. `{"op": "add_step", "id": 6, "text": "...",
  "marker": 1, "reward": "money 20"}` adds a step (the next number, or `"step": N`). `{"op": "add_node", "id": 8,
  "speaker": "Lucy", "text": "Help me?", "ask": [["Yes", 2], ["No", 0]]}` adds a node to a talk (and `"emote"`,
  `"hero"`, `"then"`, `"do"`, `"node": N`, or `"line"`: the words after `node TALK N`).
- `{"op": "rename", "id": 2, "name": "Apple"}`: its name in the editor's Hierarchy (`null` takes it away), or a
  group's.
- `"place"` on an `add`, a `move` (then without `to` or `by`) or a `turn` (then without numbers): the piece put by
  something instead of by coordinates, `{"near": ID, "side": "front", "gap": 2}`, `{"wall": true}`, `{"ring": 8,
  "round": ID, "radius": 6}`, `{"along": PATH, "every": 5}`, with `"facing"` ("Put it by something", below). Its
  answer adds `"placed"`: where each piece went and its turn.

Each operation is checked as it comes: its line is read back, and the level is checked as `--level-check` checks it
(the disc's things too, against `--level-catalog`'s list once it has been made; not the walks, which
`--level-check` does). An error the world didn't have before refuses the operation (a deletion's only warns), and
its answer is `{"error": "...", "fix": "...", "op": INDEX}`; warnings it brings come with its answer. A batch is all
or none: when one operation is refused nothing is written, the operations before it answer `"written": false`, and
those after it aren't tried; put the one refused right and send the whole batch again. The summary says
`{"summary": true, "ok": ..., "written": ..., "file": ..., "version": ..., "errors": N, "warnings": N}` (the level's
problems after the batch); the exit code is 0 when the batch went in, 1 when it didn't, 2 when it couldn't be read.

A batch writes the file once, keeping its other lines as they were (their order and `#` comments): only the lines
of what changed are written again (a new piece's at the end). Before it writes, a version of the file as it was is
kept as the editor's File > Save keeps them (`versions/<world>/<seconds>-opened.txt`; the summary's `"version"`), so
File > Revert to saved and the Project's Saved versions bring the world back. An open editor reads the file again,
and the whole batch is one undo step (Ctrl+Z takes it all back). Only your worlds (91000 to 91999) are changed,
unless the batch says `"allow_disc": true` (a disc world's file of changes). A script's `op {JSON}` does the same on
the world being edited (or `"world": N`).

### Pictures for AIs (part 69)

Pictures a vision model can read places from and choose things by. With `--json` each of these prints one JSON
line on standard output and nothing else (the game's own lines go to standard error); a failure is
`{"error": "...", "fix": "..."}` with exit code 1. Every `--level-shot --json` answer has `world`, `view`,
`picture` (its file), `file` (the same), `width`, `height` and `kind` (`top`, `all`, `camera`, `view` for an eye's,
`grid`, `piece` or `pair`); the pictures below add their own fields.

- **The grid**: `neopets-app --level-shot WORLD grid OUT.png` (or `grid X0 Z0 X1 Z1`: that box of x and z) is the
  world from straight above with the editor's panels hidden, and on it: lines every N units (10, 25, 50 or 100: the
  smallest that draws at most 14 lines across what it shows), labelled `x=...` along the top and `z=...` down the
  left (the x axis, z=0, red; the z axis, x=0, blue); a north arrow (north is up the picture, -z; east is +x, to the
  right); a scale bar; the start (a white dot with an arrow the way it faces); and each piece as a dot at its x and
  z with a label `ID name` (the labels kept off each other and off the other dots where there is room, else further
  out with a line to the dot, else the id alone). Areas (boxes, event areas, doors, water, cuts, paint, spawners)
  are drawn as their outlines on the ground and paths as lines. Events with no area (`enter`, `timer`, ...) and
  pieces hidden in the editor are left out. Without a box, it shows all the pieces and the start with a little room
  round them (at least 20 across; a world with no pieces, round the hero). The depth haze and the screen's bars are
  left off for it. Its JSON: `{"kind": "grid", "world", "grid": {"step", "origin_px": [PX, PY], "units_per_pixel":
  U, "at_y": Y, "x": "right", "z": "down", "north": "up (-z)", "shows": [X0, Z0, X1, Z1], "scene_box": [X, Y, W,
  H]}, "start": {"at", "turn", "px"}, "pieces": [{"id", "name", "at": [X, Y, Z], "px": [PX, PY]}], ...}`. Pixel PX
  PY is at x = (PX - origin_px[0]) x units_per_pixel, z = (PY - origin_px[1]) x units_per_pixel; place x z is at
  PX = origin_px[0] + x / units_per_pixel, PY = origin_px[1] + z / units_per_pixel. That holds at height at_y (the
  start's); a thing higher up is drawn a little further from the picture's middle than its dot (seen from 100
  above, a roof 5 up stands 5 in 100 out), so go by the dots. A piece's `"px": null`: it is outside the picture.
- **A piece close up**: `--level-shot WORLD piece ID OUT.png` shows piece ID four times: its front (the way its
  turn faces), its right, its back and its left, each from 25 degrees above and as far off as frames its box. JSON:
  `"kind": "piece", "piece": ID, "name", "views": [{"side", "seen", "eye": [X, Y, Z], "looking_at": [X, Y, Z],
  "box": [X, Y, W, H]}]` (`box`: where the view is in the picture).
- **Before and after**: take a picture, change the level, then take another with `--before FIRST.png`
  (`--level-shot 91003 grid private/shots/after.png --before private/shots/before.png`): OUT.png is then the two
  side by side, "before" on the left and "after" on the right, at the same height (each at most 1280 by 960). Any
  view can be paired. JSON: `"kind": "pair", "panels": [{"label": "before", "from", "box", "scale"}, {"label":
  "after", "box", "scale"}]` (`box`: x y w h of each in the pair; `scale`: how much it was made smaller), and after a
  grid picture `"after_grid"`: its `grid` as it lies in the pair (the pieces' pixels there are box x + px x scale,
  box y + py x scale).
- **Contact sheets**: `neopets-app --level-sheet KIND [PACK|all] OUT.png [--page N]` draws the catalogue's lines of
  KIND as numbered tiles, 48 a page (8 by 6), in the catalogue's order, with the pictures the editor's Project panel
  draws: `model`, `kit` (or `scenery`: the building kits' pieces), `character`, `item`, `effect`, `texture` and
  `foliage` (or `plant`) have pictures; any other kind `--level-catalog` lists (`chest`, `breakable`, `dig`,
  `world`, `music`, `movie`, ...) is drawn as tiles of its numbers and words. PACK: a world, for the kinds whose
  first number is one (models, kits, chests, breakables, dig sites, plants, textures), or a region for characters;
  `all` or nothing for every one. Every line of the kind has its tile, one with nothing to draw too (an item with no
  model, an effect of no sprites: "no picture"), so the pages and tiles are the ones `--level-catalog ... --unnamed`
  and `names_unnamed` give (part 71: `sheet model 909 page 1 tile 4` is `--level-sheet model 909 ... --page 1`, its
  tile 4). Each tile has its tile number in its corner and under its picture the numbers the level file and
  `--level-catalog` use, in yellow (`909 4` is `add ID model 909 4`; `914 0` is `add ID character 914 0`), then its
  words (a name you gave it, part 71, in gold). It writes OUT.png and nothing else (the first time, the catalogue as
  `--level-catalog` keeps it, which takes about a minute). A page past the last is refused, with the pages there
  are. JSON: `"kind": "sheet", "sheet": {"of", "pack", "page", "pages", "entries", "level_file", "tiles": [{"tile",
  "numbers", "name", "key", "box", "picture": true|false}]}` (`key`: what `--level-name` and `name_set` take, for a
  thing names are kept for).
- In a script: `gridshot FILE [X0 Z0 X1 Z1]` and `pieceshot ID FILE` (in the editor), and `pair BEFORE AFTER OUT`
  (no spaces in the three names; it waits a moment for a picture just taken). Each prints `script: picture FILE`
  and a line saying what it shows, then its JSON line as `aipic {...}`; `--level-script --json` gives those as the
  step's `answers`. A script can so pair two pictures it took, before and after something it did (a press, a
  `play`, `reset level`).
- The MCP server's `picture_grid`, `picture_piece` and `contact_sheet`, and `before` on `picture`, are these (see
  the MCP server above): each answers with the picture and its JSON line.

### Where things are

You can't see a world, so ask it (part 68). `neopets-app --level-query WORLD QUERY ARGS... [--json]` loads the world
as the game loads it (a disc world, one of yours on its flat floor, or one of yours built on a disc world's `base`
land, with its pieces as the file has them) and answers one query. To ask many with one load (a load takes some
seconds), put them in a file, one a line, and run `neopets-app --level-query WORLD --from FILE [--json]` (`--from -`
reads them from standard input); each answer is a line, in order. A line is the words below, or a JSON array of them,
or a JSON object (`{"query": "line", "from": [X, Y, Z], "to": [X, Y, Z]}`; `height` takes `at` [X, Z], `walk` and
`line` `from` and `to`, `free` `at`, `size` and `radius`, `near` `at` and `radius`). Blank lines and `#` lines are
skipped. With `--json` each answer is one JSON object on its own line and nothing else is printed to standard output;
without it, a sentence. Coordinates are `[x, y, z]` in the file's units, to a hundredth. A query that can't be
answered gives `{"error": "what went wrong", "fix": "how to fix it"}`; the exit code is 1 when one did, 2 when the
world couldn't be loaded.

- `height X Z`: the ground at X Z, every floor from the top down (a bridge, then the river bed under it). Answer:
  `{"query": "height", "x", "z", "at": [X, Y, Z], "is": "floor"|"water"|"deadly"|"nothing", "water": "wading"|"deep",
  "surface": Y, "floors": [{"y", "is", "water", "surface", "hurts", "slope", "steep"}, ...]}`. `at` and `is` are the
  top floor's. `water` is the water over a floor: `wading` the hero walks in, `deep` drowns him (a deep `water` piece,
  or the game's own water more than 2.3 deep); `deadly` is the game's deadly ground (a pit's bottom, lava); `hurts` a
  hot surface; `slope` degrees, `steep` above 25.8 (too steep to walk up). It reads the game's own ground: a disc
  land's floors, your hills, sculpted ground, rocks, solids, steps and added models' floors. A floor less than half a
  unit under another (a road laid over the land) isn't listed.
- `walk X Y Z X Y Z`: whether the hero can walk from the first point to the second, by the route search the game's
  autopilot uses (4-unit steps on the ground, up no more than 1.5 a step, no wall crossed, room for his body round the
  solids), kept off deadly ground and deep water. Answer: `{"query": "walk", "from", "to", "straight", "reachable":
  true, "distance", "route": [[X, Y, Z], ...], "steps", "walkers"}`, or `"reachable": false` with `"why"`. Each Y is
  taken from the ground under the X and Z you give. The route's points are on the ground, pulled straight where he
  walks straight; `distance` is along them, `straight` the line between the ends. `"tight": true`: only a way without
  room for his body was found (a narrow gap, or through a solid's corner). `walkers`: the walking mesh the
  characters use at the start (`{"mesh", "joined", "length"}`: whether it reaches the end), or null.
- `free X Y Z SIZE [RADIUS]`: the nearest spot to X Y Z (within RADIUS, 20 or four times SIZE if not given) where
  something SIZE across stands on dry, level-enough ground: no water or deadly ground under it or its rim, clear of
  walls, solids, rocks, placed objects and the level's pieces that take room (characters, items, chests, save points,
  breakables, books, dig sites, signs, lamps, bosses, doors). Answer: `{"query": "free", "asked", "size", "at": [X,
  Y, Z], "distance"}`, the Y the ground's there. Use it before putting a piece somewhere you haven't seen.
- `near X Y Z R`: everything within R, the nearest first. Answer: `{"query": "near", "at", "radius", "count",
  "pieces", "things": [{"id", "kind", "name", "of", "at", "distance"}, ...]}`. `"of": "level"` is a piece of the file
  (`kind` what it is: `box`, `ramp`, `cylinder`, `steps` or `wall` for a solid, `character`, `model`, `item` or
  `scenery` for an added thing, else its line's first word such as `door` or `chest`; `id` its id; `name` its name or
  an added character's); `pieces` counts them. An event whose trigger isn't an area, a conversation and a quest aren't
  listed: their places are only where the editor shows them. In a disc world, or one of yours on a disc world's land,
  `"of": "land"` are the land's own: its doors (`id` N, as `door ID land N` takes it; one a door piece already stands
  for isn't listed), chests (`id` the group, as `chest PACK GROUP`; `"sealed": true` for one with a seal), placed
  objects (`id` the object, as `object N`) and characters (`id` the record and `region`, as `add ID character REGION
  RECORD` takes them; in a world of yours on the land they are `"here": false` until you add them).
- `line X Y Z X Y Z`: whether the straight line between the points is clear. Answer: `{"query": "line", "from", "to",
  "length", "clear": true}`, or `"clear": false` with `"hit": {"what", "id", "kind", "at", "distance"}`, the first
  thing it meets: `ground` (`"deadly": true` for deadly ground), `wall` (the land's walls: a house's, a cliff's),
  `object` (a placed object, by its number), `piece` (a piece of the file, with its `kind` as `near` gives it), `box`,
  `rock`, `tree`, `chest` or `breakable`. Water doesn't stop it. A point on the ground is under a line 1.5 above it:
  ask from the eyes, not the feet.

A play script asks the same with `query ...` (below), about the world as it is at that moment. The MCP server's
`world_query` tool asks them too (`world`, and `queries`: a list of them, each words, a list or an object as above),
keeping the world loaded between calls until its level or land file changes.

### The live link

The tools above work on the files, with a hidden game of their own for pictures and scripts. The live link (part
70) lets the MCP server work in the game the user has open, while they watch: see what is selected, where the
editor's view is and which world is open, take a picture of the window as it is, select a piece and frame it, start
and stop a play-test, and read the story flags, values and quest steps during play. Without it every other tool
still works on the files.

- **Turning it on** (the user): in the level editor, File > AI live link. Its words say `on (port N)` or `off`. It
  is kept in the editor's settings file (private/level-editor.txt, the line `live_link on`), so it comes on again
  each time the game starts, until it is turned off the same way. It is off until then. In a script, `link on` and
  `link off` turn it on and off for that run only (not kept), `link` prints how it stands, and `filemenu link` is
  the File menu's entry clicked (kept: in a script's run, in the levels folder's level-editor.txt).
- **This computer only, with a key**: the game listens on 127.0.0.1 alone, at a port the system picks. Each time
  the link comes on the game makes a new random key and writes the port and the key to `live-link.txt` in the levels
  folder (private/levels): `neo-rs live link 1`, `port N`, `key HEX`. The MCP server reads that file for each call
  and sends the key first; a connection without the right key is refused and closed. The file goes when the link is
  turned off or the game ends.
- **The MCP tools** (each says so when the game isn't open or its link is off, and how the user turns it on):
  - `live_state`: `{world, user_world, name, editor, playtest, selected, camera, hero}`: `selected` is the editor's
    selection, the main one first, each `{piece, kind, name, at, turn, size}` (a path's point `{piece, point}`, a
    disc world's own placed object `{object}` or scenery piece `{scenery: [TREE, LEAF, PIECE]}`); `camera` is the
    view, `{eye, looking, at}` (`looking` a unit direction, `at` the point the view turns about). With the editor
    open also `pieces` (how many) and `unsaved`.
  - `live_picture`: the window as the user sees it, panels and all, as an image, with `{world, editor, playtest,
    width, height}`.
  - `live_select`: `piece` (an id), `also` (more ids) and `frame` (true: the view framed on it, as F does); `frame`
    alone frames what is selected. Answers with the state.
  - `live_play`: a play-test as the editor's Play buttons start one: from where the hero stood (no arguments),
    `from: "camera"` (Play here: the ground where the view looks), `point` (an entry point's id), or `at: [x, y, z]`
    with `turn` (degrees: 0 faces +z, 90 faces +x). Answers with the state once it runs.
  - `live_stop`: back to the editor, as the play-test panel's Editor button (the selection isn't kept).
  - `live_read`: `{world, editor, playtest, flags_on, values, quests, hero, watch, log}`, with `flags` (the story
    flags asked for, each `"N": true|false`) and `flags_changed: {on, off}` (since the play-test began): `quests` are
    `{name, step, done, objective}` (`objective` as the journal shows it, such as `Step 1 of 2: Ring the bell`),
    `hero` is `{at, hp, max, np}`, `watch` and `log` are the play-test panel's
    lines.
  The editor must be open for `live_select` and `live_play` (not a play-test: `live_stop` first). A world written
  with `world_write` is read again by the open editor within a second, so the user sees it, and `live_play` plays it.
- **The protocol** (between the server and the game; for another client of your own): a TCP connection to
  127.0.0.1 at the file's port, one JSON object a line each way. The first line is `{"key": "HEX"}`, answered
  `{"ok": true, "game": "neopets-app", "version": "..."}` (or `{"error", "fix"}` and the connection closed). Then
  each request is `{"id": ID, "do": WHAT, ...}` and is answered `{"id": ID, ...}` or `{"id": ID, "error": "...",
  "fix": "..."}`, one at a time in order. WHAT and its fields: `state`; `picture` (answered with `png`, the PNG in
  base64, and `width` and `height`); `select` (`piece`, `also`, `frame`); `play` (`from: "hero"|"camera"`, `point`,
  or `at` and `turn`); `stop`; `read` (`flags`); `proposal` (part 85: the world's proposal read again at once,
  answered with what the editor shows of it). A connection must give its key within 5 seconds; the game takes 4
  connections at once and lines up to 64 KB.
- **On the command line**: `neopets-app --level-live state` sends one request to the open game and prints its
  answer as a JSON line (exit 0), or `{"error", "fix"}` (exit 1; 2 when the command itself is wrong). The request
  is one of the words `state`, `picture`, `stop`, `read` and `play`, or a request of the protocol below without its
  id: `--level-live '{"do": "select", "piece": 1, "frame": true}'`, `--level-live '{"do": "read", "flags": [300]}'`.
  `--level-live picture --out private/shots/live.png` writes the picture there, its line giving `file` instead of
  `png`.
- **The same commands as a script's**: what the link does in the editor goes through the script commands (`pick
  ID`, `pick also ID`, `focus`, `play`, `play here`, `play point ID`, `play at X Y Z [YAW]`, `editor`, `shot`), so
  it does just what they and the editor's own buttons do.

### Text that fits

Every word you write is shown somewhere: a `say`, a `text`, a conversation's node and a sign's words in the dialogue
box, a `message` near the top of the screen, a `prompt` beside its button at the bottom, a question's two choices on
the box's bottom row, a quest's words and steps in the journal, a `counter`'s label in the quest list. Before you
write a long line, measure it:

`neopets-app --level-text-fit "TEXT" [--where dialogue|prompt|choice|sign|message|journal|title|counter|name]
[--button l1|l2|r1|r2|square|cross|circle|triangle] [--speaker NAME] [--json]`

It lays the words out with the game's own fonts (read from the disc) and box sizes, exactly as the game draws them.
`--where` is `dialogue` when left out; `--button` picks a prompt's button (`square` when left out) or a choice
(`circle`, the first, on the right; `triangle`, the second, on the left). Write the words as in the level file: `\n`
is a new line. Each `{NAME}` is measured as 999. With `--json` the answer is one line:

`{"where": "dialogue", "fits": false, "measured": "...", "lines": ["line one", "line two", ...], "widths": [402, 377,
...], "line_count": 9, "room": 410, "most_lines": 7, "pages": 2, "what_happens": "...", "too_long": "...", "split":
["first piece", "second piece"], "empty": false, "missing": [{"char": "é", "shows": "?", "write": "e"}]}`

- `lines` are the lines as the game breaks them (without the space a line ends at) and `widths` their widths in
  pixels; `room` is the width a line has and `most_lines` how many the place shows.
- `fits` is false when the words take more lines than the place shows, or a one-line place's words are wider than
  its room. Then `too_long` says by how much and what happens, and either `split` gives the words cut into pieces that
  each fit (ending at a sentence's end where one is near: put each in its own `say`, node or `message`) or `shorten`
  gives a one-line place's words cut back at a word's end to what fits. `pages` is how many pieces it takes.
- `missing` lists each character the place's font doesn't draw as written: what shows instead (`?`, nothing, or one
  of the dialogue font's icons) and what to `write` instead.
- `empty` is true for words that are only spaces.
- A prompt's or a choice's answer has its `button`; `--speaker NAME` adds `"speaker": {...}`, the name measured over
  the box; a sign's has `"board": {"lines": [...], "letter_height": H}`, the words on a plain board of size 1 (it
  shrinks its letters to fit, so it always fits; H is in world units).
- A failure is `{"error": "...", "fix": "..."}`.

`neopets-app --level-text-fit --fonts --json` lists each of the game's fonts, one line each: `{"font": N, "used_for":
"...", "line_height": H, "draws": "...", "lacks": "...", "latin1": "...", "composites": "...", "icons": [{"char": "@",
"draws": "the Triangle button's icon"}, ...]}`: the plain letters and marks it draws and lacks, the Latin-1 ones it has
a letter of its own for, the accented vowels the game draws as a vowel with an accent over it (this build doesn't draw
those yet), and the dialogue font's icons.

What each place does with words too long for it:

- **dialogue** (`say`, `text`, a node, a sign when it is read): the box wraps the words at 410 pixels and grows a line
  at a time; it never pages your words. With more than 7 lines its Next or Finish row is off the bottom of the
  screen, so 7 is the most. A node with three or four choices lists them under its words, and they count too.
- **message**: wrapped at 448 pixels; the first 3 lines show and the rest is cut.
- **journal**: a quest's words, and each step as the journal shows it (`Step K of N: ...` after the quest's `about`,
  with its rewards) are wrapped in the journal's row; a row shows as many lines as it has room for (18 at the top of
  the page, fewer lower down) and the rest is cut. **title** is the quest's name over them, one line.
- **prompt**: one line beside its button's icon, not wrapped: L1 and L2 have room for 72 pixels before the icons,
  the others run to the right edge.
- **choice**: one line each side of the box's bottom row, not wrapped.
- **name**: the speaker's name over the box, one line.
- **counter**: `LABEL: 3 / 10` in the quest list at the top right; a longer line wraps there onto two.

Characters: the dialogue box, the message, the prompts and the signs show plain ASCII only (anything else, such as
`é` or a curly quote, shows as `?`), and not all of it: the prompts' and choices' font has no `( ) / & #` and others
(`--fonts` lists them). The journal takes Latin-1, but its accented vowels (`é`, `ü`) are not drawn by this build yet.
In the dialogue box `@ # ^ ~ _ = $` are the Triangle, Circle, Cross, Square, SELECT and START buttons' icons and
NeoPoints'.

`--level-check` measures every line of the file the same way and warns, with the fix, of: words that don't fit where
they are shown (the lines they take against the lines that show, and where to split them); a character the font
doesn't draw; an empty `say`, `text`, quest, step, counter label or choice, and a node with no words, actions or
choices; a `say` or node speaker who isn't one of the world's characters (an added character's name, its `name`, a
`talk town` name, or `Tor` or `Roberta`; in your own worlds); and a choice that leads nowhere (to a node that says
nothing, does nothing and ends the talk). Each warning has its fix on the next line (`    fix: ...`, such as where to split
the words); in `--level-check --json` and the MCP server's `check` it is the problem's `fix`.

In a script, `textbox` prints the open dialogue box's lines as it draws them now (`script: textbox N lines`, then
`script: textbox line K: WORDS`, or `script: textbox closed`), and `textfit WHERE [BUTTON] WORDS` prints the same
answer as `--level-text-fit` (`script: textfit {...}`).

### Playtests: the player bot (part 75)

`neopets-app --level-playtest WORLD GOAL... [--ticks N] [--give ID]... [--solve] [--json]` plays one of your worlds
with nobody at the pad: a bot (the autopilot, given goals) plays it headless at full speed and answers with what it
did, which goals it reached and when, how long it took in game time, and where it got stuck and why, with a picture
from above each place it got stuck. Use it after writing a quest (and after `--level-solve` says it can be
finished), to see that a player can walk to its places and win its fights.

- **Goals** (one or more, worked in order, the next while one has nothing to go for or everything it wants is out
  of reach for now; a name with spaces in quotes): `quest NAME` or `quest ID` (the quest done: the bot works toward
  its step, reading the world's events and conversations for the ones that move it on and what they need first: the
  step's talk, the area to walk into, the item a `value` or `item` test wants, the spawner whose `cleared` event
  moves it on; with nothing else to go for, the step's `marker`), `reach ID` (a point, a character or any piece's
  place) or `reach X Y Z` (within 2.5 across and 4 up or down), `fight ID` (a spawner's waves all cleared, or an
  added character defeated), `chests` (every chest opened), `items` (every added item not for sale picked up),
  `talks` (every added character that isn't an enemy talked to, and the townsfolk a `talk town` names).
- **`--solve`**: part 73's solver (`--level-solve`) works out the way through first, and for its quest goals the
  bot follows the way's steps in order instead of its own plan: each talk, pickup, chest, breakable, defeat,
  spawner's waves and area to walk into, press in or hit. The steps it doesn't do itself (buying, digging, doors,
  games, using an item, what happens by itself) are left out and named. When the solver has no way the bot can
  follow, the answer is an error with the solver's finding and fix.
- **How it plays**: from a new game's kit (the clothes and six Juppies) and the items `--give` adds (`--give 98`, a
  Wooden Sword, to fight; `--give 58` a Kauvara's Potion), in the world at its start (on its land for a `base`
  world). It walks the routes a player can walk, talks with Square, answers a question with its first choice,
  presses Square in a `press` area and at a chest, hits a `hit` area or a breakable, drinks a potion when low, and
  fights enemies that come within 12 when armed. It doesn't buy or play minigames, and doesn't go looking for doors
  (a `door` line says when it went into another world all the same). `--ticks N` is the most time it has (60 ticks
  a second; 36000, ten minutes, when not given).
- **Stuck**: `no route` (no way to walk there), `blocked` (it couldn't get on along its route), `same spot` (30 s
  within 3 of one place with nothing moving on), `nothing to do` (nothing in the world moves the quest on from its
  step, with which step and what waits for what), `dead` (each fall; the game-over page or a third fall ends the
  run: give it a better weapon or potions with `--give`), `no progress` (three minutes with nothing moving on) and
  `out of time`. The picture of each place (up to three places) is `LEVELS/playtest/WORLD-stuck-K.png`, from 40
  above it, with each piece's id written on it: open it and look.
- **The answer** with `--json`, one JSON object a line, in this order: with `--solve` first the way handed on,
  `{"way": [KEYS], "left": [TEXTS], "finished", "steps"}` (each key one step, as `talk 6`, `pickup 10`, `clear 20`,
  `area 31`, `town NAME`); what it did, `{"did": "target", "want", "to"}` (something it went for, with why),
  `{"did": "fight", "enemy"}`, `{"did": "talk", "talk", "with", "character"}`, `{"did": "pickup", "item", "name",
  "count"}`, `{"did": "door", "from", "to"}`, `{"did": "quest", "quest", "step", "done"}`, `{"did": "chest",
  "chest"}`, `{"did": "died"}`, `{"did": "way", "step", "need"}` (a step of the way given done), `{"did": "goal",
  "goal"}` (each with `tick`, `seconds` and `at`, the hero's `[x, y, z]`; after 400 of them `{"did": "more",
  "count"}`); where it got stuck, `{"stuck", "why", "at", "to", "tick", "seconds", "goal", "picture"}` (`to`: where
  it was going, for `no route` and `blocked`, which come once for each thing it gave up on; it tries that thing
  again later); each goal, `{"goal", "reached", "tick", "seconds"}`; and last `{"world", "goals", "reached",
  "ended", "ticks", "seconds", "deaths", "fights", "talks", "pickups"}` (`ended` is `all goals reached`, `stuck`,
  `dead` or `out of time`). A failure is `{"error", "fix"}` and the exit code 1. Only JSON lines go to standard
  output. Without `--json` the same in words.
- **The MCP server's `playtest` tool** takes `world`, `goals` (a list, each goal one string, as `quest The broken
  sword` or `reach 22`), `ticks`, `give` (a list of item numbers) and `solve`, and answers with the JSON lines above
  and each stuck place's picture as an image.
- **In a script**: `playtest GOAL...` turns the bot on in the game as it is (in play, in the world the hero is in,
  in real time: `wait` while it plays); `playtest` prints its answer so far as `script: playtest {...}` lines;
  `playtest off` stops it. No pictures there.

### Fair fights and prices (--level-balance)

`neopets-app --level-balance 91003` judges the world's fights against what the hero is likely to have by then, and its
prices against the NeoPoints there are to find by then, by the game's own numbers read from the disc (the enemies'
monster rows, the items' stats and carry limits, the hero's growth and healing words). A world the levels folder's
campaign holds is judged in the campaign's order, the worlds before it counted; any other world from a new game (the
Farmer's Clothes, three Red and three Purple Juppies, no weapon, no NeoPoints).

The model (this build's own; it doesn't play the fight):

- **What the hero has by a fight**: the start's things (a new game's kit, or the campaign's start: its kit, start
  point, act, `item` and `money` lines), then each world in the campaign's order (its start world first). In a world
  he first takes everything not behind a fight (the items lying about, the chests, breakables and digs, what events
  and talks give that no fight sets off) and buys what a shop there sells that makes him better and that he can pay
  for then (a better weapon or armour, a health stat-up, healing items up to their carry limit); then he takes its
  fights one at a time (`off` spawners and hidden enemies last, else by id), each giving its sure drops (`drop ITEM`
  at 100), its NeoPoints and what its `defeat` or `cleared` events give. A quest's prizes come at its world's end. His
  health is his start and a step for each health stat-up (once per world and item, as the game's); his weapon and
  armour are the best he holds.
- **A fight**: a spawner's waves (no more standing at once than its `alive`), or placed enemies fought together when
  they share an `alarm` group or stand within 20 of each other (across the ground). He fights one enemy at a time with
  Tor's combo as the game's own example plays it (three swings, step factors 1, 1 and 2, in 100 ticks; the damage is
  the game's: his weapon's attack less the enemy's defence, no Mote). Meanwhile the enemies strike: each attack slot's
  damage through his armour, at most once per its cooldown or the recovery after an attack, whichever is longer, plus
  the wait for its chance roll; only as many strike at once as the game's attack manager lets (its weight budget from
  his weapon and armour; enemies that keep their distance are never held back). The damage he would take while he
  defeats them all, against his health and the healing items he holds, gives the verdict, and each fight's healing
  used is gone for the next. Dodging, blocking, Mote powers, the first blow's double damage and the time enemies spend
  winding up aren't counted, so it errs on the enemies' side.
- **Verdicts**: `fair`; `hard` (more damage than his health and heals, unless he dodges and blocks well; not a
  warning); `too strong` (more than three times his health and heals, or he can't hurt an enemy at all: no weapon,
  or a defence above his blows); `weak` (every enemy falls to his first swing and he loses at most a twentieth of
  his health); `not judged` (with why: an enemy that isn't one of the game's common enemies, a character the disc
  doesn't have, the hero being Roberta, whose shots it doesn't count yet).
- **Bosses**: a `boss` with `kit` is fought with the game's own things for it, as fair as the game's fight. Without
  `kit` his weapon is set against the one the game gives him for that fight: too strong with none or with less than
  half its attack, hard with a weaker one.
- **Prices**: each thing for sale with the point of his way by which there are that many NeoPoints to find
  (`on reaching world W`, `in world W before its fights`, `after spawner 20 ... in world W`, `by the end of world W`),
  or never.
- **Time trials**: against the player bot's time (part 75, Playtests below): `--level-balance` and the MCP server's
  `balance` run the bot headless through each trial that has a `finish` point, with the goals `reach` its gate, then
  `reach` its finish point, and take the game time between the two (the shortest way at full speed; a run of some
  seconds for each trial). A clock shorter than the bot's time warns, its fix a `limit` of at least 1.25 times it; one
  under 1.25 times it is `hard` (a player has little to spare; not a warning); one more than three times it is `weak`
  (not a warning). A trial that ends back at its own gate, or one the bot doesn't get through (its why says where it
  stuck), isn't judged; `--level-check`, the script's `balance` and `--no-bot` don't run the bot.

The warnings, each with its fix on the next line (`    fix: ...`):

- `fight`: a fight far too strong for what he has then, with his things in brackets and why (the seconds he needs,
  the damage he would take against his health with heals; or that he has no weapon).
- `weak`: a trivially weak fight whose `defeat`, `cleared` or `won` event ends a quest (`done`) or rolls the credits.
- `price`: something for sale in the world that would make a fight there winnable, but costs more than he has by then.
- `shop`: part 73's: a price above all the NeoPoints there are to find (said once, with `--level-solve`'s words).
- `trial`: a time trial's clock shorter than the player bot's time from its gate to its finish.

`--level-balance campaign [FILE]` judges the campaign's worlds in order (the levels folder's campaign.txt when no file
is named); `--level-balance FILE` takes a level file. The text answer is a head line (the worlds, how many fights and
warnings, what the hero starts with), then `fight: WHAT (world W): VERDICT: WHY` with `    with HIS THINGS` under it,
`price: ...`, `trial: ...`, the warnings and `note: ...` lines. `--json` prints JSON lines instead: first `{"balance":
[WORLDS], "start": "...", "fights": N, "warnings": N}`, then `{"fight": "spawner|enemy|group|boss", "world": W, "id":
ID, "ids": [...], "what": "...", "kit": "...", "health": N, "heals": N, "seconds": S, "damage": N, "verdict":
"fair|hard|too strong|weak|not judged", "why": "...", "enemies": [...]}` for each fight (`enemies`: the numbers it
went by, each kind once: `{"name", "class", "health", "defence", "weight", "approach", "recovery": [MIN, MAX],
"strikes": [{"damage", "chance", "cooldown": [MIN, MAX], "range": [MIN, MAX], "missile", "anger"}]}`, times in ticks,
60 a second), `{"price": NP, "world": W, "id": ID, "item": ITEM, "name": "...", "when": "..."|null, "money": NP}` for
each thing for sale (`money`: the NeoPoints there are by `when`, or all there are), `{"trial": ID, "world": W,
"limit": S, "bot": S|null, "verdict": "...", "why": "..."}` for each time trial, `{"finding":
"fight|weak|price|shop|trial", "world": W, "id": ID, "message": "...", "fix": "..."}` and `{"note": "...", "world":
W|null, "id": ID|null}`; a failure is `{"error": "...", "fix": "..."}`. The exit code is 1 when there are warnings, 2
when the world or campaign couldn't be read.

`--level-check` gives the same warnings, each on its piece's line with its fix (in `--level-check --json` and the MCP
server's `check`, the problem's `fix`). The MCP server's `balance` tool takes `world` (or `campaign: true`) and `bot`
(false: the time trials aren't run) and answers with the JSON lines above. In a script (below), `balance` prints the
open world's answers as the editor has it now, a `script:` line each.

### Quests as outlines

A quest is many lines: its `quest` and `step` lines, a talk with its nodes for each conversation, and an event for
each thing that moves it on. Instead, write it as an outline (part 81): the quest's name, who gives it, its steps in
order, each with what it needs and gives, and what is said. The tool compiles the outline into those same lines, the
ones the recipes below write by hand, so nothing new runs them; and it reads a quest of a world back into an
outline, so you can change it and write it again.

- `neopets-app --level-quest WORLD read "NAME" --json` prints the quest as one JSON line: its outline, with `from`
  (the world, the quest's id, each part's piece ids, and each piece the outline names: its first line and its name).
  Without `--json` it prints the outline as text for people to read (the JSON form is the one written back).
- `neopets-app --level-quest WORLD write FILE.json` (or `-` for standard input) compiles an outline into the world.
  `--allow-disc` lets it write a disc world's file of changes; otherwise only your worlds (91000 to 91999).
- In a script: `quest read NAME` and `quest write {JSON}` (the outline on one line; `"world": N` for another world
  than the one being edited), each answer printed as `quest {...}`. The MCP server's tools: `quest_read` (`world`,
  `name`) and `quest_write` (`world`, `outline`, `allow_disc`). A quest whose steps are in several worlds: Quests
  across worlds below (`campaign` or `worlds`).

The outline is a JSON object (keys in any order):

- `quest`: the quest's name (as its `quest` line has it; the actions and tests call it by it). `side`, `about`,
  `reward` (a list: `"money 100"`, `"item 106"`, `"item 12 2"`, `"flag 600"`) and `at` (where the editor shows it)
  are its `quest` line's. Left out, a new quest's `at` is above the character who gives it.
- `make` (optional): pieces to make first, each part 67's add operation with a `name` ("Changing a world by
  operations" above: `{"kind": "character", "character": [914, 0], "at": [4, 0, 8], "name": "Lucy"}` or `{"line":
  "add _ item 153 at -10 0 20", "name": "Negg 1"}`). The outline names them by that name. A piece of that name
  already in the world is used instead (so writing the same outline again doesn't make them twice). Pieces are made
  only when `make` asks: the outline's other names and ids must be of pieces the world has.
- `giver`: what starts the quest, as a step's `needs` and what is said (below). Its piece tests that the quest
  hasn't started (`quest "NAME" new`), and starts it on its first step at the end of what is said (in a talk, at the
  end of the choice that accepts). `"who": WHO` is short for `"needs": {"talk": WHO}`.
- `steps`: a list, in order, each `{"text", "marker", "reward", "needs", ...what is said}`. `text` is the step's
  words in the journal (`{NAME}` shows a value), `marker` the piece its marker points to, `reward` as the quest's.
  The steps are numbered 1, 2, 3, ... (`"n": N` gives one its own number; numbers go up). A step's piece tests
  that the quest is on that step (`step "NAME" = N`) and moves it on (`step "NAME" next`).
- `kept`: lines of the quest's own that an outline can't say (a read gives them), each piece's lines as the file
  writes them, `\n` between them: written back as they are. Leave them in when you write a read outline back; take
  one out to take its piece away.

A piece is named by its id (a number) or its name in the editor's Hierarchy (a string: its `name` line, or a name
`make` gave it). Places are `[x, y, z]`.

`needs` has one way it is set off, and what else must hold:

- `"talk": WHO`: talking to an added character (its id or name), or `{"town": "NAME"}` a disc world's own
  townsperson: a `talk` piece, its nodes what is said.
- `"pickup": [ITEMS]` or `"defeat": [CHARACTERS]` (one, or a list): picking up added items, defeating added
  characters or boss fights. With more than one, `"count": "VALUE"` counts them in a value (an event `pickup ID do
  add VALUE 1` for each, so those picked up before the step count too) and the step moves on when the value reaches
  `need` (all of them when left out): `{"pickup": [10, 11, 12], "count": "pieces"}`. Show the count in the step's
  text: `"Find the pieces ({pieces}/3)"`.
- `"cleared": SPAWNER` (and `"wave": N`): a spawner's wave cleared (that wave, or any).
- `"reach": PIECE` or `[x, y, z]`: walking into an area round it, `"size": [6, 4, 6]` when left out (and `"turn"`,
  `"shape": "cylinder"`).
- `"on": "WORDS"`: any trigger, as an event's words after its id: `"bought 14"`, `"won 5"`, `"enter"`, `"leave box
  at 0 0 5 size 4 4 4"`.
- `"if": [TESTS]` (alone: as soon as they hold; with a way: they must hold too): tests as the file writes them,
  `"flag 300 on"`, `"value gongs >= 3"`, `"item 40 >= 1"`.
- `"bring": [[ITEM, N], ...]` (or an item's number for one): the hero must have them (`item ITEM >= N`), and they are
  taken when the step is done (`take ITEM N`).
- `"once": true` (the first time each visit) or `"ever"`; `"anytime": true`: no test of the quest's step (the piece
  moves the quest on whatever step it is on; a read gives it for a hand-written piece with no such test).

A step with no `needs` has no piece: nothing in the outline moves the quest past it (a warning says so; a line in
`kept` may).

What is said, in the giver and in each step:

- `say`: the lines, in order. A line is `"words"` (said by the speaker), `["NAME", "words"]` (said by NAME; `"hero"`
  the hero, `"none"` no name over the box), or `{"speaker", "text", "emote", "hero", "do"}` (the character's and the
  hero's gestures, and actions run once the line is read). `speaker`: who says the lines with no name of their own;
  left out, the character's name in the Hierarchy (in a talk) or no one.
- `ask`: the choices after the last line, each `{"choice": "Yes", "say": [...], "ask": [...], "accept": true}`
  (2 to 4; a plain string is a choice that ends the talk). The choice with `accept` starts the quest (or does the
  step) once its lines are said; the others end the talk, and it can be talked to again. A choice's own `do` (a list
  of actions, as a line's) runs as it is picked, with its first line (or on its own when it says nothing):
  `{"choice": "Yes", "say": ["Rest well."], "do": ["heal"]}`.
- `do`: actions run as it starts the quest or does the step, before the quest moves on; `after`: actions run after
  it (each as the file writes it: `"spawn 20"`, `"text \"Thanks!\""`, `"give 12 1"`).
- Without a talk (`pickup`, `reach`, `on`, ...), `say` is shown first, each line as a `say` action (or `text` with
  `"none"`); choices, the hero's lines, gestures and a line's `do` need a talk.

A full outline (Lucy, two neggs and her gate made in a new world; the neggs counted; brought back to her; then
her gate reached):

```json
{
  "quest": "Lucy's neggs",
  "side": true,
  "about": "Lucy dropped her neggs on the way home.",
  "reward": ["money 50"],
  "make": [
    {"kind": "character", "character": [914, 0], "at": [4, 0, 8], "name": "Lucy"},
    {"line": "add _ item 153 at -10 0 20", "name": "Negg 1"},
    {"line": "add _ item 153 at 0 0 35", "name": "Negg 2"},
    {"kind": "point", "at": [20, 0, 20], "name": "Lucy's gate"}
  ],
  "giver": {
    "needs": {"talk": "Lucy"},
    "say": ["Oh dear, I dropped my neggs on the way home.", "Will you find them for me?"],
    "ask": [
      {"choice": "Yes", "say": ["Thank you! There were two of them."], "accept": true},
      {"choice": "Not now", "say": [["hero", "Sorry, not now."]]}
    ]
  },
  "steps": [
    {"text": "Find Lucy's neggs ({neggs}/2)", "marker": "Negg 1",
     "needs": {"pickup": ["Negg 1", "Negg 2"], "count": "neggs"}},
    {"text": "Bring the neggs to Lucy", "marker": "Lucy", "reward": ["item 60"],
     "needs": {"talk": "Lucy", "bring": [[153, 2]]},
     "say": ["My neggs! Thank you.", {"speaker": "hero", "text": "Glad to help.", "hero": 2}],
     "after": ["heal"]},
    {"text": "Meet Lucy at her gate", "marker": "Lucy's gate",
     "needs": {"reach": "Lucy's gate", "size": [4, 4, 4]},
     "say": [["Lucy", "Come in, come in!"]]}
  ]
}
```

Written into a new world (`--level-new`, then `--level-quest 91003 write lucy.json`), it adds these lines (the
talks and the `when` event have places only for the editor to show them at: near their character or what they
count):

```text
add 1 character 914 0 at 4 0 8
name 1 "Lucy"
add 2 item 153 at -10 0 20
name 2 "Negg 1"
add 3 item 153 at 0 0 35
name 3 "Negg 2"
point 4 at 20 0 20
name 4 "Lucy's gate"
quest 5 "Lucy's neggs" side about "Lucy dropped her neggs on the way home." reward money 50 at 4 2 8
step 5 1 "Find Lucy's neggs ({neggs}/2)" marker 2
step 5 2 "Bring the neggs to Lucy" marker 1 reward item 60 1
step 5 3 "Meet Lucy at her gate" marker 4
talk 6 1 at 4 2.5 8 if quest "Lucy's neggs" new
node 6 1 "Lucy" "Oh dear, I dropped my neggs on the way home." then 2
node 6 2 "Lucy" "Will you find them for me?" ask "Yes" 3 "Not now" 4
node 6 3 "Lucy" "Thank you! There were two of them." do step "Lucy's neggs" 1
node 6 4 hero "Sorry, not now."
event 7 pickup 2 at -10 0 20 do add neggs 1
event 8 pickup 3 at 0 0 35 do add neggs 1
event 9 when at -10 0 20 if value neggs >= 2 and step "Lucy's neggs" = 1 do step "Lucy's neggs" next
talk 10 1 at 4 2.5 8 if item 153 >= 2 and step "Lucy's neggs" = 2
node 10 1 "Lucy" "My neggs! Thank you." then 2
node 10 2 hero "Glad to help." hero 2 do take 153 2; step "Lucy's neggs" next; heal
event 11 box at 20 0 20 size 4 4 4 if step "Lucy's neggs" = 3 do say "Lucy" "Come in, come in!"; step "Lucy's neggs" next
```

Writing it: the outline is checked first (its JSON, then each part: a name or id that isn't there, a test or action
that doesn't read, choices with none that accepts), then the world as `--level-check` checks it (and the disc's
things, as part 67's operations check them). It is all or none: an outline with a mistake is refused, nothing is
written, and the answer is one `{"error": "...", "fix": "...", "part": "..."}` line for each mistake (`part`: where
in the outline, `steps[1].needs` or `step 2`, `giver`, `make[0]`, `kept[0]`, ...), then `{"outline": "NAME", "ok":
false, "written": false, ...}`; the exit code is 1 (2 when the file can't be read as JSON).

Written, the answer is `{"outline": "NAME", "ok": true, "world": W, "written": true|false, "replaced": true|false,
"id": QUEST, "giver": ID, "steps": [{"step": N, "id": ID, "counts": [IDS]}], "made": [{"name", "id"}], "reused":
[{"name", "id"}], "kept": [IDS], "removed": [IDS], "warnings": [...], "errors": N, "finished": true|false, "file":
"...", "version": "..."}` (`counts`: a step's counting events; `errors`: the level's errors after it; `finished`:
whether the solver finishes the world's quests), then the solver's lines on the world as written ("Can it be
finished" above). The file is written as part 67's operations write it: once, its other lines and comments kept,
the quest's new lines at the end, a version of it kept first, an open editor reading it again at once.

Writing over a quest: when the world has a quest of the outline's name, its own lines are replaced and nothing else
is touched. Its own lines are its `quest` line and steps, the talks and events that test it or move it on, and the
events that only count a value one of those tests (and nothing else uses). Each part keeps its piece's id, so a part
that didn't change keeps its lines as they were (writing a read outline back changes nothing: `"written": false`); a
part changed is written again in its place; a piece no part has any more goes (`removed`). Lines of the quest's own
in `kept` are written back as they are.

Reading back: each of the quest's own pieces becomes its part of the outline when compiling that part makes the same
piece again (its tests may be in any order, and where the editor shows a talk, or an event with no area, doesn't
count). A piece an outline can't say (a second piece for the same step, a talk whose choices do different things, a
cutscene that tests `quest "NAME" done`) is put in `kept` instead, so a round trip loses nothing. A piece that moves
the quest on with no test of its step is given to the first step nothing else moves on, with `"anytime": true`. A
talk that takes items without testing for them reads as `do` actions (`"take 40 1"`), not `bring`. The answer's keys
come in alphabetical order; give yours in any.

### Buttons and modes (part 87)

Minigames anyone can make: events that wait for a button, and a mode piece that takes over the camera and the
controls while a minigame runs. All of this is this build's own (the game's own minigames are fixed code and have
nothing like it); nothing in it is the original's.

- **The button trigger**: `event ID button BUTTON [hold SECONDS] [mode MODE] [once [ever]] [if TEST ...] do ...`.
  BUTTON is named by the game's action on it, as the Controls pages name them: `jump` (Cross), `attack` (Circle or
  R2, as the game attacks with either), `talk` (Square; `use` is read too), `items` (Triangle), `guard` (L1), `run`
  (R1), `l2`, `r2`, `l3`, `r3` (the sticks' presses) and the D-pad's `up`, `down`, `left` and `right`. The PS2
  names `cross`, `circle`, `square`, `triangle`, `l1` and `r1` are read too and written back as the action's word.
  It reads the game's own pad, so whatever key, mouse button or controller button the player has bound to that
  action counts (keyboard and controller alike). Start, Select and the hero switch are not buttons for it.
  - Without `hold` it runs at each press (`once` for the first only). With `hold SECONDS` (0.05 to 600) it runs once
    when the button has been held that long, and not again until it has been let go and held again.
  - With `mode MODE` it counts only while that mode piece is on (a hold starts again from nothing when the mode
    comes back on).
  - It counts no press while a text box is up or a script or a camera shot holds the hero (the box takes its own
    buttons), nor on a menu page.
- **The mode piece**: `mode ID [camera fixed|above|side|follow [DISTANCE]] [fov FOV] [controls move|aim|none]
  [hide] [hold] at X Y Z [turn YAW PITCH ROLL]`. Nothing happens until an event's `mode ID on` turns it on; while it
  is on:
  - `camera fixed`: the view stands at its `at`, looking along its turn as a `camera` piece does (yaw 0 looks
    along +z; pitch 90 looks straight down, +z then up the screen). `camera above D`: D (15 if left out, 1 to 500)
    straight above the hero's middle, looking down, its yaw up the screen. `camera side D`: level with the hero's
    middle, D away, looking at him the way its turn's yaw faces (its pitch tilts it). `camera follow D`: D behind
    the way the hero faces (easing round after him), its pitch above him. `fov F`: the view's height in degrees (10
    to 120, 50 if left out). No `camera`: the hero's own camera stays.
  - `controls move`: the stick walks the hero (by the ways on the screen, the mode's camera's), and no button does
    the game's own thing (no jump, attack, talk, guard, item, quick item, HUD, hero switch or right-stick aim).
    `controls aim`: the stick turns him where he stands (to the way it points on the screen) and only the attack
    attacks. `controls none`: nothing moves him. No `controls`: they do as ever. Every button still reaches the
    `button` triggers, a text box still takes its buttons, and Start (the item screen) and Select (the pause) still
    open their pages.
  - `hide`: the hero is not drawn (nor his sword and shield, nor his shadow). `hold`: he can't walk, run or jump
    (he may still attack, unless the controls say otherwise).
- **The mode action**: `mode ID on` turns it on (a mode already on is ended first: one mode at a time); `mode ID off`
  ends it. It ends too when the hero dies, when he leaves the world (any way: a door, `go`, `warp`, a load), and if
  its piece is taken away. Ending gives everything back as it was: the hero's own camera (the stick, the mouse and
  R3 didn't reach it meanwhile; it kept following him), his controls and his look. A camera shot (`camera`,
  `glide`, `track`, a cutscene) shows over a mode's camera while it runs.
- **Checks** (`--level-check`): an error for `mode ID on|off` or a button's `mode MODE` that names no mode piece;
  a warning for a mode no event turns on, and for one that takes nothing over (no camera, controls, hide or hold).
- **A counting game** (the scenario "buttons and modes" plays this one): walking into event 3's box turns mode 2
  on (a fixed camera looking straight down, nothing moving the hero) and shows the count; each Jump adds one; three
  end it.

```
mode 2 camera fixed controls none at 0 20 4 turn 0 90 0
event 3 box at 0 0 6 size 4 4 4 once do mode 2 on; counter presses "Presses"
event 4 button jump mode 2 do add presses 1
event 5 when once if value presses >= 3 do mode 2 off; counter presses off; text "Three!"
```

- **In a script**: `pad JUMP` (or `pad ATTACK 2`, held two seconds) presses a button by the trigger's words as
  well as by the pad's (`pad CROSS`); `mode` prints the mode on (`mode 2 on | camera fixed controls none | follow
  way 0.0 | own eye X Y Z`, the last the hero's own camera kept behind it, or `mode none`); `mode ID on|off` turns
  one on or off as the action does; `eye` prints the camera, `hero` the hero's place and `test watch` the values.
  `--level-schema` has the forms: the line `mode`, the trigger `button` and the action `mode`.
- **In the editor**: the + menu's "Mode (minigame camera and controls)" puts one where the view is (a fixed camera
  looking the view's way, controls none; `mode new` in a script); its Settings line in the Inspector takes the
  words after its id; the Hierarchy shows it as "Mode ID (its settings)"; its gizmo is a camera's (where a fixed
  camera stands) or a diamond with an arrow its turn's way; Align with view (Ctrl+Shift+F, or `camera align` in a
  script) puts a fixed camera where the view is. An event's trigger "Button pressed" takes `jump`, `attack hold 2`
  or `jump mode 5` as its target; its action "Mode" names the mode, then on or off.
- **MCP**: no tool of its own: `world_change` (an `add` of a `mode` line, an `event` line with a `button` trigger
  or a `mode` action) and `world_write` make them, `check` checks them, `schema` has their forms.

### Score and lives (part 88)

A minigame's score, lives, best scores and chance, built on part 87's modes and buttons: a minigame is a mode with
buttons, a score and lives. All of this phase is this build's own (the game's own minigames are fixed code and keep
no such numbers); nothing in it is the original's.

- **The score**: `counter NAME "LABEL" score` shows value NAME big at the top of the screen, apart from the quest
  list, its label over it in the game's own font and colours (`counter NAME "LABEL" of N score` shows `3 / N`). Under
  it, `Best: N` once the world keeps a best for NAME. A timer NAME running shows its time left, as a counter does.
  The last `score` counter shown is the one the HUD shows; `counter NAME off` takes it away.
- **Lives**: `counter NAME "LABEL" lives` shows `LABEL: 3` under the score (at the top when there is no score). The
  value is an ordinary value: `set lives 3` gives three, `add lives -1` takes one (lives lost by an action).
- **A mode's lives**: `lives NAME [hit]` on a mode piece (`mode ID ... lives NAME [hit] at X Y Z`) makes value NAME
  the hero's lives while the mode is on. A death (a hit or a hazard's hurt that empties his health, deadly ground,
  deep water; not a `kill`) with NAME above 0 takes one and spares him: his health and magic filled, put back where
  he stood when the mode came on. With `hit`, each hit that hurts him (not a poison tick, not one he guards) takes a
  life instead of health. For a second after a life is lost no other is taken. With NAME at 0 or below his death
  is the game's own (and ends the mode).
- **Running out**: the trigger `out NAME` (`event ID out NAME do ...`) runs when value NAME goes from above 0 to 0
  or below, by a `set`, an `add`, a `random` or a lost life. Its actions run on the next tick.
- **Best scores**: `best NAME` keeps value NAME as this world's best for it, in the saved game (with the save slot's
  quests and values), when it is above the best kept, or none is kept yet. The tests `best NAME OP N` (the best
  kept, 0 while none is) and `best NAME beaten` (value NAME now above the best kept) ask about it; give the test
  before the `best` action that keeps the new one. The test panel's Reset level forgets the world's bests.
- **Random numbers**: `random NAME MIN MAX` sets value NAME to a whole number from MIN to MAX (each as likely; MIN may
  be below 0). `chance N` (a test) rolls N in 100.
- **Random choices**: `choose`, then actions, `or`, more actions (as many `or`s as you like), then `end`: one of the
  parts, each as likely, runs. A `choose` can stand inside another block and hold blocks of its own; an `or` outside
  a `choose` is left out.
- **Lists of pieces**: `list ID PIECE [PIECE ...] [at X Y Z]` names pieces to pick from (1 to 64). It picks one at
  random when the hero comes into the world; the action `pick ID` picks again. Any action or test that names the
  list means the piece it has picked: `show 70`, `hide 70`, `near 70 2`, `drop 70` (a list of points), `move 70 ...`.
  A trigger names a piece itself (`pickup 70` with 70 a list is an error), and so does every other piece.
- **Checks** (`--level-check`): an error for a `pick` of something not a list, a list naming no piece or a list, a
  trigger or piece naming a list, an `or` outside a `choose`, and a list whose pieces aren't what an action wants
  (`show` of a list holding a point); a warning for an `out` of a value nothing sets, a mode's lives nothing says
  have run out (no `out` event) or never set, a `best` of a value nothing sets, a best test with nothing keeping it,
  a `choose` with one part, and a list nothing names.
- **A snapping game** (the scenario "score and lives" plays this one): walking into event 3's box starts a round: no
  snaps, three lives, the score and lives shown, mode 2 on. Each Jump scores; the attack loses a life; Square hurts
  the hero to death (a life is lost and he is spared); when the lives run out the mode ends and the best is kept.

```
mode 2 camera fixed controls none lives lives at 0 20 4 turn 0 90 0
point 10 at 4 0 12
point 11 at -4 0 12
list 9 10 11
event 3 box at 0 0 6 size 4 4 4 do set snaps 0; set lives 3; counter snaps "Snaps" score; counter lives "Lives" lives; mode 2 on
event 4 button jump mode 2 do add snaps 1; choose; add bonus 1; or; add bonus 2; end
event 5 button attack mode 2 do add lives -1
event 6 button talk mode 2 do hurt 999
event 7 out lives do if best snaps beaten; add beaten 1; end; best snaps; mode 2 off; random roll 1 6; pick 9
event 8 when if near 9 3 do add near 1
```

- **In a script**: `score` prints the HUD's score and lives, the bests this world keeps and the lists' picks, as
  `score Snaps 3 best 5 | lives Lives 2 | bests snaps 5 | picks 9=10` (`score none`, `lives none`, `bests none`,
  `picks none` when there are none); `test watch` prints every counter, the HUD's marked `(score)` or `(lives)`.
  `--level-schema` has the forms: the line `list` and the mode's `lives`, the trigger `out`, the tests `best` and
  `best beaten`, the actions `random`, `best`, `pick`, `choose` and `or`, and the counter's `score` and `lives`.
- **In the editor**: the Inspector's trigger "Value runs out" takes the value's name; its actions "Random" (the
  value, then the least and most), "Best" (the value), "Pick" (the list), "Choose" and "Or"; the test "Best" (the
  value, then beats its best or a comparison); a counter's second field takes `score` or `lives` last (`Snaps
  score`); a mode's and a list's Settings line take their words after the id. A list line is written by hand or by
  a tool (`world_change`); it shows in the Hierarchy as "List ID (N pieces)".
- **MCP**: no tool of its own: `world_change` (an `add` of a `list` or `mode` line, an `event` line with an `out`
  trigger or the new actions and tests) and `world_write` make them, `check` checks them, `schema` has their forms.

### Winning and losing (part 91)

The end of a minigame: a mode ended won or lost, with an end screen that shows the score and the best and offers a
retry, and prizes by the score. Like all of this phase it is this build's own; the end screen's layout is its own too
(the game's own minigames' result screens are not in the specs: request R-0364 asks), drawn in the game's own box,
fonts and button pictures.

- **The mode's score and prizes**: `score NAME` on a mode piece makes value NAME its score; `prize LEAST PRIZE` (as
  many as 16) gives PRIZE at the mode's end when the score is LEAST or more (LEAST may be below 0). PRIZE is `money N`
  (NeoPoints), `item ITEM [N]` (N of item ITEM, 1 if left out) or `flag N` (a story flag turned on, not shown). Each
  prize the score reaches is given, so `prize 10 money 50 prize 20 money 100` gives 150 for 20.
- **The end**: the action `mode ID win` or `mode ID lose` ends mode ID while it is on (left alone when it isn't): its
  score (the mode's `score` value, else the value of the HUD's `counter ... score`) is read and kept as this world's
  best for it when above the best kept (as `best NAME` keeps it, in the saved game), the prizes it reaches are given,
  won or lost, the game's win or lose jingle is asked for, the mode ends (the camera and controls given back) and
  the end screen comes up. Each end gives the prizes again; keep a value if they should come once.
- **The end screen**: a box in the middle of the screen, in the game's own dialogue box and fonts: "You won!" or "You
  lost", the score as its counter's label shows it (`Snaps: 12`), `Best: N` (the best before this round) or "New
  best!", a line for each prize (`Prize: 50 NP`, the item's name), and after a second Circle's "Retry" and Triangle's
  "Done". While it is up the level waits: no events, timers, hazards or actions run, nothing hurts the hero and the pad
  reaches only the screen. Circle (or Cross) retries: the actions waiting after the win or loss are dropped, the hero
  is put back where he stood when the mode came on, and the actions of the event that turns it on (the first with
  `mode ID on`) run again, `once` or not (with no such event the mode just comes on). Triangle closes it: the actions
  after the win or loss go on. Leaving the world closes it too.
- **The sounds**: the game's own stingers, as `sting` plays them (one at a time, the Jingles level): stinger 7 for a
  win (the fanfare of the game's item showcase, SPEC-0021) and stinger 3 for a loss ("Character Dies", the game's
  death jingle, SPEC-0055); the buttons play the Whinny betting screen's menu cues (0x97 Retry, 0xA2 Done).
- **Checks** (`--level-check`): an error for `mode ID win|lose` naming no mode piece; a warning for a mode with
  prizes but no `score`, a score nothing sets, and a score or prizes with no `mode ID win|lose` to end it.
- **A snap race** (the scenario "winning and losing" plays this one): a round of 10 seconds; each Jump scores, the
  attack loses a life; the time running out wins (25 NeoPoints for 2 snaps or more, and item 57 too for 4 or more),
  the lives running out lose. After a loss the text waits until the end screen is closed with Triangle; a retry drops it.

```
mode 2 camera fixed controls none lives lives score snaps prize 2 money 25 prize 4 item 57 at 0 20 4 turn 0 90 0
event 3 box at 0 0 6 size 4 4 4 do set snaps 0; set lives 2; counter snaps "Snaps" score; counter lives "Lives" lives; timer round 10; mode 2 on
event 4 button jump mode 2 do add snaps 1
event 5 button attack mode 2 do add lives -1
event 6 out lives do timer round off; mode 2 lose; text "Try again?"
event 7 timer round do mode 2 win
```

- **In a script**: `end` prints the end screen, as `end mode 2 won | score Snaps 4 | best none new | prizes 25 NP,
  ITEM | ready` (`best N` the best before the round, `new` when this one is a new best, `waiting` before it takes
  buttons), or `end none`; `pad CIRCLE` retries and `pad TRIANGLE` closes it. `save N` saves the game into slot N (1
  to 4) of a test save file as the save screen does (the slot and, beside it, the quests, values and bests), and
  `load N` loads it as the Load page does (back into the user's world it was saved in): only with NEOPETS_SAVE_FILE
  set, never the player's own saves. `--level-schema` has the forms: the mode's `score` and `prize`, and the action
  `mode win` (`mode ID win|lose`).
- **In the editor**: the Inspector's action "Mode ends" names the mode, then won or lost (click to turn it over); a
  mode's Settings line takes `score NAME` and `prize LEAST ...` after its other words.
- **MCP**: no tool of its own: `world_change` and `world_write` make the mode's words and the action, `check` checks
  them, `schema` has their forms.

### Where the hero can go

Whether the hero can get to the things a world asks him to get to (part 74). `neopets-app --level-reach WORLD
[--json]` loads the world as `--level-query` does and maps every place he gets to from the ways into it: its start,
and each point another of your worlds sends him to (`go WORLD POINT`, `exit WORLD POINT`). From each place he can:

- **walk**: to the next place 2 across, up no more than 1.5, not into deep water or onto deadly ground, his body
  clear of walls, solids and placed objects;
- **drop** off an edge onto any lower floor (falls hurt him nowhere in this map);
- **jump**: the game's running jump (SPEC-0033: 3.2 up at its highest, 14 across at the height he left from), onto
  any floor under its arc that nothing in the way stops, a box's top or across a gap; his hands reach 3.5 over his
  feet, so an item up to 6.7 over the ground under it is got by jumping;
- **climb**: the world's ladders (from the ground in front, to the top and over onto what is behind), climbing walls
  and ceilings (onto and over their tops, down off them), grab lines (a jump to their first half, then to their
  end), your `ladder`, `climbwall`, `ceiling`, `ledge` and `grabline` pieces as the guide's climbing pieces work, and
  `anchor`s and the game's own anchors when the world gives the Rope Gun (item 36; a disc world always: within 110);
- **ride** a `mover` that slides a solid (on it at its start, off at its end, and back unless it goes `once`); a mover
  that turns or swings isn't followed;
- **go through** a door, a `go` or an `exit` to a point of the same world, from where it is set off (a door's box, an
  event's area, a conversation's character; one set off by no place, as `enter` or a test coming true, from the start).

The pieces he has to get to are: items (on the ground or for sale), characters he talks to or a `defeat` event or
quest names, chests, dig sites, doors and exits, bosses, breakables that give something or that an event waits on,
spawners an event waits on, and the areas of `area`, `leave` and `press` events. Each is got to when a place he gets
to is within its reach: about 1.5 across for an item (2.5 for one for sale), 2.5 for a chest or breakable, 2 for a
dig site, 3 for a character, 5 for a boss, inside the box or circle of a door or event area, and from no more than a
little under to his reach over the ground (an item: 1.5 under to 6.7 over).

Without `--json` it prints sentences. With `--json` it prints JSON lines and nothing else on standard output: first
the map's head,

```text
{"reach": 91003, "from": [{"name": "start", "at": [0, 0, 0], "on_map": true}], "places": 5120, "area": 20480,
 "step": 2, "bounds": [X0, Z0, X1, Z1], "bounded": false, "jump": {"height": 3.2, "distance": 14}, "hands": 3.5,
 "rope_gun": false, "ways": {"walk": N, "drop": N, "jump": N, "climb": N, "ride": N, "door": N, "rope": N},
 "pieces": 14, "reached": [IDS], "unreached": [10, 11, 12], "traps": 1, "trapped_places": 30}
```

(`places`: the places on the map, each 2 by 2, `area` the ground they cover; `bounds`: the box it looks in, the pieces
and ways in with 120 round them; `bounded`: it stopped at 400000 places and took the rest as not got to; `notes` when
there is something to say), then a line for each piece he can't get to,

```text
{"problem": "unreached", "id": 10, "kind": "item", "need": "an item to pick up", "at": [X, Y, Z],
 "message": "piece 10 (an item to pick up) at X Y Z is 12.5 above the ground he can get to under it (at X Y Z); he
 reaches 3.5 up (6.7 with a jump)", "fix": "lower piece 10 to the ground at X Y Z, or give him a way up to it there:
 steps or a ramp (25.8 degrees or less), a ledge, or a ladder 10.5 high or more", "to": [X, Y, Z],
 "nearest": [X, Y, Z], "distance": D, "via": ["walk", "jump", "walk"]}
```

(`to`: where to move it, or where a way to it would start; `nearest`: the nearest place he gets to, and `via` the ways
he takes from where he comes in to get there, in order; for a piece on
ground he can't get to, such as an island, the message says so and the fix is "join it to where he goes (a bridge,
steps, a platform or a ladder from X Y Z to it), or move piece N to X Y Z"), and a line for each place he gets into
but can't get back out of (four places or more, the biggest twenty),

```text
{"problem": "trap", "at": [X, Y, Z], "area": 120, "places": 30, "box": [X0, Z0, X1, Z1], "in": {"way": "drop",
 "from": [X, Y, Z], "to": [X, Y, Z]}, "pieces": [6], "message": "a place of about 120 square units ... that the hero
 can't get back out of: he gets in by a drop from ... to ..., and nothing he can walk, jump or climb leads back;
 pieces 6 are got to only in it", "fix": "give him a way back up from ... to ... (steps, a ramp or a ladder 6 high or
 more), or take away the way in"}
```

(a way out of the world, a door or `go` to another world, counts as a way out). The exit code is 0 when everything
is got to and nothing traps him, 1 when something isn't or does, 2 when the world couldn't be loaded (its `{"error",
"fix"}` line). A world of the disc is mapped too, but its own chests, doors and characters aren't counted as pieces:
only the level file's are.

`--picture OUT.png` takes its picture too (the game run hidden, about a minute; `--box X0 Z0 X1 Z1` for that box, else
round the level's pieces; `--show` shows the window), and prints the picture's JSON line last. It is the grid picture
of "Pictures for AIs" above, the same grid, labels and mapping, with the ground tinted: green where he gets to, orange
where he gets to but can't get back out of, red where there is ground to stand on that he can't get to, and a red ring
round each piece he can't get to. `--level-shot WORLD reach [X0 Z0 X1 Z1] OUT.png` takes the same picture. Its JSON
is the grid's, with `"kind": "reach"`, `"reach"`: the map's head as above, `"unreached": [{"id", "at", "px"}]` (`px`
null: outside the picture) and `"colours"`. Look at it after building: a red patch you meant him to get to is a
place to join up; a green patch where he shouldn't be (on a roof, past a wall) is a way you didn't mean.

`--level-check` gives each piece he can't get to as a warning on its line (`the hero can't get to it: ...`, its fix
on the next line), and `--level-solve` names it in the step that waits on it, for a world with quests, events or
conversations (each loads the world: some seconds more). In a script, `reach` prints the sentences for the open world
as the editor has it now (`reach json`: its JSON lines, each `script: reach {...}`), `reachshot FILE [X0 Z0 X1 Z1]`
takes the picture (as `gridshot` does), and `solve` uses the map. The MCP server's `world_reach` tool answers with
the JSON lines (`world`; `picture: true`, `box` or `file` for the picture, which comes back as an image), keeping the
map until the world's level or land file changes; its `check` and `solve` use the same map.

What it doesn't know: how the game's own scripts move the hero (a cut scene, a lift a disc world's script runs), a
mover that turns or swings, keys and locked doors (a door is taken as open), enemies in the way, and the numbers the
specs don't give yet (specs/REQUESTS.md R-0362: how far a longer run jumps, whether falls hurt, how near he must be to
pick things up); these are this build's own, as above.

### Put it by something

You don't have to work out coordinates to put a piece by another (part 79). An `add`, a `move` or a `turn` operation
(above) can carry `"place"` instead of `at`: where it goes, said by what it is next to. The placement is worked out
against the world as the game loads it (its ground, walls, solids and placed objects, as "Where things are" reads
them) and the level as the batch has made it so far, and then goes in as an ordinary operation of the batch, all or
none. `world_change` takes it as it is; the MCP server's `world_place` tool, `neopets-app --level-place WORLD ...` and
a script's `place ...` answer where things would go without writing anything.

```json
{"op": "add", "kind": "lamp", "place": {"ring": 8, "round": 3, "radius": 6, "facing": "out"}}
{"op": "add", "kind": "chest", "chest": [790, 1], "at": [10, 0, 40], "place": {"wall": true}}
{"op": "add", "kind": "character", "character": [914, 0], "place": {"near": 5, "side": "front", "gap": 2, "facing": 5}}
{"op": "add", "kind": "lamp", "place": {"along": 7, "every": 5, "side": "left", "facing": "in"}}
{"op": "move", "id": 12, "place": {"near": "start", "side": "left"}}
{"op": "turn", "id": 12, "place": {"facing": 5}}
```

Where (one of these; none: where it is, set on the ground there):

- `"near": ID` (or `[x, y, z]`, or `"start"`, the hero's start), `"side": "front"` (the default), `"behind"`, `"left"`,
  `"right"` or `"top"`: in front of a piece, behind it, beside it or on top of it. A piece's front is the way its turn
  faces (yaw 0 faces +z, 90 faces +x) and its left is its own left as it faces; a point faces +z. `"gap"`: between
  their sides (1 when left out). Each side is the piece's real size: a solid's, a door's or an area's `size`, a
  model's or kit scenery's size from the catalogue (`--level-catalog`'s `about X x Y x Z`) times its own size, and
  this build's own for the rest (a character 2.4 across and 3.5 tall, an item 1, a chest 3, a save point 3, a
  breakable or a dig site 2, a sign 1.5, a lamp 1, a boss 4). On top: on its top, at its middle.
- `"wall": true` (the nearest wall to where it is: give `at` on an add) or `"wall": [x, y, z]` (the nearest to that
  point), and `"reach"` (how far to look, 20): its back against the nearest wall, its front facing out from it. A
  wall is a land's wall (a house's, a cliff's), steep ground, a placed object, a rock, the world's solids, and the
  file's solids (`box`, `wall`, `cylinder`, `steps`, `ramp`), doors and solid models; not a character, a chest or a
  tree.
- `"ring": N`, `"round": ID` (or `[x, y, z]` or `"start"`), `"radius": R`, and `"angle"` (the first one's direction in
  degrees: 0 is +z, 90 is +x; then evenly round): an add makes N of it, each a copy of the first (the copies take the
  next free ids and its name). Round a piece, the ring goes round its place.
- `"along": PATH` (a `path` piece's id: along the curve it is drawn by) or `"along": [[x, y, z], [x, y, z], ...]`
  (straight between the points), `"every": N`, `"from": D` (how far along the first goes, 0) and `"count": N` (at
  most; left out, to the path's end): an add makes one every N units. `"side": "left"` or `"right"` (of the way it
  runs) puts them beside it, `"gap"` from its edge, instead of on it.
- `"at": [x, y, z]`: there, on the ground.

And with any of them:

- `"facing"`: a piece's id, `[x, y, z]`, `"start"`, or `"out"` or `"in"` (away from or toward what it is put by: the
  ring's middle, the piece, the wall, the path), `"along"` or `"back"` (the way the path or the ring runs, or
  against it), `"same"` (the way the piece it is by faces). Left out, it keeps its turn (against a wall, it faces
  out). Only its yaw changes.
- `"within"`: how far from the spot asked for it may be moved (20, or four times its size).
- `"strict": true`: refused instead of moved when the spot asked for isn't free.
- `"index"`: for a move or a turn by a ring or a path, which of its spots (from 0; the first when left out).

A piece that stands (a character, an item, a model, scenery, a chest, a save point, a breakable, a book, a dig site,
a sign, a lamp, a boss, a door, a puzzle piece, a point, a solid) is set on the ground at its spot: the floor the
hero's feet would take there (as `free` finds it), on dry ground that is level enough all round it, its body clear of
walls, solids, rocks and placed objects, and of the file's other pieces by their sizes (those the batch added or
moved before it too). When the spot asked for isn't, it goes to the nearest spot that is and says so. A piece that
doesn't stand (an event's area, a zone, a camera, a path) keeps its height over the ground at its new place. Placed
on top of a piece, it isn't checked.

The answer is the operation's (`{"ok": true, "op": "add", "id": N, "line": "..."}`, `line` every piece's lines) with
`"placed"`: one for each piece it placed, exactly where it went:

```json
{"id": 7, "at": [36, 0, 0], "turn": [90, 0, 0], "facing": "out from the middle of the ring (piece 3 (cylinder))", "reaches": true}
{"id": 9, "at": [21.5, 0, 3.2], "turn": [0, 0, 0], "moved": {"asked": [20, 0, 0], "distance": 3.2, "why": "deep water is there"}, "reaches": true}
{"id": 10, "at": [0, 0, 48.4], "turn": [180, 0, 0], "facing": "away from a wall of the world", "against": "a wall of the world", "reaches": true}
```

`at` and `turn` are as the file now writes them; `on` is the piece it is on top of; `moved` (also in the answer's
`warnings`) is the spot asked for, how far it went from it and why; `notes` say what was taken for granted (a model's
size the catalogue hasn't); `reaches` is whether the hero can get there from where he comes into the world, as "Where
the hero can go" (part 74) works it out: a place of its map within 2.5 across and 2 up or down (its map of the world as
the file was when the batch began; `false` also comes as a warning, and isn't a refusal; left out on top of a piece, for
a piece that doesn't stand, and when the map stopped short at its most places). A ring or a path's answer has `"ids"`,
every piece it made. When there is nowhere to put it (no wall within reach, no free spot within `within`, a path shorter
than `from`), the operation is refused with `{"error", "fix"}` and nothing is written.

`neopets-app --level-place WORLD FILE.json|-|JSON|WORDS... [--json]` is the dry run: the operations (one, a list, or
`{"ops": [...]}`; an object without `"op"` is an add when it has `kind` or `line`, else a move of its `id`) tried on
the world as `--level-op` would, every answer `"written": false` and the summary `"dry": true`. In words:

```text
neopets-app --level-place 91000 lamp ring 8 round 3 radius 6 facing out --json
neopets-app --level-place 91000 character 914 0 front of 5 gap 2 facing 5
neopets-app --level-place 91000 piece 12 wall
neopets-app --level-place 91000 lamp along 7 every 5 left facing in
neopets-app --level-place 91000 turn 12 facing start
```

The words are the thing (a kind with its words, `piece ID` to move one, or `turn ID` to turn one), then where:
`near ID|X Y Z|start [front|behind|left|right|top]` (or `front of ID`, `left of X Y Z`, ...), `wall [X Y Z] [reach
R]`, `ring N round ID|X Y Z|start radius R [angle A]`, `along ID|X Y Z X Y Z ... every N [from D] [count N]
[left|right]`, `at X Y Z` or `here`; then `facing ID|X Y Z|start|out|in|along|back|same`, `gap G`, `within R`,
`strict`, `index K` and `name "NAME"`. Without `--json` each placed piece is a sentence. The exit code is 0 when it
would all go in, 1 when not, 2 when it can't be read. A script's `place WORDS` (or `place {JSON}`) answers the same
about the world being played, its ground as the game has it at that moment.

Not yet: the world's own solids and ground, and where the hero can go, are as the file was when the batch began (a
solid the batch adds is kept clear of by its size, not met as a solid; a wall the batch adds doesn't shut the hero
out on the map).

### The level report

`neopets-app --level-report 91003` makes one report of a world from what the other tools find, so you (or the
user) can see it whole before and after a round of changes. `--level-report campaign [FILE]` reports the campaign's
worlds together (its start world first; the levels folder's campaign.txt when no file is named). It has:

- **Pieces by kind** (how many of each, their ids and names), **the quests** and their steps (text, marker,
  rewards) with how far the solver gets in each, and **the story flags and values** the world uses: what sets,
  clears, tests or shows each (`event 4 sets it on`), the game's own words for a story flag of its quests, the
  user's note on it (the flag browser's, `flags.txt`) and its meaning (`meaning`: what the story notes, part 84,
  say it means; null when they don't, or there are none).
- **Problems**: `--level-check`'s errors and warnings, each with where it came from (`from`: `file`, `walk`,
  `text`, `reach`, `solve`, `balance` or `notes`), and the text that doesn't fit (part 76) apart.
- **Can it be finished**: `--level-solve`'s answer (the way through, each quest, the findings).
- **Fair fights and prices**: `--level-balance`'s verdicts (the player bot through the time trials unless
  `--no-bot`).
- **Where the hero can go**: `--level-reach`'s map (above): how much of the world he gets to and by what, each piece
  he has to get to but can't and each place that traps him, with their fixes, and its picture (green where he gets
  to, red where he doesn't, orange where he can't get back out) as `WORLD-reach.png`. The check and the solver are
  given the same map, as `--level-check` and `--level-solve` are.
- **How it looks** (part 126, a world of yours): `--level-looks`'s findings (below, Dressed like the game) from the
  world loaded for the map: bare patches, pieces floating or sunken, pieces inside each other, things in grid rows,
  dark spots, each with where and a fix (not judged against a disc world's style: `--level-looks WORLD like PACK`
  does that).
- **A picture**: the grid view from above (part 69's `picture_grid`), as `WORLD-grid.png` (`--no-picture`: neither
  picture).
- **The tests the world keeps** (below): each, and with `--tests` each run and answered.
- **The quest map** (a campaign's; part 86, The quest map below): its nodes, edges and problems with their fixes, and
  its picture as `quest-map.png`.

Each tool runs once on one catalogue: the world is loaded once for its map, and the check takes the map and the
solver's and the balance's answers already found instead of finding them again. Most of the time is the pictures (a
run of the game each, the map's a minute or so) and the bot's time trials.

It writes `WORLD.md` (for people: a summary, then a section each) and `WORLD.json` (`{"report", "of", "name",
"summary", "markdown", "json", "pictures", "sections": [...]}`) and the picture into the levels folder's `reports`
folder, or `--out DIR` (for a campaign, `campaign.md` and `campaign.json`, the pictures for each world). With `--json`
it prints the report's head, then each section, one JSON object a line, and nothing else on standard output:

- the head `{"report": [WORLDS], "of": "world"|"campaign", "name", "summary": {"pieces", "quests", "errors",
  "warnings", "text_warnings", "finished" (null: no quests), "solver_findings", "fights": {VERDICT: N},
  "balance_warnings", "unreached", "traps" (the pieces out of reach and the places that trap him, null when no map
  was made), "looks" (how many looks findings, null when not checked), "tests", "tests_passed",
  "tests_failed"}, "markdown", "json", "pictures": [FILES]}`;
- for each world `{"section": "world", "world", "name", "file", "base", "start", "summary"}`, `{"section": "pieces",
  "world", "count", "kinds": {KIND: N}, "pieces": [{"id", "kind", "name", "at"}]}`, `{"section": "quests", "world",
  "quests": [{"id", "name", "side", "about", "reward", "steps": [{"step", "text", "marker", "reward", "world",
  "pieces"}], "started", "done", "reached"}]}` (each step's world and the pieces that move it on there; a quest across
  worlds also has `worlds` and `giver`, Quests across worlds below), `{"section": "flags", "world", "flags": [{"flag",
  "uses", "set", "cleared", "tested", "game", "note", "meaning"}], "values": [{"value", "uses", "set", "tested",
  "shown", "note", "meaning"}]}`, `{"section": "check", "world", "errors", "warnings", "summary", "notes", "problems":
  [...]}` (each problem as `--level-check --json` has it, and `from`), `{"section": "text", "world", "warnings":
  [...]}`, `{"section": "reach", "world", "checked": true, "from", "places", "area", "ways", "pieces", "reached",
  "unreached", "traps", "problems": [...], "picture"}` (`--level-reach --json`'s head and its `unreached` and `trap`
  lines, and its picture's line; `"checked": false` and `why` when the world couldn't be loaded), `{"section":
  "looks", "world", "checked": true, "findings": [...], "counts": {FINDING: N}}` (each finding as `--level-looks
  --json` has it; `"checked": false` and `why` when the world wasn't loaded here: the MCP server's and the editor's
  reports, whose maps were made already), `{"section":
  "picture", "world", "file", "width", "height", "grid", "pieces"}` (as `--level-shot WORLD grid` has them) and
  `{"section": "tests", "world", "file", "kept", "tests", "unreadable", "ran"}` (with `--tests` also `passed`,
  `failed` and `results`, each as `--level-test` answers it);
- then `{"section": "solve", ...}` (`--level-solve --json`'s first line, with `way`, `quests`, `findings` and
  `notes` lists of its other lines) and `{"section": "balance", "worlds", "start", "fights", "prices", "trials",
  "findings", "notes"}` (`--level-balance --json`'s lines).

Without `--json` it prints the summary and the files written. The exit code is 0 when it was written, 2 when it
couldn't be made (`{"error", "fix"}`). The MCP server's `report` tool takes `world` (or `campaign: true`), `bot`,
`picture`, `tests` and `out`, and answers with the lines above and each picture as an image (a world's grid, then
its map); a world's map is the one `world_reach` keeps. In a script, `report` prints the open world's report as the
editor has it now (no pictures, no bot, its tests listed but not run; its map as the script's `reach` has it), a
`script: report {...}` line each.

### Tests kept with a world

A world can keep its own tests in a file beside its level file: `91003.tests.txt` in the levels folder for world
91003. Keep a test for each thing the world must go on doing (its quest can be finished, a gate opens, a fight can be
won) and run them after every round of changes: they say at once what a change broke. The file's first line is
`neo-rs tests 1`; then a test a line (blank lines and `#` lines are skipped), each what to run, `=>`, and what should
come of it, with a name in quotes and a colon first if you like (`"the gate": script ...`):

- `playtest GOAL... [give ID...] [ticks N] [solve] => reached [within SECONDS] | not reached | stuck [WHY]`: the
  player bot (Playtests above) toward the goals, as `--level-playtest` takes them (a quest's name in quotes),
  headless and without pictures. `reached within 300`: every goal reached, the last by 300 s of game time. `stuck
  no route`: not every goal reached, and stuck that way at least once (`WHY` one of `no route`, `blocked`, `same
  spot`, `nothing to do`, `dead`, `no progress`, `out of time`).
- `solve [most N] => finished | not finished | quest "NAME" done | quest "NAME" not done | quest "NAME" started |
  quest "NAME" not started | finding KIND | no finding KIND | no findings`: the solver (Can it be finished above;
  `KIND` one of its findings' kinds: `step`, `start`, `lock`, `flag`, `item`, `shop`, `way`, `bound`).
- `script STEP; STEP; ... => TEST [and TEST...]`: the game run hidden with the world open in the editor, the steps (a
  script's commands, below; `play` first to play the world), then the level's tests, written as an event's `if` has
  them (`flag 300 on`, `value gongs >= 3`, `item 98 >= 1`, `quest "Bells" done`, `step "Bells" = 2`, `hp hero < 50`),
  looked at in the game as it is then (the script command `holds`). A `;` or `=>` inside quotes is part of its step.
- `check => no errors | no warnings`: `--level-check`.
- `reach => everything | ID... | not ID... | no traps`: where the hero can go (`--level-reach`): he gets to every
  piece he has to get to; he gets to each of these pieces (`reach => 12 14`); he gets to none of them (`reach => not
  30`, for a piece kept out of reach on purpose); nothing traps him. A piece he doesn't have to get to fails either
  way.

A check or solve test on a level with quests, events or conversations is given the same map, as `--level-check` and
`--level-solve` are; the world is loaded for it once (some seconds) for all the tests that ask it.

```text
neo-rs tests 1
# The broken sword stays finishable, its blades count, and the bot can do it.
"can be finished": solve => finished
check => no errors
reach => everything
"a blade counts": script play; wait 3; pad SQUARE; wait 5; pad SQUARE; wait 2; fire 28; wait 1 => value pieces = 1
"the quest": playtest quest "The broken sword" give 98 => reached within 600
```

(The script skips the arrival cutscene and closes the greeting with Square first: an event's actions wait behind a
running cutscene's.) `neopets-app --level-test 91003` runs them and answers each `PASS` or `FAIL` with what happened
(`FAIL line 6 "a blade counts": script ... => value pieces = 1: value pieces = 1 doesn't hold (pieces is 0)`). With
`--json`, one JSON object a line and nothing else on standard output: each test `{"line", "test", "name", "kind",
"expect", "pass", "got", "seconds"}` and what its kind adds (a playtest's `ended`, `reached`, `goals`, `game_seconds`
and `stuck` list; a solve's `finished` and `findings`; a script's `holds`, each `{"test", "holds", "now"}`, and
`exit`; a check's `errors` and `warnings`; a reach's `reached`, `unreached` and `traps`), a line that can't be
read `{"line", "test", "pass": false, "error", "fix"}`, and last `{"world", "file", "tests", "passed", "failed",
"unreadable", "seconds"}`. The exit code is 0 when every test passed, 1 when one failed or a line can't be read, 2
when there was nothing to run (`{"error", "fix"}`: no level file or no tests file). The catalogue is read only when a
solve or check test asks it.

The MCP server's `world_test` tool takes `world`, `text` (the tests file's whole text, written first; refused, and
nothing written, while a line can't be read) and `run` (false: only write them; the map is the one `world_reach`
keeps), and answers with `{"written", "tests", "unreadable"}` when it wrote them, then the lines above. In the
editor, File > Run this world's tests runs them in the background; the menu's line then says how many passed and
which lines failed (`--level-test` gives each answer). In a script, `holds TEST [and TEST...]` prints `script: holds
{"test", "holds", "now"}` for each test now (`now`: what the game has for it, as `flag 300 is on`, `pieces is 1`,
`quest "Bells" is active`).

### Templates

A template (part 80) is a prefab with blanks: the lines of a few pieces about 0 0 0, with named blanks in them
(`{giver}`, `{item}`, `{count}`), each with its type, a default and a line about it. Filling one in gives each blank
its value, works out its sums and repeated lines, and puts the pieces into a world about a point, turned, with new
ids (the world's next free ones, as a prefab's paste gives them): a whole working quest, fight, shop or place in one
call, which you then change as any other lines.

Twenty-one come with the game, in its folder's `templates` folder: `fetch` (a fetch quest: someone asks for a few
things lying round them), `escort` (someone walks to a safe place while the hero stays near), `arena` (an arena of
waves: walls, a gate that shuts behind the hero and opens when the last wave falls, a weapon outside it), `shop` (a
shop with its keeper: a counter with three things for sale), `square` (a village square: paving, a fountain, lamps,
townsfolk who talk, a sign), `trial` (a time trial: a gate, a finish, a prize), `hunt` (a treasure hunt: chests round
a sign, each with a piece of the treasure) and `door` (a locked door and its key: a walled room with a chest inside);
part 92's eight minigames (Minigame templates, below): `whack`, `catch`, `targets`, `maze`, `pattern`, `seek`,
`race` and `defend`; and part 125's five quests across worlds (Quest templates across worlds, below): `errand`,
`gather`, `favours`, `opening` and `reply`. Yours, and an AI's, go in the levels folder's `templates` folder (one there of the same name is
used instead of the game's).

- `neopets-app --level-templates [--json]` lists them: with `--json` one line each, `{"template", "file", "about",
  "blanks": [{"name", "type", "needed", "default", "min", "max", "piece", "about"}]}` (`needed`: it has no default, so
  it must be given; `piece`: the template's own piece a piece of the world may stand in for); one that can't be read
  is `{"template", "file", "error", "fix", "line"}`.
- `neopets-app --level-make TEMPLATE WORLD at X Y Z [turn T] [with] NAME=VALUE ... [--allow-disc] [--json]` fills
  one in and puts it into a world: its 0 0 0 at X Y Z (`--level-query WORLD height X Z` gives the ground's height),
  turned T degrees about the up axis (each piece's place and facing turned with it). A value of more than one word is
  quoted (`giver="Guardsman Hector"`), or its words follow it (`giver=1026 3`). A blank left out takes its default.
  It is all or none, as part 67's operations are: the pieces are added by them, the world is checked as `check`
  checks it, and nothing is written when a blank is missing or of the wrong type, a name names nothing or two
  things, or the pieces bring an error. Then part 73's solver answers on the world as written. Only your worlds
  (91000 to 91999) unless `--allow-disc`.
- The answer, with `--json`: `{"template", "ok": true, "world", "written", "at", "turn", "ids", "made": [{"id",
  "piece", "kind", "name"}], "stand_ins": [{"piece", "id", "blank"}], "blanks": {NAME: VALUE}, "warnings", "errors",
  "finished", "file", "version"}` (`ids` the new pieces; `made` each with its id in the template (`piece`); `blanks`
  each blank's value as it was filled in, a thing with its name; `errors` the world's errors after it; `finished`
  whether the solver finishes the world's quests; `version` the world as it was, kept as a version), then the solve
  lines (`--level-solve --json`'s). Refused: each mistake `{"error", "fix", "blank", "line"}` (`blank` the blank it
  is about, `line` the template's line), then `{"template", "ok": false, "world", "written": false}`, and exit code 1.
- In a script: `template list`, and `template make TEMPLATE [WORLD] at X Y Z [turn T] [with] NAME=VALUE ...` (the
  world being edited when no world is named; an open editor reads the file again at once), each answer printed as
  `template {...}`. The MCP server's tools: `template_list` and `template_make` (`world`, `template`, `at` as `[x, y,
  z]`, `turn`, `values` as an object of the blanks' values, `allow_disc`).
- In the editor: the Project panel's Templates folder lists them (a "T" tile, what each makes and its blanks);
  double-click or drag one into the scene to put it in with its blanks' defaults, as a prefab is put in (one undo
  step, its pieces picked). One with a blank that has no default says so: make it with `--level-make`. A script's
  `template place NAME X Y Z` puts one in the same way.

A blank's value, by its type:

- `whole`, `number`: a number (`count=4`), within the blank's `min` and `max`.
- `text`: words (`quest="Lucy's errand"`), written quoted where the line has the blank outside a quote.
- `word`: one word, written as it is (a line's keyword: `ground=sand`).
- `character`, `item`, `model`, `chest`, `effect`, `breakable`, `dig`, `foliage`, `texture`, `music`, `world`,
  `book`, `movie`: one of the disc's things, by its numbers as the catalogue lists them (`giver=914 0`, `item=153`)
  or by its name: the catalogue's own (`giver=Lucy`) or the one you gave it (part 71's names; any case). A name two
  things have is refused with their numbers, to give one of them.
- `piece`: a piece already in the world, by its id (`goal=12`) or its name in the Hierarchy (`goal=Well`).
- A blank with `piece ID` (the `fetch` giver, the `escort` walker, the `shop` keeper) may name a piece already in
  the world instead (`giver=piece 12`, `giver=Lucy` when a piece is named Lucy, or a lone number for a character):
  that piece is used, the template's own piece ID isn't made, and its lines name the world's piece. The answer's
  `stand_ins` says which.

Writing a template: a text file, `neo-rs template 1` first, `#` lines are notes.

```text
neo-rs template 1
about "Coins in a ring round a post, and a cheer when they are all picked up."
blank coin item default 135 "the coin"
blank count whole default 6 min 1 max 20 "how many"
blank radius number default 8 min 2 max 100 "how far out"
solid 1 cylinder at 0 0 0 size 0.5 2 0.5
repeat count
add {10 + n} item {coin} at {radius * sin(n * 360 / count)} 0 {radius * cos(n * 360 / count)}
event {40 + n} pickup {10 + n} do add ring{uid} 1
end
event 2 when if value ring{uid} >= {count} do text "All {count} of them! You have {{money}} NP."
```

- `about "WORDS"`: what it makes.
- `blank NAME TYPE [default WORDS] [min N] [max N] [piece ID] "WORDS"`: a blank (a name is letters, digits and `_`;
  not `world`, `uid` or `n`). The words last say what it is for. No `default`: it must be given (a `piece` blank
  with `piece ID` is that piece of the template's own when none is given).
- The other lines are pieces' lines (and their `name`, `node`, `step` and `animname` lines) as a level file has
  them, about 0 0 0, each piece with an id of the template's own (under 1000000; they become the world's next free
  ids). `{SUM}` puts in a blank's value or a number worked out: the blanks, `+ - * / %`, `( )`, comparisons (`=`,
  `!=`, `<`, `<=`, `>`, `>=`), and `sin`, `cos` (in degrees), `min`, `max`, `round`, `floor`, `ceil`, `abs` and
  `sqrt`. `{NAME.name}` is a thing's name (or a piece's). Inside a quoted text a value goes in as its words. `{{`
  and `}}` are a `{` and a `}` of the line's own: a value shown in a text (`"{{found}} of 3"`).
- `world` is the world's number and `uid` the first new piece's id: a number of the make's own, to keep its values'
  names apart from another make of the same template (`ring{uid}`).
- `let NAME = SUM`; `repeat SUM [as NAME]` ... `end` writes the lines between SUM times (at most 100), NAME (`n` when
  left out) counting from 1, so their ids are sums too (`{10 + n}`); `if SUM` ... [`else` ...] `end` (a sum other
  than 0 holds).
- A template holds pieces only: no world lines (`name "..."`, `ground`, `sky`, `start`). A quest's name the world
  already has is refused (give the template's quest blank another name).

#### Quest templates across worlds

A template of pieces goes into one world, so it can't make a quest whose steps are done in other worlds: the talks
and events that move those steps on are lines of the other worlds' levels. Part 124's outlines can (Quests across
worlds, below), so part 125's quest templates are outlines with blanks: an outline template. After its `about`,
`blank` and `let` lines it has the line `outline`, then the quest's outline as JSON (the outline `quest_write` and
`--level-quest campaign write` take), with `{SUM}` in it as a piece template has them; `repeat` and `if` blocks work
the same. Filled in, it is written over the worlds as that outline is, all or none across the files, and the solver
answers across them.

- `--level-make TEMPLATE campaign [with] NAME=VALUE ... [--allow-disc] [--json]` makes one over your campaign's worlds
  (`campaign.txt`), or `--level-make TEMPLATE W1,W2,... ...` over the worlds given (no `at`: each piece made says
  its world and place). A blank of type `whole` names each world a part is in (`home`, `away`, `first`), and the
  outline's parts name them: `"world": {home}`. The quest's line is in the outline's `home`, or the giver's world. A
  piece template is refused here, and an outline template in `--level-make TEMPLATE WORLD at ...` is made over that
  one world.
- In the outline, a value inside a JSON string goes in as its words (JSON-escaped); elsewhere it is written as JSON: a
  number as a number, a thing's numbers as a number or a list (`"look": {giver}` gives `[914, 0]`), other words as a
  string. A `{` with a quote, a colon or another `{` before its `}` is the JSON's own object (`{"world": {home}}`),
  and `{{`, `}}` in a string are braces of the text's own (`"Found {{got}} of {count}"`). A comma a `repeat` leaves
  before a `]` or a `}` is taken away. Each JSON string stays on one line. The blanks are filled in against the
  first world's level (a `piece` blank names one of its pieces).
- The answer, with `--json`: `{"template", "ok": true, "worlds", "outline" (the quest's name), "home", "blanks",
  "written", "errors", "finished", "all_finished"}`, then `quest_write`'s lines (`{"outline", "ok", "home", "id",
  "worlds", "files", ...}` and the solver's lines across the worlds). `finished`: the solver finishes this quest (its
  own line); `all_finished`: one way finishes every quest of the worlds together, a search that grows with each quest
  and may stop at its bound (100000 states) when there are several, though each can be finished. Refused: the template's mistakes `{"error", "fix", "blank",
  "line"}`, or the outline's refusals `{"error", "fix", "part", "world"}` and its `{"outline", "ok": false, ...}`,
  then `{"template", "ok": false, "worlds", "written": false}`, exit code 1, and no file changed.
- In a script, `template make TEMPLATE campaign [with] NAME=VALUE ...` (or worlds with commas); the MCP server's
  `template_make` with `campaign: true` or `worlds: [...]` instead of `world` and `at`. `--level-templates --json`
  marks an outline template `"outline": true`. The editor's Templates folder lists them but doesn't drop them into
  one world: make them with `--level-make`.

The five that come with the game are shaped as the game's own quests are (How the game's quests are shaped, below;
each is written with this build's own people and words). Each blank has a default, so each is made with none given
over a campaign whose worlds are 91000, 91001, 91002 and, for `opening`, 91003; give the worlds of yours:

- `errand` (an errand between two villages): `home` and `away`; a sender gives the hero a thing, and the one it is
  for (in `away`) takes it and pays. One step, a delivery: the commonest shape of a side quest.
- `gather` (gathering from three places): `home`, `first`, `second` and `third` (`third` may be `home`); `each` of a
  thing in each place, a step a place with its count in the journal's words, then all of them brought back. Four
  steps.
- `favours` (a chain of favours): `home`, `second`, `third`; one person wants what a second has, who trades it for
  what a third gives, and back the way it went: each step names someone new. Four steps.
- `opening` (opening a new area): `home`, `fetch` and `area`; the way into `area` (an event area in `home` that
  takes the hero to point 0 of `area`, the world's start, once the quest is on its last step, and says it is shut
  before) opens when the keeper is brought a thing from someone in `fetch`; the last step is going in. A way back is
  made in `area`. Three steps, the story's shape: what it gives is the way on.
- `reply` (a delivery that comes back with an answer): `home` and `away`; a thing taken to someone in `away`, who
  gives an answer to bring back. Two steps, there and back.

Their names (people, the quest, `{quest}: first place 1`) are blanks, and a person of that name already in a world is
used instead of a new one (an outline's `make` does that), so two makes of one template need other names. A
`{{...}}` value's name has `{uid}` in it (a number of the make's own). Text of a quest's name inside a level line of
the outline (the `opening` way's `if step "{quest}"`) is put in as JSON-escaped words, so keep a quote out of it.

### The story notes

The story notes (part 84; this build's own, not the game's) are one file a campaign keeps of its story, so that the
quests and lines written for one world fit those of the others: the story so far, its places (each world, a line),
its characters (a name and a line each), its story flags and values with what each means, and a style for names and
lines. Read them before writing a world's quests or lines, and add to them after: what a new story flag means, a new
character, a paragraph of what happened.

The campaign's notes are beside its campaign file in the levels folder: `campaign.notes.md` beside `campaign.txt`. A
world of yours that the campaign doesn't hold keeps its own, beside its level file (`91003.notes.md`); a world the
campaign holds is in the campaign's. The file is Markdown, to read as it is, with fixed headings:

```text
<!-- neo-rs notes 1 -->
# The Reed Tales

## The story so far

The hero came to Reed Village to find his sister. She was last seen at the mill.

## Places

- world 91000 "A fishing village on the lake, where it starts."
- world 91001 "The old mill north of the village."

## Characters

- character "Lucy" "The baker's daughter, worried about her neggs."

## Flags and values

- flag 300 "the mill's key is found"
- value neggs "how many of Lucy's neggs the hero has found"

## Style

Short lines. Villagers say "aye"; nobody says "okay".
```

- The story so far and the style are free text (paragraphs). Places, Characters, and Flags and values are lists: a
  line each, `- world WORLD "LINE"`, `- character "NAME" "LINE"`, `- flag N "MEANING"` and `- value NAME "MEANING"`;
  a character's sheet (part 82: who they are, how they talk, what they know, where they live) is under its line,
  indented (Characters with a voice below).
  The flag and value lines are the flag browser's own lines (`flags.txt`, part 49) with `- ` before them: a line
  moves from one file to the other as it is. A section of another heading is yours, kept as it is. A list's line
  that can't be read is kept too, and said (`unreadable`, with a fix).
- `neopets-app --level-notes WORLD|campaign` prints the notes (the file as it is; an empty one when there is none);
  with `--json`, one line: `{"notes": "campaign"|WORLD, "of": "campaign"|"world", "file", "exists", "worlds",
  "title", "story", "places": [{"world", "name", "line"}], "characters": [{"name", "line", "who", "talks", "knows",
  "lives"}], "flags": [{"flag",
  "meaning"}], "values": [{"value", "meaning"}], "style", "sections": [{"heading", "text"}], "unreadable": [{"line",
  "text", "why", "fix"}], "unnoted": {"flags", "values"}}` (`worlds` the worlds they are about, the campaign's start
  first; `name` a place's world's name; `unnoted` the story flags and values those worlds' levels use that the notes
  give no meaning).
- `neopets-app --level-notes WORLD|campaign set|add|remove WORDS...` adds or changes one entry and writes the file
  (making it when there is none): `set flag 300 "the mill's key is found"`, `set value neggs "WORDS"`, `set place
  91001 "WORDS"`, `set character "Sir Aldwin" "WORDS"` (`line` may come before the words; `who`, `talks`, `knows`
  or `lives` there sets the sheet's), `add story WORDS` (a
  paragraph after the rest), `set story WORDS` (all of it), `add style WORDS`, `set style WORDS`, `set title WORDS`,
  `set section HEADING WORDS` (one of yours); `remove flag 300`, `remove value NAME`, `remove place WORLD`, `remove
  character NAME`, `remove section HEADING`; a `set` with no words takes the entry away. A quoted text is one word;
  unquoted, the words after the key are the text.
- `neopets-app --level-notes WORLD|campaign write FILE.json|-` makes a list of changes, all or none: each `{"story":
  TEXT, "add": true}` (no `add`: all of it), `{"style": TEXT, "add": true}`, `{"title": TEXT}`, `{"place": WORLD,
  "line": TEXT}`, `{"character": NAME, "line": TEXT}` (and any of `"who"`, `"talks"`, `"knows"`, `"lives": WORLD`),
  `{"character": NAME, "remove": true}`, `{"flag": N,
  "meaning": TEXT}`, `{"value": NAME, "meaning": TEXT}`, `{"section": HEADING, "text": TEXT}`, or a string of the
  words above (`"set flag 300 the mill's key is found"`); an empty text or `"remove": true` takes an entry away.
  `{"text": "..."}` instead writes the whole file. The answer: `{"notes", "ok": true, "file", "written", "made",
  "done": [what each change did]}` (`written` false: the file was already so; `made`: it was made), then the notes as
  `--json` gives them. Refused (a flag past 742, a value's name a level can't use, more than one line where one is
  wanted, a character the notes don't have): `{"error", "fix", "change": K}` (K the change refused, from 0), then
  `{"notes", "ok": false, "written": false}`, exit code 1, and nothing written.
- Only your worlds (91000 to 91999) and your campaign have notes; a guest in the host's game (co-op) writes none.
- In a script: `notes [campaign|WORLD] [read]` (the notes the world being edited is in, unless named), `notes
  [campaign|WORLD] set|add|remove WORDS...`, and `notes [campaign|WORLD] write [JSON]` (the list on one line), each
  answer printed as `notes {...}`. The MCP server's tools: `notes_read` (`world`, or `campaign`) and `notes_write`
  (`world` or `campaign`, and `changes` as the list above or `text`, the whole file).
- Where the meanings show: the flag browser (the editor's Flags tab, part 49) has a column "What it means (story
  notes)" beside your own notes, and the values a column "Means (story notes)", for the notes of the world being
  edited (read again each second, so a change an AI makes shows); with them it lists the flags the notes give a
  meaning, as it lists those you noted. Its script's `flags print` gives `meaning "..."` beside `note "..."`. The
  level report (part 78) gives each flag's and value's `meaning` from the notes (and `story_notes`, their file), and
  its Markdown a Meaning column.
- `--level-check` (and `check`) warns of each story flag a world of yours sets, clears or tests that its notes give
  no meaning, on the line that first uses it, with the `--level-notes ... set flag N` to write (`"from": "notes"`);
  only when the world has notes, so a world with none is left alone. Values aren't warned of.

### Characters with a voice

A character of yours talks through a talk piece and its nodes (part 27). Instead of writing the nodes, write the
conversation as an outline (part 82; this build's own, not the game's): what is said at its start, the choices the
player makes, what each choice brings and does, and where each goes on to. The tool measures its words as the game
shows them (Text that fits above), compiles it into the talk's lines all or none, and reads a talk back as an
outline to change and write again. Give each character a sheet in the story notes first (at the end of this
section): who they are, how they talk, what they know, where they live; read it before writing their lines.

- `neopets-app --level-talk WORLD read CHARACTER --json` prints each talk with the character (its id, or its name in
  the Hierarchy; `talk ID` for one talk, `town NAME` for a disc world's own townsfolk) as one JSON line: its outline,
  with `from` (`{"world", "id", "nodes", "character": {"id", "name"}}`) and `sheet` (the character's sheet from the
  story notes, when they have one). Without `--json` it prints each as text for people to read.
- `neopets-app --level-talk WORLD write FILE.json` (or `-` for standard input) compiles an outline into the world.
  `--allow-disc` lets it write a disc world's file of changes; otherwise only your worlds (91000 to 91999).
- In a script: `talk read CHARACTER` and `talk write {JSON}` (the outline on one line; `"world": N` for another
  world than the one being edited), each answer printed as `talk {...}`; an open editor reads the file again at once.
  The MCP server's tools: `talk_read` (`world`, `character`) and `talk_write` (`world`, `outline`, `allow_disc`).

The outline is a JSON object:

```json
{"talk": "Lucy", "if": ["flag 300 off"],
 "say": ["Hello, love.", "What will it be?"],
 "ask": [
   {"choice": "The bell", "say": ["I'll ring it for you."], "do": [{"flag": 300}], "go": "thanks"},
   {"choice": "A negg", "do": [{"give": 153}, {"set": "neggs", "to": 1}], "go": "thanks"},
   {"choice": "Work", "say": [["hero", "Any work going?"], "Find my neggs!"], "do": [{"quest": "Lucy's neggs"}]}
 ],
 "parts": [{"part": "thanks", "say": ["There you are."], "do": [{"money": 10}]}]}
```

- `talk`: whom it is with: an added character's id or its name in the Hierarchy, or `{"town": "NAME"}`. `if`
  (tests as the file writes them: it starts only while they hold), `once` (`true` the first time each visit, or
  `"ever"`) and `at` (where the editor shows it; left out, above the character) are the talk's own. `speaker`: who
  says the lines with no name of their own; left out, the character's name in the Hierarchy.
- `id`: the talk piece it is. Left out, the character's talk with the same `if` is replaced (in any order), else a
  new one is made; a read gives it.
- `say`, `ask`, `do` and `go` are what is said at the start, then the choices, what is done and where it goes on.
  A line is `"words"` (said by the speaker), `["NAME", "words"]` (`"hero"` the hero, `"none"` no name over the box)
  or `{"speaker", "text", "emote", "hero", "do"}` (the character's and the hero's gestures, and actions run once the
  line is read).
- `ask`: 2 to 4 choices after the last line: two are the game's own question (the first on Circle, the second on
  Triangle), three or four a list the stick picks from (Square takes it). Each is `{"choice": "WORDS", "say",
  "ask", "do", "go"}`, or its words alone (it ends the talk). Its lines are said once it is taken, then its `do` is
  run and it goes on to its `go`.
- `do`: actions, run once the last line is read (as it is reached when there are no lines): each as the file writes
  it (`"flag 300 on"`, `"text \"Thanks!\""`), or `{"flag": N}` (`"on": false` clears it), `{"set": NAME, "to": N}`,
  `{"add": NAME, "by": N}` (1 when left out), `{"give": ITEM, "count": N}`, `{"take": ITEM, "count": N}`, `{"money":
  N}`, `{"quest": NAME}` (starts the world's quest of that name on its first step), `{"quest": NAME, "step": N}` (or
  `"next"`) and `{"quest": NAME, "done": true}`. A read gives each as the file writes it.
- `go`: the part it goes on to: a part's name, `"start"` (the beginning again) or `"end"` (the default: it ends).
- `parts`: named parts that choices and parts go to, each `{"part": "NAME", "say", "ask", "do", "go"}`, so that two
  choices can lead to the same lines. A part no one goes to is said (a warning) and kept.
- `split`: `true` lets a line too long for the dialogue box be said in several lines, each of them fitting (the
  answer's `split` lists them). Without it a line too long is refused with its pieces as the fix.

Its words are measured before anything is written (Text that fits above, with the disc's fonts): each line in the
dialogue box (the line before three or four choices with its list under it), two choices' words beside their
buttons, each speaker's name over the box. One that doesn't fit is refused: `{"error": "start.say[0] doesn't fit in
the dialogue box: ...", "fix": "say it in 2 lines, \"...\", \"...\" (or give \"split\": true ...)", "part": "start",
"line": "THE LINE"}`. Characters the font doesn't draw are warnings.

The answer: `{"talk": ID, "ok": true, "world", "written", "replaced", "nodes", "parts": [{"part", "node"}], "split":
[{"part", "line", "into"}], "warnings", "errors", "file", "version"}` (`written` false: the talk was already so;
`parts` each part's first node, the start's 1; `version` the world as it was, kept). Refused (a choice that goes to a
part there isn't, one choice, a character that isn't one, an action that can't be read, a quest the world hasn't, a
line too long): each mistake `{"error", "fix", "part", "line"}`, then `{"talk", "ok": false, "world", "written":
false}`, exit code 1, nothing written.

A talk read back: its nodes from the first make the start; a node more than one way leads to (or none) is a part of
its own, named `node N` (its node in the file); the rest are written in place under their choices. The last line's
actions of each are its `do`; a node with no box that only does is its `do` alone. Written back as it is, nothing
changes.

A character's sheet is kept in the story notes (The story notes above), under its line in Characters, so that the
notes an AI reads first have it too:

```text
- character "Lucy" "The baker's daughter, worried about her neggs."
  - who "Nineteen; bakes for the village while her mother is ill."
  - talks "Quick and warm; calls the hero love; never swears."
  - knows "Where the mill's key is hidden; that the miller lies."
  - lives 91000
```

`--level-notes WORLD|campaign set character NAME who|talks|knows|lives WORDS` sets one (`notes_write`: `{"character":
"Lucy", "who": "...", "talks": "...", "knows": "...", "lives": 91000}`); `notes_read` gives each character's
`{"name", "line", "who", "talks", "knows", "lives"}`, and `talk_read` the sheet of the character it reads.

### Laying out a place

Laying out a place (roadmap part 83; this build's own tool for AIs, not something of the original game's) puts a
whole place into one of your worlds in a few big steps instead of piece by piece: the ground from a short
description, rooms, streets and plots for houses from a sketch, paths between places that follow the ground, and
trees, lamps and the like scattered by rules. Each step's pieces go in through the operations ("Changing a world by
operations" above), each checked, on the world as the steps before left it; the layout is all or none, so nothing is
written unless every step goes in.

- `neopets-app --level-layout WORLD FILE.json|- [--dry]`: the layout from a file (or standard input):
  `{"steps": [...]}` (or a list of steps, or one step), with `"dry": true` (or `--dry`) to try it without writing
  and `"reach": false` to skip working out whether the hero gets to the plots. One JSON line for each step, then the
  summary. Exit code 0 when it went in (or would, dry), 1 when it didn't, 2 when it can't be read. Only your worlds
  (91000 to 91999). The world is loaded once, as `--level-query` loads it (some seconds), and each step reads it as
  the steps before left it.
- The MCP server's tool: `world_layout` (`world`, `steps`, `dry`, `reach`). In a script: `layout {JSON}` (the world
  being edited, or `"world": N`; an open editor reads the file again at once), each answer printed as `layout {...}`.
- Lay the ground first: the other steps put their pieces on the ground as it is when they run, and the ground step
  doesn't move pieces already there (only the hero's start).

A step is `{"step": "ground" | "sketch" | "path" | "scatter", ...}` with its keys; a key a step doesn't take is
refused (a misspelt key isn't left out without a word). North is -z, east is +x; places on the ground are `[x, z]`.

**`ground`**: the world's sculpted ground (part 32's heights, the `terrain` line and its land file) made from a
description, with water in its rivers and lakes. Not in a world built on a disc world's land.

- `describe`: words from a small fixed vocabulary, a comma (or `;`) between shapes, for example `"valley north-south,
  river in it, hills east"`. It isn't free-form: any other word is refused with the words it takes. A part with no
  shape of its own says more of the shape before it (`"lake south, deep"`).
  - shapes: `valley`, `hill`, `hills` (three; `2 hills`, `two hills` up to 12), `ridge`, `plateau`, `river`,
    `lake`, `flat`;
  - how a line (a valley, a ridge, a river) runs: `north-south`, `east-west`, `northeast-southwest`,
    `northwest-southeast` (or the other way round, or `north to south`); north-south when not said;
  - where: `north`, `south`, `east`, `west`, `northeast`, `northwest`, `southeast`, `southwest` (the middle of that
    third of the area), `middle`, `in it` (in the shape before: along its line, at its middle), `at X Z`; the
    area's middle when not said; a line runs through its place from one side of the area to the other;
  - size: `small` (or `narrow`), `medium`, `large` (or `wide`, `big`); height: `low` (0.6 times), `high` (1.6
    times); a river's or a lake's water: `deep` (the game's deep water, which kills) or `shallow` (waded);
  - numbers: `width N`, `radius N`, `length N`, `height N`, `depth N`; the words `a`, `an`, `the`, `and`, `with`,
    `of`, `to`, `from`, `running`, `runs`, `goes` are left out.
- `shapes` (instead of `describe`): `[{"shape", "run", "where", "at": [x, z], "size", "count", "width", "radius",
  "length", "height", "depth", "deep"}]`, the same words as values.
- `area`: `[x0, z0, x1, z1]` the shapes are laid out in (-150 -150 150 150 when left out; within 600 of the middle);
  `cell`: how far apart the ground's points are (1, 2, 4 or 8; the world's own, else 4); `base`: the ground's height
  where no shape is (0); `keep: true` adds the shapes to the heights there are (else they start from `base`);
  `names`: the rivers' and lakes' names in order ("River" and "Lake" when left out).

The rules (a shape's size is a share of the area's smaller side S, or units; small, medium, large):

| shape | size | height or depth | how |
| --- | --- | --- | --- |
| `hill` | radius 0.1, 0.15, 0.22 of S | up 6, 12, 20 | a smooth bump (a half cosine), its top at its middle |
| `ridge` | width 0.1, 0.15, 0.22 of S | up 6, 12, 20 | the same across its line |
| `plateau` | radius 0.12, 0.18, 0.25 of S | up 4, 8, 12 | flat on top out to 0.6 of its radius, then falling |
| `valley` | width 0.25, 0.35, 0.5 of S | down 4, 8, 12 | its bottom flat across 0.35 of its width |
| `river` | width 10, 14, 22 | down 1.2, 1.6, 2 | its bed cut under the ground there, its banks gentle (below) |
| `lake` | radius 0.06, 0.09, 0.13 of S | down 3, 4, 6 | a round bed cut under its rim, its banks as a river's |
| `flat` | radius 0.15, 0.22, 0.3 of S | none | the ground drawn back to `base`, flat out to 0.7 of its radius |

Several hills stand round their place, each 0.6 of the size and a little lower than the one before. The shapes are made
in order, each on the ground the ones before made (so `river in it` is cut into the valley's floor), the rivers and
lakes after all the others (a hill said after a river never fills its bed), and a river or a lake leaves the beds of
those made before it as they are. A river's and a lake's bed is level across the middle, its banks a half cosine 4.4
times its depth across (or half its width when narrower: about 20 degrees at their steepest), and the ground round it is
drawn to the banks' tops wherever it is steeper than 20 degrees to them (cut down where higher, raised where lower), so
the hero walks in and out. A river is cut in pieces of up to 50 units along it, each level: its water's surface is 0.3
under the lowest of the ground along its middle there, its bed the depth under its banks; each piece is a sheet of water
(`water ID wade flow 2 ...`, or `deep back 0` when deep). A lake's surface is 0.3 under the lowest ground round it, a
square sheet over it. A river or a lake is deep (`deep back 0`: the hero is put back at his start) when its depth is
more than 2.2 or it is said `deep`; a deep river needs a bridge. The hero's start is set on the new ground (and a
warning given when it is in water). The answer: `{"step", "kind": "ground", "ok", "ids" (the water), "cell", "area",
"shapes": [each worked out: "shape", "at", "run", "length", "width" or "radius", "height" or "depth", "deep"], "water":
[{"id", "name", "at", "size", "turn", "deep"}], "lowest", "highest", "start"}`.

**`sketch`**: rooms of a building kit's walls and floors (part 56), streets, and plots for houses along them.

- `grid`: rows of characters (a list of strings, or one string with a line for each row), the first row the north
  and the first column the west, each character a square `cell` units across (4), the grid's middle at `at` (`[x,
  z]`, 0 0): `-` or `=` a street running east-west, `|` one running north-south, `+` where they cross, `#` a room,
  `D` a room's door (on its outline), `P` a plot, `.` or a space open ground. A street is a run of street characters
  two or more long along a row or a column, over its squares (on to the middle of the square past its end where a
  street the other way is); runs side by side over the same squares are one street as wide as they are together,
  else it is the cell wide (or `street`'s width). A room is each joined group of `#` and `D` (its box; a `D` on its
  outline puts its door there), a plot each group of `P` (facing the street nearest it).
- `rooms`: `[{"at": [x, z], "size": [w, d]}` or `{"rect": [x0, z0, x1, z1]}`, with `"door": "north" | "south" |
  "east" | "west"` (or `{"side", "at"}`); at least 4 by 4; no door side: the side nearest a street (south with no
  streets)]. `streets`: `[{"points": [[x, z], ...], "width", "look"}]`. `street`: `{"look", "width"}` for all of them
  (cobbles, and the cell or 4, when left out).
- `plots`: a list `[{"at": [x, z], "size": [w, d], "facing": a yaw or a side}]` (facing the nearest street when not
  said), or a rule along the streets: `{"size": [w, d] (10 10), "gap": G (2), "every": E, "side": "both" | "left" |
  "right", "most": N (40)}`: one plot every E units (its width and the gap when left out) along each straight piece
  of each street, G back from the street's edge, on both sides (or only its left or right as it runs), facing it;
  none where it would overlap a room, another plot or a street (with G round it).
- `kit`: a disc world's number (its kit's first wall, floor and roof as `--level-catalog kits` lists them, most used
  first), or `{"pack", "wall", "floor", "roof"}` (the Nth of each, from 1; `"floor": 0` none); the first world with a
  wall and a floor when left out. Or each given whole, the catalogue not read: `{"wall": {"scenery": [PACK, TREE, LEAF,
  PIECE], "size": [w, h, d]}, "floor": {"model": [PACK, OBJECT], "size": [...]}, "roof": {...}}` (the sizes at size 1,
  as the catalogue's `kit` lines give them; floor and roof may be left out). `roof: true` puts the kit's roof on each
  room. `mark`: `paint` (each plot's ground painted dirt, `paint ID dirt square`, and a point at its middle) or `point`
  (the point only). `level: false` leaves sculpted ground under the rooms and plots as it is (else it is made level at
  the height at each one's middle, a unit round it, and blended back into the ground over 6 more).

A room is the kit's walls round its box, each side as few walls as cover it stretched along it to fit (`solid box`),
a gap of 3.5 for its door, the floor stretched over the box (its top 0.4 or so over the ground), the roof on the
walls, and a point 2 outside its door facing out, named "Room N" (its walls "Room N wall", and so on). A street is a
path over the ground (a point every 8 units or less, each on the ground there) named "Street N"; a plot's point is
named "Plot N" (its painted ground "Plot N ground"), facing its street, numbered on from the world's plots. The
answer: `{"step", "kind": "sketch", "ok", "ids", "rooms": [{"room", "rect", "door", "door_at", "y", "ids"}],
"streets": [{"street", "id", "from", "to", "width", "length"}], "plots": [{"plot", "id", "ground", "at", "size",
"facing", "street"}], "levelled"}`.

**`path`**: a path from `from` through `via` (a list) to `to`, each `[x, z]`, `[x, y, z]`, a piece's id, `"start"` (the
hero's start) or a piece's name (`"Plot 2"`, `"Room 1"`, any case); `width` (2), `look` (dirt; or gravel, sand, stone,
cobbles, planks, grass, snow), `name`, `fine` (the grid the way is found on, 1 unit; 0.5 to 4). The way is found on the
ground (A* on a grid `fine` apart, within its ends' box and 40 or three quarters of the way more round it): only on
ground the hero walks on (not deep water, not deadly ground, no steeper than 25.8 degrees, no step up or down over 1.5
between spots), never across a wall, half the path's width clear of walls, solids and objects, and deep water and deadly
ground kept half its width and 1 more away (so a hero a little off its middle doesn't step in); a step costs its length,
more on a slope (1 + 3 times its rise over its run) and three times in wading water, so gentle, dry ground is taken
first. Then the way is pulled straight where the straight line keeps to the same rules and costs no more, and has at
most 64 points. An end where a path can't be is moved to the nearest spot within 12 that can (said in `moved`). When no
way is found for the path's width, the hero's own (1 across) is tried: `tight: true` says the path passes somewhere
closer to a wall or a solid than half its width. No way at all is refused with what is in the way. The answer: `{"step",
"kind": "path", "ok", "ids", "id", "points", "ends": [from, to], "length", "steepest", "wading", "tight", "moved":
[{"end", "asked", "to"}]}`.

**`scatter`**: `count` (1 to 500) of a `thing` in an `area`, by rules, from a `seed`: the same rules and seed on the
same world give the same places.

- `thing`: an add operation's keys without its place: `{"kind": "lamp"}`, `{"kind": "scenery", "scenery": [PACK,
  TREE, LEAF, PIECE], "solid": "box"}`, `{"kind": "model", "model": [PACK, OBJECT]}`, `{"kind": "item", "item": 153}`
  and so on; or foliage, `{"kind": "plants", "world": PACK, "key": KEY}` (`--level-catalog foliage`): one plants
  piece with a spot for each.
- `area`: `[x0, z0, x1, z1]` or `{"round": [x, z], "radius": R}`. `seed`: a whole number (1).
- `apart`: the least distance between them (their footprint `size` when left out); `size`: the footprint across (1).
  A tree with a solid trunk (foliage key 4's trees) keeps the hero 5.5 times its scale and his own width (1.175) from
  its middle, so its footprint is at least twice that (13.35 at scale 1, or at the most of `scale`): the paths, rooms
  and plots it is kept off stay walkable.
- `paths`: `"off"` (kept off every path, `path_gap` (1) from its edge; when left out) or `"any"`.
- `water`: `{"near": D}` (water within D) or `{"away": D}` (no water within D); `slope`: the steepest ground in
  degrees (25.8); `near` and `away`: `[[what, D], ...]`, each a piece's id or name (a path by its curve, anything
  else by its place) or `[x, z]`: within D of each `near`, at least D from each `away`.
- `turn`: `"random"` (from the seed) or a yaw; `scale`: `[least, most]` (from the seed); `lift`: how far over the
  ground each is put (a lamp's light 3, else 0); `tries`: how many places are tried at most (40 for each asked);
  `keep_out: false` lets them into the layout's rooms and plots (and the world's painted plots), else kept out.

Places are drawn evenly over the area one after another (each draw takes four numbers of the seed's stream: x, z,
yaw, scale), and each is tried against the rules in order: kept apart, kept out of rooms and plots, off paths, near
and away, then the ground: walkable and not in water, the slope, and (for anything but plants) part 79's test of
where a thing stands (dry, level-enough ground all round its footprint, clear of walls, solids and the level's
pieces), then near or away from water, until `count` are found or the tries run out. Fewer than asked is a warning
with how many each rule turned away; none at all is refused. The answer: `{"step", "kind": "scatter", "ok", "ids",
"placed", "asked", "tried", "refused": {rule: n}, "footprint", "apart", "at": [[x, y, z], ...]}`.

The summary: `{"summary": true, "ok", "world", "steps", "written", "dry", "file", "land", "version", "ids" (every
piece made), "errors", "warnings" (the world's after it), "plots": [{"plot", "id", "at", "reached"}],
"unreached_plots"}`: `reached` is part 74's map of where the hero can go ("Where the hero can go" above) from his
start: whether a place on it is within 2.5 of the plot's middle (null when the map stopped short of it). `version` is
the world as it was, kept as a version (File > Revert to saved brings it back). A step that can't be read is refused
before the world is loaded; one that doesn't go in is `{"error", "fix", "step", "op"}` (`op` the operation of the
step that was refused), the steps after it "not tried", and nothing is written.

A village in a valley (the "laying out a place" scenario's, with the catalogue's kit for Market Town): a valley north
to south with a river in it, hills to the east, a deep lake to the southwest; two streets crossing, a hall with its
roof (its door toward the street), plots along the streets; a path between two plots, one from the hall's door over
the river, one round the lake; pines (the Farm Road's foliage) and lamps by the street:

```json
{"steps": [
  {"step": "ground", "cell": 4,
   "describe": "valley north-south wide, river in it at 40 0, hills east, hill northwest low, lake southwest radius 14 deep"},
  {"step": "sketch", "at": [-6, 0], "cell": 4, "street": {"look": "cobbles", "width": 4},
   "grid": ["........|........", "........|........", "........|........", "........|........",
            "--------+--------",
            "........|........", "........|........", "........|........", "........|........"],
   "rooms": [{"rect": [2, 6, 18, 18]}], "kit": 684, "roof": true,
   "plots": {"size": [10, 10], "gap": 2, "every": 13}},
  {"step": "path", "from": "Plot 2", "to": "Plot 4", "via": [[-26, 24]], "look": "dirt", "width": 2},
  {"step": "path", "from": "Room 1", "to": [52, 20], "look": "gravel", "width": 2.5},
  {"step": "path", "from": [-70, 100], "to": [-130, 100], "width": 2, "name": "Lake path"},
  {"step": "scatter", "thing": {"kind": "plants", "world": 934, "key": 4}, "count": 30, "seed": 7,
   "area": [-70, -60, 30, 60], "apart": 7, "size": 2, "slope": 18, "water": {"away": 4}},
  {"step": "scatter", "thing": {"kind": "lamp"}, "count": 6, "seed": 3, "area": [-40, -18, 28, 18],
   "near": [["Street 1", 3]], "apart": 12, "size": 0.5}
]}
```

### Things that come and go (part 89)

Things an event brings into the world for a while: copies of the level's added models, characters, items, scenery
and effects, each with a lifetime, moving by a simple rule. Like all of this phase it is this build's own (the game's
own minigames are fixed code with nothing like it); nothing in it is the original's.

- **A copy**: `spawn ID [at X Y Z|at PIECE|at hero] [for SECONDS] [as LIST] [MOVER] [speed SPEED]` (the words after
  ID in any order) makes a copy of added thing or effect ID: a new piece of the world with an id of its own (from
  3000000000 up), drawn and played as ID is: a model or scenery drawn, an item to pick up, a character that stands
  (or fights, as ID would), an effect running (a `once` effect plays once). It comes `at X Y Z`, `at hero` (his
  feet) or `at PIECE` (where a point, an added thing, a copy or an effect stands now; in a `gone` event, where the
  copy that went stood), else where ID stands. A hidden piece is the usual one to copy (`add 3 model 909 14 at 0 -50
  0 hide`): the copy is never hidden. `for SECONDS` (0.1 to 600) is its lifetime; left out, it stays until a
  `despawn`. A bare `spawn ID` of an added thing or effect is a copy where ID stands, for good.
- **Movers**: `fall` drops it with gravity (25 units a second each second) no faster than SPEED (15 if left out),
  landing on the ground or a solid under it and staying; `bounce` falls the same way and leaves the ground again at
  SPEED (10) each time it lands, rising SPEED squared over 50; `chase` goes straight at the hero along the ground at
  SPEED (4), keeping its height over the ground, facing him, and stops 1.5 from him (a character where its body meets
  his, so as not to shove him along); `flee` runs straight away from him at SPEED (5) while he is within 12, and
  stands once he is further; `follow WAY` goes through a path's points (`follow 9` with 9 a `path`: round again if
  the path loops) or through points (`follow 7 8 10`, stopping at the last) at SPEED (3), facing the way it goes. A
  chaser or runner doesn't go where there is no ground. A character copy is put on the ground where its mover takes
  it (it doesn't fall or bounce) and slides there with no walk of its own; a copy with a mover has no walls.
- **Lists**: `as LIST` puts the copy in list LIST while it stands and makes it the list's pick, so the actions and
  tests that name the list mean the newest copy (`hide 20`, `near 20 2`, `despawn 20`). When it goes the list picks
  the newest copy left in it, else picks again at random.
- **Going**: a copy goes when its time runs out (then the trigger `gone ID` runs, ID being the piece copied, and in
  its actions ID means the copy that went), when `despawn ID|all` takes it (`despawn ID` of a copy takes it; of a
  piece, all of its copies; `despawn all` every thing spawned; no `gone` runs), when it is picked up or defeated
  (ID's `pickup` and `defeat` events run, ID meaning the copy), when more than 64 stand (the oldest goes first; and
  more than 16 characters), when the mode on is retried from its end screen (part 91), and when the hero leaves the
  world. None is kept in the saved game, nor a pickup or defeat of one. The test `spawned ID OP N` counts the copies
  of ID standing (`spawned all OP N` every thing spawned).
- **Where the hero can go** (part 74): `--level-reach` and the level report leave out a hidden added thing the level
  only copies somewhere else (`spawn ID at ...`, with no `show ID` and no `spawn ID` without `at`): it is kept out of
  the way and never got to; its copies are, and they come where the spawns put them as he plays (not worked out
  beforehand).
- **Checks** (`--level-check`): an error for a spawn of a piece that isn't an added model, character, item, scenery
  or effect, an `at` naming something else, an `as` naming no list, a `follow` that isn't one path or points, a
  `spawn ID off` of a non-spawner, a `despawn`, `gone` or `spawned` naming no added thing or effect, a `gone` of a
  list, and a piece whose id is 3000000000 or more; a warning for a `gone` of a piece no spawn gives a time.
- **Things to dodge** (the scenario "things that come and go" plays this one): Jump drops a model from 12 up that
  lands and goes after 5 seconds (a puff of effect 6 where it went, for 4), brings a character that chases the hero
  for 20 seconds and an item that runs from him; Square bounces one at the hero and sends one along points 7 and 8;
  the attack takes the item away and wins the mode, and the end screen's retry takes them all away.

```
mode 2 camera fixed controls none score gone at 0 6 -14 turn 0 12 0
add 3 model 909 14 at 0 -50 0 hide
add 4 item 50 at 0 -50 0 hide
add 5 character 1026 3 at 0 -50 0 hide
effect 6 113 off at 0 -50 0
point 7 at -6 0 12
point 8 at 6 0 12
event 1 enter do set gone 0; counter gone "Gone" score; mode 2 on
event 10 button jump mode 2 do spawn 3 at -5 12 10 for 5 fall speed 6; spawn 5 at 12 0 20 for 20 chase speed 3; spawn 4 at 3 0 5 flee speed 4
event 11 gone 3 do add gone 1; spawn 6 at 3 for 4
event 12 button talk mode 2 if spawned 3 < 4 do spawn 3 at hero for 5 bounce; spawn 3 at 7 follow 7 8 speed 2
event 13 button attack mode 2 do despawn 4; mode 2 win
```

- **In a script**: `spawned` prints the copies standing, oldest first, as `spawned 2: 3000000000 of 3 at 0.0 0.0 10.0
  1.2s left fall landed; 3000000001 of 5 at 9.6 0.0 16.0 6.8s left chase` (`for good` with no lifetime, `in LIST` for
  a list's), or `spawned none`. With NEOPETS_TRACE_EVENTS the game prints `SPAWN copy`, `GONE copy` and `DESPAWN`
  lines. `--level-schema` has the forms: the actions `spawn copy` and `despawn`, the trigger `gone` and the test
  `spawned`.
- **In the editor**: the Inspector's action "Spawn a copy" (the piece, then the words after it: `at 0 12 10 for 3
  fall`), "Despawn" (a copy, a piece or `all`); the trigger "Spawned thing gone" (the piece); the test "Spawned" (the
  piece or `all`, then a comparison and a number).
- **Online** (part 57): the things spawned are the host's; a joiner doesn't see them (not built).
- **MCP**: no tool of its own: `world_change` and `world_write` make the actions, trigger and test, `check` checks
  them, `schema` has their forms.

### Hits and touches (part 90)

When one thing touches another, and the hero's blows counted on the things they meet. Like all of phase 4 (parts 85
to 94, minigames anyone can make) it is this build's own: the game's own minigames are fixed code, and nothing here is
the original's. It extends part 39's targets and part 53's hit switches: the same blows, met the same way, counted for
the level's events too.

- **Touches**: the trigger `touch A B [within R]` runs when A and B come to touch: once as they meet, and again only
  after they have been apart (as they meet with its tests not holding, it waits for the next time). A and B are each
  `hero` (any player in the world) or a piece's id: an added model, character, item or scenery, an effect, a point or
  a block, with each copy a spawn made of it (part 89), or a list (any of its pieces, and the copies in it). Each
  thing touches with an upright box standing where it is now: the hero his body's (2.35 across, 3.5 high), a
  character its body's (its own width and height), anything else 2 across and 3 high. A hidden thing, an effect that
  is off, or one picked up or gone touches nothing. Boxes 0.1 apart across still touch; `within R` (0 to 50) lets
  them be R further apart. In the event's actions B's id (A's, when B is the hero) means the thing that touched: a
  copy, or a list's piece (`touch hero 30 do despawn 30` takes away the copy he touched). Two pairs that meet on one
  tick run it once.
- **Hits on pieces**: the hero's blows (each attack meets a thing once however its swing goes, a combo being one
  attack; each of Roberta's shots once as it passes through; a Mote power's reach), the ones part 39's targets and
  part 53's hit switches take, are counted on the added things they meet, each in a box 2 across and 3 high standing
  where it is (a hidden thing, or one picked up, is not hit). The trigger `hit PIECE [times N]` runs when one of
  PIECE's things (PIECE, each copy of it, or for a list any of its pieces) has been hit N times (1 if left out; 1 to
  1000), and again at each N more; in its actions PIECE means the one hit. The test `hits PIECE OP N` asks how many
  times PIECE and its copies have been hit this visit (a list: its pick, as part 88's tests). The counts go when the
  hero leaves the world and when the mode on is retried from its end screen (part 91).
- **Checks** (`--level-check`): an error for a `touch` naming a piece that has no place in play (an added thing, an
  effect, a point or a block, or a list of them), and for a `hit` or `hits` naming one that isn't an added model,
  character, item or scenery; a `touch` and a `hit` may name a list (the triggers that may: any of its pieces).
- **A target and a catch** (the scenario "hits and touches" plays this one, giving the hero a weapon first: as in the
  game, he attacks only with one): the frame in front of the hero goes after three blows (`hit 20 times 3`), each
  blow counted on the HUD; then two copies of model 30 fall, one onto the hero's head and one beside him: the one
  that touches him is caught (it goes and scores), the other lands and goes after its time (a miss, which ends the
  game won).

```
mode 2 camera fixed score caught at 0 6 -14 turn 0 12 0
add 20 model 909 14 at 0 0 3
add 30 model 909 14 at 0 -50 0 hide
event 1 enter do set caught 0; set blows 0; set missed 0; counter caught "Caught" score; counter blows "Blows"; mode 2 on
event 21 hit 20 times 3 do hide 20; spawn 30 at 0 12 0 for 8 fall speed 6; spawn 30 at 6 12 0 for 6 fall speed 6
event 22 hit 20 do add blows 1
event 32 touch hero 30 do add caught 1; despawn 30
event 33 gone 30 if hits 20 >= 3 do add missed 1; mode 2 win
```

- **In a script**: `hits` prints the hits counted and the touches standing, as `hits 20=3 | touching event 32: hero
  with 3000000000` (`hits none`, `touching none`). With NEOPETS_TRACE_EVENTS the game prints a `HIT piece` line for
  each hit counted and a `TOUCH` line for each meeting. `--level-schema` has the forms: the triggers `touch` and `hit
  piece` (`hit PIECE [times N]`) and the test `hits`.
- **In the editor**: the Inspector's triggers "Touch" (its words: the two sides, as `hero 30`, then `within R` if
  wanted) and "Piece hit" (the piece, then `times N` if wanted); the test "Hits" (the piece, a comparison and a
  number).
- **Online**: a joiner in the host's world runs no events of the level (part 57); the host counts the hits and touches.
  Not tried online.
- **MCP**: no tool of its own: `world_change` and `world_write` make the triggers and the test, `check` checks them,
  `schema` has their forms.

### Changes to look at first

Part 85 (this build's own, not the game's): changes can go to the user as a proposal instead of straight into the
level file, for the user to look at in the editor first and accept or reject one by one. Use it for a big round of
changes, ones you aren't sure of, or when the user asks to see changes before they go in.

A proposal is a batch of operations, as `world_change` takes them ("Changing a world by operations" above, `"place"`
included), each operation one change. It is tried as a dry run (checked as a batch is checked; nothing written) and
kept beside the level as `WORLD.proposal.json` in the levels folder. Each change is kept as what the dry run did: an
add with its piece's lines and id (a placed add's pieces where the placement put them; a ring's or a path's each
its own add), a placed move or turn as a move and a turn to where it went, a step's or a node's number as it was
given. So what goes in later is what was shown, whichever of the others go in with it. A new proposal for a world
replaces the one waiting.

- `neopets-app --level-op WORLD FILE.json --propose [--about "WORDS"]` (or `-` for standard input): the batch kept
  as a proposal (`--about`: what it is for, shown above it). The answers: each operation's as `--level-op` gives
  them (each `"written": false`) with its change's `"change"` (its number, from 1), `"what"` (in words), `"adds"`,
  `"changes"`, `"removes"` (piece ids), `"settings"` (it changes the world's settings), `"needs"` (`[{"change",
  "why"}]`) and `"ops"` (the operations accepting it writes); then the summary, `{"summary": true, "ok", "world",
  "ops", "written": false, "proposed": true, "proposal" (its file), "changes", "replaced" (how many changes the
  proposal it replaced had), "shown", "errors", "warnings"}` (`shown`: whether an editor open on the world shows it
  now, told through the live link; null when the live link isn't on). A batch that wouldn't go in isn't kept: its
  answers say why, `"proposed": false`, and exit code 1.
- `neopets-app --level-proposal WORLD [read]`: the proposal waiting, `{"world", "proposal" (its file, or null when
  none is waiting), "by" (mcp, cli or script), "about", "made" (seconds since 1970), "changes"}`, then each change
  `{"change", "what", "adds", "changes", "removes", "settings", "needs", "asked" (the operation as given), "ops",
  "lines" (its pieces' lines as they would be)}`.
- `--level-proposal WORLD accept N...|all`: those changes written into the level as one batch (checked, a version
  of the world kept first, as `--level-op` writes), with the changes they need; `{"world", "accepted", "with" (the
  ones taken along), "written", "file", "version", "warnings", "left", "proposal"}`. A change that can't go in now
  (the level changed since it was proposed) is refused with why and its number (`{"error", "fix", "change"}`), and
  nothing is written.
- `--level-proposal WORLD reject N...|all`: those changes dropped, with the changes that need them; `{"world",
  "rejected", "with", "left", "proposal"}`. `--level-proposal WORLD clear`: the whole proposal dropped, `{"world",
  "cleared"}`. When no change is left the proposal's file is taken away.
- The MCP server's tools: `world_propose` (`world`, `ops`, `about`, `allow_disc`; or `world_change` with `"propose":
  true`), `proposal_read` (`world`) and `proposal_clear` (`world`). There is no tool to accept: the user decides in
  the editor. `proposal_read` says what is still waiting, and the world's file what went in.
- In a script: `propose {JSON}` (the operations, or `{"ops": [...], "about": "WORDS"}`, on the world being edited
  or `"world": N`; shown at once), each answer printed as `propose {...}`; `proposal [read]`, `proposal accept
  N...|all`, `proposal reject N...|all` and `proposal clear` as `--level-proposal`'s (an open editor takes what is
  accepted as one undo step), printed as `proposal {...}`; `proposal click accept|reject N|all` clicks the panel's
  button for it; `proposal shown` prints what the editor shows, `{"world", "editor", "shown", "changes", "new",
  "changed", "moved", "removed", "cant" [{"change", "why"}]}`.

Changes that go together: a change needs another when it names a piece the other adds (a talk on a new character, an
event on a new item, a step's marker), when it changes or takes away a piece an earlier change adds (a node added to
a new talk, a move of a new piece), and when it adds a piece with the id an earlier change frees by taking a piece
away. Accepting a change accepts what it needs with it, and rejecting a change rejects what needs it; the answers'
`with` says which came along. Changes to a piece the world already has stand alone: each is its own operations, done
on the piece as it is when it goes in.

In the editor: when it is open on a world with a proposal (or one comes while it is open; the live link tells it at
once, else it looks at the file four times a second), the proposal is shown over the world: new pieces see-through in
green (an added thing in its own shape once its drawing is made), changed pieces outlined in orange where they would
be, a moved one's old place outlined faintly with a line to the new, and removed pieces in a red see-through box,
crossed out. The Proposal panel, at the scene's top left, lists the changes (eight at a time; `<` and `>` page), each
with its mark (`+` adds, `-` removes, `~` changes), number, words and the changes it needs, and its own Accept and
Reject, with Accept all and Reject all at the top. A change that can't go in on the level as it is now says why, in
red. What is accepted goes in as one undo step (Ctrl+Z takes it all back out; the proposal keeps only what is still
waiting). The panel goes away when no change is left. The live link's request `{"do": "proposal"}` makes the editor
read the proposal again at once and answers what it shows (as `proposal shown`).

### Minigame templates (part 92)

Eight of the templates that come with the game (part 80's, in its folder's `templates` folder) are whole minigames
built from the words of parts 87 to 91: `whack`, `catch`, `targets`, `maze`, `pattern`, `seek`, `race` and
`defend`. Like all of phase 4 (parts 85 to 94, minigames anyone can make) they are this build's own: the game's own
minigames are fixed code, and nothing in these is the original's. Make one as any template (`--level-make whack
91000 at 0 0 20 with size=4 time=45`, the MCP server's `template_make`, or the editor's Templates folder), then
change its lines as any others.

Each one makes the same shape, so one played is the others learnt:

- **A Play spot** at the template's 0 0 0: a sign saying what to do, and a `press "Play"` box (the race's says
  "Start") where Square starts a round: it sets the game's values, shows its counters, starts its timers and turns
  its mode on. A value `on{uid}` keeps a second press from starting it again while it runs (and goes back to 0 when
  the hero comes into the world).
- **A mode** (part 87) with its camera and controls: a fixed camera over a board (`whack`, `targets`, `pattern`), one
  behind a row (`catch`), one above the hero (`maze`), or one following him (`seek`, `race`, `defend`). The stick
  only walks the hero in `catch`, `maze` and `seek` (`controls move`), nothing moves him in `pattern` (`controls none
  hide`: he is hidden, and the buttons answer the pattern), and the controls are as ever where he fights or runs.
- **A score** on the HUD (part 88's `counter ... score`), and lives where it has them (`catch` and `pattern`; the
  post's health in `defend`), and its time: a counter of a timer (`whack`, `catch`, `seek`) or of seconds counted
  down that are the score themselves (`targets`, `maze`, `race`: the seconds left).
- **A win and a loss** (part 91's `mode 1 win|lose`), with prizes by the score on the mode line (money from a score,
  an item from a better one; given won or lost, so a game against the clock sets its seconds left to 0 when it is
  lost some other way). The end screen's retry starts the round again; Done ends it. Holding L1 (guard) a second
  gives up (a loss).
- **The hitting games** (`whack`, `targets`, `defend`) give the hero their `weapon` blank's item at the start when he
  holds none of it (he attacks only with a weapon). His first blow steps him about 3.5 forward: stand about 5 back
  from what he is to hit.

Each one's blanks (all have defaults; the catalogue's things among them are examples, checked when it is made):

- `whack` (whack-a-mole): a board of `size` by `size` holes (1 to 4 a side, `apart` apart) ahead of the Play spot;
  every `every` seconds a copy of `mole` (or, `chance` in 100, of `rare`, worth `worth`) pops up at a hole the list
  picks, for `up` seconds; each blow on one scores. When the `time` runs out, `need` or more wins (`prize` NP;
  `bonus_at` wins the `bonus` item too), less loses. `title` is on its sign.
- `catch` (catching what falls): a row `width` long with `lanes` places along it; every `every` seconds a copy of
  `thing` falls from `height` at a random place (no faster than `speed`); walking under one catches it (a touch,
  the score) and each that lands costs one of `lives`. Lasting the `time` wins, the lives running out loses;
  `prize_at` catches win `prize` NP and `bonus_at` the `bonus` item.
- `targets` (target shooting): `count` targets (`target`) on stands (`stand` high) in a row `away` ahead, `apart`
  apart, each sliding `sway` to and fro at `speed` (0: still), each falling after `hits` blows. All down before the
  `time` runs out wins, with the seconds left as the score (any wins `prize` NP; `bonus_at` left wins the `bonus`).
- `maze` (a maze against the clock): `rows` rows of walls (solids `tall` high) across a maze `across` cells wide,
  each cell `cell` across, each row with one way through and dead ends between (`pockets` in 100 of the places that
  may have one; `seed` changes where they are); the camera `view` above the hero. Walking onto the grass in the far
  corridor before the `time` runs out wins, with the seconds left as the score.
- `pattern` (following a pattern, like Simon): a post for each of the `buttons` it uses (1 to 4: Cross, Circle,
  Square, Triangle, each named on a sign). Each round the posts light up in the pattern's order (a copy of `lamp`
  over the post and the button's name, `show` seconds apart), one step longer each round; then the player presses
  their buttons in that order, with `think` seconds for each press. A wrong or late press costs one of `lives` and
  shows the round again. All `rounds` done wins; the score is the rounds done (`prize_at` of them win `prize` NP,
  every round the `bonus`).
- `seek` (hide and seek): `count` things (`thing`) each hiding behind one of three covers (`cover`) of its own in a
  ring `spread` round the Play spot, picked at random each round, each running from the hero at `run` (0: it stays)
  when he comes within 12. Finding (touching) them all in the `time` wins; the score is how many were found.
- `race` (a race): a loop of track `width` by `length`, `track` wide, with three gates between posts and the start
  line, passed in order (a copy of `marker` stands at the next); `laps` laps to run in the `time`. With `pace` above
  0 a copy of `rival` runs the track's path at that speed, its gates counted the same way: its laps done first lose
  the race. The seconds left are the score (0 for a race lost).
- `defend` (defending a post): a post with `entries` places round it, `spread` away; `waves` waves of `count`
  raiders (copies of `raider`), `gap` seconds apart and `rest` seconds between waves, each coming from a place the
  list picks straight for the post at `speed`. A raider the hero hits `hits` times goes and scores; one that touches
  the post goes and takes one of its `health`. Every wave seen off with the post standing wins, its health running
  out loses; the score is the raiders defeated.

A small one to try (the scenario plays it): one hole, always up, three hits in eight seconds to win. Made with
`--level-make whack 91000 at 0 0 0 with size=1 need=3 time=8 up=2 every=1 chance=0`; in a script, `pad SQUARE` at
the Play spot, then `hero to 0 0 -1.4` and `pad ATTACK 0.1` a second apart a few times, and `end` prints
`end mode 1 won | score Hits 4 | best none new | prizes 50 NP | ready`.

Checked by the scenario "minigame templates": each made with small blanks into a fresh world (0 errors, the solver
run), then played by a script to its win and, after the end screen's retry or in a world of its own, its loss, each
end screen's score read (the maze walked by the player bot from part 75; the others by presses, the hero put where
the game wants him).

What the level's words don't have yet (built round, for parts 93 and 94 to look at):

- **A line as long as a blank**: a template line has a fixed number of words, so a `list` of as many pieces as a
  blank says (`whack`'s holes, `defend`'s entries) is written once for each count under `if`, and a mover's `things`
  and a `follow` through points can't grow with one.
- **A value named by another value, and two values compared**: a test is `value NAME OP N` with N a number, so
  `pattern` has events of its own for each step of the pattern and each button (`value q1n3 = 2` and the like),
  where one would do with `value step[pos]` or `value pos = round`.
- **Something done for each of a set**: one shared `timer` trigger with an event for each piece (`targets` stands
  them all again, `seek` hides them all) stands in for a `for each`.
- **A kit piece or scenery as a blank, and a thing's size in a sum**: the maze's walls are plain solids, not a kit's
  walls, since a blank can't be a kit or scenery piece and a sum can't read a model's size to set them end to end.
- **A test for any weapon held**: the hitting games give their `weapon` blank's item when the hero holds none of it,
  not when he holds no weapon at all.
- **Prizes for a win only**: prizes go by the score won or lost, so a game against the clock sets its seconds left
  to 0 before a loss by other means (the race's rival, a give-up).
- **A copy's mover changed after it is spawned** (a raider that speeds up, a mole that ducks): a copy's mover and
  speed are fixed when it comes.
- **The player bot and minigames**: `--level-playtest` doesn't press Square at a Play spot to start a mode, so the
  bot is started in a script after the press (`playtest reach X Y Z`); it doesn't stop at an end screen it didn't
  aim for, and ways under about 7 wide aren't in its walking mesh (the maze is walked with cells of 7 in the
  scenario).

### Houses you can enter

Part 104 (this build's own tool, with the game's way in and out of its interiors): a house in one of the user's
worlds whose door the hero walks in by, into a world of its own that is its inside.

**An interior** is one of the user's worlds with the `interior` line. Build it as any world (part 56's kits and
props, part 52's lights); what the line changes is the way in and out:

- **In**: a door piece of a world that isn't an interior, going to one that is (`door ID go INTERIOR POINT`), takes
  the hero in as the game's enter-interior job does (SPEC-0026): he is held, the screen fades to black over 18
  frames (0.3 s), the interior is made current with him on the point while the screen is black, and 4 ticks later
  (the game's wait for 5 idle passes) it fades in over 18 frames.
- **Out**: a door of the interior going to a world that isn't one brings him back out at the door he went in by: 5
  in front of it on the side he stood, facing away from it, as the game's leave-interior job puts him on the door's
  landing (a 1-frame fade-out, placed on the second tick, the same wait and fade-in). Where the door out says it
  goes is used only when he came in some other way (a `go` action, the developer menu) or the door he came by no
  longer leads in. So several houses, even in different worlds, may share one interior: each comes back out at its
  own door.
- **The camera**: inside, the follow camera takes the game's interior profile (SPEC-0027 profile 1: 9 behind at
  0.25, where the outdoors is 10 at 0.2), and the room's solid walls keep it in. Keep a room at least 7 high and 10
  across so the camera has room under its ceiling and behind the hero.
- **Saves**: the door he came in by is kept with the saved game (`camein WORLD DOOR front|back` in the progress
  file). A game saved inside one of the user's interiors loads outside that door, as the game's load resumes the
  outside of a save made in an interior (SPEC-0025: the interior isn't read back); one entered some other way loads
  where it was saved.
- **Unlike the game**: the outside world isn't kept while he is inside; it starts again when he comes out (its
  characters at their places, its events from their start), as any of the user's worlds does when he enters it.

**Making one in a step**: `--level-interior OUTSIDE DOOR [like PACK] [size W D H] [kit PACK] [into WORLD] [name
"NAME"] [--dry] [--json]` (the MCP server's `world_interior`, a script's `interior OUTSIDE DOOR ...` or `interior
DOOR ...` for a door of the world being edited). DOOR is a door piece of OUTSIDE already standing in the house's
doorway (`door ID go OUTSIDE 0 at X Y Z turn YAW 0 0 size 3 4 1` will do: where it goes is replaced). It makes a
new world of the user's, all or none:

- its size: `size` (width along the door, depth, height) when given, else `like`'s (a game interior measured from
  its scenery), else the house's (the floor or the model the door stands in front of, measured with the
  catalogue's sizes), else 16 by 12 by 8; held to 10 to 80 across and 7 to 16 high;
- its walls of a building kit's walls in rows up to its ceiling, its floor and a ceiling of the kit's floor: `kit`'s
  kit, else `like`'s when it has one, else the catalogue's first (`--level-catalog kits`); of the kit's walls, the
  widest panel a storey tall (3 to 12 high), else its first panel, else its first wall;
- its light: `interior`, a dim warm `ambient` and warm lamps under the ceiling; with `like`, the game interior's
  `light` and `haze` too (the game's interiors that have a haze give it a warm tint);
- its ways: the door out (`exit`) in a gap of its front wall with an invisible wall behind it, a point named
  "Entry" 5 inside facing in (its start), the outside door sent to Entry, and a point 5 out from the door on the
  side away from the house ("Back from NAME") for the door out.

`into WORLD` sends the door to an interior made already (its point named Entry) instead of making one. It answers
one JSON object: `{"ok": true, "outside", "door", "interior", "made", "entry", "way_out", "back", "back_at",
"size", "size_from", "house", "kit", "like", "light", "haze", "lamps", "pieces", "dry", "written", "files",
"version", "errors", "warnings", "notes"}` (`size_from` is `size`, `like`, `house` or `default`; `house` is the piece
measured, `{"id", "width", "depth", "height"}`, or null), or `{"error", "fix"}` with nothing written. A version of
the outside is kept first. In a script, `interior trip` prints whether a trip runs, whether the hero is in an
interior and the door he came in by.

```
--level-interior 91000 8 like 1140 --json
{"ok":true,"outside":91000,"door":8,"interior":91001,"made":true,"entry":1,"way_out":2,"back":9,...}
--level-interior 91000 12 into 91001
```

**Worlds joined edge to edge**: the game's overworld is many worlds side by side, and the hero walks from one into
the next without a load screen (SPEC-0006 World swap). The smallest step of that for the user's worlds is `join
WORLD EDGE`: walking past a flat world's edge (600 from its middle) with a world joined there makes that world
current with the hero where he was (moved 1200 into its frame), still walking, and his camera as it was, with no
fade. Give each world the join back on its opposite edge. What isn't built yet: the world beyond isn't drawn
before he crosses (its edge is open sky until then), the world left isn't kept (it starts again when he comes back,
as with a door), and only the user's flat worlds join (not one on a disc world's land, not an interior).

Checked by the scenario "houses you can enter": an outside world with two kit houses, an interior made for each by
`--level-interior` (one from the house's size, one `like` a game interior), the hero walked in and out of each door
by a script and landing in front of the door he took, a save inside and its load outside that door, and a walk
across a joined edge and back.

### Quests across worlds

Part 124 (this build's own, not the game's; docs/EDITOR-ROADMAP.md "Next, from 2026-12-11"): one quest outline
(Quests as outlines above) whose giver and steps are in different worlds, as the original game's quests go from
one area to another: given in a village, something fetched on a farm, a wolf chased from a wood, then back to the
giver. It is compiled into every world it touches, all or none across the files, and read back as one outline.

How it is kept: **declared once**. The quest's `quest` line and all its `step` lines are in one world's level, its
home (the giver's world, unless the outline says `"home"`). A step done in another world says so on its line,
`step 5 2 "Chase the wolf from the wood" in 91002 marker 2`, and its marker is a piece of that world. The talks and
events that start the quest and move it on are in the worlds where they happen, each testing and moving it by its
name (`if step "The mayor's hay" = 2 do step "The mayor's hay" next`). Nothing new runs them: the game already
reads every level's quest lines when a world is entered, so the journal knows the quest's words and steps wherever
the hero is, and the saved game keeps its step by its name. There is no copy of the quest in each world to fall
out of step with the others, and a quest written by hand this way (Quests and the journal below: `in WORLD`) is
read back as one outline too.

- `neopets-app --level-quest campaign read "NAME" [--json]` reads the quest across the campaign's worlds
  (`campaign.txt`, A campaign below); `--level-quest campaign write FILE.json|-` writes one. Worlds' numbers with
  commas instead of `campaign` (`--level-quest 91000,91001,91002 read "NAME"`) give the worlds without a campaign.
  `--allow-disc` lets a world of the disc's file of changes be written, as before.
- In a script: `quest campaign read NAME` and `quest campaign write {JSON}` (or the numbers with commas for
  `campaign`); `quest write {JSON}` with `"campaign": true` or `"worlds": [...]` in the outline does the same. Each
  answer is printed as `quest {...}`.
- The MCP server: `quest_read` and `quest_write` with `campaign: true` or `worlds: [...]` instead of `world`.

The outline is part 81's, with:

- `home`: the world whose level holds the quest's line and steps. Left out: the giver's world, else the first
  step's.
- `"world": N` on the `giver`, on each step and on each piece in `make`: the world it is in (left out: the home).
  Its pieces, its marker and the names it gives are looked for in that world, and its talk or event is written
  there. A step's marker may be named: it is written as its id in that world.
- `kept`: each a piece's lines as before (the home's), or `{"world": N, "lines": "..."}` for lines of the quest's
  own in another world.

Compiling is all or none across the files: each world's part is compiled as part 81 compiles a quest (the other
worlds first, then the home, whose step lines take the others' markers' ids), and a mistake in any of them refuses
the whole outline, each refusal `{"error", "fix", "part", "world"}`, then `{"outline", "ok": false, "worlds",
"written": false}`, every file as it was. When every world's part is right, a version of each file it changes is
kept (part 64), each new text is written beside its file, and only then is each renamed over its file; if one
can't be, those already renamed are put back. Writing over the quest replaces its own pieces in every world it is
in (a step moved to another world leaves the old one; its old pieces there are taken away), and leaves the rest of
each world alone. The answer:

```json
{"outline": "The mayor's hay", "ok": true, "home": 91000, "id": 5, "worlds": [91000, 91001, 91002],
 "written": true, "replaced": false,
 "files": [{"world": 91000, "file": ".../91000.txt", "written": true, "version": "...", "giver": 6,
            "steps": [{"step": 3, "id": 7, "counts": []}], "made": [], "reused": [], "kept": [], "removed": [],
            "errors": 0},
           {"world": 91001, "file": ".../91001.txt", "written": true, "steps": [{"step": 1, "id": 4, "counts": []}],
            "made": [], "reused": [], "kept": [], "removed": [], "errors": 0},
           {"world": 91002, "...": "..."}],
 "warnings": [], "errors": 0, "finished": true}
```

then the solver's lines across the worlds (the campaign's from its start; worlds given, from the first given), as
`--level-solve campaign` gives them. Warnings that only say a world's part has its quest line in another world are
left out.

A read gives the outline with `home`, `world` on the giver and every step, and `from`: `{"home", "id", "worlds"
(those looked in), "by_world": [{"world", "parts": [{"part", "ids"}], "kept", "refs"}]}`, each world that holds
something of the quest. The giver is the first found (the home's first); a second giver, and a quest line of the
same name in another world, are kept as they are, with their world. Without `--json` the outline is printed as
text, each part with "(in world N)".

The journal and the map: the quest is in the journal in every world, the step's words as always. A step done in
another world adds a line under them, "In Farm", or "In Wood (on the way: Village)" when the way there goes
through another world. Its marker is on the map of the world it is in (a world of yours on its map page, part 51;
a disc world's on the game's). In another world, the marker is put at the way there: the door, or the event or
talk whose actions go, exit or warp toward that world, or toward the first world on the shortest way there through
the worlds' doors and trips. When no way there is known (none leads toward it) there is no marker in that world,
only the "In ..." line. A world of yours shows the markers on its map page only when it has a map picture.

The solver (part 73) solves the campaign's worlds together, as it always has: a quest across worlds is one quest.
When it sticks, its finding names the step it can't reach and that step's world ("can't reach step 2 ("Chase the
wolf from the wood") in world 91002: ..."), and is put in the world of the piece that would move it on. When nothing
would, it is put in the world of the step it is stuck on, where that belongs: "... nothing moves it to step 2",
world 91001, the fix "move it on with `step "The mayor's hay" next` in the actions of whatever ends step 1 (step 1
is done in world 91001)". The report (part 78) lists the quest once, in its home's quests, with `worlds` (those
holding its parts), `giver` (`{world, id}`), each step's `world` and the `pieces` that do it there; its Markdown
says "Across worlds 91000, 91001, 91002; given in world 91000 (piece 6)" and "(in world N)" on each step.

A worked example. Three worlds of a campaign (`world 91000`, `world 91001`, `world 91002`, `start 91000`): a village
with the mayor (`add 2 character 914 0 at 4 0 8`, named "Mayor") and doors to the farm and the wood, a farm with hay
(`add 2 item 153 at 6 0 6`, "Hay") and a door back, a wood with a wolf (`add 2 character 700 1 at 0 0 20`, "Wolf")
and a door back. The outline (on one line in a script):

```json
{"quest": "The mayor's hay", "about": "The mayor needs hay and a safe road.", "reward": "money 100",
 "giver": {"world": 91000, "who": "Mayor", "say": ["Fetch me hay from the farm?"]},
 "steps": [
   {"world": 91001, "text": "Fetch the hay at the farm", "marker": "Hay", "needs": {"pickup": "Hay"}},
   {"world": 91002, "text": "Chase the wolf from the wood", "marker": "Wolf", "needs": {"defeat": "Wolf"}},
   {"world": 91000, "text": "Bring the hay to the mayor", "marker": "Mayor",
    "needs": {"talk": "Mayor", "bring": [[153, 1]]}, "say": ["Thank you!"]}]}
```

`--level-quest campaign write mayor.json` writes into the village:

```text
quest 5 "The mayor's hay" about "The mayor needs hay and a safe road." reward money 100 at 4 2 8
step 5 1 "Fetch the hay at the farm" in 91001 marker 2
step 5 2 "Chase the wolf from the wood" in 91002 marker 2
step 5 3 "Bring the hay to the mayor" marker 2
talk 6 2 at 4 2.5 8 if quest "The mayor's hay" new
node 6 1 "Mayor" "Fetch me hay from the farm?" do step "The mayor's hay" 1
talk 7 2 at 4 2.5 8 if item 153 >= 1 and step "The mayor's hay" = 3
node 7 1 "Mayor" "Thank you!" do take 153 1; step "The mayor's hay" next
```

into the farm `event 4 pickup 2 at 6 0 6 if step "The mayor's hay" = 1 do step "The mayor's hay" next`, and into
the wood `event 4 defeat 2 at 0 0 20 if step "The mayor's hay" = 2 do step "The mayor's hay" next`. The solver
finishes it from the village, through the doors. In play, after talking to the mayor the journal in the village
says "Step 1 of 3: Fetch the hay at the farm / In Farm" with the marker at the door to the farm; on the farm the
marker is on the hay (each on its world's map page once the world has a map picture). `--level-quest campaign read
"The mayor's hay" --json` gives the outline back (the pieces by id), and writing that back changes no file. Then
look at the quest map (`--level-graph campaign --picture private/shots/map.png`, The quest map below): it lists a
step in a world nothing leads to, or a flag one world tests that no world sets, with the operations that fix it.

Checked by the scenario "quests across worlds" (`python scripts/scenarios.py "quests across worlds"`): the three
worlds built with the tools, the quest written and read back across them, a mistake in one world's part refused
with every file unchanged, the solver's answer, and a script that plays it through the doors with a save in the
wood and a load there, the journal read in each world.

What it doesn't do yet: a quest's line and its steps are always in one level (the home), not split over worlds;
the journal's way there is the first door or trip found toward the world (by its id), not the nearest one to the
hero; a world of the disc on the way is looked through only by its file of changes; and a solve of worlds given
without a campaign starts in the first world given.

### An editable copy of a game world

A world of yours can be a copy of one of the game's that keeps the game's own level script (part 102): the
characters stand, walk and talk as they do in the game, its signs read, its doors open, its story's scenes play and
set their flags, and your own pieces, events, talks and quests run beside all that. It is a world on that world's
land (`base PACK`, below) with the word `script`: `base 1023 script`. The script is this build's own (written from
the specs, as the game's worlds run here); nothing of the game's program is copied into your file.

Make one in one step:

- `neopets-app --level-copy 1023` writes a new world (the first free number; `--level-copy 1023 91005` gives it
  one) named "Copy of Meridell Village": the land, its script kept, its start where the game puts the hero coming
  in, its music the land's own. No window; a few seconds.
- `--level-copy 1023 --import` also brings in as pieces the land's characters that its script knows and that stand
  there when the world has just started (in Meridell Village the guards, two knights and two villagers;
  `add ID character REGION RECORD at ... own`, each standing in for the land's own, below), and its entry records as
  points named "Entry N"; the game runs hidden for about 20 seconds. A character brought in stands there for good
  (the zones no longer bring it in and take it away). Its items, shops and doors aren't brought in: the script and
  the land bring those as the game does.
- `--json` prints `{"world", "land", "name", "file", "kept", "pieces", "characters", "points"}`. The MCP server's
  `world_copy` (`land`, `world`, `import`) and the script command `world copy [WORLD] [import]` do the same, and in
  the editor, in a world of the game, the + and File menus' "Editable copy of this world" (with its characters).

What runs, and what wins:

- The land's script runs from the world's start as it runs in the game: what its start shows and hides by the
  story's flags, its triggers (signs, scenes, the zones that bring the walkers of a district in and out), its
  characters' talk, its yes-or-no questions and its doors. The story's flags are the saved game's: a copy played
  after the chase in the village has been seen doesn't start it again, as the game doesn't.
- Your events run beside it. Where your event's area is where one of the land's triggers is, both run when the hero
  walks in, the land's first (the check warns only of the triggers the player sees run, a sign or a scene, not of
  the zones that bring a district's walkers in). Your events can test and set the game's story flags (`if flag 127 on`, `do flag 300
  on`), so a quest of yours can wait for the game's scene or start one.
- A door of the game opens where it opens in the game: into a house and back out into your copy, or out to the
  game's world next door (from there the way back is the game's own village, not your copy). A door of yours put
  where one of the game's is takes it over (`door ID ...` or `door ID land N`, below). A door of yours into an
  interior of yours (Houses you can enter, above) takes the hero in and its door out brings him back in front of it
  in the copy; one going to point 0 of the copy itself puts him at its start. (Checked by the scenario "the doors of
  an editable copy".)
- `object N hide` hides a placed object whatever the script does with it (your hide wins); `object N at ...` puts
  it there to start with, but the script's moves take it from there.
- `talk ID town "NAME"` (below) gives one of the land's characters a talk of yours in place of the script's (yours
  is asked first); for one you stand in for, `talk ID CHARACTER` with your piece's id.

Taking parts over:

- `neopets-app --level-script-info 91000` (or `--level-script-info 1023` for the game's world itself; `--json` for
  data; the MCP server's `script_info`; the script command `scriptinfo`) lists the script: a first line `{world,
  land, area, kept, samples, triggers, characters, objects, flags, doors, found}`; each trigger `{trigger, routine,
  at, shape, size, does, reads, sets, clears, characters, objects, lines, scene, hero_to, off}`; each door and the
  other parts of the script (`init`, `activate`, `enter`, `update`, `entity setup`, `answer R`) `{door|hook, does,
  reads, sets, clears, characters, objects, lines, scene}`; each character it can act on `{character (its entity),
  region, record, name, at, talk, says, used_by [{by, how}], off, taken_by}`; each placed object it acts on
  `{object, at, used_by, hidden, moved}`; each story flag `{flag, read_by, set_by, cleared_by}`. It is found by
  running the script with 16 sets of story flags: a flag it reads only in a state those don't make isn't listed.
  The editor's Inspector (nothing picked) has a Script row (click: keep the script or leave it out) and the same in
  short under it.
- `script trigger N off`: the land's trigger N doesn't run (the sign says nothing, the scene doesn't start).
- `script character REGION RECORD off`: the land's character isn't brought in (what the script does with it then
  does nothing).
- A character of yours with `own` that is one of the land's (its region and record are in the listing) stands in
  for it: the land's isn't brought in, and the script's talk and moves for it reach yours. Move it, rename it or
  give it a `walks` path of yours; the script still walks it in its scenes.

`--level-check` warns where your changes and the script clash, each with its fix: a trigger or character switched off
that the land hasn't, a switched-off character the script uses, a character of yours that stands in for one the
script moves but stands far from where the script expects it (while the script moves it, the script wins), one of
the land's characters added without `own` (a second one the script doesn't reach), two of yours standing in for
the same one, an object hidden or moved that the script shows or moves (the hide wins), and an event area where one
of the land's signs or scenes is.

An example: a new quest in a copy of Meridell Village. Make the copy (`--level-copy 1023 91000 --import`), look at
its script (`--level-script-info 91000`: trigger 17 starts the chase of the thief, and reads flag 127, which its
scene sets; trigger 15 is the sign by the south gate; Guardsman Darol is region 1026 record 0), then add to the file:

```
add 30 character 724 0 at -15 27.5 545 turn 180 0 0
talk 31 30 if flag 127 on
node 31 1 "Oscar" "The thief ran right past me! Help me find my bucket?" ask "I'll look" 2 "Not now" 0
node 31 2 hero "Leave it to me." do step "The Lost Bucket" 1
quest 32 "The Lost Bucket" side about "Oscar's bucket was taken in the chase." reward money 50
step 32 1 "Find the bucket"
event 33 box at -30 26 560 size 4 6 4 if step "The Lost Bucket" = 1 do done "The Lost Bucket"
script trigger 15 off
object 0 hide
```

and in the line the copy wrote for Darol (`add 1 character 1026 0 at ... own`) put him at `22 27.6 597`. Oscar (a
character of another world, so a second character, not a stand-in) asks only after the game's chase scene has set
flag 127; the quest ends where the bucket fell. The sign by the gate says nothing; Darol is the game's own, taken
over: he stands where you put him and still says the lines of his talk in the game, for the story's flags as they
are. Being yours, he stays there all the time: in the game the guards are gone for a while after the chase, in the
copy Darol isn't. `--level-check 91000` warns that the
script's start shows object 0 (your hide wins); a line `add 40 character 1025 0 at 100 27.5 500 own` would add a
warning that the chase walks Heermedjet (the script wins while it moves him), with the fix `script trigger 17 off`.
Play it: `world open 91000`, `play`, `hero to -218.7 21.8 609.5` (the chase starts), `pad SQUARE` through its
scene, then `hero by "Oscar"`, `pad SQUARE`, `textbox`, `pad CIRCLE` (the first of two choices), `pad SQUARE`.

Checked by the scenario "an editable copy of a game world": this example, made in one step and played by a script
beside the game's own village (the chase's scene shows the game's lines and sets flags 7 and 127, Sir Aldwin,
brought in by the import and so standing in for the land's, says after it what he says in the game, Darol stands
where he was put, the sign is dark only in the copy, Oscar's talk and quest run, the check's warnings), with a
picture of each.

### The quest map

Part 86 (this build's own, for you and the user, not the game's; docs/EDITOR-ROADMAP.md part 86): one graph of how a
campaign's story hangs together across its worlds, with what looks wrong and how to fix it. **After you write a quest
across worlds (or change one), look at the map** and fix what it lists before you say it is done:

```
neopets-app --level-graph campaign|W1,W2|W [--quest NAME] [--flag N|VALUE] [--json] [--markdown [FILE.md]]
            [--picture OUT.png] [--no-solve] [--no-game]
```

`campaign` is the levels folder's campaign.txt (its start world first); worlds' numbers with commas, or one world,
are those worlds (the first is where the hero starts). It reads the level files as they are; nothing runs and
nothing is written but the picture and the Markdown you ask for.

- **Nodes**: each world (an interior, part 104, goes with the world whose door leads into it); each quest (in its
  home world) and its steps, each step in the world it is done in (part 124's `in WORLD`); each event, talk and mode
  that touches the story (starts, moves or tests a quest, sets, clears, tests or shows a flag or value; the others
  are left out), with its trigger, its tests and its actions in short; each story flag and value, with what the
  story notes (part 84) say it means, or the game's own words for a flag of the game's story; and in a world of the
  disc, or a copy that keeps the game's script (part 102), the game's own hooks (`trigger 17 (the game's)`) that set
  or read a flag your pieces use (what `--level-script-info` finds; `--no-game` leaves them out).
- **Edges**, the way the story goes: `door`, `trip` (an event's or talk's `go`, `exit` or `warp`) and `join` between
  worlds; `next` from a quest to its first step and from each step to the next; `starts` from what starts a quest
  to its first step; `moves` from what moves a step on (or passes it, or finishes the quest) to that step (to the
  quest when it moves every step); `sets` and `clears` from a piece (or a quest's or step's `reward flag`, or the
  game's hook) to a flag or value; `reads` from a flag or value to what tests or shows it, and from a step to a
  piece that only tests it.
- **Problems**, each with its fix in words and, where one is plain, the operations (part 67) that make it, each
  with its `world`:
  - `unset` (an error): a flag tested `on` that nothing in these worlds sets (no action, reward, campaign start
    line or game's hook), so what tests it never happens. Its operation adds `flag N on` to the piece that comes
    just before the one that tests it (what moves the step before the one it tests, or what starts the quest). A
    value read that nothing sets is a warning (it stays 0).
  - `unread` (a warning): a flag or value set that nothing tests or shows (a flag of the game's own story is read by
    the game, so it isn't one).
  - `unreachable` (an error): a step done in a world that no door, trip or join leads to (through the worlds' levels,
    as part 124's way toward a world goes) from the world of the step before (the first step: from where the quest is
    started). Its operation adds a door by the start of the world before that goes to the step's world's start
    (`door _ go W 0 at X Y Z size 3 4 1`): move it where it belongs. A way through a world of the disc, or a land's own
    door, isn't known here, so nothing is said of a step past one.
  - `unmoved` (an error): a step nothing moves on (no event or talk does `step "Q" next` while it is at that step, or
    `step "Q" N` past it, or `done "Q"`): the quest stops there. `unstarted`: a quest nothing starts.
  - `unreached` (an error): a step the solver (part 73, `--level-solve`) finds no way to, when nothing above says
    why (`--no-solve` leaves the solver out; it is left out too when it stops at its bound).

`--quest NAME` narrows the map to that quest: its steps, what starts, moves and tests them, the flags and values those
pieces use, and what else sets and reads those. `--flag N` (or a value's name) narrows it to that flag: what sets
and reads it and the steps those move or test.

With `--json`, one object a line: the head `{"graph": "campaign"|[WORLDS], "name", "worlds" (in the map's order),
"start", "quest", "flag", "nodes", "edges", "problems", "errors" (how many of each), "solved" (whether the solver's
answers are in it), "waiting", "picture", "markdown" (the files, when asked for)}`; then each node `{"node": ID,
"kind": "world"|"quest"|"step"|"event"|"talk"|"mode"|"flag"|"value"|"game", "label", "world", "id" (its piece),
"step", "detail": [...], "meaning", "game": true, "inside" (an interior's outside world), "reached" (a step: whether
the solver gets the quest to it), "finished" (a quest: whether the solver finishes it)}`
(ids: `world:91000`, `quest:NAME`, `step:NAME:2`, `event:91001:4`, `talk:91000:6`, `flag:300`, `value:NAME`,
`game:WORLD:trigger 17`); then each edge `{"edge": KIND, "from": ID, "to": ID, "label"}`; then each problem:

```
{"problem": "unset", "node": "flag:300", "world": 91002, "id": 5, "level": "error",
 "message": "flag 300 is tested on by event 5 in world 91002 but nothing in these worlds sets it, so it never happens",
 "fix": "set it where it should happen first: the action `flag 300 on` in the event or talk that comes before ...",
 "ops": [{"world": 91001, "op": "add_action", "id": 4, "action": "flag 300 on"}]}
```

To make the fixes, run each problem's `ops` on its world (`--level-op WORLD -` with the ops of that world as a
list, or `world_change`), then look at the map again: it should list none. Without `--json` it prints the map in
words (each world and its ways, each quest's steps, each flag's setters and readers, then the problems);
`--markdown` prints it as Markdown (or writes it to the file named).

**The picture** (`--picture OUT.png`): the worlds as big boxes side by side, the start first and the others in the
order the doors lead (an interior under the world it is inside), each with its quest, its steps and the events and
talks that touch the story inside, in the order of the steps; the flags and values as small circles in the gaps
between the worlds, by what sets and reads them; arrows coloured by kind (the key at the bottom); the ways between
worlds over the boxes, each labelled with whose way it is (`Village door 3`); a line between worlds two or more
columns apart goes round under the boxes. A node with a problem is outlined in red with its number, and the problems are listed under
it with their fixes. `--quest` and `--flag` narrow the picture too; it reads best at two or three worlds and about
thirty nodes, so narrow a big campaign to one quest.

The same map elsewhere: the script command `graph [campaign|W,W|W] [--quest NAME] [--flag N] [--picture FILE]`
(JSON lines `graph {...}`; with no worlds, the campaign that holds the world being edited, else that world and your
worlds its ways lead to); the MCP server's `quest_map` (`campaign` or `worlds`, `quest`, `flag`, `picture`, `solve`,
`file`: its lines, then the picture as an image); the level report of a campaign (its "quest map" section, the
picture as `quest-map.png`); and in the editor, **File > Quest map**: the picture over the editor, where a click on
an event, talk or step picks it in its world (opening that world first when it is another; a step picks its quest
line) and a click on a world goes there. The editor's page is read-only: change a step's words or the flag an action
sets in the Inspector or with operations, then Refresh. Script commands for it: `graph open`, `graph click NODE` (a
node's id, clicked where it is on the page), `graph shown` (`{open, world, editing, picked, graph, nodes, problems,
...}`: the map's world, the world open and the piece picked), `graph close`.

Checked by the scenario "a quest map across a campaign": part 124's three worlds with their quest, a flag one of
its events tests that nothing sets and a fourth step in a world no door leads to; the map lists both with their
fixes, and once the fixes' operations are made it lists none; with pictures of the map and of the editor's page.

### Dressed like the game

Dressed like the game (roadmap part 126; this build's own tool for AIs, not something of the original game) helps a
place you make look like the game's own places instead of bare or randomly scattered. It measures how a world of the
disc is dressed, at run time from your disc (nothing of it is written in this build's source: the measurement is kept
beside your levels, in `styles/PACK.txt`, with the pack's hash, and measured again when that changes); it dresses one
of your worlds the same way; and it checks how a world looks. The numbers that say what "near", "bare" and "too even"
are are this build's own judgement.

- `neopets-app --level-style PACK [again] [--picture OUT.png [area X0 Z0 X1 Z1]] [--json]` (the MCP's `world_style`:
  `world`, `again`, `picture`, `file`, `area`): how disc world PACK is dressed. What it measures: its foliage (each
  plant where its record puts it), its placed objects that stand still and aren't buildings, the pieces of its scene
  that stand on the ground (cut as the editor cuts scenery, each copy of an instanced one counted) and its character
  lights' point lights; each thing where it stands against the world as `--level-query` loads it (its ground, walls
  and solids, water), and the area's path list as its paths; and its buildings (its roofs, and the ground its walls
  close in) with their doors (its teleport planes), what stands round them, and its fences in runs. The first time
  takes a few seconds; after, it answers at once (`again` measures it again). `--picture` measures it again and takes
  the grid picture from above (Pictures for AIs, above) of the 120 by 120 square round its thickest dressing (or of
  the area given): its buildings framed in red with their doors in blue, its fence runs drawn in yellow, and each
  thing a dot in its class's colour (trees dark green, plants light green, lights pale yellow, rocks grey, props
  pink); the MCP returns it as an image.
- `neopets-app --level-dress WORLD like PACK [area X0 Z0 X1 Z1] [--seed N] [--density D] [--most N] [--no-houses]
  [--no-belt] [--no-settings] [--dry] [--propose] [--again] [--json]` (or `--level-dress FILE.json|-` with the same
  keys as JSON; the MCP's `world_dress`: `world`, `like`, `area`, `seed`, `density`, `most`, `houses`, `belt`,
  `settings`, `dry`, `propose`, `about`, `again`; in
  a script: `dress like PACK ...`, the world being edited unless a number is given, each answer printed as `dress
  {...}`): one of your worlds dressed in PACK's style.
- `neopets-app --level-looks WORLD [like PACK] [area X0 Z0 X1 Z1] [--picture OUT.png] [--json]` (the MCP's
  `world_looks`: `world`, `like`, `area`, `picture`, `file`; in a script: `looks [WORLD] [like PACK] [picture
  OUT.png]`, each answer printed as `looks {...}`; a section of the level report): what looks wrong in one of your
  worlds, each finding with where it is and how to put it right.

Each prints JSON lines as the other tools do (with `--json` only those on standard output; without it, each in words
on standard error too); a failure is `{"error": ..., "fix": ...}`. Exit code 0 when it went (or would go) in, 1 when
it didn't, 2 when the words can't be read.

**A style.** The first line is the world's: `{"style": PACK, "world": NAME, "area", "box", "paths", "path_length",
"dressing_apart", "left_out", "thickest"}`: the square units of open ground its densities are of (dry ground a thing
could stand on within 10 of its dressing things: its dressed part, not the empty fields round it), its paths and how
long they are, the distances between its dressing things of any kind, what was left out, and where its dressing is
thickest (the 40 by 40 square with the most kinds of things, then the most; `[X, Y, Z]` on the ground: where to look
at it, `--level-shot PACK EX EY EZ X Y Z`). Then a line for each class (`tree`, `plant`, `grass`, `light`, `fence`,
`rock`, `prop`) with all of its things, and a line for each kind kept (the six of each class there are most of, each
with two or more):

```json
{"thing": {"kind": "plants", "world": PACK, "key": KEY}, "name": "trees (foliage PACK key KEY)", "class": "tree",
 "count": N, "per_1000": D, "size": S, "apart": {"least", "quarter", "middle", "three_quarters", "most", "mean", "even"},
 "spread": R, "spread_words": "in clumps", "clumps": {"count", "mean", "radius", "alone"},
 "stands": {"path", "wall", "water", "open"}, "slope": [MIDDLE, MOST], "turn": null, "turned": null, "lift": H}
```

- `thing`: the add operation's keys that put one in (`plants` with its world and key, `model` `[PACK, OBJECT]`,
  `scenery` `[PACK, TREE, LEAF, PIECE]` with `"solid": "box"` when it is one to bump into, `lamp` with the middle
  colour, strength and radius of the world's lights).
- `per_1000`: how many on each 1000 square units of open ground. `apart`: each one's distance to the nearest of its
  kind, in a few numbers (`even` is their spread over their mean: near 0 when they are evenly spaced). `spread`: their
  mean nearest distance over a random scatter's (under 0.7 in clumps, over 1.4 evenly spaced, between: scattered);
  `clumps`: the groups of two or more within twice the middle distance of each other, their mean size, how far their
  things stand from their middles, and the share standing alone.
- `stands`: the share within 5 of a path's middle, else within 4 of a wall or a solid, else within 8 of water, else
  on open ground (each thing counted once, in that order). `slope`: the ground under them in degrees.
- `turn`: for things with a facing of their own (placed objects), the share turned along the path they stand by,
  square to the wall they stand by, square to the world, or none of those (random); `turned` the way most are.
  `lift`: how high over the ground they stand (a light's height).
- `long`: the way a kind is long (`x` or `z`, its own): a fence piece is laid end to end along it.
- Its buildings: `{"buildings": {"count", "size": [LONG, SHORT], "apart", "doors"}}`: how many (its roofs, as the
  kit's look test finds them and not leafy, and its placed models as big as a house, joined where they come within
  half a unit of each other; and the pieces of ground its walls close in, not under a tree's leaves: its ground cut
  into cells of 2, each piece one can't walk into from the place round it, walled off from it along at least half of
  its edge by walls higher than a fence, filling at least half of the rectangle round it; each at least 3 and at most
  40 across), the middle of their longer sides and of their shorter ones, how far each one's middle is from the
  nearest other's (the middle), and how many doors they have (its teleport planes within 3 of a building's outline).
  `copies`: how many of them a dressing can copy whole (below).
- Each building to copy: `{"copy": {"at": [X, Z], "half": [HX, HZ], "yaw": Y, "reach": R, "high": H}}`, biggest
  first: a building of its own scene (none under a placed object's roof; not under a hedge's or a tree's leaves; not
  a pile of rocks: fewer than half its pieces look like rock or are grey, and not two of its foliage's rocks in it)
  with at least 3 pieces of its own standing in it that reach at least 4.5 above the lowest of them, at least 3
  across each way; standing on the ground (within 1.5 of its foot at its middle or just past a side: not a dormer or
  a window high on a bigger building); and with walls of its own (by area at least 400 and twice what it takes of
  bigger pieces: not a porch, a bay window, a stair or a post against a bigger building's wall). A copy takes of a
  bigger piece only what stands in its footprint, from its foot to its top. `at`, `half` and `yaw` are its footprint (its roof's, or the ground its walls close in), `reach`
  its longer half and 2 more (the circle a copy takes of its scene: its walls, roof, the ground patch it stands on,
  its ropes and pegs), `high` how high its pieces reach.
- What stands round them: `{"groups": {"buildings", "outline", "door", "corner", "wall", "size", "single", "same",
  "gap", "kinds": [[KIND, N], ...]}}`: its plants, props and rocks within 4 outside a building's outline or 1.5 in
  under its eaves, each the nearest building's, in groups (each within 2.5 of another); how many buildings have them
  and their outlines' mean length; a building's groups on average by its doors (the group's middle within 4 of one),
  at its corners (the nearest point of the outline within 4 of one) and along its walls; the mean count in the groups
  of two or more, the share of groups of one thing, the share of a group's things of its commonest kind, how far out
  from the outline they stand (the middle), and the kinds in them (indexes into the kind lines, in their order) with
  how many of each.
- Its fences: `{"fences": {"runs", "pieces", "step", "alone", "house", "path"}}`: its fence pieces in runs (two or
  more end to end), the pieces in a run on average, the step from one to the next over a piece's length (the middle),
  the share standing alone, and the shares of the runs by a building and by a path.
- The summary: `{"summary": true, "ok", "style", "classes", "kinds", "kept", "file"}` (`kept`: read from the file
  beside the levels, not measured now); with `--picture`, also `picture`, `picture_file` and the picture's `grid` (or
  `picture_error`).

**The world's settings.** First (unless `--no-settings`, `"settings": false`) your world takes the style world's sky,
haze, character lights and music, each only where your world still has the default (sky dome 1, no haze, no lights,
the game's music) and the catalogue has it for the style world (`sky PACK`, `haze PACK`, `light PACK` lines; its music
the first `music KEY (NAME)` line named for it). Meridell Village gives `sky 1023`, `haze 1023` and its music; it has
no character lights.

**Buildings, fences and groups.** Then the buildings. Your world's buildings are its rooms (a layout's "Room N"
walls, their doors the points named for them, and part 104's houses) and any piece the size of a house (a solid, a
disc model or a scenery piece at least 3 across each way and as high as a storey, by the catalogue's sizes), their
doors the door pieces near them. Each plot with no building on it gets a house (unless `--no-houses`,
`"houses": false`): one of the style world's own buildings (its `copy` lines) copied whole, as
`add ID scenery PACK near X Z R walls W D YAW at ... turn YAW 0 0 size S S S` named "House N": the copy used least so far, then the
one that fills most of the plot, turned square with the plot (its long side along the plot's, or across it when that
keeps more of it) and shrunk no more than it must to stand at least 1.5 in from the plot's edges, never below 0.7 of
its size (a plot none fits stays empty, its answer saying so: make the plot bigger; Meridell Village's houses want
plots about 20 by 16). Beside it, an invisible solid box the size of its footprint, as high as its pieces (at most
12, times its size), named "House N walls": the hero walks into the building and not into its ropes and ground patch.
A copy has no door that leads in (to go in, part 104: put a door piece at its doorway and `--level-interior`). When the
style has no buildings to copy, each plot gets a room of a building kit instead (part 56; the wall, floor and roof of
your rooms when the world has some, else the style's world's own kit when the catalogue has one, else the first it
has) the size of the style's buildings (its `buildings` line's `size`), at least 1.5 in from the plot's edges, its
door to the plot's front, named "Room N" as a layout names its rooms (the answer's `interior` says how to go in).
Then the style's fences in runs
(its commonest fence kind, as many as its fences' density gives, shared between the plots and the paths as its runs
are): pieces end to end, turned along the run (by the way the piece is long) and as far apart as the style's step;
round a plot's edge 0.4 in from it, with a gate at the front (before its house's door when it has one), and beside the
paths 1 out from their edges, one side of each, the longest first; gaps where a path crosses and by doors, each piece
on ground it stands on; each piece named for what it fences ("Plot N fence", so that the looks check doesn't take a
run for a grid). Then groups round each building as the style's stand round its buildings: by its doors, at its
corners and along its walls, as many as the style's buildings have (times `density`), each of as many things as the
style's groups have (one alone as often as theirs are) of the kinds that stand round its buildings (of the group's
first kind as often as theirs are), side by side against the wall as far out as theirs, each put by the scatter's
rules for one place (below).

**Dressing.** Then for each kind the style keeps (grass left out; the fences when they went in runs), as many as its
density gives on the place's ground (as the style's densities are of: dry ground within 10 of your paths, rooms, plots
and the things in it, or the area's open ground when that is more) (the kinds kept of a class standing in for all of
the class: a class whose kept kinds are half its things has each of them twice) (the box round the world's pieces when
no `area` is given; open ground is dry and level enough, not on a path, not in a room or a plot), times `density`, at
most 80 of a kind and `most` (400) in all. They are shared out as the style's things stand: beside your paths (by
their length), round your houses and plots (not those by walls when the groups went round the buildings) (the rooms
and plots a layout's sketch made: "Room N" walls, "Plot N" ground), by your water, and on the open ground, in clumps
where the style's stand in clumps (what your world has none of goes to the open ground). Each is put by the layout's
scatter rules (Laying out a place, above): on ground it stands on (part 79's test), off paths, rooms and plots, at
least the quarter of the style's distances apart (and its footprint; a solid-trunked tree's trunk keeps the paths
walkable; what goes on the open ground, not in clumps, at least half the side of the square of open ground each would
have, so that it spreads over all of it), kept from what the other kinds put down, on slopes no steeper than the
style's; turned as most of the style's are (along the path, facing out from the house, square, or at random; a fence
whose turn wasn't measured, a scenery piece's, squared to the world), a model and a light as high over the ground as
the style's. Then each bare patch left (open ground farther than 10 from everything, as the looks check finds it,
below) gets a plant of the style's commonest kind at its middle, until none is left (at most 40; "in the bare
patches left"). Last, when no `area` is given (unless `--no-belt`, `"belt": false`), a belt of the style's commonest
tree round the place, as the game's villages stand in a wood: 3 rows round the box of what was dressed, the first 6
beyond its edge, the trees as far apart as the style's trees' middle spacing (kept to 4 to 9), every other row
offset half a step and each tree moved a little, none on or within 2.5 of a path, within 6 of a door or 8 of the
start, on a building, in water or on a slope over 30 degrees. The same seed, style and world give the same places.
All of it goes in as one
batch of operations, all or none (`--dry` tries it; `--propose` keeps it as a proposal for you to accept in the
editor, "Changes to look at first" above).

```json
{"order": K, "settings": ["sky PACK", "haze PACK", "music KEY"], "from": PACK, "ops": [OP, ...], "ids": []}
{"order": K, "house": "House N", "on": "Plot N (piece ID)", "copy": "world PACK's building at X Z", "reach": R, "size": S, "turn": YAW, "footprint": [W, D], "high": H, "ops": [OP, OP], "ids": [ID, ID]}
{"order": K, "house": "Room N", "on": "Plot N (piece ID)", "box": [X0, Z0, X1, Z1], "size": [W, D], "door": "front", "door_at": [X, Y, Z], "kit": "...", "interior": "to go in: ...", "ops": [OP, ...], "ids": [ID, ...]}
{"order": K, "thing": {"kind": "model", ...}, "name": "...", "class": "fence", "where": "round the edges of N plots (...)", "asked": N, "placed": N, "apart": STEP, "turned": "along", "kind": KIND, "ops": [OP, ...], "ids": [ID, ...]}
{"order": K, "where": "round Room N: 1 by its doors, 2 at its corners", "groups": N, "asked": N, "placed": N, "things": ["..."], "ops": [OP, ...], "ids": [ID, ...]}
{"order": K, "thing": {"kind": "lamp", ...}, "name": "...", "class": "light", "where": "beside path ID", "asked": N, "placed": N, "apart": D, "turned": "random", "ops": [OP, ...], "ids": [ID, ...]}
{"order": K, "thing": {"kind": "plants", ...}, "name": "...", "class": "tree", "where": "a belt of 3 rows round the place, from 6 past it", "asked": N, "placed": N, "apart": D, "turned": "random", "ops": [OP], "ids": [ID]}
{"summary": true, "ok": true, "world": WORLD, "ops": N, "written": true, "file": "...", "errors": 0, "warnings": 0, "like": PACK, "dressed": N, "houses": N, "orders": N, "area": [X0, Z0, X1, Z1], "open": A, "basis": A}
```

(`dressed`: the things put down, the houses not counted; `open`: the area's open ground; `basis`: what the densities
were of.) An order that found room for fewer than asked says so in `short`, with the rules that turned places away.
Look at the result: `--level-looks`, and a picture from above and from the side (Pictures for AIs, above).

**Looks.** Each finding is `{"finding", "at", "ids", "about", "fix", "box", "op"}`:

- `bare`: open ground farther than a gap from everything (the pieces that stand, the plants, the edges of the rooms
  and plots; not the paths: beside a bare road is bare), joined, at least 200 square units (and one and a half gaps
  squared). The gap is 12, or with `like` 10 (the reach its densities were measured within: farther is bare in its
  terms). `square_units`: how big it is. `fix`: the `--level-dress` with its box.
- `floating`, `sunken`: a piece that stands (a model, scenery, a character, an item, a chest, a save point, a
  breakable, a book, a dig site, a sign, a boss, a door; not a lamp, a point or a solid) more than 0.3 over the ground
  under it (the highest floor up to 3 over its foot, its own top left out) or more than 0.6 into it; a model's foot is
  the bottom of its mesh's box. `op`: the move that sets it on the ground.
- `inside`: two solids (the file's solids and the added things that are solid by a box, upright and taller than 0.6)
  going more than 0.3 into each other, with more than a fifth of the smaller one's footprint in the other (two walls
  meeting at a corner aren't, nor two pieces of one room, "Room N ...", or of one run of fences, "... fence": they are
  built to meet). `op`: a move that puts one beside the other.
- `too_even`: five or more of one thing (a model, a scenery piece, a character, an item, the lamps, one plants
  piece's plants) each as far from its nearest as the others (within 8 percent), lined up on one or two square axes,
  in two rows or more: a grid placed by a program. A single row (lamps along a street) is how streets are lit, and
  the pieces a layout names "Room" and "Plot" are left out.
- `dark`: when the world has lights (its lamps that are on; on a disc world's land, the land's lights too), ground
  where the hero walks (within 10 of a path, a room or a plot; all of it in a world with none) beyond 0.9 of every
  light's radius, at least 150 square units together. `op`: a lamp there.

Then `{"summary": true, "ok", "world", "findings", "counts": {"bare", "floating", "sunken", "inside", "too_even",
"dark"}, "bare_area", "box", "like", "picture", "file", "grid"}` (`bare_area`: the bare patches' square units). With
`--picture OUT.png` (or `"picture": true`) the findings are marked on the grid picture from above (Pictures for AIs,
above; its `grid` mapping in the summary): bare patches framed in orange, dark ones in blue, grid rows in violet,
floating, sunken and overlapping pieces ringed in red.

What it doesn't know: which of a disc world's scene pieces are props and which are bits of its buildings (a house is
found by its roof or by its walls: one whose roof the look test doesn't know and whose walls don't close it in isn't
one, a row of houses under one roof or closed in by the same walls is one, and a walled yard can be taken for one) (a
piece is taken as a thing standing about when its bottom is on the ground, is no wider than 3 and isn't a kit's wall,
floor, roof or stairs; a fence or a rock up to 12; a placed object that stands still up to 12), where a disc world's
streets are (its area path list stands in for them: a world without one has no things "by a path"), what the game's
own scripts add at run time, and how good a place looks to a person: look at the pictures. A copied building is
the pieces of the scene within its reach: a neighbour's corner, a fence or a lamp that stood that close comes with it,
and a building whose pieces stand wider than its reach comes cut short (a market stall's awning). Your world keeps its
own ground (the style world's ground texture isn't copied: paint it, part 40) and its own camera.

### Scroll bars and kept undo steps (bug reports 406 and 407)

**Scroll bars**: the editor's Hierarchy, the Project panel's folders and tiles, and the Inspector each have a scroll
bar at their right edge while their list is longer than its view: drag its thumb, or click the track above or below
the thumb for a page; the mouse wheel scrolls each of them too. In a script, `bar print` prints where each list is
and its bar, `bar Hierarchy: F to L of T in view; the bar shown, its thumb A to B of LEN` (rows for the Hierarchy,
the folders and the tiles, pixels for the Inspector; `hidden (all of it fits)` when there is no bar), and `bar NAME
at F` (NAME `hierarchy`, `folders`, `tiles` or `inspector`) puts the mouse on that bar's track at F of its length (0
its top, 1 its bottom), for `down`, another `bar NAME at` (a drag) and `up`.

**Undo steps kept**: the editor keeps a world's undo and redo steps (the newest 100 of each) when it closes on it,
for the next time it opens on that world, and in the levels folder's `history/WORLD` (`steps.txt` and a file for
each step) when it closes or the game quits, so they come back after the game starts again; the opening says how
many. A change made to the world's file while the editor was shut (by a text editor, by these tools, by another copy
of the game) is one more undo step at the next opening, as a change made while it is open is: its undo goes back to
the world as the editor left it, and the redo steps go. A world with no steps has no folder; deleting it forgets
them. A script keeps them for its run only, unless NEOPETS_EDITOR_HISTORY is set; its opening prints `kept steps of
WORLD: undo N redo M` (with `(the file changed while the editor was shut: one of them)` when it was).

Checked by the scenarios "bug report 406" and "bug report 407".

### How the game's quests are shaped

To write quests that feel like the game's own (part 125), look at how its quests are built, then build yours the same
way with your own people, places, things and words. Never copy the game's quests, names or lines into a world.
What follows is this build's own reading of the specs (SPEC-0049's quest rows and flags, SPEC-0058's walk through the
story, SPEC-0022's talk, the level-script specs) and of the game's quest table as the listing below reads it from the
disc; the shapes are described in general words, and the listing gives the game's own quests at run time.

**The listing.** `neopets-app --level-game-quests [story|side] [WORDS...] [--summary] [--json]` lists the game's
quests from the disc: `story` or `side` only those, WORDS only quests whose name has all of them (any case),
`--summary` only the last line. Without `--json` it is words for people. In a script, `gamequests [story|side]
[WORDS...] [--summary]` prints each answer as `gamequests {...}`; the MCP server's tool is `game_quests` (`side`: true
or false, `words`, `summary`). With `--json`, one line a quest:

- `{"quest", "side", "act", "rows", "shape", "flags": {"start", "advance", "finish"}, "steps": [...], "areas",
  "area_changes", "returns", "worlds", "characters", "hand_ons", "items": [{"item", "name"}], "money", "gives",
  "after", "during", "leads_to", "opened_with"}`. A quest is the rows of the quest table that share a title, in the
  table's order. `act`: the act it is done in, by the stage table (null for a side quest it doesn't place). `shape`:
  `one step`, `chain` (each step's done flag is the next one's start flag), `parallel` (the steps share a flag: any
  order) or `mixed`. `flags`: the flags that start it, move it on and finish it. `areas`: the map areas its steps'
  markers are in, each once; `area_changes`: how often it moves to another area from one step to the next;
  `returns`: it comes back to an area it left. `worlds`: the disc's worlds of those areas. `characters` and `items`:
  the names of the catalogue's characters, townsfolk and speakers, and of the items, that its words give;
  `hand_ons`: steps that name only people the step before didn't. `money`: its words speak of Neopoints. `gives` is
  null: not known (below). `after`: the quests whose finishing flag starts it; `during`: those it starts while they
  go on; `leads_to`: those its finishing flag starts; `opened_with`: those the same flag starts.
- Each step: `{"row", "text", "kind", "start", "done", "listed", "marker", "area", "area_name", "map", "worlds",
  "characters", "items"}`. `text` is the journal's words; `kind` what the step asks, read from them (`talk`, `fetch`,
  `deliver`, `defeat`, `reach`, `find`, `rescue`, `task`, `cutscene`, or `other`: this build's reading of the words,
  not a field of the disc's); `start` and `done` its flags (null for -1: then `listed` is false, the journal never
  shows it); `marker` `story`, `side` or null (no map marker); `area` the scene id and `area_name` its name; `map`
  the marker's `[x, z]` (the row has no height); `worlds` the disc's worlds of that area.
- The last line: `{"quests", "story", "side", "steps", "of", "survey": {"all", "story", "side"}, "lines", "known",
  "unknown", "notes"}`. Each survey counts `steps_per_quest`, `areas_per_quest`, `shapes`, `acts`, `step_kinds`,
  `markers`, `returning`, `after_another`, `during_another`, `opened_together`, `leading_on`, `with_characters`,
  `with_hand_ons`, `with_items`, `with_money`, and the words of a title and a step (`title_words`, `step_words`:
  median and most). `lines`: the words of the game's talk lines (median, most, count). `unknown` says what the disc's
  data doesn't tell: what a quest gives (the game's level scripts give it, and this build doesn't read them as data),
  which world's script sets each flag (a step's worlds are those of the area its marker is in), who gives each step
  beyond the names its words give, and whether each quest can be played (some of the game's rows can't be started
  from a new game, or have steps done out of order; SPEC-0049 says which, where it knows). `notes`: the catalogue
  couldn't be read, or nothing was listed.

**A quest is a short chain of steps.** Each step of the game's journal has a start flag and a done flag: the journal
lists the step while the first is on and the second off, and something in a world (a talk, an item picked up, a
fight won, a place reached, a scene) finishes it by turning its done flag on, which is usually the next step's start
flag. More than half of the game's quests are one step; most of the others are chains of two or three; a few long
chains of five to seven carry the story's big moments, and a side quest's round of errands can be longer. Steps
that may be done in any order share a flag. Your quest's steps (`step "NAME" next`, an outline's `steps`) are such a
chain.

**The kinds of step.** By the journal's words, the game's steps are mostly finding (a person, a thing, a way in or
out), reaching (go to, get into, make your way through) and delivering (take, give, bring something to someone);
then tasks done in place (learn a move, use something on something, clear a set of things), fetching (get, gather,
catch so many of something), talking (talk to, speak to, report to), defeating (drive off, defend, beat the
waves), rescuing (free, rescue, revive) and a few cutscenes (rest, watch). In the worlds (the specs):

- A talk is a character's talk that tests the story's flags (and sometimes an item held, the hero, the Neopoints) and
  turns the next flag on. In an outline: `"needs": {"talk": WHO}`.
- A fetch is an item lying in the world, in a chest or a breakable, dropped by enemies, or made by a small trade
  (something empty filled at one place and carried to another); a gathering counts them. Often the step is done as
  soon as the hero holds enough, wherever he is (a watcher tests the items held). `"pickup": [...]` with `"count"`,
  or `"if": ["item ITEM >= N"]`.
- A delivery is a talk that needs the item held, takes it and turns the flag on. `"talk"` with `"bring"`.
- A defeat waits until every enemy of a group is down, or a boss falls. `"defeat"`, or `"cleared"` for a spawner.
- Reaching is walking into a place, or into the next world. `"reach"`, or `"on": "enter"` in the next world.
- A find is a reach or a talk whose words send the hero looking (and once a chase: a runaway who waits at points
  until the hero is near, the step done when he is caught).
- A cutscene, or a rest at a prompt, finishes a step at its end: `"on"` with the trigger's words.
- Puzzles (blocks on plates, levers, lit pedestals, bells) and minigames (catching runaway animals) finish a step
  when solved, with the game's flag.

**Where they happen, and moving on.** A step's map marker is in one area: a map page of the game, which is a few
worlds (a village and its houses, a castle's floors). About one step in five has no marker and is only in the
journal. Most quests stay in one area; about one in five has steps in a second area, and only a few go through three
or more (a round of deliveries can go through many). The story crosses the land from quest to quest instead: one
quest ends by sending the hero on, and the next is given where he arrives; about two story quests in three begin in
a different area from the one the quest before ended in. A few quests send the hero somewhere and back with what he
found or learned. The ways between areas are walking off the edge of one into the next, doors (Square at a prompt),
and a scene or a talk that takes the hero to the next world; and the story's flags open them: a door that stays
shut until a flag, a mended bridge or a broken wall (the world's ground changes from its next load), people who
appear or leave, and the next marker on the map. With your worlds: the quest's step is kept by its name in the save,
so a quest may start in one of your worlds and go on in another (Quests and the journal above); give each step a
`marker` in the world it is done in, and open the way with the flag or the step (a `door` or a gate whose event
tests it).

**One character hands on to the next.** A step's done flag is the next step's start flag, so the talk with one
person turns on the flag the next person's talk waits for: one person sends the hero to another, who asks for
something a third has. The step's words name the next person and where to find them ("talk to someone in some
place"). When a quest ends, its last flag often starts the next quest (about a third of the game's quests start as
another ends), and one flag sometimes opens several at once, to be done in any order (a few places to free, a few
things to find). People's talk changes at each flag (a talk tests the flags from the latest first), so the people of
a place remark on what the hero has done: give the people near a quest a line for after each step.

**What they give.** The game's journal shows no rewards; its level scripts give them, and the listing can't read
them (its `gives` is null; R-0374 asks the specs). By the specs: the thing the next step needs (a key, a tool, a
letter, a pass), weapons and armour (in a chest, from a person), potions and other items, Neopoints (coins, at
times a price per thing handed in), and above all the way on: a flag that opens a door or a road, changes a place's
ground, brings new people, or starts the next act. Many story steps give nothing but the way on. Yours: `reward` on a
`quest` or `step` line (money, items, a flag), and the way on opened by the flag or the step.

**Side quests.** The journal's side quests, with the secondary marker: about a third of the game's quests and of its
steps. They are optional: nothing in the story waits for them. They seldom follow from another quest's flags: they
open when the hero talks to someone, and some only after a moment of the story (the giver's talk tests a story flag).
They are shorter (half are one step) and are more often deliveries and collections (nearly half of their steps take
something to someone; others gather so many of a thing, with a count), paid in items or Neopoints. They take the hero
to places the story passes by, and back to places it left. Some have a choice that closes another way (help one of
two people, and the other is refused), hand-ins whose pay depends on how many are brought, or a round of errands from
one giver (a set of deliveries, one at a time). One asks the hero to come with a petpet of a kind. The thing asked
for is often found in another place than the giver's (lying in a far ground, dropped by the enemies there, broken out
of something), so a one-step side quest still crosses worlds: asked in a village, found out in the wilds, brought
back. Story quests carry the way on; side quests fill the places in.

**How they sound.** A title is two or three words (at most five): a noun phrase, often a person's or a thing's name.
A step's words are one or two short sentences, about nine words: the verb first ("find", "take ... to", "talk to"),
naming who and where, sometimes with a reason, a warning or a cheer before it. Talk is one line a press: a line is
about ten words, a character has two or three lines in turn for each stage of the story and new ones when the story
moves on, the hero rarely answers, and questions are yes or no. People are named with what they do (a smith, a
keeper, a hunter) or a title, and they speak of the place, the trouble and what they need. Keep yours as short; Text
that fits (above) checks that they fit the box.

**Writing one in that spirit.** For each quest:

1. Give each step one place and one person (or thing), name both in the step's words, and put its `marker` there.
2. Chain the steps, so that each step's end starts the next (an outline's steps do), and let one person send the
   hero to the next.
3. Across worlds, end a quest by sending the hero on, and have the next quest given where he arrives; open the way
   with its flag or step, and change what the people of each place say after it.
4. Give what the next step needs, a little money or an item, or the way on; a story quest opens the way, a side quest
   fills a place in.
5. Keep titles to two or three words, steps to a sentence and lines to one short line a press.
6. Write the story flags and values it uses into the story notes (The story notes above), and check it can be
   finished (`--level-solve`).

`--level-game-quests --summary` gives the counts these words come from, and `--level-game-quests side` (or a word of a
name) lists quests to look at; read them for their shape, and write your own.

**Templates of those shapes.** Five quest templates across worlds (Quest templates across worlds, above) are written in
these shapes, with this build's own people and words: `errand` (one delivery to another village, the commonest side
quest), `gather` (so many of a thing from each of three places, the count in the step's words, then back), `favours`
(one person hands on to the next and back, each step naming someone new), `opening` (the story's shape: a keeper's
errand that opens the way into a new world, the last step going in) and `reply` (somewhere and back with an answer).
Make one over your campaign with `--level-make NAME campaign`, then change its words and people to fit the story
notes.

## The world

- **Units and axes**: y is up. The hero is 3.5 tall. A user's world's floor is at y 0 and reaches 600 each way from
  0 0 (x and z from -600 to 600). Keep things on it.
- **Places**: `at X Y Z` is where a piece stands: for boxes, ramps, walls, doors, event areas and water it is the
  middle of the piece's bottom. `turn YAW PITCH ROLL` is in degrees: yaw turns about y (0 faces +z, 90 faces +x,
  180 faces -z, -90 faces -x), pitch tips it (a positive pitch looks down), roll leans it. `size X Y Z` is the
  piece's width, height and depth for solids, areas, doors, hills and water, and a scale (1 is the disc size) for
  models. `at`, `turn` and `size` may each be left out (0 0 0, 0 0 0 and 1 1 1).
- **Distances**: a door is about 3 wide and 4 high. A ramp steeper than about 25.8 degrees can't be walked up.
  Something 40 away is far; 100 is across a big field.
- **Ids**: every piece has its own id, a whole number from 1 (all kinds share the numbers). Events name pieces by
  id. Give each new piece the next free number.
- **In the pictures**: `view top` has +x to the right and +z down the picture; the gizmo in the top right corner
  shows the axes (x red, y green, z blue).

## The file

The first line is `neo-rs level 1`. Empty lines and lines starting with `#` are passed over. Words with spaces
go in double quotes; inside them `\"` is a quote, `\n` a new line in a text box and `\\` a backslash.

### A user's world's settings

- `name "World name"`: shown on the map and in the editor.
- `ground stone|grass|sand|snow|dirt|dark`: the floor's look.
- `sky 1|2|3`: one of the game's three sky domes. `sky PACK`: disc world PACK's sky as it draws it: its area's dome
  and the colour its haze lays over the sky (`--level-catalog sky`; a world with no haze of its own gives only its
  dome). The world's own `haze` still hazes the ground and the models.
- `sun YAW PITCH [colour R G B] [strength S]`: the world's sun, shining the way a camera turned YAW PITCH looks (yaw
  about the up axis, 0 toward +z, 90 toward +x; pitch 0 to 90 down from level, 90 straight down). Colour 0 to 255
  (255 255 255 left out), strength 0 to 2 (0.25, the game's own sun's, left out). It lights the characters (as the
  game's main directional light) and the ground, the scenery and the models at their corners (this build's own: the
  game lights none of them), and it is the way the shadows fall. With a sun and no `ambient` the ambient is 64 64 64.
- `ambient R G B`: the light every side takes, the characters' and the ground's (128 128 128 leaves the ground's
  colours as made; less darkens it: 40 40 60 for night). Without `sun` and `ambient` the ground is as made and the
  characters are lit as the game lights them (or by `light PACK`).
- `music KEY`: one of the disc's music records (`--level-catalog music`). Its area sounds come with it: the sound
  bank the points' looping sounds take their cues from. Music zones and the `music` action change the music while
  the hero is in the world (below).
- `light PACK`: the characters are lit as in disc world PACK (`--level-catalog light`).
- `haze PACK`, or `haze R G B STRENGTH [depth D] [tint R G B STRENGTH]`: the world's haze, as disc world PACK has it
  (`--level-catalog haze`) or your own (see the `haze` action).
- `start at X Y Z turn YAW 0 0`: where the hero arrives.
- `base PACK`: the world is built on disc world PACK's land instead of a flat floor: its ground, buildings, scenery,
  floors and walls, the ways its characters walk, its plants, lights, sky, haze, save points and breakables.
  None of its characters, scripts, items or doors come with it (`--level-import` writes its characters, items and
  doors into the file as pieces), and the worlds next to it aren't joined on, so put invisible walls across its ways
  out. Its chests do come with it (as the game's, opened once in the saved game). On a land, `ground`, `sky 1|2|3`, `light` and `haze` are the land's own (the lines are kept but do nothing);
  `music`, `sky PACK`, `sun` and `ambient` still choose the music, the sky and the light. Hills and ground paint are made only on a flat floor (`--level-check` warns);
  cuts cut the land's floors and walls; places aren't held to the floor's 600 each way.
- `interior` (part 104): the world is an inside (a house's, an inn's). A door of another world into it takes the
  hero in as the game's doors take him into its interiors, its doors out bring him back out at the door he came in
  by, and the camera there is the game's interior camera (Houses you can enter, above).
- `join WORLD north|south|east|west` (part 104): the user's world beyond one of this flat world's edges (600 from
  its middle; north is -z, east +x). Walking past that edge takes the hero into it with no fade, his walk and camera
  carried on. Give that world the join back on its opposite edge (`--level-check` warns when it hasn't one). Not on a
  world with `base` or an `interior` (errors).
- `base PACK script` (part 102): the same, keeping world PACK's own level script too: an editable copy of a world
  of the game, whose characters, talk, doors, story events and flags run as in the game beside your pieces (see
  "An editable copy of a game world" above; `--level-copy PACK` writes one).
- `script trigger N off` and `script character REGION RECORD off` (only with `base PACK script`): the land's
  trigger N doesn't run, and the land's character REGION RECORD isn't brought in (`--level-script-info WORLD` lists
  both).

### A disc world's own things

- `object N at ... turn ... size ...` moves object N of the disc world; `object N hide` hides it.
- `scenery TREE LEAF PIECE at ...` or `... hide` moves or hides a piece of the world's scenery (the editor finds
  these numbers; you rarely write them by hand).

### Pieces

- `add ID model PACK OBJECT at ... turn ... size ... [solid box|off]`: a copy of a model from a disc world. One the
  catalogue marks `solid` has its own walls and floors (the hero walks into it and stands on it) while it keeps its
  own size (leave `size` out); the others are looks only, so put a `solid` box where something should stop the hero.
  `solid box` stops the hero at an invisible box round what it draws instead (at any size and turn: he walks into its
  sides and stands on its top); `solid off` takes a solid model's own walls and floors away, so he walks through it.
  Left out, it is `solid own` (as before the word: its own walls and floors, if it has any). Before `walks`, `emerge`
  and `hide`.
- `add ID scenery PACK TREE LEAF PIECE at ... turn ... size ...`: a copy of one piece of a disc world's scenery (a
  tree, a bush, a bed of flowers, a stretch of cliff or wall), its look only. `neopets-app --level-scenery PACK
  [X Z RADIUS]` lists the world's pieces with these numbers, their sizes, where they stand and their textures (copies
  of one tree share a texture); `--level-scenery PACK X Z RADIUS parts` also says how each piece's part is drawn, and
  `--level-scenery PACK points TREE LEAF PIECE` prints each corner of one piece; `--level-scenery PACK instances`
  lists the meshes the world draws many times (only the first copy has pieces of its own: copy that one). A
  world's foliage (grass, bushes, the Farm Road's pines) is not scenery and is not listed. `at` puts the middle of the piece's
  bottom. Put a `solid` where it should stop the hero, or end the line with `solid box` (a box round what it draws,
  as for a model). `--level-scenery PACK kits` lists the pieces read as kit pieces (below) with what their surfaces
  are made of (`kits all`: every piece).
- **Building kits** (part 56): `--level-catalog kit [PACK] [KIND]` lists each disc world's walls, floors, roofs,
  fences, stairs and rocks as `kit PACK KIND scenery TREE LEAF PIECE about W x H x D, N there (AREA)` (or `kit PACK KIND
  model OBJECT ...`), the most used of each kind first, at most 12 a kind. The disc names none of its pieces, so they
  are found by their shapes (this build's own grouping, not the game's, and it errs: a banner or a drape can be a
  wall, a bush's leaves a roof): a wall stands at least 2.5 high and is thin, its faces upright and filling its box
  seen from the front (an arch, a frame or a beam doesn't); a fence is thin and from 0.6 to 2.5 high; a floor lies
  flat and thin and covers its box seen from above; a roof slopes in a few planes over its whole box, with little
  upright; stairs have three or more treads, each a step up and on from the one below; a rock (a boulder) is a lump
  0.6 to 30 across, about as deep as wide, at most 1.25 times as high, sloping every way on a wide foot, with an
  opaque greyish picture (rocks don't snap). Put one in as `add ID scenery
  PACK TREE LEAF PIECE at ... turn ... solid box` (a kit model: `add ID model PACK OBJECT ... solid box`, or leave
  `solid` out when the catalogue marks the model `solid`): it is then solid by its box. W x H x D is its box: `at` is
  the middle of its bottom, W along its own x and D along its own z, so two walls W wide stand W apart side by side,
  a wall turned 90 runs along z, and a roof goes at the walls' height (`size` stretches it: a roof's box times its
  size should cover the walls). Put a floor on the ground, not sunk into it (some are trays drawn at their box's
  bottom; the hero steps up onto its box). Leave a gap of 3 or more between two walls for a door. `--level-check`
  warns when a kit piece stops nothing. Market Town (684) has plain walls, floors and tiled roofs.
- `add ID scenery PACK near X Z RADIUS [walls W D YAW] at ... turn ... size ...`: a copy of every piece of that world's scenery within
  RADIUS (0.5 to 60) of the point X Z and no wider than twice RADIUS: a whole tree (its trunk, branches and every leaf
  layer), a rock with its moss. `at` puts the bottom of the lowest piece. A piece that fades at its edges (a leaf
  fringe, the soft shadow under a canopy) is blended as in its own world. `walls W D YAW`: the footprint of the
  building it copies (width, depth and turn, round X Z in that world): where a street's walls are one long piece from
  house to house (Meridell Village's), the upright parts of it standing on the footprint come too, so the copy has its
  walls. A dressing writes it (`--level-dress`, from the style's measured buildings).
- `add ID character REGION RECORD at ... turn ... [walks PATH] [emerge D] [own [stay [R]]] [hide]`: a character from the disc with
  the game's own behaviour: townsfolk stand and talk, enemies fight. `walks PATH` walks it along path PATH. `emerge D`
  (an enemy, not with `walks`): it waits hidden under the ground and comes up the game's way as the hero comes
  within D (1 to 50); one with no hiding animations stands instead (`anims ID` in a test script lists them: 9 and
  10, or 128 to 131 and 133 to 136). `own`: it acts as the game placed it in its own world, keeping its record's own
  behaviour (a guard's round, a villager's wander on the land's walking ways), talk, alarm and drop; without it, it
  stands where it is put. `--level-import` writes `own` for the characters it brings. `own stay` (not with
  `walks`): its own talk, looks, alarm and drop, but it stands where it is put (greeting the hero and turning back
  to its way, as the game's standing townsfolk do), so a quest giver doesn't wander off; `own stay R` (1 to 100): it
  goes its own ways within R of its place and walks back when it strays further. An enemy keeps its own ways.
  Its own talk is the land's talk routine for it, so it talks on a world with `base PACK` (Square beside it) where
  the land's script has one (Meridell Village's townsfolk have none in this build; Bogshot Village's do).
- Wild petpets (part 54): `add ID character PACKAGE 0` with PACKAGE 534, 535, 537, 540 or 541 puts a wild petpet of
  kind 0, 1, 3, 6 or 7 (the catalogue's `Wild petpet, kind K`; a disc world's own wild petpets, such as record 4 of
  1066, work the same). It roams as the game's do, and the hero takes it as in the game: with a petpet food in his
  items (ids 145 to 157 but 145, 148, 151 and 154: `give 150 1`), Square in front of it ("Feed petpet") drops one;
  it walks to the food, eats it and joins him as his petpet (`petpet` events run). While a petpet of its kind is
  his, it isn't put out; once that one is gone (its time ran out, another joined), it is back where it ate, and can
  be fed again. Leaving the world and coming back puts it back at its place. A Mortog (for a `shrine`): `add ID
  character 539 0` (the catalogue's `Mortog`).
- `add ID item ITEM at ...`: an item lying on the ground; the hero picks it up, and once picked up it stays gone in
  the saved game (a new game has it back; a find game's things come back each time the game starts). Some items look
  the same in every world (potions, weapons, money, food, most neggs and motes); a story item's model is its own
  world's, and in the user's worlds it is drawn with that world's model: `--level-catalog item` says which (`shown
  in every world`, `world PACK's model`, or `no model`, which `--level-check` warns of). `give`, `take` and tests
  use any item. The game's placing rules hold, as in its own worlds: the stat-up items (the Four-Leaf and
  Twelve-Leaf Clovers 19 and 20, the Red, Golden and Starry Neggs 174, 151 and 154) are gained once in each world
  (one found or bought here isn't put out here again), equipment no better than what the hero has isn't put out,
  nor an item he holds as many of as he may (its carry limit). A Treasure Map (175) that a `dig` names as its `map`
  gives that dig's map when picked up, not an item.
  For sale: `price P [stock N]` after the place (before `hide`): it stays on its spot and the hero buys it as in the
  game's shops (facing it within 4: "Buy" with its name, the price and his NeoPoints; Square buys). P is 0 to 10000,
  or `price never` (the game's "Exorbitant!", never bought). The game's rules hold: not enough NeoPoints ("I need
  another ...!"), the item's carry limit, and equipment, stat-up Neggs, clovers and treasure maps are taken from the
  counter while everything else stays to be bought again. `stock N` (1 to 99): after N are bought in the saved game
  it is gone. Example: `add 3 item 50 at 2 1 0 price 30 stock 5`.
- `shop ID [times F] [keeper ID] [off] at X Y Z turn YAW 0 0 size W H D`: a shop: the items for sale standing in the
  box (8 by 4 by 8 when `size` is left out) are its stock. `times F` (0.1 to 10) multiplies their prices, as the
  game's own price rise does (the price times F, at most 32767). `keeper ID`: an added character; while it is
  defeated or hidden, nothing in the shop can be bought. `off`: shut (no Buy prompt) until a `shop ID` action.
- `hazard ID [cylinder] [hurt N] [knock K] [status NAME [SECONDS]] [kill [POINT] | deadly hot|water|plain [POINT] | drop POINT] [wait S | once] [cycle ON OFF [START]] [swing DEGREES SECONDS] [model ID] [off] at X Y Z turn YAW 0 0 size W H D`:
  something that hurts the hero while his feet are in its box (4 by 3 by 4 when `size` is left out; `cylinder`: the
  upright oval in it). Each time it works it does, in order: `hurt N` (takes N HP, 1 to 9999, with the game's hit
  sound and flinch, never through a block; at 0 HP he dies), `knock K` (the hit pushes him away from its middle, 0
  to 10; only with `hurt`), `status NAME [SECONDS]` (one of the hero's statuses: `stun`, `curse`, `poison`,
  `slow`, `strength`, `speed`, `fire`, `nocurse`, `nopoison`, `noslow`, `regen`, `magic`, for SECONDS, 1 to 3600,
  or the game's own length when left out; 0 ends it; the hero's immunities hold), and then at most one of: `kill`
  (the game's death: game over, or the other hero takes over), `kill POINT` (he falls down, and a second later stands
  on point POINT, his health as it was), `drop POINT` (put on point POINT, at its height, falling from there) or
  `deadly hot|water|plain [POINT]` (the game's own deadly ground: lava, deep water or a plain death, with its death
  animation and splash or flames; a second and a half later he comes back on point POINT, or at the checkpoint
  when left out, losing up to 5 HP; `deadly` takes no `hurt`, `knock` or `status`, and doesn't wait). It works
  again every `wait` S seconds while he stays in (0.5 when left out, as the game's own damage zones do; 0: every
  tick; 0 to 600), or with `once` only once each time he comes in. `cycle ON OFF [START]`: it works ON seconds of
  every ON + OFF (0.05 to 600), from START seconds after he comes into the world (a vent that puffs). `swing
  DEGREES SECONDS`: it swings like a pendulum from the middle of its top about its own x axis, DEGREES each way (0
  to 180), there and back in SECONDS (0.1 to 60): an axe or a log on ropes. `model ID`: an added model it carries
  with its swing, shown only while it works. `off`: it does nothing until a `hazard ID` action. Examples: `hazard 5
  hurt 2 at 0 0 10 size 6 1 6` (spikes), `hazard 6 status poison 10 wait 2 cylinder at 8 0 0 size 6 2 6` (a poison
  cloud), `hazard 7 deadly hot 1 at 0 -1 30 size 20 1.5 10` (lava, back on point 1).
- `solid ID box|ramp|cylinder|steps at ... turn ... size W H D [invisible]`: something to stand on and walk into. A
  ramp rises along its depth (z). A `cylinder` stands on its oval (W by D) and is H high; pitch it 90 for a log
  lying on its side. `steps` rise along their depth as a ramp does (one step to about every 0.4 of height) and are
  walked as a ramp, as the game's own stairs are: steeper than 25.8 degrees the hero can't walk up them, so give
  them a depth of at least twice their height. The hero walks onto a solid whose top is less than 0.55 over his
  feet, so a ramp or steps can lead onto a box as high as their top. `invisible`: an invisible wall.
- The walking mesh (a user's flat world): townsfolk and enemies find their way by a navigation mesh, as in the
  game's own worlds. In a flat world this build makes it from your pieces (not from the disc) whenever they change:
  the floor, hills and sculpted ground they walk up and down (up to about 30 degrees: on steeper ground they would
  slide back, though the hero walks up to 35), the tops of solids and rocks (reached by ramps, steps or a rise under
  0.55), less a unit or two round each wall, about a unit back from each drop, steep slope and deep water, and
  anywhere with less than 3.5 of headroom. So they walk round walls and up your ramps; leave ways at least 5 wide, or
  they may not fit through. A box top with no way up is a mesh of its own: a character put on it stays there. A world
  built on a disc world's land (`base`) walks that land's own meshes (your solids there aren't in them); they are
  its walkers' ways (roads and paths), not all of its floor, and none goes into its rivers. Added models' own walls
  and floors aren't in the mesh either. `--level-check` warns of a walk or a walking path with no way to its point,
  and of a spawner whose box no mesh reaches (for a `base` world, against the land's meshes read from the disc); the
  scripts' `nav` commands show the meshes.
- `point ID at ... turn YAW 0 0 [sound CUE [bank B] radius R [inner R0] [volume V]]`: an entry point (doors and `go` arrive
  at it). With `sound` it is also a looping sound, played as the game plays its placed sounds: heard within R (full
  within R0), at V times the usual volume. The cue is from the sound bank the world's `music` brings:
  `--level-catalog ambience` lists each disc world's looping sounds with the music to use (`with music KEY`). With
  `bank B` the cue is from sound bank B instead (347 to 490, `--level-catalog bank` lists them; a torch from one
  world's area bank, a creek from another's), held while the world is up. An event's `sound CUE POINT stop`
  silences it, `sound CUE POINT loop` brings it back.
- `path ID LOOK width W [loop] at ... points X Y Z X Y Z ...`: a walking path through 2 to 64 points (in the
  path's own frame: `at` moves them all). Looks: `dirt`, `gravel`, `sand`, `stone`, `cobbles`, `planks`, `grass`,
  `snow`. Width 0.25 to 40. `loop` joins its ends.
- `savepoint ID at ...`: the game's save point.
- `door ID go PACK POINT [exit] [touch] at ... turn ... size 3 4 1`: standing in it shows "Enter" (or "Exit");
  Square takes the hero to point POINT of world PACK (0 is that world's start). `door ID warp PACK ENTRY ...` goes to
  an entry record of a disc world instead. Another world of the disc loads as the game's own doors load one: the
  screen goes black, the game's loading spinner turns while it loads, and the new world fades in. To one of the
  user's worlds the screen fades to black, stays dark a moment and the new world fades in. `touch` makes it an area
  exit: the trip starts as the hero walks into it, with no prompt and no Square (as the game's doors that have no
  prompt). One he arrives standing in doesn't send him back until he has stepped out of it, so a point inside the
  way back is safe; still, put the arrival point a few steps in front of the way back. Into one of the user's
  interiors (`interior`), and out of one, it goes as the game's interior doors go (part 104: Houses you can enter).
  A door to one of the user's worlds must go to a point that world has: to join two new worlds both ways with
  operations (`--level-op`, `world_change`), add each world's arrival point first, then the doors.
- `door ID land N [exit] [touch] at ... turn ... size W H 1` (part 59; a world with `base PACK` only): the land's own
  door N (`--level-catalog door PACK` lists them with their places, prompts and where they go): the hero takes it as
  the game takes him through that door of the land, by the game's own rule and the story's flags. Its prompt is the
  game's for that door (walk-in, Enter or Exit). Into an interior (a house, the inn): the interior loads as the
  game's do, and leaving it brings him back out at this door, in your world. A door the game opens only at some
  point of the story (most of Meridell Village's open with flag 136) does nothing before then; a door to another
  outdoor world of the disc (the dark village, the sewers) leaves your world for the disc's, and the way back from
  there is the disc's own. `--level-import` writes these for you.
- `mapicon ID main|side|treasure "LABEL" at X Y Z`: an icon on this world's map page (the world needs a map picture:
  `mapshot` in a script, or the editor's Create menu, Map picture of this world), in the art of the game's main-quest, side-quest or
  treasure icons, at X and Z (its height and turn are unused). The map page's cursor goes from icon to icon (Up or
  Right the next, Down or Left the one before, in id order) and shows the label of the one it is on.
- `chest ID PACK GROUP [item ITEM COUNT | money N] [key ITEM] [camera own|off|CAMERA [CAMERA2]] at ... turn ...`: a
  chest that looks like chest GROUP of disc world PACK (`--level-catalog chest`) and gives what you say. Its turn is
  the way the hero faces to open it.
  - `key ITEM` locks it, as the game locks its chests: Square opens it only when the hero carries the item, and
    takes all of it. Without the key, Square sets off the chest's `locked` events (with none, a short note names
    the key). Give the key somewhere: a `give`, another chest, a breakable or an added item.
  - A chest the catalogue lists as `sealed, opened by element E` is one of the game's element-sealed chests. It
    keeps its seal: the hero must hit the seal with his blade while carrying the Mote of that element (Nova opens
    any). Square doesn't open it. The wrong Mote makes Tor bounce off, as in the game.
  - Its view while it opens: `camera own` (or nothing) cuts to the disc chest's own camera shots, as the game
    does, moved and turned with the chest (some chests have none; check the picture: a wall of your level can
    stand in the way). `camera off`: the view stays behind the hero. `camera CAMERA [CAMERA2]`: your `camera`
    pieces, the first as it opens and the second (if given) as the reward lands, before the view comes back.
- `dig ID PACK GROUP [item ITEM COUNT | money N] [map ITEM] at ... turn ...`: buried treasure: a dig site that looks
  like dig site GROUP of disc world PACK (`--level-catalog dig`) and is dug up as the game's are, once in the saved
  game. Its turn is the way the hero faces to dig; its place is on the ground, where the disc site's ground is (the
  game's sites lie buried: until the dig nothing of them shows above the ground). Until its map is held nothing
  happens there; once the map is held its marker (the game's sparkle) shows, and the hero walking into it digs: he
  is put in front of it and held, the site's camera shots, the shake, the site's clips (Crossroads' chest comes up
  out of the ground and opens) and the game's effects play, and then what you say it gives (`item ITEM COUNT` or
  `money N`, the coins 0.4 s apart) drops toward him and the view comes back. Afterwards it shows its dug look, has
  no marker and is never dug again. Its map: `map ITEM` names an
  added item (a Treasure Map, `add ITEM item 175 at ...`) whose pickup gives it, or an event's `map ID` action gives
  it (from any of your worlds: `map WORLD ID`). The map isn't used up. Its `dug ID` events run when the dig is over,
  and `dig ID new|held|dug` tests where it stands. Example: `add 4 item 175 at 3 0 -6` and `dig 5 880 0 item 55 2
  map 4 at 20 0 15 turn 90 0 0`.
- `breakable ID PACK INDEX [item ITEM COUNT | money N] [once] [after ID2] [element E] at ... turn ...`: one of the
  disc's breakables (`--level-catalog breakable`), broken by the game's rules; `once`: it stays broken.
  - `element fire|leaf|light|water|wind|shadow` makes it an element gate, as the game's sealed chests' seals are:
    only an attack with a Mote of that element breaks it (Tor's swing or power with that Mote in his weapon word,
    Roberta's shot with hers, a Mote power of that kind). With another, Tor's sword bounces off it, and Roberta's
    shot and the other Mote powers do nothing. `element any`: every attack breaks it. Left out: the disc
    breakable's own (nearly all are `any`). The elements' Motes: fire 160 and 161, leaf 164 and 165, light 170 and
    171, water 162 and 163, wind 166 and 167, shadow 168 and 169 (the Nova Motes, 172 and 173, are `nova`).
  - `after ID2` makes it the next stage of a chain, as the game's switch groups chain theirs: it isn't there (not
    drawn, not hit) until breakable ID2 breaks, then it shows at once and can be broken 0.4 s later. A breakable
    that another comes after breaks without its sound or push (the game's chain hook). Put the stages in one
    spot (a big pot, then a smaller one) or apart; chain as many as you like, and end a chain with a `broken`
    event to open something. A stage whose breakable before it is `once` and broken stays there.
- `hill ID round|flat|dip|pit at X 0 Z turn YAW 0 0 size WIDTH HEIGHT DEPTH`: raises or lowers a user's world's
  floor (hills add up where they meet, and with the terrain). Not in a disc world.
- `terrain CELL`: a user's flat world's sculpted ground, its points CELL units apart (1, 2, 4 or 8) over the whole
  floor. Its heights are in a file beside the level's (`PACK.land`), made in the editor (the Inspector's Terrain
  section, or the test script commands `sculpt ...`); with no land file the ground is flat. Hills, rocks, water,
  paint and the things put on the floor stand on it. The hero walks up ground up to about 35 degrees (where the
  game still lets him jump) and is held at the foot of anything steeper, going along it instead. Not in a disc
  world or one built on a disc world's land.
- `layer N LOOK [repeat S]` (after the `terrain` line; N from 1 to 8): a look painted on the terrain, over the
  floor's own look and the layers with lower numbers. LOOK is one of the floor's looks (stone, grass, sand, snow,
  dirt, dark) or `texture PACK G`: texture G of disc world PACK's ground (`--level-catalog texture [PACK]` lists them:
  `texture PACK G WxH, about A square units of ground, one copy every S units`; `--level-check` warns about one it
  doesn't list). One copy of its picture covers S units across (0.25 to 256; 16 for a look and 8 for a texture
  when left out; the catalogue's S is how its own world lays it). Where each layer lies, and how much (0 to 1, so
  its edges are soft), is in the land file beside the level's: paint it with the editor's texture brush (L, the
  Inspector's Textures section, the Project panel's Ground textures folder, or the test script commands `texture
  ...`). A layer with nothing painted shows nowhere.
- `plants ID world PACK key KEY [shade R G B A] [fill N [apart D]] at X Y Z turn YAW 0 0 size W H D [spots X Y Z YAW SCALE ...]`:
  a disc world's own foliage (grass, flowers, bushes, trees, reeds and beds), in any world. A world has the models of
  its own plants only: `--level-catalog foliage [PACK]` lists the keys each world has (`foliage PACK KEY NAME`, with
  how many plants of each it has), and `--level-check` says when a world doesn't have the key. They act as the
  game's own: a bush is cut with a blow and drops what the game's bushes drop, reeds bend as the hero goes through
  and are cut too, the trees of key 4 have trunks that stop him, grass sways. `spots` (in fives) are the plants:
  X Y Z from the piece's `at`, turned with its yaw; YAW in degrees, added to the piece's; SCALE more than 0. `fill N`
  spreads N more (at most 2000) over its box, D or more apart (2 when left out), the same ones each time the level
  loads. In play each plant stands on the highest ground at or below 8 above its spot (with no ground there, it
  isn't there). `shade` is the colour far plants and grass take (64 64 64 128 when left out). The editor's plant
  brush (B, or the Project panel's Plants folder) writes the spots: paint them rather than write them, at most 5000
  in a piece. The game's clover beds (keys 27 and 35, the Four-Leaf and Twelve-Leaf Clover beds) hide a clover: while
  the hero walks through one, a roll of 2 in 101 each tick finds the clover at his feet (one find a bed each time the
  world loads, and none once that clover was gained in this world); the Negg bushes (keys 36, 38 and 39) drop their
  Negg when cut, as the game's do. A clover bed or Negg bush whose item was gained in this world isn't there the next
  time the world loads. The coin bushes (key 33) drop coins.
- `effect ID EFFECT [scale S] [once] [off] at X Y Z turn YAW PITCH ROLL`: one of the disc's effects (fire, smoke,
  sparkles, splashes, glows), in any world: `--level-catalog effect` lists them (`effect EFFECT (N emitters ...; the
  worlds that place it)`) and the editor's Project panel has an Effects folder with a picture of each. It plays as
  the game plays the effects its worlds place: its emitters turned with the piece (most send their particles up
  its up), the near or far ones by the camera's distance, and none when the camera is far or looking away (each
  effect's own distances). Running, it starts again each time its emitters run out; `once` plays it through once
  when the hero comes into the world and at each `effect ID start` instead. `scale S` (0.1 to 10; 1 when left out)
  sizes its sprites and how far its particles go (the disc's own placed effects use 0.15 to 8). `off`: it starts
  off.
- `mover ID slide X Y Z SECONDS | turn DEGREES SECONDS | swing DEGREES SECONDS [loop|once] [pause P] [smooth] things ID ID ... [off] at X Y Z turn YAW PITCH ROLL`:
  a mover (this build's own) carries its `things` (added models and scenery copies, solids and effects) from where
  their own lines put them, along one motion of its own frame (its turn): `slide` takes them X Y Z along its own x,
  y and z in SECONDS (0.1 to 600; a lift: `slide 0 6 0 3`); `turn` turns them DEGREES about its own up axis through
  its `at` (a turntable: put it at the platform's middle); `swing` swings them like a pendulum about its own x axis
  through its `at`, DEGREES each way (up to 180), there and back in SECONDS (put it where the rope would hang from,
  above what swings). It goes back and forth, waiting `pause` P seconds at each end (0 when left out); `loop`: from
  its end it starts again at its start (a turn keeps turning round: `turn 360 8 loop`); `once`: it goes to its end
  and stays there (a door: `slide 0 4 0 1 once off`, opened by `mover ID start` and shut by `mover ID back`).
  `smooth` eases it in and out each way. A swing takes no `loop`, `once`, `pause` or `smooth`. `off`: it stands still
  until a `mover ID start`. The hero standing on something it carries goes with it, sideways and round too; a solid
  or a model's walls push him as they come. Its size is unused. A thing it carries isn't moved by `move` (the mover
  puts it back on its way each tick).
- Puzzles (this build's own pieces; `size` is each one's box, its kind's own when left out). Each sets off
  `switched` events as it changes, and the `switch`, `gate` and `facing` tests read it:
  - `block ID [model ID] [room W D] at X Y Z size S H S`: one of the game's push blocks, S on a side and H high (2
    and 2 when left out; at most 20). The hero walks up to one of its sides, Square takes hold, and the stick
    pushes or pulls it half its size a time, as the game's blocks go (one stops another; they stay at their height
    and never fall, so keep them on flat floor). Its sides face the world's x and z (its turn is left out). `room W
    D`: a push or pull that would take it out of the box W wide (along x) and D deep (along z) round where its line
    puts it is refused, as the game's floor patches keep its blocks (left out: it goes anywhere). The hero stands on
    it. `model ID`: added model ID goes with it instead of its plain crate (put the model where the block is).
  - `plate ID [model ID] [on ID] [hero|blocks] [stays] at X Y Z turn YAW 0 0 size W H D`: a pressure plate (2 by 0.2
    by 2): on when the hero steps on it (his feet within about 1.2 of it) or a block stands on it (its middle within
    0.6 of its size of it), off when they leave it; `hero`: only the hero presses it, `blocks`: only blocks; `stays`:
    on for good once pressed. It is walked over, not stood on. `model ID` is shown while it is off and `on ID` while
    it is on (left out: a plain plate that sinks and turns gold).
  - `hitswitch ID [model ID] [on ID] [stays] at X Y Z turn YAW 0 0 size W H D`: a switch the hero's blow flips (a
    swing, a shot or a Mote power meeting its box, 0.8 by 1.8 by 0.8, or within 1 of its sides): on, then off at the
    next blow (`stays`: it stays on). One swing flips it once, and nothing flips it again within 0.4 seconds. It is
    solid. Its looks are a plate's (plain: a post whose knob is red, and green while it is on).
  - `statue ID [model ID] [start DEGREES] [step DEGREES] at X Y Z turn YAW 0 0 size W H D`: a statue Square turns, as
    the game's turning statues turn: beside it the Square prompt shows; a press holds the hero, turns it `step`
    degrees about its up (45 when left out; below 0 the other way) over half a second, easing to a stop, and lets
    him go half a second later. It starts turned `start` degrees from its line's facing (0 when left out), and it is
    on while it faces as its line puts it (its turns from `start` come to whole turns: `start 270` is on after two
    presses, and off again at the third). It is solid (1.4 by 3 by 1.4); `model ID` turns with it (plain: a block
    with a nose on its front, which faces its own +z).
  - `gate ID [model ID] [slide X Y Z | swing DEGREES] [seconds S] [open] [by ID ID ...] at X Y Z turn YAW 0 0 size W H D`:
    a solid gate (4 by 4 by 0.5): it opens by sinking its own height into the floor, by sliding X Y Z along its
    own axes (`slide 0 4 0`: up), or by swinging DEGREES about its left edge (its own -x side; `swing 90`), over
    `seconds S` (1.5 when left out; 0.1 to 600), easing in and out; shutting goes back. `open`: it starts open. `by`:
    the plates, hit switches and statues that open it once they are all on, and shut it when one goes off. A `gate`
    action opens or shuts it too. `model ID` goes with it (left out: plain bars). The hero standing on it rides it.
  - `reaction ID idle ID react ID [speed S] at X Y Z size W H D`: a reaction object, as the game's: added model
    `idle` is shown, its clip looped; a blow on the reaction's box (2 by 2 by 2, or within 1 of its sides), or a
    `react` action, hides it, shows model `react` and plays its clip once through (at S times its pace, 1 when left
    out), then hides it, puts its clip back at its start, and shows `idle` looping again. A blow while it reacts does nothing. Give it two
    added disc models with clips (`--level-catalog model` says `clip S`), at the same place.
- Minigames: each ends won or lost (the `won ID` and `lost ID` triggers) with a score (the `score ID` test); `off`
  on any: it starts only by a `game ID start` action.
  - `wheel ID [copy 1023|758|1358] [model ID] [off] at X Y Z turn YAW 0 0 size W H D`: the game's own prize wheel:
    `copy` 1023 (left out), 758 or 1358 of the three, with that copy's fee (15, 25, 100 NP), lines (of its world),
    pay-outs and rules. Standing in its box (6 4 6 when left out) shows the game's Square prompt. Square: too few
    NeoPoints shows the copy's too-poor line; else the hero is held, the start prompt asks, yes takes the fee, the
    cells flash and five are lit, and the wheel spins: Square stops it (from about a second and a half in). A lit
    cell wins and goes dark; then go on (spin again) or cash out (the copy's pay-out for 1 to 4 wins, as coins); the
    fifth win pays the most; a dark cell loses all. `model ID` names an added model it turns about its depth axis and
    lights (add the 1023 wheel: `add ID model 1023 0`, its lit face toward its +z, so `turn 180 0 0` faces a hero
    coming from -z). Score: the wins of its last game (won: cashed out or five
    wins; lost: the wins before the loss). The copy's win and loss sounds play only in the copy's own world.
  - `trial ID [limit S] [down] [finish POINT] [off] at X Y Z turn YAW 0 0 size W H D`: a time trial: walking through
    its gate (6 4 2 when left out) starts the game's HUD clock counting up from 0 (to S seconds, 600 when left out;
    `down`: down from S). Walking through the `finish` gate (a gate of the same size on point POINT, turned as the
    point; left out, this gate again once he has left it) stops the clock, shows the time held, and the trial is
    won, its score the whole seconds taken. The clock reaching its end loses it (score S). It starts again each time
    he walks through its gate.
  - `find ID things ID ID ... [spots POINT POINT ...] [limit S] [off] at X Y Z size W H D`: a find game (this build's
    own): walking into its box (10 4 10 when left out) starts it once a visit: its `things` (added items and
    characters) are shown, each put at its own random point of `spots` if there are any. Picking up an item or
    talking to a character (Square beside it) finds it. With `limit S` the HUD clock counts down from S, blinking red
    under 10 seconds. All found: won (the clock hidden). The clock at 0: lost, and the ones not found go. Score: how
    many were found. Give the things `hide` to keep them out of sight until it starts.
  - `targets ID things ID ID ... [hits N] [limit S] [off] at X Y Z size W H D`: targets (this build's own): walking
    into its box starts it once a visit: its things (added models, or any added things) stand, and each falls (is
    hidden) after `hits` N (1 when left out) of the hero's blows, shots or Mote powers meet a 2 by 3 by 2 box standing on
    it. `limit S`: the clock counts down. All down: won; the clock at 0: lost. Score: how many are down.
  - `delivery ID ITEM [count N] [from ID] to ID [off]`: a delivery (this build's own): talking to character `from`
    (or a `game ID start`) gives the hero N (1) of item ITEM; talking to character `to` while he carries any takes
    every one, and the delivery is done for good in the saved game (won, score 2; under way 1; not started 0).
  - `shrine ID [need N] [hold MIN MAX] [off] at X Y Z size W H W` (part 54): the Petpet shrine's Mortog yard, as the
    game's (Altador's, before the Petpet shrine's door): the world's Mortogs (`add ID character 539 0`) wander, flee
    the hero within about 5, and one that flees into its zone (a level disc on `at`, as wide as W: 10.4, the game's,
    when left out) holds there for a time drawn from MIN to MAX seconds (25 30), then walks out. Each rise of the count
    holding, on the first, third, fifth ... rise only, adds 5 seconds to both. When N hold at once (`need`, 4, the
    game's) it is won and they hold for good. Score: how many hold now. It starts as the world does (`off`: by `game
    ID start`); a world has one zone, as the game's, so a second shrine started takes it. So chase them in one by one,
    and fast: the first one's hold is the time the rest have to come in.
- Climbing: pieces the hero climbs by the game's own climbing (the records a disc world gives it), in any world. A
  box's place is a solid box's (`at` the middle of its bottom, `size` width, height, depth); its front is its own +z,
  so `turn 180 0 0` faces a hero coming from -z. `solid`: its box is also met and stood on as a solid box's.
  `model ID`: an added model (or scenery) is its look; left out, it is drawn plain (this build's own looks).
  - `ladder ID [solid] [model ID] at X Y Z turn YAW 0 0 size W H D`: a ladder (1.6 wide, 6 high and 0.5 deep when left
    out). Walking or jumping into its front takes hold of it (from the ground up to 4.75 under its top: make it
    4.75 high or more); up and down climb it rung by rung (every 1.25 from 0.45), at the top he climbs off forward
    onto what is behind it, Cross jumps off. He climbs 0.8 in from its side at its own -x, so 1.6 wide puts him in
    its middle. Lean it on a `solid` with its top about 1.2 above the solid's: the climb off ends a little under
    the ladder's top and he drops onto the floor (a ladder level with the floor sinks him into it until he stands).
  - `climbwall ID [ceiling] [solid] [model ID] at X Y Z turn YAW 0 0 size W H D`: a climbing wall (6 8 2): walking or
    jumping into its front (1 or more in from its sides) takes hold of it; the stick climbs any way, at the top he
    hangs from its edge and climbs over onto its top (make it `solid` to stand there). Walls side by side, or one on
    another, in the same plane are climbed from one to the next, and round a corner where their sides meet. With
    `ceiling` (6 1 6): its bottom is hung from instead, jumping under it (4.5 or less below it); the stick moves him
    along it hand over hand, and Square lets go within 2 seconds of a move or the catch (later, the ceiling takes
    him again at once: the game's grab cooldown, an open question).
  - `ledge ID [solid] [model ID] at X Y Z turn YAW 0 0 size W H D`: the top edge of the box's front (W long, H above
    its bottom; 6 5 2 when left out) is a ledge: jumping at it hangs from it (when it is 4.5 or more above the ground
    under him; lower, he climbs straight up onto it); the stick shimmies him along it, onto a ledge whose start meets
    its end and back, up climbs onto it and Square lets go. Walking slowly off its top drops him into the hang
    (walking faster, he jumps off). Make it `solid` for a block to climb onto.
  - `grabline ID [model ID] at X Y Z turn YAW PITCH 0 size T T L`: a grab line from X Y Z along its own +z for L
    (20 when left out; T its thickness, 0.5): a jump that brings his head near its first half takes hold of it (it
    is 1.5 to 4 above his feet); he slides down it to its end and lets go there, Square lets go sooner, Cross with
    the stick to a side leaps to a line beside it. Tilt it down (a positive pitch) for a zip line.
  - `anchor ID [model ID] at X Y Z`: a Rope Gun target: with the Rope Gun (item 36) and the anchor in sight (within
    110), right stick up aims and R2 fires: the rope reels the hero up to it and he hangs under it until Square lets
    go. Give him the gun (`give 36`, a chest, an item) unless the story has.
- `book ID BOOK at X Y Z [size D H D]`: one of the game's book stations: standing in its upright cylinder (D across,
  H high from X Y Z; 2 3 2 when left out; its turn counts for nothing) the game's "Read Book" prompt shows, and Square
  opens book BOOK (1 to 88, the game's books, `--level-catalog book` lists them) in the game's book reader. The hero's
  petpet standing in it offers the book too, as at the game's own stations.
- `sign ID "WORDS" [on ID] [reach R] at X Y Z turn YAW 0 0 [size S S S]`: a sign with your own words (this build's
  own; at most 200 letters, `\n` a new line). Left alone it is this build's plain board on a post (1.6 wide, 0.9 high,
  on a post 1.2 high; `size` scales it), its words on both faces of the board, in the game's text font, facing along
  its turn. `on ID`: the words go on the board of added model or scenery ID instead (a signpost of the disc: one of
  the game's boards with made-up script on it), as the Readable signs option puts a sign's words on its board; give
  the sign the model's place. Within `reach` R across (3 when left out; 0.5 to 20) of X Y Z, and 3 up or down,
  facing it, the game's "Examine" prompt shows; Square shows the words in the game's text box (`{name}` puts a
  value in, as `text` does).
- `mode ID [camera fixed|above|side|follow [DISTANCE]] [fov FOV] [controls move|aim|none] [hide] [hold] [lives NAME
  [hit]] [score NAME] [prize LEAST PRIZE]... at X Y Z [turn YAW PITCH ROLL]` (part 87; this build's own): a
  minigame's camera and controls, taken over while an event's `mode ID on` has it on. See "Buttons and modes" above;
  `lives` (part 88) in "Score and lives"; `score` and `prize` (part 91) in "Winning and losing".
- `list ID PIECE [PIECE ...] [at X Y Z]` (part 88; this build's own): pieces to pick one of at random; an action or
  test naming the list means its pick. See "Score and lives" above.
- `hill ID cliff|cave|tunnel|steps at X 0 Z turn YAW 0 0 size WIDTH HEIGHT DEPTH`: rock in a user's world's ground,
  standing on the ground under its middle (on the hills there) with sheer sides the hero can't climb. `cliff`: a
  block of ground HEIGHT high with its look on top. `cave`: a cliff with an opening in its front (its -z side) that
  goes most of the way in; `tunnel`: one that goes right through. The opening is about 0.4 of the width (3 at
  least) and the height less a roof of about a quarter: make a cave 6 high or more so the hero (3.5) walks in.
  `steps`: a flight cut into the ground, walked as `steps` solids are. Put steps or a ramp beside a cliff to get up.
- `water ID wade|deep [back POINT] [look PACK] [flow S [D]] at ... size W 1 D`: a sheet of water; `look PACK` gives it
  disc world PACK's water (its picture, tint and flow; `--level-catalog water` lists them), else it is this build's
  own. `flow S [D]`: its picture flows S units a second (0 to 50) along the sheet's forward (+z) turned D degrees
  (toward its +x for a positive D; 0 left out), instead of drifting as the look's own: a river, a stream into a pond.
  The water itself doesn't push the hero. `wade`: walked through (too deep, over 2.3
  deeper than the hero, drowns him). `deep`: deadly water; the hero comes back at point POINT (0: the start) with
  5 health less, or with no `back` the game is over. Put water in a dip or a pit.
- `cut ID [back POINT] [objects] [boxes] at X Y Z turn YAW 0 0 size W H D`: in a world of the disc, the level's
  own floors and walls inside the box are gone (a way through a wall, a hole in a floor); its scenery stays drawn
  (hide those pieces) and placed objects keep theirs. `objects`: the placed objects' own floors and walls inside
  the box go too (the objects stay drawn: hide them if they should go). `boxes`: so do the level's other collision
  shapes whose middle is inside the box (its push boxes, flat walls, spheres and posts). A box that starts just
  above a floor keeps that floor and takes the walls over it. Where nothing at all is under it, its bottom is the
  game's pit: the hero comes back at point POINT (0: the start) with 5 health less, or with no `back` the game is
  over.
- `paint ID stone|grass|sand|snow|dirt|dark [square] [repeat S] [soft E] at X Y Z turn YAW 0 0 size W H D`: paints
  the ground in one of the floor's looks over an oval W by D (`square`: a rectangle) with a ragged edge, lying on
  whatever ground is under it from Y up to H above Y (hills, cliff tops, a disc world's floors). Later ids are drawn
  over earlier ones. A sandy shore round a pond, a dirt clearing, snow on a hilltop. `paint ID texture PACK G ...`
  paints texture G of disc world PACK's ground instead (`--level-catalog texture`), as a terrain `layer` takes it.
  `repeat S`: one copy of its picture covers S units (16 for a look, 8 for a texture when left out). `soft E` (0 to
  1): it fades in from its edge over that share of the way to its middle (0, a cut edge, when left out).
- `camera ID [fov DEGREES] at X Y Z turn YAW PITCH ROLL`: a view for cutscenes (field of view 10 to 120, 50 when
  left out).
- `boss ID FIGHT [near D] [back POINT] [kit] at X Y Z turn YAW 0 0 [hide]`: one of the game's boss fights. FIGHT is
  `juppie1` (the Juppie, Act 1), `gnarfas`, `serpent` (the Plague Serpent), `knight` (the Black Knight), `juppie3`
  (the Juppie, Act 3), `ixi` (the Ixi Chieftain, Act 3), `king` (the Werelupe King), `gelert` (the Gelert
  Assassin), `draik` (the Undead Draik), `sisters` (the Faerie Sisters), `darkest` (the Darkest Faerie's final
  fight), `fyora` (Queen Fyora's chamber: the trap, the Darkest Faerie's duel with Queen Fyora and the switch
  puzzle), `arena1` to `arena5` (the Meridell arena's five rounds: the Rogue, the Ixi Henchman, Sludgy, the Skeleton
  Fighter and the Werelupe Elite) or `cloud` (the Cloud Beast). Only the Cloud Beast is fought in the user's world;
  every other fight is run by its own arena's scripts, so the boss only stands in the user's world and the fight is
  a visit to its arena. The boss stands still at its place (it can't be
  hurt there) until the hero comes within D units (8 when left out; 0: only a `fight` action starts it). Then the
  screen goes dark and the hero is in the boss's own arena of the disc, fighting it as the game does: the arena's
  own scenes, cameras, music, walls and ending. `darkest` is won by its finale, `fyora` by walking out of the hall
  once the switches are solved, an `arena` round when its opponent falls (the arena's own result). Won, he comes
  back (to point POINT, 0 the start; without `back`, where he stood), the boss is gone for good in this saved game,
  and the `defeat ID` (and `won ID`) events run. With `kit` he fights with the game's own things for that point of
  the story and comes back as he went; without it he takes his own things (bring a sword: `give`) and keeps what is
  left. Lost (the game over, after its page) he comes back as the fight began, where he stood, with his things as
  they were; an arena round's own loss (and win) brings him back with full health, as the arena's town does.
  Leaving the arena any other way brings him back with no win. A fight that isn't won runs the `lost ID` events.
  `cloud` is fought here, in this world, not in an arena (the game has no arena for it): the Cloud Beast (this
  build's own stand-in body; the disc has none) floats at its place and moves between six points, the point pieces
  101 to 106 when all six are in the world, else a ring of six 20 apart from a middle 20 ahead of the boss (its
  place is the first point). It is beaten when its health runs out (12 of its own lightning bolts turned back by a
  guard with the Fog Mote, item 166, in the shield word). The hero's death loses the fight with no game over: he is
  back where he stood when it began, with the health he had then, the beast stands again, whole, and the `lost ID`
  events run (not the `died` ones; a `kill` action's death is the game's own and ends the fight with no `lost`
  events). One Cloud Beast to a world; `kit` does nothing for it. `hide`: not there until `show ID`.
- `lamp ID [colour R G B] [strength S] [radius R] [off] at X Y Z`: a light (colour 0 to 255, 255 255 255 when left
  out; strength 0 to 12, 1; radius 1 to 120, 20). It lights what is within its radius: fully to half of it, fading
  to nothing at 0.9 of it; surfaces facing it take the most, so hang it a little above what it lights. Characters
  are lit by it as by the game's own point lights (the two nearest point lights light them). The ground, the
  scenery, placed objects and added models are lit at their corners (this build's own; the game lights none of
  them), so a big face with few corners is lit in steps. `off`: it starts off; an event's `show ID` turns it on,
  `hide ID` off.
- `hazezone ID haze off|PACK|R G B STRENGTH [depth D] [tint R G B STRENGTH] [fade F] [hero] at X Y Z turn YAW 0 0 size W H D`:
  while the camera is in the box (with `hero`: while the hero is), the haze is this one (written as for the `haze`
  action; a smaller depth brings it nearer: with depth 20000 it starts about 10 away and is thick by 50); within F
  of the box (0 to 500, 50 when left out, as the game's own zones) it comes in gradually. The world's own haze stays
  everywhere else; a zone with a higher id is laid over a lower one.
- `lightzone ID [sun YAW PITCH [colour R G B] [strength S]] [ambient R G B] [light PACK] [fade F] at X Y Z turn YAW 0 0 size W H D`:
  inside the box the light is its own (at least one of `sun`, `ambient` and `light`, written as the world's lines).
  The ground, the scenery and the models in it take its sun and ambient (a sun alone brings an ambient of 64 64 64;
  an ambient alone keeps the world's sun), coming in over F around the box (0 to 100, 5 left out). A character
  whose middle is in it (or within half the fade) takes its sun and ambient, and with `light PACK` is lit as in disc
  world PACK instead of the world's own lights; the change eases in, as the game's lights do. A zone with a higher
  id is laid over a lower one. A cave's dark (`ambient 30 30 40`), a lit hall, a sunny clearing in a dark wood. It
  works in a world of the disc too (there the world's own light is under it).
- `musiczone ID KEY|off at X Y Z turn YAW 0 0 size W H D`: while the hero is in the box the music is disc music KEY
  (`--level-catalog music`; with its area sounds), or none with `off`; when he leaves, the world's own comes back.
  The music changes as the game changes it between worlds: the old fades out (3.6 s for `off`), the new comes in.
  Where zones overlap the smallest wins; an event's `music` action wins over every zone for the rest of the visit.
- `fall ID [look PACK] [speed S] [sound CUE [bank B] radius R [inner R0] [volume V]] at X Y Z turn YAW 0 0 size W H D`:
  falls: a sheet of water W wide running down from the top of the box's back (H high) to the bottom of its front
  (D ahead: a small D makes it upright), its picture flowing down at S units a second (0 to 100, 8 when left out).
  `look PACK`: disc world PACK's water (`--level-catalog water`), else this build's own white water. `sound`: a
  looping sound at its middle, as a point's (`--level-catalog ambience`). It is a look only: put `water` at its foot
  and a `solid` behind it.
- `spawner ID character REGION RECORD [count N] [alive M] [every S] [waves W] [rest S] [off] [FIGHT] at X Y Z turn YAW 0 0 size W H D`:
  enemies that come in waves (`--level-catalog character enemy` lists them). When the hero first walks into the box
  each visit (`off`: only when a `spawn ID` action starts it), copies of the character come at random places in it,
  on the ground: on open ground (not a roof, not in water or on deadly ground) in the hero's sight where the box
  has some (so not inside a house's walls), on the world's walking mesh where it can; else on open ground out of
  his sight. On a disc world's land the meshes are its roads and paths: an enemy off them goes straight at the hero,
  and when something stands in the way (a wall, a tree) it walks onto the nearest road first and comes round by it.
  `--level-check` warns of a box no mesh reaches. One each `every` S seconds (2 when left out; 0.1 to 60), `count` N to a wave (3; 1 to 50), no more
  than `alive` M standing at once (all of the wave when left out; 1 to 15). Once a wave is all down, the next comes
  after `rest` S seconds (3; 0 to 600), `waves` W in all (1; 1 to 20). They come straight at the hero. The box is 10 by 4 by 10 when `size` is
  left out. Once it has started it carries on wherever the hero goes in the world. FIGHT: the words below, for each
  of its enemies; with `stays`, once all its waves are cleared it never starts again in this saved game.
- What an enemy drops and keeps when it falls, the FIGHT words, on a spawner's line or an added character's (after
  `own`, before `hide`): `drop ITEM [CHANCE]` (again for more: each item falls where it fell, CHANCE in a hundred,
  always when left out), `money N` (NeoPoints, falling as the game's coins; at most 10000), `alarm G` (its alarm group,
  0 to 254: when one of a group sees the hero, the others of the group wake too, as the game's own enemies do) and
  `stays` (an added character: once defeated it is gone for good in this saved game). Example:
  `add 4 character 754 0 at 9 0 -6 drop 52 money 5 stays`.
- `name ID "Name"` (after the piece's line): the piece's name in the editor.
- `animname hero|ID NAME NUMBER` (after the character's line): a name for the hero's or added character ID's own
  animation NUMBER, used in place of the number in `anim` actions (`animname 4 wave 12`, then `anim 4 wave`). A
  name is letters, digits and `_` (not first a digit), and not `stop`, `loop`, `wait` or `hero`.
- The editor's own, its Hierarchy's groups (the game never reads these; it plays the same whatever they say):
  `group ID "Name" [in GROUP] [hide] [lock]` is a folder of the Hierarchy (its id is one of the pieces' numbers, used
  by no piece; written after the `scenery` lines, each after the group it is in), and `editor ID [in GROUP] [hide]
  [lock]` (after piece ID's line and its `name`) puts the piece in group GROUP. `hide` leaves the piece (or all that
  is in the group) out of the editor's view, `lock` keeps the Scene view from picking or moving it (the Hierarchy
  still picks it). Example: `group 20 "Market" lock`, then `add 3 character 754 0 at 9 0 -6`, `editor 3 in 20`. A
  piece or a group in a group that isn't there, or groups inside each other, is a warning, and the editor shows it
  at the top.

### Events

`event ID TRIGGER [at ... turn ... size ...] [once [ever]] [if TEST and TEST ...] do ACTION; ACTION; ...`

Triggers (what sets it off):
- `box`, `cylinder`: the hero walks into its area (give it `at` and `size`).
- `talk ID`: the hero talks to added character ID (Square beside it).
- `talk town "NAME"`: the hero talks to one of a disc world's own characters, by its name (`--level-catalog
  townsfolk PACK`, or the `townsfolk` script command, which lists who is really there). Only for your file of a
  disc world. While the event can run, its "Talk" replaces the character's own talk; otherwise the game's talk is
  left alone. Use `once` or a test, or the character never says its own lines again.
- `locked ID`: the hero pressed Square at chest ID (one with a `key`) without the key.
- `broken ID`: added breakable ID breaks (a hit, a blast, its chain or a `break` action).
- `pickup ID`: the hero picks up added item ID.
- `defeat ID`: added character ID is defeated, or boss fight ID is won (`boss`).
- `enter`: the hero comes into the world.
- `when`: its tests come true (it runs again only after they stop holding).
- `timer NAME`: timer NAME runs out (a `timer` action starts it).
- `cleared ID [WAVE]`: a wave of spawner ID is all down (with WAVE, from 1: only that wave). The last wave's
  `cleared` is the fight's end: without WAVE it runs after every wave, so to move a quest on when the whole fight
  is won write `cleared ID W` with W its last wave (`--level-check` warns of a quest moved on by each wave). In the
  editor the Inspector's trigger button has both: "Each wave cleared" (no WAVE) and "One wave cleared" (WAVE, at
  first the spawner's last; type another in its target).
- `bought [ID]`: something is bought: anything (no ID), added item ID (one with a `price`), or anything from shop
  ID.
- `died`, `died spare`: the hero dies (from a hit, a hazard's hurt, deadly ground or deep water; not a `kill`), as a
  world's own death script runs. `died`: its actions run while he is down, then the game's death goes on (game over,
  or a deadly ground's respawn). `died spare`: he is spared, with no death and no game over, and he stands at 0 HP:
  give it `heal` (or `heal N`) and move him somewhere safe at once (`drop`, `go`). While one's actions run, another
  death starts no more `died` events (and one whose actions run still spares him).
- `leave box|cylinder` (with `at` and `size`): the hero walks out of its area (not when a warp, a `go` or a `drop`
  takes him out).
- `enters ID box|cylinder` (with `at` and `size`): added character ID walks into its area (on a walk, its path or a
  chase).
- `hit box|cylinder` (with `at` and `size`): the hero's blow meets its area: a swing, a shot or a Mote power. Once a
  blow: one swing runs it once, however it goes in and out, and a shot or power that stays in it doesn't run it again. The area isn't solid; put a model in it to have something to
  hit.
- `won ID`, `lost ID`: minigame ID (a `wheel`, `trial`, `find`, `targets`, `delivery` or `shrine`) ends won, or
  lost; or boss fight ID (a `boss`) is won (as `defeat ID`), or ends without a win (lost, or left).
- `used [ITEM]`: the hero uses an item (any, or item ITEM) from the quick items or the item screen, and the game's
  use goes through (a potion heals and one is taken). `used [ITEM] instead`: while the event can run (not spent,
  its tests holding), it takes the use instead of the game, as the game's own levels' use hooks do: nothing is used
  up and nothing happens but the event (the item screen plays its "no" sound). Motes are equipped, never used, so
  they don't set it off.
- `dug ID`: dig site ID's dig is over (its reward has dropped).
- `press "WORDS" box|cylinder` (with `at` and `size`): the hero presses Square in its area. While he stands in it and
  the event can run (its tests hold, and a `once` one hasn't run), WORDS (at most 40 letters) are the HUD's Square
  prompt, as the game's own prompts show theirs: a lever's `press "Pull" box`, a door's `press "Knock" box`. Square
  then runs it. A text box, the hero talking or a wheel takes Square first; it takes Square before a door, the
  feed and book prompts and the sneak.
- `switched ID [on|off]`: puzzle piece ID changes: a plate, hit switch or statue goes on or off (a statue is on
  while it faces as its line puts it), a gate gets all the way open (`on`) or shut (`off`), a reaction is set off
  (`on`) or is idle again (`off`). Without `on` or `off`: either way.
- `petpet [KIND]` (part 54): a petpet joins the hero: a wild petpet he fed has eaten (any kind, or only KIND: 0, 1,
  3, 6 or 7, the kinds a hero can have). In any world, the disc's wild petpets too.
- `button BUTTON [hold SECONDS] [mode MODE]` (part 87; this build's own): the player presses a button (`jump`,
  `attack`, `talk`, `items`, `guard`, `run`, `l2`, `r2`, `l3`, `r3`, `up`, `down`, `left`, `right`), or has held it
  SECONDS; with `mode`, only while that mode is on. See "Buttons and modes" above.
- `out NAME` (part 88; this build's own): value NAME runs out: an action or a lost life takes it from above 0 to 0
  or below. See "Score and lives" above.
- `gone ID` (part 89; this build's own): a copy of piece ID a spawn made goes because its time ran out; in its
  actions ID means that copy. See "Things that come and go" above.
- `touch A B [within R]` (part 90; this build's own): A and B (each `hero` or a piece, or a list) come to touch; in
  its actions the piece means the one that touched. `hit PIECE [times N]`: the hero's blows have hit PIECE (or a copy
  of it, or a list's piece) N times, and again at each N more. See "Hits and touches" above.

`once`: the first time each visit; `once ever`: the first time in the saved game. Left out: every time.

In co-op (two to four players, on one computer or online), "the hero" in a trigger is any player for these: `box`,
`cylinder` and `leave` (each player's own walk in or out counts: one player already inside doesn't hold it off for
another walking in, and `once` still runs it once a visit), `talk` and `talk town` (any player's Square), `hit` (each
player's blow, once a blow) and `used` (any player's item). The others are about the world everyone shares and run
once whoever made them happen (`pickup`, `defeat`, `broken`, `enter`, `when`, `timer`, `cleared`, `enters`, `won`,
`lost`, `dug`), or are player 1's alone: `locked` and the level's chests, `bought` (only player 1 shops) and `died`
(another player's fall is co-op's knocked-out rule). Tests that name the hero (`hp hero`, `near`, `hero`, `item`,
`money`, `mote`) look at player 1. Online the actions run once, on the host: a joiner sees what they do to the world
(pieces shown, hidden, moved and animated, movers, effects, hazards, counters, the clock, quest values and quests)
and its text boxes, and the host's level files are the ones played (the joiner's own aren't read or changed).

Tests (all must hold):
- `flag N on|off`: one of the game's story flags (they are the game's own story: use values for your own).
- `value NAME OP N`: a number you keep (0 until set). OP is one of `=`, `!=`, `<`, `<=`, `>`, `>=`.
- `item ITEM OP N`: how many of an item the hero carries.
- `money OP N`: the hero's NeoPoints.
- `quest "Name" new|active|done`.
- `step "NAME" OP N`: the step quest NAME is on (0 before it starts; past its last step once done; see Quests
  below).
- `alive ID OP N`: how many of spawner ID's enemies stand now (an added character: 1 while it stands, 0 once down).
- `hp ID OP N`: added character ID's health (0 once it is down or gone). `hp hero OP N`: the hero's.
- `near ID R`: the hero's feet within R of point ID, added thing ID (a character where it stands now) or block ID
  (where it has been pushed to).
- `hero tor|roberta`: which hero is played.
- `chance N`: a roll of N in 100, made each time the test is looked at. An area, `enters` or `when` event rolls again
  each tick it waits, so it runs soon anyway: roll once with `if chance N` among its actions.
- `time OP SECONDS`: the whole seconds since the hero came into the world.
- `movie N seen|unseen`: whether the game's movie N has played in this game (`--level-catalog movie`).
- `clock OP SECONDS`: the whole seconds (rounded down) on the game's HUD clock, shown or not.
- `score ID OP N`: minigame ID's score (see each game above).
- `mote [armour|shield|weapon] none|fire|leaf|light|water|wind|shadow|nova`: the element of the Mote in that word of
  the hero played (the weapon word if left out); `none`: the word is empty.
- `dig ID new|held|dug`: where dig site ID stands: its map not held yet, held and not dug yet, or dug.
- `switch ID on|off`: plate, hit switch or statue ID is on or off (a statue is on while it faces as its line puts
  it). `gate ID open|shut`: gate ID is all the way open or shut (on its way it is neither). `facing ID DEGREES`:
  statue ID has finished a turn facing DEGREES (0 to 359) round from its line's facing (`facing 5 0`: as placed).
- `petpet none|any|KIND`: which petpet the hero has, as the game's own levels ask it: none, any, or that kind (0, 1,
  3, 6 or 7). A petpet whose time has run out (below one tick) is none.
- `players OP N`: how many play in the world: 1 alone, 2 to 4 in co-op (on one computer or online; a joiner off on
  its own in another world isn't counted). `{players}` in a text shows it.
- `best NAME OP N`, `best NAME beaten` (part 88): the best this world keeps for value NAME (0 while none is), or
  value NAME now above it. See "Score and lives" above.
- `spawned ID|all OP N` (part 89): how many copies of piece ID (or of anything) a spawn made stand now. `hits PIECE
  OP N` (part 90): how many times the hero's blows have hit PIECE and its copies this visit. See "Things that come and
  go" and "Hits and touches" above.

Actions (in order):
- `text "Words"`: a text box. `say "Who" "Words"`: with a speaker. `{NAME}` in the words shows value NAME, and
  `{money}`, `{hp}`, `{maxhp}`, `{time}`, `{clock}` and `{players}` show the hero's NeoPoints, health, most health,
  the seconds he has been in the world, the whole seconds on the HUD clock and how many play (so don't give your own
  values those names).
- `line PACK N`: line N of disc world PACK's own text, as the game shows it (`--level-catalog line PACK`).
- `show ID`, `hide ID`: an added model, character or item, or a boss (a hidden boss can't be fought); a lamp turns on or off.
- `flag N on|off`, `set NAME N`, `add NAME N` (N may be below 0).
- `give ITEM N`, `take ITEM N`, `money N` (NeoPoints, below 0 takes), `heal` (health and magic full).
- `quest "Name" "What to do"`: starts a quest or changes its step (shown on the screen); `done "Name"` ends it.
- `step "NAME" N`: quest NAME (a `quest` line's, here or in another of your levels) goes to step N; `step "NAME"
  next` on to its next step (a quest not started starts on its first). Past its last step it is done. See Quests
  below.
- `wait SECONDS`: the next action waits.
- `warp PACK ENTRY`, `go PACK POINT`: to another world or a point (another world of the disc loads as the game's
  doors load one: black, the spinner, then the world fades in).
- `exit PACK POINT`: the way a door goes, from an event: the screen fades to black, stays dark a moment, the hero
  goes to point POINT of world PACK (this world too) and it fades in. To another world it ends the actions, as `go`
  does.
- `landdoor N` (part 59; a world on a land): the hero takes the land's own door N, as a `door ID land N` takes him
  (its rule, its flags, its fades). A trip ends the actions, as `go` does.
- `credits`: the game's credits roll, as its last chapter rolls them: no button skips them, and their end goes back
  to the title (the game isn't saved). In a game a campaign began, the campaign's `credit` lines roll with them (see
  A campaign). Put it last; nothing after it runs.
- `save`: the save screen.
- `fight ID`: boss fight ID (a `boss` line of this world) starts now, as if the hero had come near (one won stays
  won). Like `warp`, it ends the actions: what follows a win goes in a `defeat ID` event.
- `camera ID`: the view cuts to camera ID (`camera ID look`: it turns to keep the hero in the middle;
  `camera ID look ID`: added model or character ID instead);
  `glide ID SECONDS`: the view moves to camera ID (the next action waits for it); `camera off`: back to the
  hero's camera. While a shot is up the hero waits; it ends by itself when the event's actions are done.
- `movie N`: one of the disc's 92 movies (`--level-catalog movie`).
- `walk ID POINT [wait]`, `walk hero POINT [wait]`: an added character, or the hero, walks to point POINT of
  this world as the game's script walks go, turning to the point's facing at the end. It stands there afterwards
  (a character with a path stops following it for the rest of the visit). With `wait` the next actions wait until
  it arrives (at most 20 seconds), otherwise they run while it walks.
- `place ID POINT`: an added character is put on point POINT at once, facing the point's way.
- `home ID [wait]`: added character ID walks back to its own place, turns to its way, and goes back to its own ways
  (its path, its wander, or standing): after a `walk` or a `place` it is free again. With `wait` the next actions
  wait until it is there (at most 20 seconds).
- `face ID|hero ID|hero`: the first turns to face the second, at once (`face 4 hero`, `face hero 4`).
- `sound CUE [POINT] [bank B]`: one of the game's sound effects, once; with a point it is heard from there (fainter
  further off), else everywhere. It is from the game's main bank (347: footsteps, pickups, doors, the screens'
  sounds) or, with `bank B`, from sound bank B (347 to 490: the heroes' voices, the creatures', the area sounds,
  the shields', swords', wands' and powers'), held while the world is up. `--level-catalog bank` lists the banks
  and how many sounds each has (`bank B 0 to N: ...`). The game's sounds have no names: the editor's Sounds folder
  plays each one and keeps the names you give them (below).
- `sound CUE [POINT] [bank B] loop`, `sound CUE [POINT] [bank B] stop`: a looping sound starts and stays on (as the
  game keeps its looping sounds on, refreshed every tick) until a `stop` of the same sound, or the hero leaves the
  world. A `stop` with a point that has its own looping sound of that cue silences it for the visit, and a `loop`
  brings it back.
- `music KEY|off|back`: the music changes for the rest of the visit to disc music KEY (`--level-catalog music`; its
  area sounds come with it), or none (`music off`: it fades out over 3.6 s), over any music zone; `music back`
  gives the world's own music and its zones back.
- `sting N`: one of the game's 19 stingers (0 to 18), the short jingles it plays for a quest's steps, by the game's
  rules: the music is turned down under it, one at a time (one asked for while another plays isn't played), and
  stinger 4 not again within 40 seconds.
- `haze off|PACK|R G B STRENGTH [depth D] [tint R G B STRENGTH]`: the world's haze changes at once, for the rest of
  the visit: none, disc world PACK's (`--level-catalog haze`), or your own (colours 0 to 255, strengths 0 to 1;
  depth 0 is the game's default, the disc's worlds use 20000 to 300000; the tint colours the whole picture).
- `move ID POINT [SECONDS] [wait]`: added model or effect ID moves to point POINT's place and turn over SECONDS (1
  if left out, 0 at once), for the rest of the visit; `wait` holds the next actions until it gets there. A solid
  model takes its walls and floors along, and the hero standing on it with it; a running effect's new particles
  start where it is.
- `timer NAME SECONDS [repeat]`, `timer NAME off`: timer NAME starts (again) from SECONDS; when it runs out, the
  events set off by `timer NAME` run (with `repeat` it starts again each time). Timers belong to the visit and
  stand while a text box is up.
- `counter NAME "LABEL" [of N]`, `counter NAME off`: shows value NAME as `LABEL: 3 / N` at the top of the quest list
  for the visit; if a timer NAME is running it shows the time left (`LABEL: 0:42`). Example: a `pickup` event
  with `add coins 1`, and `counter coins "Coins" of 10`. With `score` or `lives` last (part 88) it shows on the HUD
  instead: the score big at the top, the lives under it (see "Score and lives" above).
- `random NAME MIN MAX` (part 88): sets value NAME to a whole number from MIN to MAX, at random. `best NAME`: keeps
  value NAME as this world's best for it (saved with the game) when above the best kept. `pick LIST`: list LIST
  picks one of its pieces again. See "Score and lives" above.
- `anim ID|hero NUMBER|NAME [loop] [wait]`, `anim ID|hero stop`: added character ID (or the hero) plays its own
  animation NUMBER (or the one an `animname` line calls NAME) once (then goes back to what it was doing) or round
  and round until `anim ID stop`; `wait` holds the next actions until a once-through ends. The game's numbers have
  no names: the test script command `anims ID` lists the ones a character has; try them, and name the ones you
  use. The hero's loop lasts at most 10 minutes.
- `break ID`: added breakable ID breaks, as the game's scripts break theirs (its pieces, drop and sound, no push),
  if it stands whole; a chain's stage that hasn't shown yet is left alone.
- `shop ID`, `shop ID off`: shop ID opens, or shuts (its items stay on show, but there is no Buy prompt).
- `spawn ID`, `spawn ID off`: spawner ID starts (as when the hero walks in; one stopped carries on where it was), or
  stops bringing more (those standing stay; its wave isn't counted cleared until it is started again). One whose
  waves are cleared doesn't start again. `spawn ID` of an added thing or effect copies it where it stands (part 89).
- `spawn ID [at X Y Z|at PIECE|at hero] [for SECONDS] [as LIST] [fall|bounce|chase|flee|follow WAY ...] [speed SPEED]`,
  `despawn ID|all` (part 89): things that come and go; see "Things that come and go".
- `ride PATH SECONDS [up H] [look [ID]]`: the camera rides along path PATH from its first point to its last (round
  a loop) over SECONDS, H above it (2 if left out), facing the way it goes, or at the hero with `look` (`look ID`:
  at added model or character ID); the next actions wait until it ends. `camera off` gives the hero's camera back.
- `track CAMERA SECONDS CAMERA [SECONDS CAMERA ...] [look [ID]]`: a camera track keyed by hand: the view starts at
  the first camera and moves on through each next one, taking that step's SECONDS (0.1 to 600) and passing the
  ones between without stopping (`track 1 2 2 1.5 3`: camera 1, 2 seconds to camera 2, 1.5 more to camera 3); it
  can look at the hero or a thing as `ride` does. The next actions wait until it ends.
- `fade out|in [SECONDS] [white|black|rgb R G B] [wait]`: the screen fades out to a colour, or in from it, over
  SECONDS (0.5 if left out, 0 to 60), as the game's fades do (black if no colour); `wait` holds the next actions
  until it is done. A world's arrival fades in by itself; a fade out stays until a fade in.
- `letterbox on|off [SECONDS] [wait]`: the cinema bars come in at the top and bottom of the screen (and stay until
  `letterbox off`) or go, over SECONDS (0.5 if left out), as the game's cutscene bars do.
- `shake SECONDS [STRENGTH]`: the camera shakes for SECONDS (0.1 to 30) at STRENGTH (1 if left out, 0.1 to 10), as
  the game's quakes shake it.
- `hurt N [knock K] [from ID]`: the hero takes N HP (1 to 9999) as a hazard's hit takes it (at 0 he dies); `knock K`
  pushes him (0 to 10) away from added thing or point ID, or backwards when there is no `from`.
- `heal N`: gives N HP back (1 to 9999, no more than his most); plain `heal` fills health and magic.
- `status NAME [SECONDS]`: gives the hero a status, as a hazard's `status` does (0 seconds ends it).
- `switch tor|roberta [effects] [fade]`: asks the game to switch to that hero, as its levels do: `effects` with its
  sound and sparkles, `fade` through white. The swap mode decides, and a partner who is down can't come; nothing
  happens when that hero is played already. The weapon is put away either way. The actions after it (and the
  world's events and timers) wait until the switch is done.
- `swap tor|roberta|free|locked`: the swap mode, as the game's levels set it. `tor`: no switching away from Tor
  (a switch to him is allowed); `roberta`: the same for Roberta; `free`: either way; `locked`: none, and a `switch`
  is refused too. A new game is in `tor` until the story's Act 2, so set `swap free` before a `switch roberta`. The
  mode stays when the hero leaves the world (and is saved with the game): set it back before he goes.
- `equip MOTE|none [armour|shield|weapon] [tor|roberta]`: puts Mote MOTE (160 to 173) into a hero's Mote word, as
  the game's Mote picker does: only when the party has it (`give` it first), the shield word only with a shield and
  the weapon word only with a weapon (else nothing changes); `none` empties the word. The weapon word if none is
  given; the hero played unless one is named.
- `charge MOTE|armour|shield|weapon N`: a Mote's charge (how much of it the party holds) goes up by N (1 to 9999),
  as a `give` adds it; below 0 it is used as attacks use it, and using all that's left takes the Mote away (the
  words holding it are emptied). With a word: the Mote in that word of the hero played (an empty word: nothing).
- `kill`: the hero dies at once (the game's death; `died` events don't run for it).
- `control off`, `control on`: the player can't move the hero (he stands, the camera and the actions go on), or can
  again. It ends by itself when he leaves the world.
- `checkpoint POINT`: where a `deadly` hazard with no point brings him back: point POINT (until then, where he came
  into the world).
- `drop POINT`: the hero is put on point POINT, at its height, and falls from there (no fall hurts him).
- `hazard ID`, `hazard ID off`: hazard ID works, or stops (a swinging one stops where it hangs, its model hidden).
- `effect ID start`, `effect ID stop`: effect ID starts (a `once` one plays through again), or stops (its particles
  in the air live out their lives).
- `clock up [S]`, `clock down S`, `clock stop`, `clock go`, `clock off`: the game's HUD clock (M:SS:CC at the top
  of the screen; one for the whole game): shown and counting up from 0 (to S seconds if given), shown and counting
  down from S to 0 (blinking red under 10), held where it is, running again, or hidden. It doesn't run while a text
  box is up, and it is hidden when the hero leaves the world. A minigame with a clock takes it over.
- `game ID start`, `game ID stop`: minigame ID starts now (a trial's clock starts, a find game's things are set out
  again, the targets stand again, a wheel opens, a delivery's item is given), or stops (its clock hidden, nothing
  won or lost; a wheel shuts, a delivery is forgotten).
- `mode ID on`, `mode ID off` (part 87; this build's own): mode piece ID takes over the camera and the controls
  (another mode on is ended first), or gives them back as they were. See "Buttons and modes" above. `mode ID win`,
  `mode ID lose` (part 91): mode ID, while on, ends won or lost with its end screen (its best kept, its prizes
  given, a retry offered). See "Winning and losing" above.
- `clock colour R G B`: the HUD clock's text colour (the game's SetTimerColor): red, green and blue, 128 the text's
  own brightness and up to 255 brighter (the clock starts as 128 128 128). `clock up` and `clock down` set it back,
  as the game's do, so give it after them; it stops a count-down's red blink.
- `bar ID ["NAME"]`, `bar off`: the game's monster health bar (the boss bar at the top left, its frame as wide as
  the character's most health) for added character or boss ID, with NAME over it (left out: the character's own
  name; the game shows the first 31 letters), from now while it stands, even before the hero hits it; once it is
  defeated the bar goes as the game's does. `bar off` takes it off (a hit on an enemy still shows the game's own).
  One at a time; it goes when the hero leaves the world.
- `message "WORDS" [SECONDS]`, `message off`: your words on the screen for SECONDS (4 when left out; 0.5 to 60), in
  the game's screen-message font and colour, near the top, in the middle. One at a time: a new one replaces it; it
  doesn't count down while a text box is up, and goes when the hero leaves the world. `{name}` puts a value in.
- `prompt BUTTON "WORDS" [SECONDS]`, `prompt BUTTON off`: WORDS (at most 40 letters) beside the button's icon in the
  HUD's button prompts at the bottom of the screen, for SECONDS (left out: until `prompt BUTTON off` or the hero
  leaves the world). BUTTON is `l1`, `l2`, `r1`, `r2`, `square` or `cross`: the game's six prompt places (the game
  itself only ever uses `square`). Its HUD has one icon place a row, the words of L1 to its left and of R1 and Square
  to its right on the top row, and of L2, R2 and Cross on the bottom row, so a row shows one prompt at a time: the
  Square prompt (yours or the game's own: Talk, Examine, a `press` area's...) before R1's before L1's, and Cross's
  before R2's before L2's; the others wait, still counting down. It only shows; it doesn't make the button do
  anything (use `press` for that). `prompt square` wins over the game's own Square prompts (Talk, Open, Save
  Game...) while it shows, as a level script's does, but Square still does what the game's prompt would.
- `block ID home`, `block ID to POINT`, `block ID off`, `block ID on`: block ID is put back where its line puts it,
  put on point POINT (its middle there, on the floor under it, as the game moves its blocks to a spot), taken out of
  play (not drawn, met or pushed) or put back in it. The hero holding it lets go.
- `gate ID open [wait]`, `gate ID shut [wait]`, `gate ID toggle [wait]`: gate ID opens, shuts, or goes the other
  way; `wait` holds the next actions until it gets there. Its switches move it again when they next change.
- `flip ID on|off|toggle`: plate or hit switch ID is set on or off, or flipped (`toggle`, or nothing); a plate keeps
  it until it is next pressed or let go.
- `turn ID [by DEGREES | to DEGREES] [wait]`: statue ID turns as Square turns it (the hero isn't held): its step,
  DEGREES more, or round to face DEGREES from its line's facing the short way. A statue already turning doesn't.
  `wait` holds the next actions for the turn and the half second after it.
- `react ID [wait]`: reaction ID is set off as a blow sets it off; `wait` holds the next actions until it is idle
  again.
- `mover ID start [wait]`, `mover ID stop`, `mover ID back [wait]`: mover ID runs on (a `once` one goes to its end),
  stops where it is, or goes back the way it came (a `once` one to its start); `wait` holds the next actions until
  it gets to the end it is going to (a `loop` or a swing has none, so nothing waits).
- `animate ID play [SPEED] [wait]`, `animate ID loop [SPEED]`, `animate ID time SECONDS`, `animate ID stop`,
  `animate ID first`, `animate ID last`: added model ID's own clip, the motion the disc records for its placed
  object (a gate swinging open, a lift rising, a wheel turning: `--level-catalog model` says `clip S` with its
  seconds after the ones that have one; the others don't move), played as the game's scripts play their objects:
  once through at SPEED (1, its own pace, when left out; -10 to 10 but not 0; below 0 backwards from its end) and
  held at its end, round and round, held at SECONDS in, stopped where it is, or put at its first or last pose.
  `wait` holds the next actions until a `play` has gone through. A model at its own size takes its walls and floors
  with it, and the hero standing on it rides it as he rides the game's own moving objects. `animate object N ...`:
  the same for this world's own placed object N of the disc (in a world built on a disc world's land, that world's
  objects), which may be one the game's own scripts move too.
- `map ID`, `map WORLD ID`: the map of dig site ID of this world (or of your world WORLD) is given, as the game gives
  its treasure maps: its sound, and the site's marker shows. Held already, nothing more happens.

Blocks, among the actions (each word is an action of its own, between `;`):
- `if TEST [and TEST ...]`, then actions, then `end`: they run only when all the tests hold (the tests above). With
  `else` between: the actions after it run when they don't. An `if` can stand inside another.
- `repeat N`, then actions, then `end`: they run N times over (1 to 100).
- `meanwhile`, then actions, then `end`: they run on their own beside the rest, which goes on at once, so a `wait` or
  a `walk ... wait` inside holds only them. A warp, a `go` to another world or a `fight` ends them all.
- `choose`, then actions, `or`, actions (`or` again for more parts), then `end` (part 88): one of the parts, picked
  at random, runs.

Each block needs its own `end` (the checker says when one is missing, and the game ends it with the actions). A text
box holds every block's actions until it closes. Example: `do add gong 1; if value gong >= 3; text "Done!"; else;
text "{gong} of 3"; end`.

### Conversations

A conversation is a `talk` piece with `node` lines under it: what a character says, line after line, with
questions the player answers. Talking to the character (Square beside it) starts it at its lowest node, in place
of what the character would say, while its tests hold.

`talk ID CHARACTER [at X Y Z] [once [ever]] [if TEST and TEST ...]`, or `talk ID town "NAME" ...` for one of a disc
world's own characters (as the `talk town` trigger). `at` is only where the editor shows it. `once` and the tests
are an event's.

`node TALK N SPEAKER "WORDS" [emote E] [hero E] [then M | ask "A" M "B" M ["C" M ["D" M]]] [do ACTION; ...]`:
- `TALK` is the talk's id, `N` the node's number (from 1). The node lines come after their talk's line.
- `SPEAKER`: `"Name"` (shown in the character's colour), `hero` (the hero's name and colour) or `none`.
- `"WORDS"`: the line, with `\n` for a new line and `{NAME}` for a value. Empty words (`""`) show no box: the node
  only runs its actions and goes on.
- `emote E`: the character plays its emote E with the line (its gesture and voice clip; SPEC-0022 table 7);
  `hero E` the hero's (table 8). Try numbers and look.
- `then M`: on to node M. `ask`: the player chooses, and each choice goes to its node (0 ends the talk). Two
  choices use the game's own question, the first on Circle and the second on Triangle, with your words on them.
  Three or four are a list under the line: the left stick moves the dash, Square picks. Neither: the talk ends.
- `do`: actions, as an event's, run once the line has been read. The next node waits for them (a walk, a wait).

Choices that do something: put the actions on the node the choice goes to.

### Quests and the journal

A quest made of steps is a `quest` piece with `step` lines under it: what the hero has to do, one step after
another, each pointing to a place. The game's journal (D-pad Right in play, or the pause menu's quest page) lists it
after the game's own quests, as the game lists its own: the name over its words, a main quest's row gold and a side
quest's grey. While it is under way its step's marker shows on the map page (D-pad Left) with the game's quest
markers, and Cross on its row opens that map. These quests are this build's own; the game's journal has no steps
or rewards of its own to copy.

`quest ID "NAME" [side] [about "WORDS"] [reward money N | reward item ITEM [N] | reward flag N]... [at X Y Z]`:
- `"NAME"`: what the actions and tests call it, and the journal's title. Two quests of a level can't share a name.
- `side`: a side quest (its row grey, its marker the game's secondary marker). Left out: a main quest (gold, the
  primary marker).
- `about "WORDS"`: a line over the step in the journal (`{NAME}` shows value NAME).
- `reward ...`: given when the quest is done, as the `money`, `give` and `flag` actions give them: `money N`
  NeoPoints, `item ITEM [N]` (N of the item, 1 left out), `flag N` (one of the game's story flags turned on). The
  journal names the NeoPoints and items to come ("Quest reward: 50 NP, Speckled Negg"), not the flags.
- `at` is only where the editor shows it.

`step QUEST N "WORDS" [in WORLD] [marker ID] [reward money N | reward item ITEM [N] | reward flag N]...`:
- `QUEST` is the quest's id, `N` the step's number (1 to 99). The step lines come after their quest's line. The
  steps go in their numbers' order; numbers may skip.
- `"WORDS"`: what to do, shown in the journal as "Step 2 of 3: WORDS" (`\n` a new line, `{NAME}` a value).
- `in WORLD` (part 124): the step is done in world WORLD, not this one (a quest across worlds: Quests across worlds
  above). Its marker is then a piece of that world, and the journal says where it is done.
- `marker ID`: the piece the step points to (a point, an added character or item, a chest, ...): its place is the
  step's marker on the map. The map is a disc world's: a marker shows in a world of the disc, or in one of yours
  built on a disc world's land (`base`); a flat world of yours shows it on its map page when it has a map picture
  (A campaign below), and has no map otherwise.
- `reward ...`: given when the step is done (the quest moves past it), and listed under it in the journal
  ("Reward: 20 NP").

How a quest goes: an event's (or a conversation's) `step "NAME" 1` starts it on step 1, `step "NAME" next` moves it
to its next step, and `step "NAME" N` to step N (back too; passing steps gives their rewards). Past its last step it
is done: "Quest complete" shows, its rewards are given, and the journal lists it grey as "Done" with them. `done
"NAME"` ends it at once (the steps it skips give theirs too). `if quest "NAME" active` and `if step "NAME" >= 2` test
it. The saved game keeps each quest's step by its name, so a quest may start in one of your worlds and go on in
another (each level's quest lines are read when a world is entered). The banner at the top says "New quest", "Quest
updated" or "Quest complete".

A quest started with `quest "NAME" "WORDS"` (no `quest` line) still works as before: its words in the journal, no
steps, no marker.

The editor: the + menu's Quest (journal) adds one; the Inspector's Settings line types its name, `side`, `about`
and rewards as the file has them, and its Quest steps list types each step (+ adds one, - takes it away). An
event's Step action (its first value the step's number or `next`, its second the quest's name) and Step test name
the level's last quest.

The flag browser: the editor's Flags tab, beside the Project and the Timeline along the bottom, lists the game's
story flags (0 to 742): whether each is on in the game now, what the disc's quest rows say of it ("done T" when it
is the done flag of the game's quest T, "start T" when it starts it), where this level uses it ("event 6 tests it",
"quest 3 step 2 gives it"), what the story notes say it means (part 84, The story notes above) and your own note on
it; and beside them the level's values with their numbers now, their uses, their meanings and your notes. Its button lists the flags this level uses or you noted, those on
in the game now, or all; < and > turn its pages. Click a note to type it. The notes are yours, kept in the levels
folder's `flags.txt` (`flag N "NOTE"` and `value NAME "NOTE"` lines), not in a level.

### A campaign

A campaign (this build's own) is a set of the user's worlds that a new game starts in: the file `campaign.txt` in
the levels folder. When there is one, the title shows a line under its items: Left or Right on New Game chooses the
campaign or the game's own new game (which is unchanged). `--title --campaign` starts with the campaign chosen;
`--campaign` alone (or `--campaign FILE`) starts its new game at once; `--campaign-check [FILE]` checks it. A save
of a campaign's game loads as any other; its credits keep the campaign's lines.

```text
neo-rs campaign 1
name "The Reed Tales"
world 91000
world 91001
start 91000 point 2
startpoint 2
act 2
kit off
flag 300 on
value chapter 1
item 12 3
money 500
credits before
credit title "The Reed Tales"
credit heading "Worlds and words"
credit "Me"
credit ""
```

- `name "NAME"`: shown on the title.
- `world N`: one of its worlds (one line each). `start N [point P]`: where the new game begins (the world's start,
  or its point P); the start world counts as one of its worlds.
- `startpoint K` (0 to 8): the game's own start index K first, as its start-point chooser gives one: the story flags
  and the items of the chapters before it. `act N` (1 to 4): the game's act start N (act 2: Roberta, the act's kit and
  the party's things put away; act 3: Tor, and the things back; the act's story flag). `kit off`: without the new
  game's kit (the Farmer's Clothes and the Juppies). Then `flag N on|off`, `value NAME N`, `item ITEM [COUNT]` (1 to
  99; the coins 135 to 139 add Neopoints as the game's grants do) and `money N` (added), in that order.
- `credits before|after|only` and `credit [title|heading] "TEXT"`: the campaign's lines, before the game's credits
  (when left out), after them, or in their place. `title` is drawn in the game's title colour, `heading` in its role
  headings' and the rest in its names'; `credit ""` is a blank line. An event's `credits` action rolls them.
- The ways between its worlds are doors (`touch` for an area exit), events' `go` and `exit`, and talks' actions.
  `--campaign-check` says when one leads to a point or a world that isn't there, a world nothing leads to, a world
  outside the campaign, and when no world rolls the credits.

Each world's map page is a picture of it from above that the game takes (`mapshot` in a script, or the editor's Create
menu, Map picture of this world, which plays and takes it): `N.map.png` and `N.map.txt` in the levels folder. With it, View Map, the D-pad's
Left and the journal's L2 open the world's page: its picture, the hero's marker (pointing his way), its `mapicon`s
and its name, as the game's pages show its areas. A world with no picture has no page. Take the picture again after
moving things.

In the editor, the Create menu's Campaign: start in this world (at the picked entry point, if one is picked) and
Campaign: add this world write `campaign.txt` (made when there is none, named after the world); its other lines are
written by hand. The title reads it again each time the game goes back to it.

## Recipes

The numbers of characters, items and chests in these recipes are examples from the disc's catalogue: look up your
own with `--level-catalog`, and `--level-check` says when one isn't on the disc.

A quest giver and a quest to collect three neggs:

```text
neo-rs level 1
name "Negg field"
ground grass
sky 1
start at 0 0 0 turn 0 0 0
add 1 character 914 0 at 4 0 8 turn 180 0 0
name 1 "Lucy"
add 2 item 153 at -10 0 20
add 3 item 153 at 0 0 35
add 4 item 153 at 12 0 22
event 5 talk 1 if quest "Neggs" new do say "Lucy" "Please find my 3 speckled neggs!"; quest "Neggs" "Neggs found: {neggs}/3"
event 6 pickup 2 do add neggs 1
event 7 pickup 3 do add neggs 1
event 8 pickup 4 do add neggs 1
event 9 when if value neggs >= 3 and quest "Neggs" active do done "Neggs"; money 100; text "All 3 neggs! +100 NeoPoints"
```

A cutscene when the hero arrives:

```text
neo-rs level 1
start at 0 0 0
solid 1 box at 0 0 20 size 4 8 4
camera 2 at 0 8 -14 turn 0 20 0
camera 3 fov 35 at 18 4 20 turn -90 0 0
event 4 enter once ever do camera 2; wait 1.5; text "A strange stone..."; glide 3 2.5; wait 1; camera 2 look; wait 1
```

A three-step quest with a marker for each step and rewards, on Meridell Village's land (`base 1023`, so the map
page has its area; the item and character numbers are examples):

```text
neo-rs level 1
name "Quest land"
base 1023
start at -40 27.5 600
add 1 character 1026 3 at -109.8 27.5 540.5 turn -13.9 0 0 own
name 1 "Lucy"
point 2 at -60 27.5 620 turn 0 0 0
add 3 item 153 at -20 27.5 640
quest 4 "Lucy's errand" about "Lucy needs a hand." reward money 50 reward item 153
step 4 1 "Go to the old well" marker 2 reward money 10
step 4 2 "Find the speckled negg" marker 3
step 4 3 "Take it back to Lucy" marker 1 reward flag 600
event 5 talk 1 if quest "Lucy's errand" new do say "Lucy" "Could you help me?"; step "Lucy's errand" 1
event 6 box at -60 27.5 620 size 6 4 6 if step "Lucy's errand" = 1 do text "The well."; step "Lucy's errand" next
event 7 pickup 3 if step "Lucy's errand" = 2 do step "Lucy's errand" next
event 8 talk 1 if step "Lucy's errand" = 3 do say "Lucy" "Thank you!"; step "Lucy's errand" next
```

Flag 600 is only an example: pick a flag no game quest uses (the Flags tab shows each one's quest rows), or use
values for your own story.

Two worlds of a campaign joined by area exits, the second rolling the credits (world 91000 here, world 91001 below;
`campaign.txt` as in A campaign, with `start 91000`):

```text
neo-rs level 1
name "Reed Gate"
start at 0 0 0
point 2 at 0 0 30 turn 180 0 0
door 3 go 91001 1 touch at 0 0 40 turn 180 0 0 size 6 4 1
mapicon 4 main "The gate" at 0 0 40
```

```text
neo-rs level 1
name "Reed Hall"
start at 0 0 0
point 1 at 0 0 8
door 2 go 91000 2 touch at 0 0 -6 size 6 4 1
event 3 box at 0 0 30 size 4 4 4 once do text "The end."; credits
```

Two worlds joined by doors (world 91001's file has a door back to point 3 here):

```text
neo-rs level 1
start at 0 0 0
point 3 at 0 0 30 turn 180 0 0
door 4 go 91001 0 at 0 0 40 turn 180 0 0 size 3 4 1
```

A boss fight that a townsfolk asks for, with a reward when it is won (the boss starts only by the talk):

```text
neo-rs level 1
start at 0 0 0
point 1 at 0 0 -10
add 2 character 914 0 at 4 0 8 turn 180 0 0
boss 3 knight near 0 back 1 kit at 0 0 30 turn 180 0 0
event 4 talk 2 if quest "Knight" new do say "Lucy" "The Black Knight! Will you fight him?"; quest "Knight" "Beat the Black Knight"; fight 3
event 5 defeat 3 do done "Knight"; money 500; text "You beat the Black Knight! +500 NeoPoints"
```

An arena behind invisible walls, opened when the enemy falls (look up an enemy with `--level-catalog character
enemy`; `add 6 character REGION RECORD ...`):

```text
neo-rs level 1
start at 0 0 -30
solid 1 box at 0 0 20 size 40 6 1 invisible
solid 2 box at 0 0 -20 size 40 6 1 invisible
solid 3 box at 20 0 0 turn 90 0 0 size 40 6 1 invisible
solid 4 box at -20 0 0 turn 90 0 0 size 40 6 1 invisible
chest 5 757 1 money 50 at 0 0 10 turn 180 0 0
```

A guard who asks a question, and a list of three:

```text
neo-rs level 1
name "Guard post"
ground grass
sky 1
start at 0 0 0
add 1 character 1026 3 at 0 0 4 turn 180 0 0
talk 2 1 at 0 2.5 4
node 2 1 "Hector" "Halt! Who goes there?" emote 12 then 2
node 2 2 hero "A friend." ask "Pass me" 3 "Ask more" 4
node 2 3 "Hector" "On you go." do give 149 1; set passed 1
node 2 4 "Hector" "Pick a colour." ask "Red" 5 "Green" 6 "Blue" 7
node 2 5 "Hector" "Red it is." do set colour 1
node 2 6 "Hector" "Green it is." do set colour 2
node 2 7 "Hector" "Blue it is." do set colour 3
```

An arena: three waves of skeletons when the hero walks in, a reward when the last is down, and not again.

```text
spawner 10 character 754 0 count 3 alive 2 waves 3 drop 50 25 money 20 stays at 0 0 30 size 20 4 20
event 11 cleared 10 do counter waves "Waves" of 3; add waves 1
event 12 cleared 10 3 do counter waves off; text "The arena is clear!"; give 52 1
```

A cave with spikes, a poison cloud, lava with a checkpoint, a swinging log, and a friend who saves the hero once:

```text
neo-rs level 1
start at 0 0 0
point 1 at 0 0 20
point 2 at 0 0 45
add 3 model 909 13 at 0 0 60
hazard 4 hurt 2 knock 2 at 0 0 10 size 6 1 4
hazard 5 status poison 15 once cylinder at 6 0 20 size 5 3 5
hazard 6 deadly hot at 0 -1 32 size 12 1.5 6
hazard 7 hurt 4 knock 4 swing 50 3 model 3 at 0 0 60 size 3 6 2
event 8 box at 0 0 40 size 8 3 2 once do checkpoint 2; text "Checkpoint!"
event 9 died spare once do heal 10; drop 1; shake 0.5; text "A friend pulled you out!"
```

A guard who paces while the hero is greeted, a post to strike three times, a coin game that rolls, and goodbyes:

```text
neo-rs level 1
start at 0 0 0
point 1 at -6 0 12
point 2 at 6 0 12
add 3 character 754 5 at -6 0 12
add 4 model 909 13 at 0 0 20
event 5 enter once do meanwhile; repeat 3; walk 3 2 wait; walk 3 1 wait; end; end; text "That guard walks all day."
event 6 hit box at 0 0 20 size 4 3 3 do add strikes 1; if value strikes >= 3; text "Third strike!"; money 30; set strikes 0; else; text "Thud. ({strikes} of 3)"; end
event 7 box at 8 0 0 size 3 3 3 do if money < 5; text "You need 5 NP to play."; else; money -5; if chance 50; money 10; text "You win! You have {money} NP."; else; text "No luck. You have {money} NP."; end; end
event 8 leave box at 0 0 0 size 6 3 6 once do say "Guard" "Off you go, then."
event 9 enters 3 cylinder at 6 0 12 size 3 3 3 if near 3 6 do say "Guard" "Mind the post."
```

A fair: the 758 prize wheel, a time trial to a far gate with a prize ladder, a find game, three targets, a
delivery, and a timed arena (spawner waves against the HUD clock):

```text
neo-rs level 1
name "Fairground"
start at 0 0 -10
add 1 model 1023 0 at 0 4 14 turn 180 0 0
wheel 2 copy 758 model 1 at 0 0 8
event 3 won 2 if score 2 >= 3 do text "Three in a row: a lucky spin!"
point 4 at 60 0 40 turn 90 0 0
trial 5 limit 120 finish 4 at 20 0 0 turn 90 0 0
event 6 won 5 do if score 5 <= 30; money 300; text "{clock}: a record!"; else; money 50; end
event 7 lost 5 do text "Out of time."
add 8 item 98 at 0 0 0 hide
add 9 character 1026 2 at 0 0 0 hide
point 10 at -30 0 10
point 11 at -40 0 30
point 12 at -20 0 40
find 13 things 8 9 spots 10 11 12 limit 90 at -30 0 25 size 30 4 40
event 14 won 13 do text "Found them all!"; money 100
add 15 model 909 9 at 30 0 -30
add 16 model 909 9 at 36 0 -30
add 17 model 909 9 at 42 0 -30
targets 18 things 15 16 17 hits 2 limit 60 at 36 0 -34 size 20 4 12
event 19 won 18 do text "All down in {clock} seconds left."
add 20 character 754 5 at -10 0 -30
add 21 character 754 6 at -50 0 -30
delivery 22 33 from 20 to 21
event 23 won 22 do say "Neighbour" "My parcel! Thank you."; money 25
spawner 24 character 754 0 count 3 waves 2 off at 0 0 -60 size 20 4 20
event 25 box at 0 0 -48 size 6 3 2 once do clock up; spawn 24
event 26 cleared 24 2 do clock stop; if clock <= 60; text "Under a minute!"; give 52 1; end
```

An element gate only a water Mote breaks, with a sword and the Water Mote given and the Mote put on the sword as the
hero comes in, and no potions in this arena:

```text
neo-rs level 1
start at 0 0 0
breakable 1 732 3 element water at 0 0 12
event 2 enter once do give 98 1; give 163 100; equip 163 weapon
event 3 broken 1 do text "The Water Mote cracked it."
event 4 used instead do text "No potions in the arena!"
```

A pine wood behind a hedge of the Farm Road's bushes (cut them with a blow), with a coin bush by the path
(`--level-catalog foliage 934` lists the Farm Road's plants):

```text
neo-rs level 1
name "Pinewood"
ground grass
start at 0 0 -20
plants 1 world 934 key 4 fill 60 apart 6 at 0 0 40 size 80 3 40
plants 2 world 934 key 9 fill 20 apart 3 at 0 0 5 size 30 3 6
plants 3 world 934 key 33 at 8 0 -6 size 4 3 4 spots 0 0 0 0 1
```

A lift, a turntable, a swinging log to cross on and a gate that slides up when the hero comes near (movers carry
solids here; they carry added models and scenery the same way):

```text
neo-rs level 1
name "Works"
ground stone
start at 0 0 -20
solid 1 box at 0 0 10 size 4 0.5 4
mover 2 slide 0 6 0 3 pause 2 smooth things 1 at 0 0 10
solid 3 box at 6 6 10 size 6 0.5 4
solid 4 cylinder at 16 6 10 size 6 0.5 6
mover 5 turn 360 10 loop things 4 at 16 6 10
solid 6 box at 26 6 10 size 2 0.5 6
mover 7 swing 25 4 things 6 at 26 12 10
solid 8 box at 0 0 30 size 6 4 0.5
mover 9 slide 0 4 0 1 once off things 8
event 10 box at 0 0 26 size 6 3 4 do mover 9 start wait; text "The gate is open."
```

A puzzle room: push the block onto the plate, strike the switch and turn the statue round to face as it is placed,
and the gate in the wall opens (a second plate the hero stands on puts the block back):

```text
neo-rs level 1
name "Puzzle room"
ground stone
start at 0 0 0
block 1 room 2 12 at 0 0 10
plate 2 blocks at 0 0 15
hitswitch 3 at 6 0 4
statue 4 start 270 at -6 0 4
gate 5 by 2 3 4 at 0 0 24 size 6 4 0.5
solid 6 box at -8 0 24 size 10 4 0.5
solid 7 box at 8 0 24 size 10 4 0.5
plate 8 hero at 4 0 0
event 9 switched 5 on once do text "The gate is open."
event 10 switched 8 on do block 1 home
```

## Scripts

`--level-script FILE` starts the game (in a hidden window, unless `--show`) and runs FILE's commands, one a line,
a moment apart; `wait SECONDS` waits longer. The game starts in play in the disc's first world (909, the farm),
with Dev mode on for the run (it isn't saved). Commands that load a world wait for it (up to a minute). The game
ends a moment after the last command (or at `quit`). Pictures are PNG files; lines starting with `#` are notes.

- `world open N`: the user's world N, opened in the editor. `world warp N [ENTRY]`: world N of the disc (before
  `editor`). `editor`: opens the editor in the world the hero is in. `world new`: a new user's world (in the
  editor). `world land` (in the editor, in a world of the disc): a new user's world built on its land, with its
  characters and items brought in (as `--level-import`), opened. `world copy [WORLD] [import]` (part 102; in the
  editor, in a world of the disc): an editable copy of it that keeps its script (as `--level-copy`), opened.
- `scriptinfo` (part 102): prints the current world's land's script, a line each (as `--level-script-info`).
- `graph [campaign|W,W|W] [--quest NAME] [--flag N] [--picture FILE]` (part 86): the quest map's JSON lines (The quest
  map above), each printed as `graph {...}`; `graph open` and `graph close` the editor's Quest map page, `graph click
  NODE` a node of it clicked where it is (`graph click {...}` says what it picked), `graph shown` what it shows.
  `hero by "NAME"`: puts the hero beside the character of that name standing here (the nearest of them), facing it,
  to talk (`pad SQUARE`).
- `play`: closes the editor and plays (the game carries on where it is: in a world just opened, the hero is at
  its start, and its `enter` events run); `editor` goes back to the editor. `play here` (in the editor) plays from
  where the editor's camera looks: the hero stands on the ground there, facing the camera's way. `play point ID`
  plays from entry point ID (on the ground under it, facing its way). `play at X Y Z [YAW]` plays from that spot
  (on the ground under it), facing YAW degrees (0 faces +z, 90 faces +x).
- `link on|off` turns the live link (above) on or off for the run; `link` prints how it stands.
- `swap tor|roberta|free|locked` sets the story's swap mode, as the `swap` action does (a new game's is `tor`: Tor
  alone; `free` lets Roberta come, as the Whinny races mod's Crokabek Shoot needs).
- While a play from the editor runs (the play-test, part 37): `fly [on|off]` (the stick moves the hero through the
  air and through walls the way the camera looks, `CROSS` held rises, `SQUARE` held sinks, `R1` held is faster; with
  it off he falls), `god [on|off]` (the hero takes no harm), `fire ID` (event ID's actions run now, whatever its
  trigger, tests and `once`), `reset level` (the story flags put back as they were when the test began, every value
  and quest and this world's `once ever` events, stay-dead enemies and stock sold forgotten, then the world entered
  again at its start), `test watch` (prints the test panel's watch: the world, the hero, the values, quests, timers,
  counters, spawners and actions waiting, and the story flags turned on and off since the test began), `test log`
  (prints what ran since the test began, with the seconds: each event and its trigger, its actions in the file's
  words, its ifs and how they came out, and the panel's own doings), `test panel on|off` and `test mouse on|off` (the
  panel shown, and given the mouse as the ` key does, for a picture).
- `view top`, `view all`, `view camera ID`, `view X Y Z X Y Z` (from, to): the editor's view.
- A campaign (part 51): `title` (the game ended and its title shown, as Quit does: a new game waits behind it),
  `campaign on|off` (the title's choice), then `pad CROSS` (New Game) starts the campaign's new game; `campaign new`
  starts it at once, without the title; `campaign` prints how the game stands against the campaign's start (its world
  and place, whether the game is a campaign's, its flags, values and items as set, the Neopoints). `mapshot [X0 Z0 X1
  Z1]` (in play, in one of the user's worlds) takes the world's map picture (of its pieces and start, or of that box
  of x and z) and prints where it went. `page map|journal|items|pause|options|title`: that page, as View Map or Start
  opens it (`page play` closes it); `page` prints the page open, the map's area and the credits' first line. In the
  editor: `campaign start` and `campaign world` (the Create menu's Campaign lines), `map picture` (the Create menu's
  Map picture of this world).
- `ids on|off`: each piece's id written on it in the editor's view.
- `panels W W H`: the editor's panels sized as their borders dragged would: the Hierarchy's width, the Inspector's
  and the Project's height (a script's sizes aren't kept for the next run).
- `shot FILE`: a picture now.
- Pictures for AIs (part 69, see "Pictures for AIs" above): `gridshot FILE [X0 Z0 X1 Z1]` (in the editor: from
  straight above with the grid and the pieces' ids and names), `pieceshot ID FILE` (in the editor: piece ID from its
  front, right, back and left), `pair BEFORE AFTER OUT` (two pictures side by side). Each prints `script: picture
  ...` and its JSON line as `aipic {...}`.
- `pad BUTTON [SECONDS]`: a press of the game's pad, or held that long: `CROSS` (jump), `SQUARE` (talk, open, read
  on), `CIRCLE` (attack), `TRIANGLE`, `START`, `SELECT`, `L1`, `R1`, `L2`, `R2`, `L3`, `R3`, the D-pad's `UP`,
  `DOWN`, `LEFT` and `RIGHT` (the item ring and its picks), the left stick's `WALK_UP`, `WALK_DOWN`, `WALK_LEFT` and
  `WALK_RIGHT` (the way the camera looks: `pad WALK_UP 2` walks ahead for two seconds) and the right stick's
  `LOOK_UP`, `LOOK_DOWN`, `LOOK_LEFT` and `LOOK_RIGHT` (the camera); and the `button` triggers' words (part 87):
  `JUMP`, `ATTACK`, `TALK` (or `USE`), `ITEMS`, `GUARD` and `RUN`.
- `mode`: prints the mode on (part 87), as `mode ID on | SETTINGS | follow way DEGREES | own eye X Y Z` (the
  hero's own camera, kept behind it), or `mode none`. `mode ID on` and `mode ID off`: a mode turned on or off as the
  event action does. `mode new` (in the editor): a mode where the view is, as the + menu's Mode puts one.
- `score`: prints the HUD's score and lives, this world's bests and the lists' picks (part 88), as `score LABEL
  SHOWN best N|none | lives LABEL N | bests NAME N, ... | picks LIST=PIECE ...` (`none` for each there isn't).
- `end`: prints a minigame's end screen (part 91), as `end mode ID won|lost | score LABEL N | best N|none [new] |
  prizes ... | ready|waiting`, or `end none`. `save N`: the game saved into slot N (1 to 4) of the test save file
  NEOPETS_SAVE_FILE (refused without it), with its quests, values and bests beside it; `load N`: slot N of it loaded
  as the Load page loads it (prints `loading slot N`). See "Winning and losing".
- `key KEY`: a key: a letter, `Enter`, `Escape`, `Insert`, `Delete`, `Tab`, `Space`, `Up`, `Down`, `Left`, `Right`,
  `F1` to `F12`.
- `log WORDS`: printed. `quit`: ends the game.
- `haze`: prints the haze the game chose (vector A the depth haze's colour and weight out of 128, B the tint's).
- `lights`: prints the hero's four light slots (type 1 ambient, 2 directional, 3 a point light such as a lamp;
  each one's weight and colour), and the light zone he takes them from.
- `hero`: prints where the hero is, as `hero at X Y Z` (to check he stands on something or stopped).
- `hero to X Y Z [look X Z]`: puts the hero there, facing +z (he lands on what is under him); with `look X Z`, facing
  that point with the camera put behind him (kept out of trunks), which is the way to aim a `shot`. A conversation
  left open is closed first with no answer, and the script says so: a question of two choices is answered with
  `pad CIRCLE` (the first) or `pad TRIANGLE` (the second), not Square, so Square presses at one leave it waiting.
- `np [N]`: sets the hero's Neopoints to N, and prints them (to try things that cost or pay Neopoints).
- `near R`: prints the level's collision shapes within R of the hero: its push boxes, spheres and primitives, and
  the placed objects' floors and walls (to see what a cut takes).
- `anims ID|hero`: prints the animation numbers added character ID (or the hero) has.
- `digs` (part 48): prints each dig site of the world as `dig ID PACK GROUP new|held|digging|dug marker on|off`, and
  the added items picked up for good (`taken WORLD ID`, as the saved game's progress keeps them).
- `petpet` (part 54): prints the hero's petpet (`petpet kind K type T T N F N at X Y Z`, or `petpet none`), each wild
  petpet of the world (`wild ID (added ID) type T at X Y Z state S fed true|false`) and each added one away (`away
  added ID of WORLD type T, ate at X Y Z`). `give ITEM [N]`: N (1) of item ITEM put in the hero's items, as a
  pickup puts them (a petpet's food to feed one: `give 150 3`). `games` prints a shrine as `shrine ID: running
  holding N of NEED hold MIN to MAX s score N`.
- The editor's sculpting (in a user's flat world): `sculpt on|off` (dragging in the view sculpts), `sculpt
  raise|lower|smooth|flatten|noise` (the brush), `sculpt size R` (how far it reaches from its middle), `sculpt
  strength S` (for raise, lower and noise the units a second its middle moves), `sculpt spacing CELL` (the
  terrain's points made CELL apart, the ground kept), `sculpt at X Z [SECONDS]` (the brush held there that long,
  1 s if not given, as one undo step; flatten draws to the height there), `sculpt clear` (the sculpted ground
  gone). `land X Z`: prints the ground's height and slope there, and whether it is too steep to walk up.
- The walking meshes (part 42; any world): `nav` prints the world's meshes (made first if they are being made: in a
  user's flat world how many, their triangles and the time they took; in a disc world its own); `nav on|off` draws
  them in the editor's view (each a colour of its own, its edges brighter; the Scene bar's Nav); `nav at X Z` prints
  the meshes holding that spot, their height there and which one a walker standing there takes; `nav route X Z X Z`
  prints the way a walker takes from the first spot to the second (triangles and length), or that there is none;
  `nav walkers` prints each character of the world that walks by a mesh, as `walker "NAME" at X Y Z mesh M
  triangle T` (or `no mesh`), to follow a walk.
- Where things are (part 68; any world): `query height X Z`, `query walk X Y Z X Y Z`, `query free X Y Z SIZE
  [RADIUS]`, `query near X Y Z R`, `query line X Y Z X Y Z` print `script: query ` and the answer's JSON, as
  `--level-query --json` gives it (Where things are, above), from the world the hero is in as it is now: its
  characters where they stand, its chests and breakables solid.
- Where the hero can go (part 74; in the editor): `reach` prints the map of the open world as the editor has it now,
  as `--level-reach` says it (`reach json`: its JSON lines, each as `script: reach {...}`); `reachshot FILE [X0 Z0 X1
  Z1]` takes its picture as `gridshot` takes the grid's; `solve` takes the pieces it can't get to as out of reach.
- The editor's plant brush (part 36; in any world): `plants on|off` (dragging in the view paints), `plants world PACK
  key KEY` (the plant it paints, as `--level-catalog foliage` lists them; its scales become the key's own), `plants
  size R` (how far it reaches from its middle), `plants density N` (plants on each 100 square units), `plants apart
  D` (the least space between two), `plants scale LO HI`, `plants at X Z [SECONDS]` (the brush held there that long,
  1 s if not given, as one undo step; prints how many painted plants the world has), `plants erase X Z [SECONDS]`
  (the brush's plants there taken away; a plants piece left with none goes). `project NAME`: the editor's Project
  panel shows its folder NAME (`project plants`, `project this world`), for a picture.
- The Project panel's search (part 44): `add search WORDS` (nothing after `search` clears it), `add everywhere
  on|off` (the search looks in every folder at once), `add solid on|off` (only models with solid parts), `add world
  PACK|any` (only disc world PACK's models, plants, ground textures, characters and the effects it places), `add
  print` (the tiles shown, to the log as `add window: NAME | WHAT IT IS`, with `| in FOLDER` when searching every
  folder), `add recent` (the Recent folder: the last things placed or picked, kept in the settings file; in a
  script's run a `level-editor.txt` in the levels folder). `add pick K` picks the shown tile K (0 the first) and `add
  choose` puts it ahead of the camera; `add stamp on|off` with `at U V`, `down` and `up` places the picked tile's
  thing at each click in the view.
- The editor's texture brush (part 40; in a user's flat world): `texture on|off` (dragging in the view paints),
  `texture world PACK group G [repeat S]` (it paints disc world PACK's ground texture G, as `--level-catalog texture`
  lists them), `texture look LOOK [repeat S]` (one of the floor's looks), `texture floor` (the floor's own look: it
  takes the layers away), `texture size R` (how far it reaches from its middle), `texture strength S` (how much of
  the way to all of it a second paints at its middle), `texture at X Z [SECONDS]` (the brush held there that long,
  1 s if not given, as one undo step; a look with no layer gets the next one), `texture erase X Z [SECONDS]` (the
  brush's look taken away there), `texture weights X Z` (prints each layer and how much of it lies there, 0 to 1),
  `texture read` (prints the ground textures read from the disc so far). For the picked paint: `paint texture PACK
  G [repeat S]`, `paint repeat S`, `paint soft E`, `paint look N` (a floor look again, by its number).
- The editor's clipboard, prefabs and world files (part 33): `clip copy` and `clip cut` (the pieces picked; `pick
  ID`, `pick also ID`), `clip paste [X Y Z]` (where they were copied, or their middle at X Y Z; prints the new ids),
  `clip print` (the clipboard's text), `prefab save [NAME]` (the pieces picked, named NAME, the main piece's name or
  "Prefab N"), `prefab place NAME X Y Z` (its middle there; prints the new ids), `world export` (this world to the
  worlds folder; prints the file), `world import NAME|FILE.world` (a new world from it, opened).
- The File menu (part 64): `file save` (keeps a version of the world in the levels folder's `versions/<world>/`,
  `<seconds>-saved.txt`), `file saveas` (one of your worlds copied as the next free world, "<name> copy", and opened),
  `file revert` (the last save put back), `file open WORLD` (goes there with the editor open), `file versions`
  (prints `versions of W: N | unsaved yes|no`, then each `version K: saved|opened | FILE`, the newest first),
  `file version K` (the K-th newest put back), `filemenu [on|off]` (the menu shown, for a picture). A version is a
  level file as written; `-opened` ones are the world as the editor first found it in a run, or before a batch of
  operations.
- `op {JSON}` (part 67): a batch of operations (one operation, or a list, on the rest of the line) on the world being
  edited, or on `"world": N`; prints each answer as `op {...}`, then the summary. An open editor reads the file
  again at once (one undo step). An operation's `"place"` (part 79) reads the world being played as it is now.
  `place WORDS` or `place {JSON}`: where a placement would put its pieces (as `--level-place`; nothing written),
  each answer printed as `place {...}`. `history` (the editor's own): prints `history undo N redo M | pieces ID ID ...`.
  `layout {JSON}` (part 83): a place laid out in big steps (as `--level-layout`, "Laying out a place" above) in the
  world being edited, or in `"world": N`; each answer printed as `layout {...}`; an open editor reads the file again
  at once.
  `propose {JSON}` and `proposal ...` (part 85): a batch kept as a proposal, and the proposal read, accepted,
  rejected, cleared or its panel clicked (Changes to look at first above).
- `quest read NAME` and `quest write {JSON}` (part 81): a quest of the world being edited read back as an outline,
  and an outline (on the rest of the line; `"world": N` for another world) compiled into it, as "Quests as outlines"
  above has them; each answer printed as `quest {...}`. An open editor reads the file again at once. `quest campaign
  read NAME` and `quest campaign write {JSON}` (or worlds' numbers with commas for `campaign`; part 124): a quest
  across worlds, as "Quests across worlds" above has it.
- `notes [campaign|WORLD] [read]`, `notes [campaign|WORLD] set|add|remove WORDS...` and `notes [campaign|WORLD]
  write [JSON]` (part 84): the story notes the world being edited is in read, or changed (The story notes above);
  each answer printed as `notes {...}`.
- `talk read CHARACTER` and `talk write {JSON}` (part 82): a character's talk in the world being edited read back as
  an outline, and an outline (on the rest of the line; `"world": N` for another world) compiled into its talk, as
  "Characters with a voice" above has them; each answer printed as `talk {...}`. An open editor reads the file again
  at once.
- `report` (part 78): the open world's level report as the editor has it now (The level report above; no picture,
  no bot, its tests listed but not run), a `script: report {...}` line each. `holds TEST [and TEST...]`: the
  level's tests, as an event's `if` has them, looked at in the game now, `script: holds {"test", "holds", "now"}`
  each (a world's script tests end with it; Tests kept with a world above). `filemenu tests`: File > Run this world's
  tests, as a click on it (`filemenu on` then shows how they went once they end).
- `eye`: prints where the camera is and the way it looks (to check a ride or a glide).
- `sounds`: prints the area sound bank, the music chosen (and what chose it: the world, a music zone or an event),
  the looping sounds events started, and each point's looping sound, playing or not (a hidden window's sound is
  off, so use `--show` to hear them start).
- The sound names (part 41): `sound name BANK CUE NAME` gives a sound your own name (nothing after the cue takes it
  away), `sound names` prints them, `sound play BANK CUE` plays one as the Sounds folder does (its bank read first;
  a hidden window has no sound, so it says "not started"). `musiczone` adds a music zone ahead of the camera.
- Building kits (part 56): `kits` prints each world's kit the Project has read so far (`kit WORLD AREA: 3 walls, 1
  floor, ...`; it reads the disc's worlds when the editor first opens, so `wait` before it); `project kits` (or
  `project walls`, `project floors`, `project roofs`, `project fences`, `project stairs`) shows them, `add world
  PACK` keeps one world's kit, and `add pick K` with `add choose` places one (solid by its box, snapped to the kit
  piece near it). `kit snap` snaps the picked kit piece to the kit pieces near it now (as a move of it does: its
  nearest corner, edge middle or top middle onto one of theirs within 1.25) and prints where it went; `kit snap
  off` and `kit snap on` turn kit snapping off and on.
- `climb ladder|wall|ceiling|ledge|line|anchor` (part 46): adds that climbing piece ahead of the camera, its front
  toward the camera (a wall, ceiling or ledge solid), as the + menu does.
- `puzzle block|plate|hitswitch|statue|gate|reaction` (part 53): adds that puzzle piece ahead of the camera, as the
  + menu does (a gate opened by the level's plates, hit switches and statues; a reaction of the picked added model
  and the next one). `puzzles`: prints each puzzle piece as it stands in play (a block where it is, a plate, switch
  or statue on or off, a statue's angle, a gate open, shut or moving, a reaction idle or reacting).
- `defeat`: every enemy and boss of the current world is defeated at once (the developer menu's defeat, to try a
  fight's ending and a `defeat` event without fighting it). `god`: the hero takes no harm (again: he does), to
  watch a fight without the game ending; deadly ground and deep water put him back where he last stood on dry
  ground instead of killing him (the play-test panel's God too). `fight`: prints whether a boss fight is going on, and
  how it stands.
- `townsfolk`: prints the current world's own characters, each as `townsfolk "NAME" at X Y Z` (the names
  `talk town` takes; streamed-in characters show here but not in the catalogue).
- `use ITEM [screen]`: the hero uses item ITEM as from the quick items (`screen`: from the item screen, with its "no"
  sound when the use is refused or a `used ... instead` event takes it). `party`: prints the hero played, the swap
  mode, whether a switch runs, the partner's health, both heroes' Mote words, weapons and shields, the Motes' charges
  and the statuses on the hero.
- `characters`: prints every character standing in the current world, the added ones too (marked `(added)`), each as
  `character "NAME" at X Y Z`, after a count of the added pieces by state (to check characters came, and walk).
- The editor's own (they wait until it is open): `pick ID` picks a piece, `pick also ID` picks another with it (the
  first stays the main one), `focus` looks at it, `reload` reads the file again.
- The editor's Timeline (pick an event first): `timeline` shows it (`timeline off` the Project again); `timeline at
  S` puts the playhead at S seconds and previews (the view through the shot up then, the added characters where the
  actions have them, the fade, the bars and the words over the view); `timeline play`, `timeline stop` (the view
  and the characters back); `timeline move I S` starts action I (its place in the list, from 0) at S seconds, the
  waits written again; `timeline keys` prints each key (`key I on ROW at S for L: WORDS`, `(holds)` when the
  actions after it wait for it) and, while previewing, the screen (`at S s: fade ... bars ... words ...`), the shot
  (`shot eye X Y Z looking X Y Z`, or `no shot up`) and each moved character (`character ID at X Y Z playing N`).
- The mouse: `at U V` puts it at that fraction of the window (0 0 the top left), `down` and `up` press and let go
  of its left button (`down right` and `up right` its right button: a right click on an option's button steps it
  back), `double` double-clicks there (a search box's double click picks its whole text). `tool move|rotate|scale` picks the handles and `grab x|y|z|px|py|pz|all` puts the mouse on
  one of them; then `down`, `move DX DY` (pixels) and `up` drag it.
- The grid: `grid STEP` sets the step moves snap to, `grid on|off` draws it or not, `snap on|off` makes moves and
  turns snap without Ctrl, `angle A` sets the turns' step (a script's grid starts at step 1, turns 15, off; it
  never changes the user's own settings). `quarter left|right` turns the picked a quarter round (the `[` and `]`
  keys). `fields K V` sets number K (0 to 8: position x y z, rotation, scale) to V on everything picked.
  `align x|y|z` lines the picked up with the main one; `spread x|y|z` spaces them evenly between the two at the
  ends (three or more); `copies N X Y Z` makes N copies of the picked piece, each X Y Z on from the one before.
  `measure` turns the measuring tool on or off (then `at` and `down` `up` twice set its ends) and `measure say`
  prints what it measured. `talk new` adds a conversation for the picked character; on the picked conversation, `talk add` adds
  a line, `talk del K` takes line K away and `talk line K WORDS` sets line K (counted from 1 down the Inspector's
  list) to WORDS, typed as a `node` line has them after its number. `quest new` adds a quest ahead of the camera;
  on the picked quest, `quest add` adds a step, `quest del K` takes step K away and `quest step K WORDS` sets step K
  (counted from 1 down the Inspector's list) to WORDS, typed as a `step` line has them after its number; `settings
  WORDS` sets its name, `side`, `about` and rewards.
- The flag browser (part 49): `flags` puts its tab in front (`flags off` the Project again), `flags show
  used|on|all` lists the flags this level uses or you noted, those on in the game, or all, `flags page N` turns to
  page N, `flags print` prints what it lists (`flag N on|off: game "...", level "...", meaning "...", note "..."` and
  `value NAME = N: level "...", meaning "...", note "..."`; `meaning` the story notes', part 84). `flag note N WORDS` and `value note NAME WORDS` set a note (no words take it away), kept in `flags.txt`.
- `quests` (in play): prints each quest of the saved game (`quest "NAME" under way|done step N`) and the journal's
  rows of yours (their words and marker); and for each one under way whose step is done in another world (part
  124), `way "NAME" step N in world W: piece ID of world HERE leads to world NEXT` (the marker's door or trip), or
  `... no way there from world HERE`. The journal and the map in a picture: `pad RIGHT` opens the journal,
  `pad LEFT` the map.
- The Hierarchy (part 43): `hierarchy` prints its rows, one `row DEPTH KIND ID "NAME"` each (the world at depth 0,
  KIND `world`, `object`, `scenery`, `group` or the piece's line word), with `hide` or `lock` for the row's own,
  `hidden` or `locked` for a group's (or the kind's layer), `shut` for a folded group and `picked`. `search WORDS`
  keeps the rows with all the words (a name, a kind, `group`, `hidden`, `locked`; `search` alone shows all).
  `group new [NAME]` makes a group of what is picked (prints its id), `group put ID... GROUP|top` puts pieces or
  groups in a group (or at the top), `group pick G` picks the group (its pieces), `ungroup G` takes the group away
  (what it held goes to the group it was in), `rename ID NAME` names a piece or a group, `hide ID [on|off]` and
  `lock ID [on|off]` set a piece's or group's own hide and lock (all of these as undo steps), `fold G [on|off]`
  folds a group's rows shut. The Layers: `layer hide|show WORD` (WORD a kind: `model`, `scenery`, `character`,
  `item`, `solid`, or a piece line's word such as `event` or `lamp`) hides or shows every piece of that kind in the
  editor's view (not the file's, no undo), `layers` prints each kind the level has, and `layers menu on|off` shows
  the Scene bar's Layers menu, for a picture.

A script that plays a level, reads a text box and takes pictures:

```text
world open 91003
view all
shot private/shots/before.png
play
wait 3
shot private/shots/arrived.png
# Read on through the text box an enter event shows.
pad SQUARE
wait 1
pad SQUARE
wait 2
shot private/shots/after.png
```

## Before you say a level is done

- `--level-check` shows no errors, and you have read the warnings.
- You looked at `--level-shot ... top` and `all`: things stand where you meant, on the floor, not inside each other.
- Characters that walk get there: no `--level-check` warning of a walk with no way, and `nav on` with a picture
  shows the walking mesh going where they go.
- You played it with a script: events run (the text boxes show), doors go where they should, rewards come. `test
  log` after it shows each event that ran, why, and its actions; `test watch` the values and quests they left.
- Talk, pickup and defeat events name added characters and items (defeat also bosses) by their ids; cameras and
  points exist.
- Values you test are set somewhere; quests you test or end are started somewhere.
- A quest across worlds: `--level-graph campaign` (The quest map) lists no problems, and its picture shows each step
  in the world you meant, reached from the step before.

## Worked example: a quest across worlds

The whole way from nothing to a quest that plays through. A mayor in a village wants a negg from the farm and a
black feather from the wood: three worlds of the user's, joined by doors. The files and commands below are run as
they stand by a check of this build (scripts/scenarios.py, "the guide's worked examples", with
scripts/guide_examples.py), so they work as written. Each file goes in the levels folder, private/levels. In an empty
levels folder the worlds come out as 91000, 91001 and 91002; if yours come out with other numbers, use those.

**Make the three worlds.**

```powershell
neopets-app --level-new "Village"
neopets-app --level-new "Farm"
neopets-app --level-new "Wood"
```

```text
91000 private/levels/91000.txt
91001 private/levels/91001.txt
91002 private/levels/91002.txt
```

**Write their files.** Each replaces what `--level-new` wrote. The village has the mayor (a guardsman's model:
`--level-catalog character 1026` lists world 1026's characters), a point the other worlds' doors arrive at, and a
door each way: a `touch` door goes as soon as the hero walks into it. The farm has the negg (item 153, a Speckled
Negg: `--level-catalog item` lists the items) and the wood the feather (item 78, a Black Feather). Choose items the
hero doesn't start with: a new game gives him his kit (`campaign` in a script prints it), and item 40, the Sword
Blade, is in it. The `name` lines give pieces the names the quest finds them by.

```text 91000.txt
neo-rs level 1
name "Village"
ground grass
sky 1
start at 0 0 -4
point 1 at 0 0 -4
add 2 character 1026 3 at 4 0 8 turn 180 0 0
name 2 "Mayor"
door 3 go 91001 1 touch at 20 0 0 size 2 4 6
door 4 go 91002 1 touch at -20 0 0 size 2 4 6
```

```text 91001.txt
neo-rs level 1
name "Farm"
ground grass
sky 1
start at -14 0 0
point 1 at -14 0 0
add 2 item 153 at 6 0 6
name 2 "Negg"
door 3 go 91000 1 touch at -20 0 0 size 2 4 6
```

```text 91002.txt
neo-rs level 1
name "Wood"
ground grass
sky 1
start at 14 0 0
point 1 at 14 0 0
add 2 item 78 at 0 0 14
name 2 "Feather"
door 3 go 91000 1 touch at 20 0 0 size 2 4 6
```

**Join them in a campaign** (A campaign, above), so the tools see them as one game that starts in the village:

```text campaign.txt
neo-rs campaign 1
name "The mayor's errands"
world 91000
world 91001
world 91002
start 91000
```

**Check them.**

```powershell
neopets-app --campaign-check
neopets-app --level-check 91000
neopets-app --level-check 91001
neopets-app --level-check 91002
```

```text
private/levels/campaign.txt:1: warning: no world's event rolls the credits (the campaign's end: an event's credits action)
0 errors, 0 warnings. World 91000 "Village": 1 character, 2 doors, 1 point
0 errors, 0 warnings. World 91001 "Farm": 1 door, 1 item, 1 point
0 errors, 0 warnings. World 91002 "Wood": 1 door, 1 item, 1 point
```

The campaign check warns that no world rolls the credits: this campaign has no end yet, which is fine while you
build it.

**Write the quest** as an outline (Quests as outlines, above): who gives it, then each step, the world it is done in
and what moves it on.

```json mayor.json
{"quest": "The mayor's negg", "about": "The mayor wants a negg from the farm and a black feather from the wood.",
 "reward": "money 100",
 "giver": {"world": 91000, "who": "Mayor", "say": ["Fetch me a negg and a feather?"]},
 "steps": [
   {"world": 91001, "text": "Fetch a negg at the farm", "marker": "Negg", "needs": {"if": ["item 153 >= 1"]}},
   {"world": 91002, "text": "Find a black feather in the wood", "marker": "Feather", "needs": {"if": ["item 78 >= 1"]}},
   {"world": 91000, "text": "Bring them to the mayor", "marker": "Mayor",
    "needs": {"talk": "Mayor", "bring": [[153, 1], [78, 1]]}, "say": ["Thank you!"]}]}
```

```powershell
neopets-app --level-quest campaign write private/levels/mayor.json
```

It answers with JSON: `"ok":true`, and for each world what it wrote. Each world's part is ordinary lines in its file.
The village now has the quest, its steps, and the mayor's two talks:

```text now 91000.txt
neo-rs level 1
name "Village"
ground grass
sky 1
start at 0 0 -4
point 1 at 0 0 -4
add 2 character 1026 3 at 4 0 8 turn 180 0 0
name 2 "Mayor"
door 3 go 91001 1 touch at 20 0 0 size 2 4 6
door 4 go 91002 1 touch at -20 0 0 size 2 4 6
quest 5 "The mayor's negg" about "The mayor wants a negg from the farm and a black feather from the wood." reward money 100 at 4 2 8
step 5 1 "Fetch a negg at the farm" in 91001 marker 2
step 5 2 "Find a black feather in the wood" in 91002 marker 2
step 5 3 "Bring them to the mayor" marker 2
talk 6 2 at 4 2.5 8 if quest "The mayor's negg" new
node 6 1 "Mayor" "Fetch me a negg and a feather?" do step "The mayor's negg" 1
talk 7 2 at 4 2.5 8 if item 153 >= 1 and item 78 >= 1 and step "The mayor's negg" = 3
node 7 1 "Mayor" "Thank you!" do take 153 1; take 78 1; step "The mayor's negg" next
```

Why `if` and not `pickup`: with `"needs": {"pickup": "Negg"}` the solver warns that the quest can be locked for
good. A hero who picks the negg up before he talks to the mayor has used the pickup up (a pickup happens once), so
nothing moves the quest on later. `"if": ["item 153 >= 1"]` moves it on whenever he holds a negg, picked up before
or after.

**Check it again, and solve it.**

```powershell
neopets-app --level-check 91001
neopets-app --level-solve campaign
```

```text
private/levels/91001.txt:10: warning: event 4 moves quest "The mayor's negg" on a step, but no quest line of this level gives it steps
private/levels/91001.txt:10: warning: quest "The mayor's negg" never starts: event 4 (when) would start it
0 errors, 2 warnings. World 91001 "Farm": 1 door, 1 event, 1 item, 1 point (1 event actions)
worlds 91000, 91001, 91002: can be finished
the way through:
  1. come into world 91000
  2. talk to Mayor (id 2): quest "The mayor's negg" step 1
  3. go through door 3 to point 1 of world 91001: now in world 91001
  4. pick up Negg (id 2): quest "The mayor's negg" step 2, item 153 held 1
  5. go through door 3 to point 1 of world 91000: now in world 91000
  6. go through door 4 to point 1 of world 91002: now in world 91002
  7. pick up Feather (id 2): quest "The mayor's negg" step 3, item 78 held 1
  8. go through door 3 to point 1 of world 91000: now in world 91000
  9. talk to Mayor (id 2): quest "The mayor's negg" done, item 78 held 0, item 153 held 0
quest "The mayor's negg" (quest 5 in world 91000): can be finished
```

A world checked alone doesn't know the other two. The farm's check warns that its event moves on a quest whose quest
line no level has, and that the quest never starts: both are in the village. The village's check, likewise, warns
that nothing gives the negg its talk asks for. The campaign's solve sees the three worlds together, and it is the
check that counts here: it can be finished, in this order, and nothing can lock it.

**Play it** with a script (Scripts, above). `campaign new` starts the campaign's new game in the village; `hero to`
puts the hero somewhere (and through a door he is put into); `pad SQUARE` talks and picks up; `holds` prints whether
a test holds now.

```text play.txt
campaign new
wait 8
hero to 4 0 5.5
wait 1
pad SQUARE
wait 2
pad SQUARE
wait 2
holds step "The mayor's negg" = 1
hero to 20 0 0
wait 10
hero to 6 0 6
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
holds step "The mayor's negg" = 2 and item 153 >= 1
hero to -20 0 0
wait 10
hero to -20 0 0
wait 10
hero to 0 0 14
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
pad SQUARE
wait 3
holds step "The mayor's negg" = 3 and item 78 >= 1
hero to 20 0 0
wait 10
hero to 4 0 5.5
wait 1
pad SQUARE
wait 2
pad SQUARE
wait 2
holds quest "The mayor's negg" done
quit
```

```powershell
neopets-app --level-script private/levels/play.txt
```

```text
script: holds {"holds":true,"now":"quest \"The mayor's negg\" is on step 1","test":"step \"The mayor's negg\" = 1"}
script: holds {"holds":true,"now":"quest \"The mayor's negg\" is on step 2","test":"step \"The mayor's negg\" = 2"}
script: holds {"holds":true,"now":"the hero holds 1 of item 153","test":"item 153 >= 1"}
script: holds {"holds":true,"now":"quest \"The mayor's negg\" is on step 3","test":"step \"The mayor's negg\" = 3"}
script: holds {"holds":true,"now":"the hero holds 1 of item 78","test":"item 78 >= 1"}
script: holds {"holds":true,"now":"quest \"The mayor's negg\" is done","test":"quest \"The mayor's negg\" done"}
```

Every test holds: the quest is given, moved on in the farm and in the wood, and done at the mayor's. That is the
loop's last step; what's left is to look (`--level-graph campaign` draws the quest map, `--level-shot` each world)
and to make the worlds look like places, as the next example does.

## Worked example: a dressed village

A village laid out in a few big steps and dressed like the game's Meridell Village (world 1023): its buildings copied
onto the plots, a wood of its trees round it, its sky, haze and music. Run after the example above, the world is 91003.

**Make the world and lay it out** (Laying out a place, above): a gentle hill, two streets crossing with six plots for
houses beside them, and a dirt path out from the end of the long street.

```powershell
neopets-app --level-new "Little Meridell"
```

```json village.json
{"steps": [
  {"step": "ground", "describe": "hill northeast low", "cell": 4},
  {"step": "sketch", "at": [0, 0], "cell": 4, "street": {"look": "cobbles", "width": 4},
   "grid": ["............|............", "............|............", "............|............", "............|............",
            "------------+------------",
            "............|............", "............|............", "............|............", "............|............"],
   "plots": {"size": [20, 16], "gap": 2, "every": 23}},
  {"step": "path", "from": [50, 0], "to": [62, 34], "look": "dirt", "width": 2}],
 "reach": false}
```

```powershell
neopets-app --level-layout 91003 private/levels/village.json
neopets-app --level-looks 91003 like 1023
```

```text
bare: 2860 square units with nothing on them farther than 10 from anything at [25.0,0.0,31.0]
bare: 216 square units with nothing on them farther than 10 from anything at [7.0,0.0,-15.0]
```

The looks find it bare, as it is: streets and plots with nothing on them.

**Dress it like Meridell Village** (Dressed like the game, above). The dressing takes the village's sky, haze and
music, copies one of its buildings onto each plot (with an invisible solid box round it), puts fences and bushes by
the streets and paths, and a belt of its commonest tree round the place. `--seed` makes the same choices each time.

```powershell
neopets-app --level-dress 91003 like 1023 --seed 5
neopets-app --level-looks 91003 like 1023
neopets-app --level-check 91003
```

```text
"copy":"world 1023's building at 127.16 355.8","footprint":[17.0,11.62],"high":11.6,"house":"House 1"
"counts":{"bare":0,"dark":0,"floating":0,"inside":0,"sunken":0,"too_even":0},"findings":0
0 errors, 0 warnings. World 91003 "Little Meridell": 6 paints, 3 paths, 12 plants, 6 points, 28 scenerys, 6 walls
```

Each copied house is a line like the first (the building it copies, its footprint and height on the plot). The
looks find nothing left: no bare ground, nothing floating, sunk or inside something else. When they do find a
bare patch, each finding gives the command that dresses just that box.

**Look at it and walk it.** A picture from straight above with a grid, then the hero on the street, looking along it:

```text walk.txt
world open 91003
play
test panel off
hero to -26 0 -2
wait 4
shot private/shots/village-street.png
quit
```

```powershell
neopets-app --level-shot 91003 grid private/shots/village-grid.png
neopets-app --level-script private/levels/walk.txt
```

Open both pictures and look: houses on the plots facing the streets, the trees round the edge, nothing floating or
sunk. From here, go round the loop again: a door into a house (`--level-interior`), people in the streets, a quest.
