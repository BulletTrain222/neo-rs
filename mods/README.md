# Mods

Put each mod in its own folder here, then open **Options → Mods** in the game (or choose
**Reload mods** there if the game is running). The Mods page lists every mod folder it finds,
switches each one on or off, and sets the load order: where two mods change the same thing,
the one lower in the list wins. A new folder joins the end of the list, switched off.

Your choices are saved in `private/mods.txt`. Start the game with `--no-mods` to run once with
every mod off (your choices are kept), for example when a mod stops the game from starting.

## mod.txt

A folder is a mod when it has a `mod.txt`: plain text, one `key = value` per line, `#` starts a
comment line. Only `name` is required.

```
name = Brighter Sky
version = 1.0
author = Your name
description = A brighter blue sky over Meridell.
type = cosmetic
adds = texture
```

- `type`: `cosmetic` (changes only the look or the sound; the default) or `gameplay` (changes
  how the game plays). Achievements and the leaderboard, when they come, will count a run with
  a gameplay mod switched on as modded.
- `adds`: what the mod adds, separated by commas. **This version cannot load anything a mod adds
  yet**: the Mods page lists such mods and says so.

The Mods page shows a mod as **Broken** (and keeps it off) when its `mod.txt` has no name, is not
UTF-8 text, or is larger than 64 KB. Its help line lists any other problems it found.

## Built-in mods

Some mods come with the game and are on the Mods page's **Built-in** tab:

- **Input display:** player 1's buttons and sticks on an Xbox-style controller in a corner of
  the screen, lit while held, for videos and speedruns. Its corner, its size and what its face
  buttons show (the Xbox letters or the PlayStation shapes) can be chosen there.
- **Speedrun timer:** a clock in the top right of the screen, with no background. A run starts
  with a new game and ends at the credits. Loading a save makes no run, but Continue after a game
  over keeps the run going (the clock keeps its time). It splits when a quest
  is done and when a boss is beaten; each split shows its time, your best time for it and the
  difference, green when faster and red when slower. Your best whole run is under the clock. **Cutscenes** chooses whether the clock
  runs through the story scenes and movies (Included, the default) or stops for them (Left out).
  **Best times** forgets your best times (press it twice). They are kept in
  `private/speedrun.txt`.
- **Extra save slots:** the load and save screens show 8 save slots instead of the original's 4,
  and 4 more each time they are all used, with no limit.
  Saves in slots 5 to 8 stay in the save file while it is off and come back when it is on.
- **Readable signs:** the signposts' boards show the words their Examine prompt gives, in the
  game's own lettering, instead of the made-up script painted on them. The words are read from
  your disc when a world loads. Shop signs (pictures) and gravestones keep their look.
- **Whinny riding:** Square beside a Whinny in the fields gets on its back, and the stick rides
  it, faster than running. Square again gets off. While riding there is no attacking, jumping,
  doors, talking or saving; a hit or a cutscene gets you off. One player only: it is off in
  co-op. A Whinny ridden away from its field runs back to it.
- **Whinny races:** a door in the cliff north of the tents beside the spin wheel in Meridell
  Village, at the end of a dirt path, leads to a racetrack in the countryside. The door is the
  arched wooden door of Meridell's houses. The track is closed in by Meridell's cliffs, with a
  dense wood of the Farm Road's pines, a big lake in the middle, boulders all round and a white
  finish line. Square beside the bookie there opens the betting screen, drawn in the game's own
  box: pick
  one of six Whinnies (Red, Blue, Green, Purple, Pink or White) and bet 50 NP on it: it pays
  back 200 NP when it comes 1st, 125 NP for 2nd and 75 NP for 3rd. Then they race one
  lap of about 45 to 60 seconds, the camera on the one in front (Left and Right watch another,
  Up goes back to the one in front); their speeds are drawn again every race. Along the track,
  before the finish line, a path leads to the **Crokabek Shoot**: Roberta shoots at Crokabeks
  flying across the cliff, three shots a flight, in rounds of ten that get faster. It is free to
  play and pays Neopoints for the score. Not while playing online.
- **Stacked health bars:** every monster's health bar stacks at the bottom of the screen, up to
  three.
- **Play as:** Tor, Roberta or both look like someone else: Lucy, Papa Hubert, King Skarl, the
  Black Knight, the Darkest Faerie, Vanity, Spite or Malice. They hold the hero's sword, shield
  or wand (the Black Knight his own sword), in a size you can choose. Only the look changes.
- **Strafe lock-on:** holding strafe (L2) locks onto the enemy nearest the middle of the view,
  with an arrow over it. The hero circles it, attacks turn to it and the camera stays behind the
  hero. Let go and press again within a second to move to the next enemy.

## Rules

- A mod holds files only. No code from a mod is run.
- Never put anything taken from the game disc in a mod, and only share mods you have the right
  to share. The game's own content always comes from your ISO.
- Everything in this folder except this file is ignored by Git.

None of this is in the original game.
