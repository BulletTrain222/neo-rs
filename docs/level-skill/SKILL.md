---
name: neo-rs-levels
description: Make or change levels for neo-rs (the Neopets: The Darkest Faerie rewrite) with its level tools - worlds, quests, quests across worlds, villages dressed like the game's - by the loop make, look, check, play, fix. Use when asked to build, edit, check or play-test one of the user's worlds or a campaign of them.
---

# Making levels for neo-rs

The game's level tools are `neopets-app --level-...` commands and an MCP server with the same tools
(`neopets-app --mcp`). The whole guide is `neopets-app --level-help` (docs/LEVEL-AI.md); every MCP tool with its
arguments is in docs/LEVEL-AI-TOOLS.md (`neopets-app --level-tools`). Read the guide's "Start here" first, and the
section for what you are making before you write it.

## The loop

Work in small steps, and go round the loop after each one:

1. **Make**: `neopets-app --level-new "NAME"` prints a new world's number and file (the user's worlds are 91000 to
   91999, in private/levels). Write its file by hand (the guide's lines), or change it by operations
   (`neopets-app --level-op WORLD FILE.json`, all or none). Look numbers up with `neopets-app --level-catalog`; never
   guess a number.
2. **Look**: `neopets-app --level-shot WORLD grid OUT.png` (from above, with ids and a grid) or `... top`, `... all`,
   `... X Y Z X Y Z`. Open the picture and look at it.
3. **Check**: `neopets-app --level-check WORLD` (every error and warning by line, with its fix);
   `neopets-app --level-solve WORLD` (can it be finished, and can it be locked); for quests across worlds a campaign
   (`--level-solve campaign`, `--level-graph campaign`).
4. **Play**: a script of the editor's commands (`world open WORLD`, `play`, `hero to X Y Z`, `pad SQUARE`,
   `holds TEST`, `shot FILE`), run with `neopets-app --level-script FILE`.
5. **Fix** what any of them found, then look, check and play again.

## Rules

- The level file's first line is `neo-rs level 1`. Fix every error; read every warning.
- Add `--json` to a command for one JSON object a line.
- Over MCP, the same steps are `world_new`, `world_write`/`world_change`, `picture`, `check`, `solve`, `run_script`.
- A level is done when the guide's list "Before you say a level is done" holds.
- The two worked examples at the end of the guide go the whole way from nothing: a quest across three worlds, and a
  village dressed like Meridell Village.
