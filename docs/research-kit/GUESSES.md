# Our guesses and stand-ins (Part C of DECOMPILE_PLAN.md)

Written from docs/STATUS.md by the clean side on 2026-11-28: every sentence of a STATUS entry that marks a build choice,
a stand-in or something unverified, under the entry it comes from. STATUS is a log, so some of these were settled by a
later entry or spec; say so where you can see it. Answer by number in ANSWERS.md: "same as the original",
"the original does ... (SPEC section)", "settled already (where)" or "no evidence".

## Hero locomotion (SPEC-0033, SPEC-0040; M7 groundwork)
- G-001: Unverified (R-0011): the hero routine's own gates;
- G-002: the 0.25 step height that keeps low edges from blocking is this build's choice;

## Doors (SPEC-0006 Doors, Door prompt and confirm, Hero placement, Interior entry steps; SPEC-0028 section 13)
- G-003: Unverified: the hero's touch test (R-0012);

## Navigation and the Whinny round-up (SPEC-0018 Navigation meshes and queries; SPEC-0056 Navigation step, Route step, Route table, Wall confinement, Blocked flag, Travel by root motion; SPEC-0029 Behaviors 2b and 5; SPEC-0049 item 6)
- G-004: This build's choices, labelled: a random point on a mesh is a uniformly drawn triangle's centroid;

## Enemy projectiles (SPEC-0029 Behaviors 9 and 13; SPEC-0038 Behavior 13, state 2; SPEC-0005 table B release bit)
- G-005: Live shots are drawn as small plain cubes (a stand-in: the flight effects of SPEC-0034 are not implemented;

## World items, drops and pickups (SPEC-0021 World items, Drop and money flow, Pickup dispatch and the luck gate, Pickup timing gate, Pickup, Auto-collect, Coin pickups, Wallet; SPEC-0006 Kind 8; SPEC-0038 Behavior 34 part B)
- G-006: Items are drawn as small plain markers (a stand-in for the item display models).

## Equipment and the item screen (SPEC-0021 Equipment families and ranking, Party inventory lists, Equipment slots, Using an equipped item; SPEC-0035 sections 9c, 14.1 and 14.2; SPEC-0023 section 34)
- G-007: Unverified: the empty-cell rule, the Mote picker's directions and the hero order of the codes (R-0031).

## Tor's Mote power-attack objects (SPEC-0036 Charm attack hits, Object pairing, Ten-slot timed lists, Hurt shapes body cylinder, Power-ready check)
- G-008: Unverified or not done: the Wind and Nova centres stay at the spawn point (hero position plus facing x reach;
- G-009: the spec does not say where +0x80 goes, R-0033), the orbit starts along the facing at the hero's feet height (R-0033), the 0.2 step toward a target, the family A objects (163, 165, 172) and Shadow 169 and Sun 171 (sizes open, R-0033), the Lava fire status and the other status requests (the enemy status apply of SPEC-0029 Behavior 27 is not built), the effects (the objects are not drawn) and the breakable walks.

## Mote panel re-arms and shot reductions (SPEC-0023 section 4 re-arms; SPEC-0029 Behavior 9 hit on the hero; SPEC-0036 Enemy attack damage to a hero)
- G-010: Unverified: the four HUD timers of a failed power-ready check, the shot shield rule's details, the reflection's charge and element test, and the strike's curse scale (R-0034).

## The live petpet (SPEC-0047 Layout pet type to kind, Packages by kind, Kind multipliers, Activation by type, Spawn, Scene start restore, Save, Class 34, Passive bonuses; SPEC-0025 petpet fields)
- G-011: Unverified or not done: feeding and wild petpets (class 33), the strike and food reservation, class 20, the HUD petpet panel and meter draw (its gate, R-0035), the script query's readers (packs 758 and 1300 are not built), the bumped recovery and the nearby-character response, the act-start removal, and how the petpet behaves across world changes (it follows and is placed 7 units ahead when over 60 units away;

## Wild petpets, feeding and the petpet panel (SPEC-0047 Acquisition, State selection, States, Strike, Hit value and score, Spawn, Activation by id, Feeding a petpet; SPEC-0022 Feed petpet; SPEC-0023 sections 2 and 7; SPEC-0036 Hittable predicate tests 4 and 5)
- G-012: Unverified or not built: which item the feed uses (the selected quick item is used), whether a wild petpet's roam centres on the hero, the roam wait range, the reach test (food always counts as reachable), slot 38's value (SPEC-0023 and SPEC-0035 differ;

## First playtest round (2026-10-27)
- G-013: (3) **Farm ladder:** the box primitives are skipped in state 41 (this build's choice, R-0108): the barn wall's box undid the mount every tick.

## Hero shot world contact (SPEC-0036 Roberta's shots, Ground test and World contact; SPEC-0031 Weapon hits on the world)
- G-014: The spec says only that the entry's surface code drives a ground-cue lookup, so the table is this build's reading.

## Animated-object sounds (SPEC-0030 row 224; SPEC-0031 Animated-object sounds)
- G-015: The object's rest position stands in for its reference centre (+0x180).

## Texture flipbooks (SPEC-0003 Sub-texture frame addressing, UV mode 3)
- G-016: This stands in for the GS region repeat, so the mesh's UVs are taken to lie in cell 0.

## Second pass on held items and attachments
- G-017: Unverified: side by side against the original.

## Movie player shell
- G-018: Placeholder, not verified gameplay: each movie is a black screen with its name and time left, because no spec describes the Bink stream (R-0112, asked: container index, video and audio bitstreams, codec table locations).

## More movie calls
- G-019: the spec gives no site detail), 23 (1324's plate puzzle, not built) and 65 (1394;

## Element-sealed chests (SPEC-0048 Element gate on hits).
- G-020: Unverified: not yet watched in game;

## Thorn hazards (SPEC-0011 Main-loop launches, Thorn hits; SPEC-0029 Layout 1a).
- G-021: Unverified: not watched in the fight;

## Immunity block one-shots (SPEC-0036 Status display and cues, Immunity block).
- G-022: Unverified: not watched in game.

## Counter-attack choice (SPEC-0038 Behavior 14; Layout section 5).
- G-023: Unverified: not watched in a fight.

## Distance-hide gate and state 14 (SPEC-0038 Behaviors 24 and 38).
- G-024: Distances are 3D here (the spec does not say horizontal).
- G-025: Unverified: not watched in game.

## Attack manager and wait in line (SPEC-0038 Behavior 45).
- G-026: Unverified: not watched in a fight (fights with several enemies now hold most of them back).

## Cloud Beast test spawn and stand-in models (SPEC-0010 Placement and reachability, Test spawn; placeholder art).
- G-027: **Cloud Beast test spawn and stand-in models (SPEC-0010 Placement and reachability, Test spawn;
- G-028: They are drawn with `placeholder` stand-ins, this build's own procedural art and not recovered assets: the boss as a white storm cloud (puffs over a grey underside, two dark eyes with brows, a frown, floating 2.0 above its ground point, sized to the row's radius 3.0 and height 3.5) and the companion as a small yellow lightning orb in a ring of dark puffs, riding 3.4 above the boss's body (the rig contract's bone 1...
- G-029: Seen: a screenshot in 909 with the stand-ins in front of Tor.
- G-030: Test: the stand-in meshes are well formed.

## Cloud Beast fight (SPEC-0010; cut content, finished here with guesses where the disc has nothing).
- G-031: the stand-in effects (definitions 447 to 454 are missing): a translucent column for the gust, a bright core in a yellow glow per beam, glowing spheres for the balls, a pulsing dome for the shock, short sparks for bursts and reply hits;

## Cloud Beast follow-ups (guesses, cut content).
- G-032: The stand-in models take the hit flash (their rigid parts are recoloured while the flash runs, as skinned characters' parts are).
- G-033: Unverified: the menu spawn was not clicked through in game;

## Cloud Beast defeat (guesses, cut content: the spec gives no aftermath).
- G-034: **Cloud Beast defeat (guesses, cut content: the spec gives no aftermath).** At the defeat the boss drops 200 Neopoints in coins and the Wind Mote (167, whose pickup text likens it to a tiny thundercloud) at its ground point through the item spawner;
- G-035: the stand-in cloud and its companion shrink and sink over the first two seconds of their corpse timers (each with its own row's timer) instead of standing frozen.

## Cloud Beast gaps closed (SPEC-0010 Companion; stand-in body).
- G-036: stand-in body).** `Character::stand_in_body` gives the floating stand-in's body cylinder (the row's radius 3.0 and height 3.5, its base raised by the 2.0 hover), now used by every hit path that had read the ground-level body or the (missing) rig: Tor's swing (as before), Roberta's shot contact (the shot sphere against that cylinder), her homing aim point and the target pick's aim point (the body's centre instead o...
- G-037: Unverified: Roberta was not driven against the boss in game (her two-hero mode needs story flags that also start the Juppie arena's own scenes);

## Confused enemies (SPEC-0029 Behavior 27.2 step 7; SPEC-0038 Behavior 44 outer 11).
- G-038: Unverified: not watched in game.

## Reanimating enemies (SPEC-0038 Behaviors 34 and 35).
- G-039: Unverified: not watched in game (the countdown is minutes long).

## Alarm groups (SPEC-0038 Behaviors 2 step 5, 3 and 5).
- G-040: Unverified: alarm groups not watched in game.

## Hero head look (SPEC-0040 Behavior 23A mode 0; SPEC-0005 word A bit 13).
- G-041: this build's single rotation stands in for it), Roberta's hair chains after the look.

## Plague Serpent neck look (SPEC-0040 Behavior 23A mode 1; SPEC-0016 6A, Medium-High).
- G-042: Unverified: in a trace of pack 735 (the fight started with level state 8) the serpent never reached its idle state without the hero fighting, so the neck was not seen;

## Developer-menu boss fights (this build's tool; SPEC-0035 start-point confirm, SPEC-0049 and SPEC-0024 tables 11 and 12, SPEC-0058 walkthrough, SPEC-0062 atlas).
- G-043: Unverified: the menu entry was not clicked in the window;

## Spec update, target points (SPEC-0040 Behavior 20 item 6 and Open question 210, R-0102).
- G-044: **Spec update, target points (SPEC-0040 Behavior 20 item 6 and Open question 210, R-0102).** The Cloud Beast's target point is now its controller's override, the companion's pose point 1 (the stand-in's orb), and Roberta's homing shots and the hero's head look aim at the shared target point (render attachment point 7, the spec's default;

## Pack 1393's guard rooms (SPEC-0044 1393; R-0090 and R-0105; High for the room structure, Medium for the rules).
- G-045: New host call SetAI_Behavior (`AiBehavior`): it ends script control and returns an enemy to its think start (a stand-in for the unrecovered patrol data);
- G-046: Unverified in play.

## Spec update, locomotion (SPEC-0033 States 37 and 38, Top-edge hang, test vector 148).
- G-047: Unverified in play.

## TriggerBaggus (SPEC-0030 row 64; R-0116; Medium-High).
- G-048: Unverified in play.

## The bars' loss effects (SPEC-0023 section 3, Loss response; SPEC-0034 Fixed users of group 3; R-0116 part 2; High for the rule, Medium for the projection).
- G-049: this build's reading).
- G-050: this build keeps the step-0 ids as a labelled stand-in so her shots are seen, and new request R-0120 asks what the original draws.
- G-051: Unverified in play (the loss effect has not been looked at on screen).

## The Rope Gun (SPEC-0036 Right-stick aim mode; SPEC-0033 State 27 and Aim and anchor selection; SPEC-0030 row 126; High for the rules, stand-ins marked).
- G-052: High for the rules, stand-ins marked).** New `neopets_sim::rope`: the aim mode (starts when the right stick's Y is pushed in state 1, or in attack sub-states 1, 9 and 14 with the retained R2 choice;
- G-053: Drawn: a thin gold cylinder from M to the endpoint (stand-in for model key 159's repeated segments).
- G-054: Stand-ins (R-0121): the sight sweep tests each sampled cell's frame records against the line stopped 1.0 short;

## No shadows from effects (user report; the user found the cause: the dust puffs of the hero's walk).
- G-055: The effect batches (smoke, fire, dust, sparks and every other particle), the swing trails, the held-item glows, the Cloud Beast's stand-in effects, the shot markers and the rope strand are now marked as not casting.

## The Rogue's attack cadence (SPEC-0038 Behaviors 7 and 13, SPEC-0005 Playback 1a; user report: the Rogue attacked too rarely).
- G-056: Unverified against the original.

## The softlock after an arena round (SPEC-0027 Camera initialisation, SPEC-0030 row 294; user report: the game locks up after the Rogue fight).
- G-057: Unverified against the original: whether the original's hero hold survives the load (the arena return in 1023 then waits 2.5 s with the hero free in this build).

## Cloud Beast test stage (this build's test tool and own art, not the original's; user request: a flat world to fight the cut Cloud Beast in, with what the fight needs).
- G-058: the hero stands at the origin, and the Cloud Beast spawns on its stand-in ring of radius 16 with the hero in the middle.

## Faerie Sisters, Plague Serpent and Undead Draik against their build guides (SPEC-0011 Hero actions; SPEC-0016 Hero actions; SPEC-0029 G11; SPEC-0036 Hittable predicate and Quick-shot payment).
- G-059: the shared bone test stands in), the shot bounce off a guarding knight or Draik, the Serpent's shot strike using the melee damage query, and the guides' tick-level timelines.

## Plague Serpent arena, module 735 (SPEC-0044 735 Intro, Platform-time thread, Breaker thread; SPEC-0016).
- G-060: Where the hero stands in this fight (the bite gate needs feet above 115.0) is open in SPEC-0016 and SPEC-0044, so the placement is not guessed: asked as R-0125.

## Boss guide leftovers (SPEC-0011 item 7, SPEC-0016 Hero actions, SPEC-0014 Hero actions).
- G-061: **Boss guide leftovers (SPEC-0011 item 7, SPEC-0016 Hero actions, SPEC-0014 Hero actions).** `Character::hit_body` gives the body a hero swing or shot is tested against instead of the bone capsules: the Cloud Beast stand-in's as before, and a Faerie Sister's own cylinders (melee: radius 3.0, height 6.0 standing on her position;

## Prepass glitch fixed; Roberta's hair drawn (this build's choice pending R-0128).
- G-062: Roberta's hair drawn (this build's choice pending R-0128).** Bevy's depth prepass tests only the material and texture alpha, not the vertex alpha, so a Mask(0.5) surface cut by its vertex alpha wrote depth and showed a black hole wherever the sun or ambient occlusion put a prepass on.

## Cloud Beast stand-in: the Cloudbreaker (this build's own art, after the user's concept sheet "Concept 07 â€” Cloudbreaker"; no spec art exists, SPEC-0010 Placement and reachability).
- G-063: **Cloud Beast stand-in: the Cloudbreaker (this build's own art, after the user's concept sheet "Concept 07 â€” Cloudbreaker";
- G-064: The hurt cylinder and the stand-in's size follow the row as before.

## The user's own Cloud Beast model (this build's option; no spec art exists).
- G-065: The model is centred, stood on the ground, scaled to reach just under the companion's ride height, turned by NEOPETS_CLOUD_MODEL_YAW degrees (default 0, the file's +z the front), given smooth normals and coloured lavender with the stand-in's key-light shading.
- G-066: Screenshot on the test stage (NEOPETS_DEV_BOSS=12, NEOPETS_CLOUD_RING=12): the golem stands in the arena with the companion over its head.

## Item page: equipped icons and Quest items (user report: the sword, shield and picked-up items such as the bucket and wrench are not seen on the item page).
- G-067: **Item page: equipped icons and Quest items (user report: the sword, shield and picked-up items such as the bucket and wrench are not seen on the item page).** Build choice per SPEC-0035 section 14.1 (HUD lines) and SPEC-0023 section 11 (R-0020): element 0xBE's three icons (nodes with handler 9, args 0/1/2) show the art of the equipped weapon, body and shield (the child of key 0x9F at the item id, drawn into the 6...
- G-068: Unverified against the original: the icon scale in the orbs, the Quest tab's order and scrolling, and whether the original shows emblems there.

## Arena Rogue missing from a loaded save (user report: the Rogue never shows up when playing from save slot 4).
- G-069: Unverified: which 1023 step issues the late unload (the old world's script is not stopped at the replacement;

## Quest-items tab scrolling (SPEC-0035 section 14.1; build choice until R-0130).
- G-070: build choice until R-0130).** The cursor was moved inside the 20 cells only, so a player holding more than 20 quest items (73 category-7 items exist on disc) could not reach the rest.

## Werelupe King's boomerang frame (SPEC-0019 Boomerang flight, thrown model frame, Medium-High).
- G-071: Build choice: the model's third axis lies along the flight, the reference axis (made perpendicular) is its second.

## Spore Monster seeds (user report: the Spore Monster spits out attacks with missing textures).
- G-072: **Spore Monster seeds (user report: the Spore Monster spits out attacks with missing textures).** The seed (a kind-8 lobbed summon, visual kind 23) has all six effect ids -1 (traced in 934 near (-1266, 977): NEOPETS_TRACE_SHOTS prints each new pool shot's kind, visual kind and effect ids), so this build drew its stand-in marker, a plain yellow cube.

## Cloud Beast moves (this build's own rig and animation, not the original's; user request 2026-11-20 to put a lot of effort into the fight; SPEC-0010 has no model, skeleton or clips).
- G-073: Each stand-in clip of the controller (`Cloud::clip`) has its own pose, eased in: idle breathing and a tail swish;
- G-074: the companion keeps its stand-in model.
- G-075: Unverified: none of these poses are the original's (it has none);

## Cloud Beast, the designed fight (SPEC-0010 build guide; user request to rework the cut boss as its makers meant it).
- G-076: New stand-in effects (the disc lacks definitions 447 to 457): jagged lightning (eight thin segments re-drawn every 3 ticks in a glow), yellow for the first beam and pale cyan for the second (the reflected or wall-bounced beam) so a successful reflect reads;

## Pass 1 and the pass-0 environment map on characters (SPEC-0003 How a pass is drawn, UV modes).
- G-077: Unverified on screen: a census (`NEOPETS_TRACE_RIG` on about 60 packs, `NEOPETS_TRACE_PASS1` with Tor and Roberta) found no region character or starting outfit with a pass-1 or environment-mapped part, so the layer was not seen drawn;

## Every boss fight traced past its defeat (user request: does the game soft-lock after a boss; this build's tools, two game fixes).
- G-078: the Cloud Beast stand-in defeat.

## Pass 1 on foliage, the shorter boss box, and the sweep after the boss work (SPEC-0003 How a pass is drawn; this build's tools).
- G-079: Unverified on screen: a census (`NEOPETS_TRACE_PASS1`, 52 packs' foliage) found no foliage model with a pass-1 or environment-mapped part, so the layer was not seen drawn;

## D-pad hint at the window's left edge (this build's choice, at the user's request).
- G-080: **D-pad hint at the window's left edge (this build's choice, at the user's request).** The hint (element 0xBB, SPEC-0023 section 9) keeps its canvas x of 16 measured from the window's left edge instead of from the centred 4:3 canvas, so in a wide window it sits at the screen's left side rather than inside the game area;

## HUD pieces at the window's edges (this build's choice, at the user's request).
- G-081: **HUD pieces at the window's edges (this build's choice, at the user's request).** Extending the D-pad hint change, each HUD group keeps its distance from its own window edge instead of from the centred 4:3 canvas, horizontally and vertically: the bars, item and equipment panels, petpet panel and pet panel counts go to the top-left;

## Coin pickups: the showcase and the caption coin.
- G-082: this build's choice: centred at canvas (426, 108), just right of the caption's right edge, following the caption to the window's top-right edge, 5 units in front of the camera at scale 0.25, turning at the showcase rate of 2 pi / 5 rad/s, lit as a world item.

## Spec update R-0152 to R-0157 and the SPEC-0046 light list.
- G-083: In a window wider than the canvas it stays with the caption at the top-right edge (this build's choice, the spec's fractions being of the PS2's whole screen).

## Multiplayer summary (2026-11-14; this build's feature, not in the original game; docs/MULTIPLAYER.md has the plan, the checklists and "How to play together").
- G-084: tried against a stand-in only), player 2's Square rows (blocks, ladders), platforms, the petpet online, a down player's line, an hour online and an hour alone with memory level.

## Multiplayer: opening the port on the router with UPnP; an internet section in the guide (docs/MULTIPLAYER.md night plan 5, items 14, 23 and 24; this build's feature, off by default).
- G-085: Tried only against a stand-in router on this computer (NEOPETS_UPNP_SSDP points the search at it;

## The camera no longer flips in front of a hero walking forward (user report 168, 2026-11-26; SPEC-0027 Recentre pass, the two blocked tests; SPEC-0018 Segment query step 1).
- G-086: Not verified against the original.

## Hubert faces the pump while he repairs it (user report 169, 2026-11-26; SPEC-0045 open question 29, flag-117 scene part A; build choice, R-0291).
- G-087: build choice, R-0291).** The scene walks him to locator 16 and plays his animation 110.

## Roberta's aimed shots go where the reticle is (the user's report of 2026-11-27: "sometimes robertas shots dont land where the recital is"; this build's choice over SPEC-0036 Right-stick aim mode).
- G-088: this build's choice over SPEC-0036 Right-stick aim mode).** In aim mode a shot without a locked character (none scoring above 0.998 on the view line) flew from her hand toward the spec's stored point, the eye plus 150 along the view line: the camera sits about 10 behind and above her, so for anything nearer than that point (a wall, the ground, an enemy just off the lock) the shot's line and the reticle's line met...

## Field of view and Monitor options (the user's request of 2026-11-27: "add in fov and a option to select which monitor the game is on"; this build's options).
- G-089: Not verified: moving to a second monitor (this computer has one), and how the camera's wall clearance looks at wide views (it keeps the original's sizes).

## Multiplayer: walking into the next area (user report 142; this build's feature).
- G-090: Now, with Doors take Only you, player 2 standing in the next area goes off on its own, as at a door: the host hands over player 2's place with it (its last state had not caught up), and the joiner's game makes that area current as its hero stands in it, loading the areas beyond as it goes.

## Menus: Esc goes back, and the mouse works in the disc's pages (this build's option, not in the original; user request).
- G-091: **Not verified:** a real mouse and keyboard on the window.

## Button pictures: Keyboard and Auto (this build's option, not in the original; user request).
- G-092: **Not verified:** Auto with a real gamepad.

## Reports 161 and 162 (2026-11-20): the Plague Serpent's scenes.
- G-093: Until it is answered, a **stand-in** (the user's choice, like the Cloud Beast's) draws each beam as a column of 16 thin blue rings travelling from the hand to the chest over 48 ticks and widening from 0.35 to 1.35 (`mesmerize_view.rs`, endpoints from `Play::mesmerize_beams`).

## Report 163 (2026-11-20): pack 722's house 752 could not be entered.
- G-094: This build's choice: the enter-interior arrival clears the flag, so an exit door asks for its press;

## Report 164 (2026-11-20): "it won't let me jump on his shell" (the class 20 shell petpet, pack 1238).
- G-095: Now, in its shell the body does not push (SPEC-0047 Class 20 Body: the collidable word is cleared then), and, as this build's choice after the user's memory of the original, a hero over it with his feet within 1.0 under the top of its hurt shapes stands on that top while not rising, so the pop-up (animation 16) launches him by SPEC-0047's rule.

## Reports 165 to 167 (2026-11-20).
- G-096: Now a queued entry's clip is taken when it starts and never starts twice (this build's choice;

## The Act 3 Ixi Chieftain's six falling stones (SPEC-0044 864 stage thread; SPEC-0014 Hazards and lava presentation; user request).
- G-097: Not seen in the window, so what the player sees of them is unverified.

## The new boss scenes in the window (this build's test tools; no gameplay change).
- G-098: the end scene (HP forced to 0) shows the hero and the Chieftain at their spots, him standing on his polearm and then lying down, with the D-pad HUD showing because this scene has no letterbox (the spec does not say either way);

## Townsfolk wander, enemy support spells and more talk (SPEC-0056 Wander; SPEC-0038 Behaviors 9, 42 and 43; SPEC-0064 Map-search spells; SPEC-0041 1363; SPEC-0043 956; SPEC-0045 934; user request: keep filling gaps).
- G-099: the first stands in as the fallback), 956's entities 1 and 47, and 934's arrival objects.

## Enemy chatting (SPEC-0038 Behavior 10 and Behavior 3's halving; SPEC-0064 Socialize; user request).
- G-100: The pairs' states were read from the trace, not seen in the window, so how the clips look is unverified.

## Effect model particles and the box host's bars (SPEC-0034 2.3, 4.2 step 3, 4.7; SPEC-0035 state 23; user request: keep filling gaps).
- G-101: this is this build's choice.

## Movie hand-off and the landing break (SPEC-0026 Playback and handoff steps 2, 6 and 7; SPEC-0036 Hero collision-kind contact tests; SPEC-0033; user request: fill what needs no research).
- G-102: Not run in a window to the end of a movie, so the reload is unverified in play.

## Script breakable hooks, the Crokabek nests and more talk (SPEC-0030 row 267; SPEC-0048 Break routes step 1; SPEC-0044 1056 and 735; SPEC-0042 1081; SPEC-0039 1405, 1417, 1419, 1425; user request: fill what needs no research, and make requests).
- G-103: Stand-ins: Prunella's line (143), and the halls show each listed first line (R-0186).

## Talk targets, the HUD reset and small gaps (SPEC-0022 Interaction range and target choice; SPEC-0021 Panel visibility and clears; SPEC-0023 section 4.1; SPEC-0030 row 161; SPEC-0009 World-load audio reset; SPEC-0006 Blocks; SPEC-0036 and SPEC-0038 Tattered Cloak; user request: continue working).
- G-104: The reorder over eligible entries only is this build's reading (R-0195).

## Story cross-checks: a missing quest and silent NPCs (SPEC-0045 758, 1163, 1300; SPEC-0043 1358; SPEC-0044 1056; SPEC-0047 Level-script pet branches; SPEC-0058 goal 424; user request: long gap run).
- G-105: the three-line sets are this build's reading of Medium text.

## Per-enemy checklists: ghosts and the summon cap (SPEC-0029 Behaviors 31 and 33; SPEC-0038 Behavior 7 step 5e; SPEC-0064, SPEC-0065; user request: go through each kind).
- G-106: Their fade is not drawn: below opacity 0.25 they are not drawn and above it they are solid, this build's stand-in, as character alpha has no path yet (R-0202).

## Answers R-0157 to R-0202, fix-first items (implemented, traced; not played by hand).
- G-107: Row 212's bolt: the missile path reads only spawn bit 0x20, so no change, but no trace in this pass showed that row, so it is unverified.

## Answers R-0157 to R-0202, bosses and scenes (built from the specs; traced where noted, not played).
- G-108: Juppie (R-0167, R-0168): flash 222 moved from the slam to the counted stun-loop hit, placed at the weapon segment's centre (this build's stand-in for the hit point).

## Answers R-0157 to R-0202, closing items (not played).
- G-109: Giant Slorg 1369 entity 6 and four Minion Archers still read as frozen, and Minion Wizard row 212's bolt did not appear in any trace, so it stays unverified.

## Breakable debris (SPEC-0048 Piece record and Piece flight; R-0187).
- G-110: Unverified: the look against the original, the sprites' colour (white on the GS scale), type 3 and 5 values the spec marks Medium, and the push when something other than the hero's position is the attacker (the hero's position stands in;

## Air attacks, the stick step and the Mote objects (SPEC-0033 Behavior 50; SPEC-0036 Tor's sub-states 7, 8, 10, Spin step, Charm attack hits, Attack animation choice, Attack sweeps).
- G-111: SPEC-0036 Tor's sub-states 7, 8, 10, Spin step, Charm attack hits, Attack animation choice, Attack sweeps).** Tor's plunge from jumps and strafe jumps and the strafe jump's air slash run the hit scan with sub-states 12 and 11 (the slash uses main id 25 as a stand-in for its second main id;
- G-112: her sub-state 14 turns toward the stick (the turn's form is a blend at 0.35, unverified) and waits on clip 63 until no object is live.

## Roberta's Rock, Fog and Supernova bolts (SPEC-0036 Rock skipping shot, Three-spoke spawner, Aimed timed object, Hit volume re-arm).
- G-113: As the spec gives no damage step for them, the Fog and the bolts deal no damage (R-0208 asks;

## World 777's doors and library ladder (SPEC-0045 777; user report; R-0226).
- G-114: The spec does not place this call (it names helpers at Low confidence), so this is this build's reading, asked as R-0226;
- G-115: how the original names a record's owner is not in the specs (R-0226).

## User check of world 777 (2026-11-03).
- G-116: The door call and the ladder owner rule are still this build's readings until R-0226 is answered.

## Act 1 play reports (user, playing steps 1 to 22 by hand).
- G-117: **Act 1 play reports (user, playing steps 1 to 22 by hand).** (1) The chest's sword drew as the green stand-in cube: `item_model` looked ids 98 to 118 up in resource 7, but SPEC-0021 Item model registry has swords, wands and shields registered from resources 544 to 564.

## Sound cue channels and child cues (SPEC-0031 Command types 4 and 5).
- G-118: Build's reading, not in the spec: the parent's request volume also scales the child, so a far emitter's child stays quiet.
- G-119: the spec gives no odds.

## User reports.
- G-120: **User reports.** Plant Gunner: its shots have no effect ids and its model has no parts, so the stand-in yellow cube showed.
- G-121: Red Negg (174): the green stand-in, as resource 7 has no such model;

## User reports 17 to 19.
- G-122: That list is this build's choice from the user's word, not from a spec, and other buildings in that family may need adding;

## User reports 21 to 32 (first part).
- G-123: A nest already marked and still standing breaks on its next hit: this build's choice for saves from that fault.

## User reports 24, 26 and 27.
- G-124: The hero's box push now lifts onto a top within 0.25 from any side (this build's choice from the user's report;

## Health bar whole (user's report 20).
- G-125: **Health bar whole (user's report 20).** The HUD's widescreen placement (this build's choice) moves each piece of the bars group by the canvas third its own x lies in.

## Shell petpet (user's report 34).
- G-126: Build choices, asked as R-0245: a hero not rising, with his feet in the top 1.0 of a class 20 body and his centre over it, stands on its top;

## Shell height and throw (user's report 34, second play).
- G-127: Both are this build's choices, added to R-0245.

## Shield reflect, Mote overlay (user's reports 37 and 38).
- G-128: A reflected shot with no owner (the lesson's launcher, owner -1) goes straight back along its path (this build's choice, asked as R-0246).
- G-129: it now shows the Mote panel's icon of the Mote in that word (this build's choice, asked as R-0247).

## Reports 39 to 46.
- G-130: (4) 822 lever (report 44): CB5 now also brings up objects 5 and 4 and starts effects 55 to 60, what Init shows with flag 621 set (this build's choice, R-0249).
- G-131: (5) 1098 arrival camera (reports 39 and 40): values 10 to 70 of the activate-world routine now use SetToNormalCamera(5.0, 0.0, true), the eye in front, as value 90 does (this build's choice, R-0250);
- G-132: Asked, not changed: report 43, the lever pulled with his back to it (R-0248: locator 242 faces away from the lever, and the spec does not say which walk call CB5 uses).

## Canal rise and platform contact (user's reports 48 and 49).
- G-133: their animations raise the water (object 5 from -1.7 to -0.1, object 4 by 1.3, traced with the new NEOPETS_DEV_OBJEND switch), so the lever now plays them (this build's choice, added to R-0249;

## 800 stage B and stuck charges (user's reports 51 and 52).
- G-134: now it gives up after 100 ticks (this build's reading, R-0252).

## Chieftain down into the basin (user's report 53).
- G-135: **Chieftain down into the basin (user's report 53).** This build's choice, asked as R-0253: SPEC-0041 800 stage B now places the Chieftain (entity 9) at locator 17, stage C's floor place (501.49, 296.31, 2404.70), under a 0.4 s fade after his animation 4, before he is released into stage 1.
- G-136: Unverified: whether the original moves him at all, and if so whether he leaps or is placed.

## Chieftain removed after his fall (user's account).
- G-137: **Chieftain removed after his fall (user's account).** This build's choice, added to R-0254: SPEC-0041 800 stage D now ends with a 60-tick sleep and DeactivateEntity on entity 9, so the Chieftain disappears once his one-shot animation 2 (about 110 ticks, started 55 ticks before the camera returns) has played.
- G-138: Unverified: the original's timing, and whether it fades him or just removes him.

## Red Negg for the eye patch (user's report 58).
- G-139: **Red Negg for the eye patch (user's report 58).** This build's choice, asked as R-0255: SPEC-0045 842 trigger 2's first scene (flag 55 set, 56 clear) now gives one Red Negg (item 174, a stat-up: +25 max health, through the party add) right after line 168.

## Camera behind doors (user's report 59).
- G-140: This build's reading, asked as R-0256: the visibility test also counts a push box the line crosses, skipping a box that holds either end.

## Throne doors, additive pass 0 and the 956 lift (user's reports 61 to 63).
- G-141: **Throne doors, additive pass 0 and the 956 lift (user's reports 61 to 63).** (1) This build's choice, asked as R-0258: pack 1098's Init turns on objects 10 and 11, the throne room's closed double doors at x Â±9.1, z 52.5.

## The 956 lift ride (user's report 64).
- G-142: Two of this build's choices, asked as R-0259.

## Atmosphere zones and effect colours (user's reports 69 to 71).
- G-143: (3) This build's choice, asked as R-0260: the overlay of step 10 (vector B, when its alpha byte is nonzero) is drawn over the frame under the HUD, weighted by the alpha byte / 128.

## Throne doors closed again from stage 30 (user's reports 75 and 76).
- G-144: **Throne doors closed again from stage 30 (user's reports 75 and 76).** (1) R-0258, this build's choice: pack 1098's Init now shows the throne doors (objects 10 and 11) at their end pose only while flag 622 is set and the castle stage is below 30.

## Walkable flat rectangles (the 1174 plank; user's report 76).
- G-145: This build's reading, added to R-0261: this plank is that path.

## The 1174 pull-up question (user's reports 77 and 78).
- G-146: but the original's pull-up at the broken stump has no counterpart in this build's reading.

## Pull-up onto the 1174 column (user's request; this build's choice, R-0261).
- G-147: this build's choice, R-0261).** Pictures of the original show Tor catching the broken stump's top edge, climbing onto it and walking up the fallen column.
- G-148: As a stand-in, a jumping hero (states 7 to 10) whose feet are 0.25 to 3.5 below an active plank's surface over his position (its width widened by 1.0) is lifted onto it.

## The escape's sister goals (user's report 81).
- G-149: This build's reading, asked as R-0262: a goal off the current section's mesh is replaced at once.

## The user's spec update, answers R-0244 to R-0266.
- G-150: The build's gate-4 plank stand-in (R-0261) is removed: the kind-7 sheet is an inert wall.
- G-151: Unverified in a window: all of the above.

## The rest of the user's spec update (the user's request to review the other specs).
- G-152: Unverified in a window.

## The escape's reports 82 to 87 (user's reports).
- G-153: Whether that makes the barrier fire look like the original's near-solid wall is not verified (each fire effect, 4029, holds about 12 particles of size up to 2.7).
- G-154: Unverified in a window.

## The 1174 fire wall and rubble (R-0267 and R-0268 answered; user's reports 83, 85, 88 and 89).
- G-155: for example the 4015 curtain of pack 742, the cloud walls 4019 of packs 696 and 714, definitions 102, 103 and 131), unverified in play.

## Camera hold glide and recentre pass (SPEC-0027 update of 2026-11-08 and 09).
- G-156: Unverified against the original.

## Camera eye pass (SPEC-0027 Walls and the stuck timers, Camera collision and occlusion, Eye pass per-primitive routines, Eye pass failure flag, Side-swing event).
- G-157: This build's choices: the spring displacement is the eye motion direction;
- G-158: the current world stands in for the camera's ground world;
- G-159: the old eye push stands in for the occlusion clip of the recentre commit and the pull-in.

## Camera occlusion clip and the pinned spring (SPEC-0027 Camera on world entry, Occlusion clip; Eye frozen against a remembered wall); R-0271 asked.
- G-160: (3) The turn lean of state 0x12 (block push and pull) is left at 0: the spec does not say which direction gives its d (R-0271);

## Act 2 gaps filled (SPEC-0067, SPEC-0044, SPEC-0043, SPEC-0028, SPEC-0046, SPEC-0026).
- G-161: per pair (group k, objects 3 + 2k and 4 + 2k) member A starts at step 0 going up and B at step 200 going down, each after a 0 to 300 tick start delay (a module-word generator stands in for the host's Random), then the ease-in ease-out offset b + ...

## Spec sweep batch (SPEC-0026, 0023, 0033, 0018, 0045).
- G-162: (3) The Rope Gun's outbound flight is the resolved update: s starts at 1.0 and falls by 0.5 / (2 |A - M|) a step (floor 0.01), the endpoint is M + the old direction x the stored length + unit(G - endpoint) x s, and it attaches within 0.5 of G (was a 4.0-a-tick stand-in).

## Enemy AI audit fixes (SPEC-0038 Behaviors 3, 13, 15 and 44; SPEC-0029 Behavior 9).
- G-163: Unverified in play: all of it (unit tests and the 38 scenarios pass).

## Level script fixes from the two-day spec audit (SPEC-0039, 0041, 0042, 0043, 0045, 0067, 0031).
- G-164: Unverified in play.

## Rule fixes from the two-day spec audit (SPEC-0011, 0005, 0020, 0021, 0022, 0030, 0033, 0035, 0036, 0040, 0006).
- G-165: Unverified in play.

## More level script fixes from the audit (SPEC-0041, 0044, 0045, 0067).
- G-166: Unverified in play.

## Targeting, steering and hand-off fixes from the audit (SPEC-0053, 0036, 0029, 0033, 0026, 0067).
- G-167: Unverified in play.

## Scripted camera arrivals and more audit fixes (SPEC-0027, level scripts, SPEC-0029, 0030, 0033, 0040, 0050, 0006).
- G-168: Unverified in play.

## Arena walls, platform cycle, arrivals and collision-query fixes from the audit (SPEC-0041, 0042, 0043, 0044, 0027, 0018, 0038, 0030, 0029, 0033).
- G-169: Unverified in play.

## Camera clearance over the other world and the 864 exit walk (SPEC-0027, SPEC-0018, SPEC-0044).
- G-170: Unverified in play.

## Follow links pose at evaluations only (SPEC-0030 row 124, SPEC-0042 990).
- G-171: Unverified in play.

## Aim-view marker, stand-in (SPEC-0033 section 23; SPEC-0036 Right-stick aim mode; R-0280 asked; this build's own art).
- G-172: **Aim-view marker, stand-in (SPEC-0033 section 23;
- G-173: The draw is a stand-in, this build's own geometry shaped after the public footage at the user's request (not the disc's model): a thin eight-pointed star outline (points at radius 1, notches at 0.78, a band 0.07 wide), 10 units in front of the camera facing it, turned by the spin and scaled by M, unlit in the colour with its lanes doubled (a guess at the colour scale) and the fourth lane as opacity.

## The castle and the squire's first night (SPEC-0058 steps 10 and 11; SPEC-0045 packs 1023 and 1098)
- G-174: Unverified or not done: trigger 14's region choice (R-0037), triggers 13 and 15, the story triggers 4 to 10 and 17 to 20, the objects, effects, movies and navmesh steps, the hero-death callback, the scenes' cameras (their lines are shown in order) and the prompt contexts of teleports 2 and 5 (R-0037).

## Squire lessons in the courtyard and the gesture attacks (SPEC-0058 step 12; SPEC-0044 pack 1056; SPEC-0033 Behavior 52; SPEC-0036 Attack router)
- G-175: the mote area's magic refill and item 160 x 100), the pending remark spoken with no attack active, and the auto-talk when the hero stands in the stage's talk zone, free and not talking.

## The Miamice catch and the sneak (SPEC-0058 step 12; SPEC-0029 Behavior 28; SPEC-0033 Behaviors 1A, 4A.1, 5.1 and 18; SPEC-0005 Attach points and carrying; SPEC-0045 pack 1163)
- G-176: Not done or unverified: the Miamouse's movement clips (R-0039), the carry's optional offset and the damage-bit attach choice (R-0039), the sneak's ground-record clip test and state 39 (R-0039), the serving scene, the shared entity-control records, and 1163's other proximity routines.

## Effects: definitions, spawners, particles and sprites (SPEC-0034 Where it lives, Layout 2.1 to 2.8, Behavior 3.1 to 3.4, 3.16, 4.1 to 4.7, 5.2, section 12's series; SPEC-0029 Behavior 9 effect ids and the shared hit flash; SPEC-0015 head slam)
- G-177: The two birth perpendiculars, the cosine through the series, the footstep effect's frame and the sprite UV orientation are this build's choices (R-0043).

## Clip effect lists (SPEC-0034 Layout 1, 1.1, 1.2, 5.1; SPEC-0006 kind 16)
- G-178: Unverified: matrix slot k is taken as attach point k, list-started objects are updated once at start and then only moved, and positional entries also start their id as an effect (R-0044).

## Status display: effects and tint (SPEC-0036 Status display and cues; SPEC-0034 5.4)
- G-179: Unverified: the effects sit at the character's origin, because the main attach point (and fire's two other points) are not identified;

## Module 1382, the six element pedestals (SPEC-0041 1382)
- G-180: A strike is the first tick of the hero's attack window (the frame bit 0x1) while the strike box fires: whether the host's trigger paths fire these boxes at all, and how the callback's attack word is written, is R-0059 (unverified in play).

## Modules 748, 749, 752 and 776, small interiors (SPEC-0043 748, 749, 752; SPEC-0037 776)
- G-181: its two dialogue routines are not wired because the spec does not say which is the on-enter and which the proximity routine (R-0060).

## SetWorldLoadOverRide and modules 1427 and 1391 (SPEC-0006 Pending slot writer; SPEC-0030 row 217; SPEC-0037 1427, 1391)
- G-182: Not verified in play: packs 1427 and 1391 are not reached by the traces.

## Module 956, the glade, partly (SPEC-0043 956)
- G-183: the zone triggers (3 to 6, 214 and 248 clear) load the knight records' regions (962, 961, 960, 959, or 963 once 208 is set) into slot Z while the hero stands inside, unless the record's flag is set;

## Module 1428, the Darkest Faerie arena script (SPEC-0041 1428)
- G-184: Deviation: trigger 1 acts on entry (the spec gives no state test).

## The Gnarfas boss (SPEC-0020; behaviour class 14)
- G-185: Not verified: the defeat (event 2) in play, phase 2's heal in play.
- G-186: Not built: the missile reaction's bone cylinders (the body cylinder, radius from the monster row and 5.0 tall, stands in), the block-missile pose (event 0x14;
- G-187: the idle clip stands in), the orbit's blocked-side flip and walk-mesh test, the one-time phase-2 effect, the sounds of block 393.

## The Werelupe King (SPEC-0019; behaviour class 32)
- G-188: Not verified in play: in pack 1246 the King loads inactive and the trace route does not reach the arena entrance, so the fight has not run on the disc (R-0064).

## The Faerie Sisters (SPEC-0011; behaviour classes 13, 15 and 16)
- G-189: Not verified in play: the shield break, the flinch and death, events 1 and 2 (Tor's swing never lands: the sisters dodge and hover above his reach, and Tor has no shot), the status and special missiles (the sisters stayed above 0.66).

## The Undead Draik (SPEC-0029 Behavior 6; behaviour class 12)
- G-190: Not verified in play: the reflection, the stun and the hits on it, the transitions, the death and level events 0 and 12 (the trace hero does not guard at the standoff range, so the breath is never reflected).

## The Darkest Faerie and the final fight (SPEC-0054; behaviour class 37; module 1432)
- G-191: Not verified in play: the reflection, the stun, the absorb window, the falls, the landed window, the swaps, the finale and the timeout ending (the trace hero neither guards with a matching Mote nor shoots).

## Spawn by key (SPEC-0029 Behavior 31)
- G-192: Not verified: the burst's four Minion Grunts (the burst needs the stun swap), a lobbed summon in play.

## The Queen Fyora duel (SPEC-0029 Behaviors 19, 30 and 7 loop B; behaviour class 38; pack 1428)
- G-193: Not built: the orbs' visuals, loop B's burst effect at the knockback, the hero's attach point 7 (the hero's position stands in;

## The Plague Serpent (SPEC-0016; behaviour class 2; pack 735's fight region 740)
- G-194: Not verified in play: the trace route to pack 735's arena crosses deadly swamp water, so the fight has not run on the disc.

## Mortog (SPEC-0029 Behavior 3; behaviour class 39; module 1363)
- G-195: Not verified in play: a hold in the zone and the puzzle's count of 4.

## The Mote-eater drain (SPEC-0034 3.13; SPEC-0011)
- G-196: Not verified in play (the sisters' special missiles need them below a third of their health).

## The Black Knight's controller (SPEC-0012; world pack 989; sim only)
- G-197: The flying sword's orbit offset is built from the knight's facing (the spec's pose-derived basis is Low) and its launch turn is approximated as a fixed drop, so its world path is unverified.

## Shops (SPEC-0050 sections 3 to 5, 8 and 9; SPEC-0035 section 15.2; SPEC-0023 section 15; SPEC-0022 chooser step 1)
- G-198: Unverified: the Buy caption and price lines were not checked in the window.

## The Meerca chase in Meridell Village (SPEC-0045 pack 1023; SPEC-0058 step 6)
- G-199: Unverified: the scene's set choice and slots (R-0028);

## The road encounter (SPEC-0042 module 678, carried by packs 678, 686 and 691; SPEC-0058 step 5; SPEC-0030 rows 49, 104, 105, 107, 110, 114 to 116, 139 and 140; SPEC-0052 letterbox; SPEC-0038 via SetAI_Agro)
- G-200: Unverified: the staging choices listed in R-0026;

## Scene staging (SPEC-0052 Threads and waiting, Camera track record and playback, Sampling a track, Screen effect fade, Control locks; SPEC-0027 Scripted cameras and Cutscene camera tracks; SPEC-0030 rows 34, 35, 106, 108, 112, 136, 137, 156, 158, 159 and 164; SPEC-0033 4A.4 and 4A.5; SPEC-0056 Walk-to-point)
- G-201: Unverified: the fade times, camera end modes, waits and omitted cameras named in R-0025.

## Script triggers, the farm chores and the house (SPEC-0028 sections 6, 11 and 13; SPEC-0030 Layout section 3 and Triggers; SPEC-0045 pack 909; SPEC-0041 pack 951; SPEC-0048 Lock chests; SPEC-0049 New game; SPEC-0058 steps 2 to 4; SPEC-0021 Placement id table)
- G-202: Unverified: the pump's 163 to 165 choice, the rectangle extents and moving test, and trigger 7's word (R-0024);

## Credits roll (SPEC-0026 Credits; SPEC-0024 table 15; SPEC-0035 state 18 and Behavior 3a)
- G-203: Unverified: the font, its spacing and whether y is the baseline (R-0023;

## Quit teardown (SPEC-0026 Quit teardown; SPEC-0035 Behavior 2 state 7, section 13.1; SPEC-0006 a new game; SPEC-0025 pending flag)
- G-204: Unverified: whether the answer acts on its own pass (ours) or after the card boxes' two passes (the spec gives no delay for this box).
- G-205: Whether the original's effects, sounds and world-object state reset by the teardown match ours in every detail is unverified.

## Levels and story (SPEC-0057 5A, SPEC-0047 Acquisition, SPEC-0049, SPEC-0053 3.4, 3.5 and 3.7; R-0042)
- G-206: R-0042):** checked against the updated specs: the 1090 hurt zones (20 HP once every 61 ticks while the hero stands in a firing hazard) and the 1381 falling hazards (5 HP and 2 s, only after the pad with trigger index 3) already matched;

## Hero attack-effect driver (SPEC-0034 3.17 and Where it lives; SPEC-0034 birth modes 2 and 3)
- G-207: Unverified: the burst and hold (the trace's autojump ends sub-state 1 before tick 50 of a press), all of Roberta's roles, and how any of it looks on screen.

## Movable blocks and the hero's block state (SPEC-0048 Movable blocks: Source, Placement, Push start, Second clearance test, Per tick, Solid for characters; SPEC-0033 Behaviors 4A.2 and 15A; SPEC-0022 Square chooser; SPEC-0028 section 6 n1 entries; R-0063 answered)
- G-208: Unverified: how a push looks in the window, the side moves and the pull in play.

## Block-fired triggers, the block script calls and the 1324 plate puzzle (SPEC-0048 Trigger volumes; SPEC-0030 Layout section 3 +0x28 and rows 18, 22 and 63; SPEC-0041 1324; SPEC-0042 1381)
- G-209: Unverified reading: on a block's leaving with one mark left the beam is 10 for mark A and 11 for mark B.

## Standing on, climbing onto and hanging from blocks, and blocks solid to characters (SPEC-0033 Floor-contact flag, Behaviors 15, 15A, 50 and 51 states 19 and 58; SPEC-0048 Solid for characters; SPEC-0040 Behavior 14A)
- G-210: Unverified: how these look in the window, a hang on a block taller than 3.7 above the floor, the shimmy.

## Controller rumble and the pad stick scaling (SPEC-0033 Behavior 1C and Behavior 2; SPEC-0036 sub-state 13; SPEC-0034 positional mode 0)
- G-211: Unverified: the motor on a real controller.

## Play fixes from the user's report (SPEC-0046 Sky domes; SPEC-0033 Behavior 7; SPEC-0029 Behavior 5 and SPEC-0056 Far centroid pick, R-0073 answered)
- G-212: Unverified: the sky and the camera in the window (the camera change is checked by the test only).

## Block answers R-0077 to R-0079 and placed-object ground (SPEC-0033 Behaviors 4A.2 and 51; SPEC-0048 Solid for characters, The block's moving-rectangle test; SPEC-0018 Patch-id table and Ground probe steps 2 and 4; SPEC-0028 section 7)
- G-213: this replaces the earlier stand-in that moved him by the block's motion, and the approach turn requests the idle picker's clip.
- G-214: Not built: the block contact's second (predicted-point) test (the 0.01 rest stands in;
- G-215: Unverified: the rest of the 1324 puzzle in play.

## Spec update, first pass (SPEC-0060 Plant colour in the draw, R-0072; SPEC-0007 When a hit on a hero takes effect; SPEC-0036 Hittable predicate; SPEC-0034 size factors; SPEC-0033 1A.1)
- G-216: Unverified: grass in the window (a farm screenshot shows the flowers and bushes at full colour).

## Spec update, second pass (SPEC-0055 2A; SPEC-0011 Movement speed; SPEC-0056 Far centroid pick; SPEC-0012, SPEC-0014 checked)
- G-217: Not applied: the Ixi Chief's height-check lock word and its touched-flag body contact (a 2.0 distance stands in), the Plague Serpent and Juppie notes (their set-back and slot rules), the remaining bosses.

## World item models, lock chest objects and the farmhouse fire (SPEC-0004 and SPEC-0006 type 8 global model ids; SPEC-0021 Item model registry; SPEC-0048 Set-up poses by kind; SPEC-0028 Draw gate and section 9; user report)
- G-218: Other group kinds whose set-up is not built keep the at-rest stand-in.

## Spec update, Mote attack families (SPEC-0036 Charm attack hits, Family A users, Tor Mote object placement)
- G-219: Unverified: Water and Nova's attach points are taken as the spawn point (hero plus facing x reach).

## Module 1381's block group (SPEC-0042 1381 Block group, Block group points and routines, Activate-world restore; R-0078 answered)
- G-220: Unverified: the rest of the six pieces in play.

## Breakable script calls and the 956 knights' release (SPEC-0030 rows 46, 47 and 55; SPEC-0048 breakable states; SPEC-0043 956 Init step 7, Knight records and Cage triggers)
- G-221: Unverified: breaking a lock in play (the hero's melee on breakables is built) and the scene itself.

## The other modules' breakable calls (SPEC-0037 837; SPEC-0042 986 Init and indexes 2 and 3, 1171 Init; SPEC-0039 1244 trigger 3)
- G-222: Unverified: these breaks in play.

## The 1130 and 758 breakables (SPEC-0041 1130 Update; SPEC-0045 758 Init and breakable routine 27; SPEC-0059 section 5 course reset)
- G-223: Unverified in play: breaking them.

## Module 1397, the block, button and statue room (SPEC-0042 1397)
- G-224: Unverified: the room in play.

## The Ixi Chief's navmesh and walk (SPEC-0029 Behavior 2 Navmesh pick, Movement and Steering by mode; SPEC-0056 Navigation step; SPEC-0014 Charge sub-steps)
- G-225: Unverified: the half-health stage change, the second lava event and the death in play.

## Zone grids and the zone query (SPEC-0006 Binary grids, Zones, Zone manager, Query, Edge cases; SPEC-0060 Behavior 1; SPEC-0046 Character lights)
- G-226: Not used yet: the streaming release of cell-off characters, the cell gate of unbound records, the placed-object draw gate (its zone key byte 0x1B8 has no known writer, R-0050), the camera world's grid when the camera stands in the other world, and the second world's active block while its objects draw.
