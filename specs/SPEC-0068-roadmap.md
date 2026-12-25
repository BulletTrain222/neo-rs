# SPEC-0068: Roadmap of all four acts

- Answers: user request 2026-12-24 (complete roadmap of all acts); D1131; D1120; D1110; D1078; D1073; D1021; D1022; D1023; D1024; D1036; D1069; D1169
- Status: Draft
- Disc build: SCUS-97367 v1.00
- Confidence: High for order, conditions and flags (compared with the level scripts); walking routes are computed, not played

## Summary

The whole game from New Game to the credits, in playing order: every required step of the four acts, what it needs, what it changes, the areas, enemies, items, optional things, the places where a player can get stuck, and a build order in milestones. The cases that can block the story, with a default for each, stand together in the last section, "Ways to get stuck". It gives the order and points to the specs that hold the details. For an automated player use the goal lists of SPEC-0058; for flags SPEC-0049; for the build details of Act 2 SPEC-0067 and of Act 4 SPEC-0069.

Steps are numbered act.step (1.1 to 1.66, 2.1 to 2.31, 3.1 to 3.72, 4.1 to 4.46). If this document and an owning spec disagree about a detail, the owning spec holds.

## Overview: the whole game in four acts

A farm boy, Tor, becomes a knight; a diplomat, Roberta, goes to Faerieland for help. A banished faerie, the Darkest Faerie, takes over both lands. The two heroes join, free the land region by region, wake the heroes of the lost city of Altador and seal her away.

"Flag" is a story flag number (SPEC-0049), "pack" the archive number of an area. The journal has 158 main rows; the step tables of the act parts are counted separately and are finer.

### The four acts

| | Act 1 | Act 2 | Act 3 | Act 4 |
| --- | --- | --- | --- | --- |
| Hero | Tor | Roberta | Both, switch at will | Both, switch at will |
| Places | Tor's farm, Meridell village and castle, Shadowglen, Cogham, Illusen's Glade | Fyora's gardens, library, palace, clocktower, Endless Staircase | Brightvale, Bogshot, Market Town, the darkened Meridell, the castle dungeons, back to Faerieland | Altador and its four districts, Jerdana's temple, the final arena; the gardens for the epilogue |
| Goal | Become a knight and answer the attacks on the land | Warn Queen Fyora, learn magic, escape the fallen palace | Win back the regions, take Fyora's Rod, free King Skarl and Queen Fyora | Wake the four legends and Jerdana, defeat the Darkest Faerie |
| Bosses, in story order | Juppie; Ixi Chieftain; Gnarfas; then a run from the Faerie Sisters and the Darkest Faerie (not a fight to win) | None | Black Knight, Werelupe King and Plague Serpent in any order; Juppie and the Ixi Chieftain after the Plague Serpent, in any order; Gelert Assassin after the Plague Serpent, Juppie and the Werelupe King; Undead Draik; Faerie Sisters; last a trap with the Darkest Faerie that ends by a puzzle | The Darkest Faerie, against a clock of 180 s |
| Starts in | Farm, pack 909 | End of the castle escape, pack 1174; play begins in the gardens, pack 1300 | Library landing, pack 1327; play begins in Brightvale, pack 886 | Queen's chambers, pack 1428; play begins in Altador, pack 1411 |
| Start flag | None of its own (flag 1 marks the opening as done) | 220 | 248 | 332 |
| Act card (movie) | 88 | 89 | 90 | 91 |
| Start-menu entry (index) | Act 1 Start (0) | Act 2 Start (1) | Act 3 Start (2) | Act 4 Start (3) |
| Checkpoint stages applied by that entry | None | 0 | 0, 1 | 0, 1, 2 |
| Journal rows | 0 to 69 | 70 to 89 | 90 to 119, 121 to 141 | 120, 142 to 157 |
| Share of the 158 journal rows | 70 (44 %) | 20 (13 %) | 51 (32 %) | 17 (11 %) |
| Steps in this roadmap | 66 | 31 | 72 | 46 |

### How each act hands over

- **1 to 2.** Tor warns the king too late and flees the castle. When he reaches the end of the escape, movies 16, 89 and 18 play and the player is Roberta in Fyora's gardens. The two stories run side by side; Tor is put aside.
- **2 to 3.** Roberta leaves by the library landing. Movies 27, 29, 90 and 30 play and both heroes stand on the coast of Brightvale, with Tor selected.
- **3 to 4.** After the Faerie Sisters are beaten the heroes return to Faerieland, cross the palace once more to the Queen's chambers and solve the trap there. Movies 56, 91, 57 and 58 play and they stand in Altador. This last chapter still belongs to Act 3: flag 332 is set only at its end.
- Once an act has started there is no way back to the one before, but many areas are visited again in a later act in a changed state.

### What is kept and what is lost

| | Start of Act 2 | Start of Act 3 | Start of Act 4 |
| --- | --- | --- | --- |
| Items and equipment | Tor's are stored; Roberta gets a small kit | Stored ones come back and join Roberta's | Kept |
| Neopoints | Stored; Roberta has exactly 1,150 | Both purses added | Kept |
| Health, magic and luck upgrades | Kept, and they count for both heroes | Kept | Kept |
| Health and magic now | Roberta filled | Both filled | Both filled |
| Live petpet | Leaves | Leaves | Leaves |
| Story flags, journal, movies seen | Kept | Kept | Kept |

The Queen's chambers trap takes Fyora's Rod and gives the Sorcerer's Wand just before Act 4. Saving is always by hand, at save points. A new game loses everything that is not saved.

### All areas and in which act the hero can enter them

"1.14 to 1.60" gives the steps between which he can get in; one number means from then to the end of the act; "-" means not in this act. The numbers are those of the map table of each act; in Act 3 "from 3.18" means once step 3.18 is done. Conditions, neighbours and what is there: the map table of the act and its guide (Act 1 SPEC-0070, Act 2 SPEC-0067, Act 3 SPEC-0071, Act 4 SPEC-0069). In Acts 1 and 2 he is Tor, then Roberta; the end of the castle escape is counted to Act 1.

| Area (packs) | Act 1 | Act 2 | Act 3 | Act 4 |
| --- | --- | --- | --- | --- |
| **The farm and Shadowglen** | | | | |
| Ellis Family Farm (909); Farm Road (691) | 1.1; 1.12; both to 1.60 | - | 3.18 | - |
| Farm rooms (951, 955); cave (950) | 1.1 to 1.60 | - | 3.18 | - |
| Farm Road, the farms (934) | 1.12 to 1.60 | - | 3.18 | - |
| Root cellar (947) | with Addison's errand, to 1.60 | - | 3.18, only if that errand was taken in Act 1 | - |
| Meridell Outskirts (1066) | 1.13 to 1.60 | - | 3.18 | - |
| Shadowglen Woods (1184), second part (1225) | 1.24 to 1.60 | - | 3.18 | - |
| Shadowglen sinkhole (1220) | - | - | 3.18 | - |
| The nest (1217) | 1.25 to 1.60 | - | 3.31 | - |
| **Meridell** | | | | |
| Crossing round the town (696); Bandit Caves (1083) | 1.13; 1.14 | - | 3.18 | - |
| Meridell Village (1023) | 1.14 | - | 3.41 | - |
| Village shops (1131, 1133, 1136, 1140, 1143, 1172) | 1.15 | - | 3.41 | - |
| Recruitment centre (1148), tavern (1150) | 1.15 to 1.61 | - | shut | - |
| Village arena (1176) | 1.14 to 1.61 | - | - | - |
| Thieves' den (1139) | - | - | 3.43 | - |
| Meridell Plains (1230) | 1.14 | - | 3.18 | - |
| Drackon Ridge, lower road (714) | 1.14 to 1.60 | - | 3.18 | - |
| Haunted Tombs (1074), road (719) | 1.14 | - | 3.18 | - |
| Illusen's Glade (706, 956); high ledge (985) | 1.14, 1.53; 1.58 to 1.60 | - | 3.30; 3.40 to 3.42 | - |
| Glade Negg shop (984) | 1.53 to 1.60 | - | once the Glade is free (67) | - |
| **Ridge and Cogham** | | | | |
| Drackon Ridge (893), Mote shop (859) | 1.14 to 1.60 | - | 3.18 | - |
| Cogham Village (851, 842) | 1.44 to 1.60 | - | 3.18 | - |
| Cogham shops (855, 856, 857, 858) | after the raid, to 1.60 | - | 3.38 | - |
| Cogham Steppes (800, 822, 837, 809); Meriload Mine (816) | 1.44 to 1.60 | - | 3.18 | - |
| Abandoned Mines (861, 864, 874) | - | - | 3.18 | - |
| Old Mine and its road (906, 908) | - | - | 3.18, with the mine key | - |
| **Meridell Castle and below** | | | | |
| Castle hall (1098); library and side room (1156, 1159) | 1.28 | - | 3.60 | - |
| Courtyard (1056); guardroom (1152) | 1.29 to 1.61 | - | 3.60 | - |
| Storeroom and kitchen (1163) | 1.29 | - | 3.60 | - |
| Long stair (1121); King's chambers (1122) | 1.28, only its low floor and middle hall | - | 3.61 | - |
| Food chute (1173); Meridell Sewers (1171) | 1.29, 1.36; to 1.61 | - | 3.60 | - |
| Castle under attack (1174) | 1.63 to 1.66 | - | - | - |
| Ancient Sewers (1129, 1130) | - | - | 3.46 | - |
| Ruined Caves (1080, 1079); corridor and Oubliette (685, 1078) | - | - | 3.48 | - |
| Knights Crypts (1081); Castle Spires (1089, 1090, 1091) | - | - | 3.54 | - |
| Treasure Vault (1096) | - | - | 3.56 | - |
| **Brightvale** | | | | |
| Landing (886), road (704), Crossroads (880, 702), Outskirts (753) | - | - | 3.1 | - |
| The broken bridge (699) | 1.14, the west bank only | - | 3.1 the east bank; 3.18 whole | - |
| Brightvale Village (758), yard at its gate (797), houses (776, 783, 786 to 789) | - | - | 3.2 | - |
| Brightvale Castle (777), rooms (793) | - | - | 3.3 | - |
| Coast road (703), coast (772), lighthouse (784), Mountain Passage (796), Dungeon Ruins (790), Rathbone Crypts (757, 799) | - | - | 3.5 | - |
| Steppe Plateau (1238), Bogshot (713, 722) and its houses (745, 748, 749, 750, 752) | - | - | 3.5 | - |
| Bogshot Swamp (735), Finn's cellar (732) | - | - | 3.5 | - |
| Market Town (991), shops (1005, 1008, 1011, 1014, 1020), guild (1017) | - | - | 3.19 | - |
| Black Keep Grounds (705, 986); top (989); dungeon (990) | - | - | 3.19; 3.20 to 3.21; 3.21 | - |
| **Werelupe Woods** | | | | |
| South road (717), Woods (1250), sinkholes (1254, 1253), witch's hut (1251) | - | - | 3.5 | - |
| Graveyard (1256, 1257), crypts (1247, 1248, 1249) | - | - | 3.5 | - |
| Werelupe Burrows (1244, 1245, 1246, 1255) | - | - | 3.26 | - |
| **Faerieland** | | | | |
| Fyora's Palace Gardens (1300) | - | start to 2.16 | 3.64 | 4.43 to 4.46 |
| Vorsh's shop (1433) | - | with the gardens | 3.64 | shut |
| Fyora's Library (1327) | - | 2.2 to 2.16; 2.30 | 3.65 | shut |
| Endless Staircase (1299) | - | 2.28 to 2.30 | 3.65 | - |
| Fyora's Palace (1335, 1344) | - | 2.14 to 2.28 | 3.67 | shut |
| Clocktower (1324) | - | 2.18 to 2.25 | - | - |
| Fyora's Tower (1428) | - | - | 3.68 | - |
| **Altador** | | | | |
| Hall of Heroes (1411) | - | - | - | 4.1 to 4.39 |
| Altador (1370); Park (1363), Arena (1350), Money (1358), Bazaar (1353) | - | - | - | 4.5, the Park 4.4; to 4.39 |
| Coliseum (1371); library (1414); Secret Sewers (1369) | - | - | - | 4.6; 4.5; 4.5; to 4.39 |
| Treasury (1397) | - | - | - | 4.12 to 4.39 |
| Sewer Shrine (1392, 1395, 1393, 1396, 1394) | - | - | - | 4.18 to 4.22 |
| Park Shrine (1398) | - | - | - | 4.23 to 4.39 |
| Shops (1407, 1419; 1417, 1421; 1405; 1409, 1423, 1425) | - | - | - | 4.10; 4.17; 4.22; 4.28; to 4.39 |
| Passage and lift (1391); Heroes Rest (1381); temple (1382) | - | - | - | 4.30; 4.32; 4.34 to 4.37 |
| Final arena (1432) | - | - | - | 4.39 to 4.43 |

**World packs nobody can stand in, in any act:** 678, 683, 684, 686, 720, 742, 879, 970, 1003, 1004, 1055, 1077, 1082, 1170, 1259, 1298 and 1323 (nothing loads them or leads to them; SPEC-0066), 718, 721 and 798 (scenery beside a road, with no way onto it), and 1427, 1429, 1430 and 1431 (only the surroundings of the final arena). (High for the first group; Medium-High for the rest.)

### The start-menu entries

The title page offers New Game, Load Game and Options. **New Game always begins at Act 1.** The disc also holds a start-point page with nine entries, marked as a developer page, and no shipped menu opens it (SPEC-0035, section 5). Every entry loads Tor's farm (pack 909) and only sets story flags and some items; none moves the hero to the place where that part of the story goes on, and none runs an act start.

| Index | Entry | Story point it stands for |
| --- | --- | --- |
| 0 | Act 1 Start | The first step of Act 1 |
| 4 | Act 1 Squire Done | Act 1: the approval papers are handed in and Tor is accepted; next he reports at the castle |
| 5 | Act 1 Chores Done | Act 1: castle training and chores done; next the mission to Cogham |
| 1 | Act 2 Start | The first step of Act 2 |
| 2 | Act 3 Start | The first step of Act 3 |
| 6 | Act 3 Middle | Act 3: Bogshot, Market Town and the Werelupe King done; Tor's farm, Cogham and Illusen's village still open |
| 7 | Act 3 Entering Dungeons | Act 3: all regions free; next the way into Meridell village and the dungeons |
| 3 | Act 4 Start | The first step of Act 4 |
| 8 | Act 4 Districts Done | Act 4: the four legends awake; next Jerdana |

### Endings and after the credits

- **Good ending.** The heroes bring the Darkest Faerie down inside the 180 s. Movie 85 plays and they return to Fyora's gardens. Nothing goes on by itself: walk south to the landing (movie 79), then back north (movie 83). Then the credits roll for about 235 s; they cannot be left early.
- **Bad ending.** The clock runs out: movie 80 plays and the game-over page follows. Continue goes back to the last save or load.
- **Death.** Alone (Acts 1 and 2) a death ends in the game-over page. With both heroes the other one normally takes over; the game ends when both are down or when the other is not allowed to take over at that point.
- **After the credits** the world and all flags are cleared and the game returns to its logo and title. There is no free play, no second round and no save offered. The garden's save point can be used until movie 79 (flag 367). After it, walking back to the save point starts movie 83 and the credits.

Sources: SPEC-0058, SPEC-0049, SPEC-0026, SPEC-0054, SPEC-0055.

## Act 1: Tor becomes a knight

"Pack" is the archive number of an area; "flag" is a story flag number (SPEC-0049). "Goal" numbers are the rows of SPEC-0058, "Goal list for an automated player (Act 1)"; goals 100 to 110 stand in the Act 2 list. NP is Neopoints.

### At a glance

- You play Tor alone, a farm boy who wants to be a knight. The act runs from his farm to the fall of Meridell Castle.
- It is the longest tutorial of the game: moving, climbing, fighting, Motes and shields are all taught here.
- Big steps: 1. farm chores and a wooden sword; 2. carry a parcel to Meridell and chase the thief who takes it; 3. gather what the recruiting officer asks for; 4. save sister Lucy from the Juppie Monster and get the consent form signed; 5. a squire's chores and weapon lessons in the castle; 6. drive the Ixi raiders from Cogham; 7. be knighted; 8. free four knights and beat Gnarfas in Illusen's Glade; 9. come home to a castle taken by the Darkest Faerie and run.
- It ends when Tor reaches the end of the escape run. The story then moves to Roberta.
- In numbers: 66 story steps, 27 areas on the way and 23 optional ones, 3 bosses to beat plus one chase that cannot be won by fighting, 17 movies inside the act (and 2 before the title menu).

### Start and end

**Start.**

| Item | Fact |
| --- | --- |
| Before the menu | Publisher and developer pages, memory card check, logo page, legal page, movie 0, movie 86, title menu |
| Event | "New Game". It sets flag 707 and loads the farm (pack 909) with the road beside it (pack 691) |
| What happens, in order | Flag 1 on; movie 88 (act card), movie 1 (opening); act start 1; fade in; flag 706 on. About 95 s |
| Start flag | None of its own. Flag 1 marks the opening as done |
| Start-menu entry | "Act 1 Start" (index 0). It is the setup that New Game itself runs, with no checkpoint stage |
| Hero | Tor only; switching is refused for the whole act |
| Health and magic | 150 and 90, both full |
| Items | Farmer's Clothes (worn), 3 Red Juppies, 3 Purple Juppies. No weapon, no shield, no Mote |
| Money | 0 NP |

**End.**

| Item | Fact |
| --- | --- |
| Event | Tor walks into the end rectangle of the escape run (pack 1174, step 1.66). It tests no story flag |
| What happens, in order | Fade to black; flags 219 and 220; movie 16; act start 2; act card 89; flag 221; movie 18; Act 2 begins in pack 1300 |
| Carried over | Maximum health, magic and luck gained from Neggs, for both heroes. Every flag |
| Put away until Act 3 | All of Tor's items and all his Neopoints |
| Lost | The live Petpet, and every side quest listed as closing below |

Details: SPEC-0058 steps 1, 2 and 21; SPEC-0021 "New game"; SPEC-0053 section 3.7; SPEC-0026.

### Story steps in order

Steps are in story order. "Free order" is said where it applies.

**Part 1: the farm (tutorial)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.1 | Ellis Family Farm (909) | Watch the opening | Tor's family | New Game | Flags 1, 706; control starts | Movies 88, 1 | Goal 1 |
| 1.2 | Farm (909) | Drive three Whinnies into the pen. Lucy teaches moving, looking and running | Three Whinnies, Lucy | Nothing | 107 to 110 | Lucy's talk | Goals 2, 3; SPEC-0029 Behavior 5 |
| 1.3 | Farm (909) | Take the Empty Bucket, or talk to Mum first and take it then | Patricia (Mum) | 110 | 111; Empty Bucket | Talk | Goals 4, 5 |
| 1.4 | Farm (909) | Square at the water pump | The pump | 111, Empty Bucket | 112; bucket becomes the Bucket of Water | Short scene | Goal 6 |
| 1.5 | Farm (909) | Bring the water to Mum | Patricia | 112 | 113; bucket gone | Talk | Goal 7 |
| 1.6 | Farm (909), barn | Talk to Dad | Hubert (Dad) | 113 | 114, 115 | Short scene | Goals 8, 9 |
| 1.7 | Farm (909), barn | Push the crate under the ladder, climb, jump the gap in the loft, climb to the roof, take the Pliers | Crate, two ladders | No flag; 1.6 gives the errand | Pliers | - | Goals 10 to 13; SPEC-0048 |
| 1.8 | Farm (909) | Bring Dad the Pliers | Hubert | 114, Pliers | 116 to 119; Pliers gone | Dad mends the pump | Goals 14, 15 |
| 1.9 | Farmhouse (951, no name shown) | Go in by the farm door | Hubert | 119 | 120; Hubert's Chest Key | Movie 2 | Goals 16, 17 |
| 1.10 | Farmhouse (951), upstairs | Open the chest, take the Wooden Sword | Locked chest | Chest Key | Wooden Sword; key used up | - | Goals 18, 19 |
| 1.11 | Farmhouse (951) | Talk to Dad | Hubert | Wooden Sword held | 121, 122; Package to Meridell | Talk | Goal 20 |
| 1.12 | Farm (909) | Leave the house, walk out by the farm gate | Family | 122 (the house exit and the farm gate are both shut before it) | 123 | Farewell scene | Goals 21, 22 |

**Part 2: to Meridell and the recruiting officer**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.13 | Farm Road (691) | First fight: hurt the three robbers for 31 damage in all. Three help boxes: on attacking after the intro scene (the robbers wait until it is closed), on saving when Tor first touches the small volume for it, on putting a Mote on the weapon after the end scene | Darrick the Blade, Sid the Vicious, Drub; Kell the Beggar is the victim | 126 off | 124, 125, 126; 100 Light Motes | Intro and end scene, movie 3 | Goals 22 to 25 |
| 1.14 | Meridell Outskirts (1066), the wilds by the village (696, no name shown), Meridell Village (1023) | Walk to the west gate of the village. The bridge in 1066 is out until 1.23 (flag 17): jump from the deck onto the slide line, ride it to the rock island, jump on to the low stone shelf and climb the ladder to the unbuilt ramp; a full running jump from the deck's east corner straight to the shelf also works, narrowly (goal 26). A level jump is too short and the water is deadly | Meerouladen the Meerca steals the parcel | 127 off | 7, 127; parcel gone | Theft scene | Goals 26, 27 |
| 1.15 | Meridell Village (1023) | Chase the thief past eight places and catch him | Meerouladen | 127 | 128 to 136; parcel back; shop doors 1 to 8 open | Movie 4 | Goal 28 |
| 1.16 | Armour shop (1131), or the village arena (1176) | Get the Wooden Shield: buy it for 400 NP, or win the first arena fight for it | Armourer Inga, or Shanra | 136 for the shop; 400 NP or a win | Wooden Shield | - | Goals 29, 30; SPEC-0050; SPEC-0063 |
| 1.17 | Recruitment Centre (1148) | Talk to the recruiting officer with the shield in the pack. Without it he only takes the parcel | Officer Kendrick | 136, Wooden Shield | 137, 138; parcel gone; Sponsorship Paper | Talk | Goals 31, 32 |
| 1.18 | Tavern (1150) | Ask a knight for his name on the paper. He wants a sword mended | Master Torak | 138 | 139 | Talk | Goals 33, 34 |
| 1.19 | Village (1023), on roofs and ledges | Pick up Sword Blade, Sword Guard and Sword Tip. Free order, any time after 1.15. The Blade can be reached only by the slide line over the Guard's roof, so slide lines are needed for the story from this step on (High; computed, not played) | - | Nothing | Three sword parts | - | Goal 35 |
| 1.20 | Recruitment Centre (1148) | Get the Sword Hilt: pay 100 NP, or swap your sword (you get it back at once) | Tark Gutterunner | 139 | 140, 644; Sword Hilt | Short scene after a swap | Goal 36 |
| 1.21 | Smithy (1133) | Hand over all four parts | Rognus the Smithy | 138, four parts | 141; Man-at-Arms Sword; parts gone | Talk | Goals 37, 38 |
| 1.22 | Tavern (1150) | Give Torak the sword | Master Torak | 139, Man-at-Arms Sword | 142; Signed Sponsorship Paper | Talk | Goal 39 |
| 1.23 | Recruitment Centre (1148) | Hand in the signed paper | Officer Kendrick | 142, signed paper | 143, 17, 2; Letter of Consent | Talk | Goal 40 |

**Part 3: Lucy and the consent form**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.24 | Farm (909) | Walk home | The family has gone to look for Lucy | 2 | 145; the way to the woods opens | Movie 5 | Goal 41 |
| 1.25 | Shadowglen Woods (1184) | Walk through the woods and into the burrow | Flower Monsters | 145 (in 1066 Tor turns back on the woods path before it) | 661, 645 | - | Goal 42 |
| 1.26 | The nest under Shadowglen (1217, no name shown) | **Boss: Juppie Monster** and its Tentacles | Juppie Monster (190 health), Lucy | 145, 82 off | 82, 147 | Intro and end scene | Goals 43 to 46; SPEC-0015 |
| 1.27 | Farm (909), farmhouse (951) | Leave the burrow by the farm side and enter the house | Tor's parents | 147, 148 off | 148; the letter becomes the Signed Letter of Consent | Movie 6 | Goals 47, 48 |
| 1.28 | Recruitment Centre (1148) | Hand in the signed letter | Officer Kendrick | 143, signed letter | 150, 3, 8; Regulation Chainmail; the castle door opens | Talk | Goal 49 |

**Part 4: a squire's day**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.29 | Meridell Castle (1098) | Enter by the great door of the village | - | 150 | 21, 151 | - | Goal 50 |
| 1.30 | Castle (1098) | Report for duty | Master Torak | 151 | 152 | Talk | Goal 51 |
| 1.31 | Castle (1098), bed in the south-east corner | Square to rest | - | 152 | 22, 153, 642 | Movie 7 | Goal 52 |
| 1.32 | Meridell Castle Courtyard (1056) | Chain attack lesson: hit the dummy with a full chain | Master Torak, one Target Dummy | 22 | 154, 155, 632 | Lesson talks | Goals 53 to 55; SPEC-0036 |
| 1.33 | Storeroom and kitchen (1163, no name of its own) | Catch five Miamice and put them in the cage, in one visit | Servant Faun | 632 | 156, 158, 23 | Talk | Goals 56, 57; SPEC-0029 Behavior 28 |
| 1.34 | Courtyard (1056) | Spin attack lesson: one spin must hit three dummies | Master Torak | 23 | 160, 161, 633 | Lesson talks | Goals 58 to 60 |
| 1.35 | Guardroom (1152, no name of its own) | Ask what to do next: the sewers are blocked | Guardsman Malcom | 23, 633 | 162 | Talk | Goal 61 |
| 1.36 | Sewer entrance (1173) | Pull the lever, then Square at the drain shaft | Lever, gate | 162, 167 off | 630 | Gate opens | Goals 62, 63 |
| 1.37 | Meridell Sewers (1171) | Break the clogs of five drains, three blows each. Free order | Tentacles, Slorgs | 630 | 637 to 641, 163 to 167, 33 | - | Goal 64 |
| 1.38 | Sewers (1171), 1173, 1152, castle, Courtyard (1056) | Climb the ladder out and go back to the courtyard | - | 167 | 24 | - | Goal 65 |
| 1.39 | Courtyard (1056), wall walk | Mote lesson: take the Fire Mote, put it on the sword, hit the dummy, then hit it with a charged attack | Master Torak | 24 | 169 to 173, 658, 634; Fire Mote | Lesson talks | Goals 66 to 69; SPEC-0021 "Second quick panel and Mote equipping" |
| 1.40 | Castle (1098), second floor balcony | Take the next chore | Chamberlain Lazlo | 24, 634 | 174 | Talk | Goal 70 |
| 1.41 | Courtyard (1056), walls and roofs | Knock down five Crokabek nests, three blows each. Free order. One needs a throw from the Turtum's shell, one a crossing on ceiling vines | Crokabeks | 174 | 625 to 629, 175 to 179 | Two hint lines | Goal 71; SPEC-0047 |
| 1.42 | Castle (1098), balcony | Report back | Chamberlain Lazlo | 179 | 180, 185; 26 on the next visit to the courtyard | Talk | Goal 72 |
| 1.43 | Courtyard (1056) | Shield lesson: put a Fire Mote on the shield and turn back a shot | Master Torak | 26 | 187 to 191; 20 Fire Motes | Lesson talks | Goals 73 to 75 |
| 1.44 | Castle (1098), bed | Rest | - | 191 | 27, 193 | - | Goal 76 |
| 1.45 | Castle (1098), hall | Walk up to Torak: he sends Tor to Cogham | Master Torak | 193 | 194 | Scene | Goal 77 |

**Part 5: Cogham**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.46 | Drackon Ridge (893), Cogham Village approach (851), Cogham Village (842) | Cross the ridge bridge and enter the burning village | Guardsman Oliver no longer bars the bridge | 193 | 197, 53 | Village scene | Goal 79 |
| 1.47 | Cogham Village (842) | Kill seven Ixi raiders | Ixi Spearmen, Ixi Archers | 53 | 54, 198 | - | Goal 80 |
| 1.48 | Cogham Village (842) | Walk up to the mayor | Mayor Jurgin | 54 | 199 | Scene | Goal 81 |
| 1.49 | Cogham Steppes (800) | **Boss: Ixi Chieftain**, after two Henchmen; five more join at half health | Ixi Chieftain (300 health), Ixi Henchmen | 55 off | 200, 55; Raider Boss Eye Patch | Opening and end scene | Goals 82, 83; SPEC-0014 |
| 1.50 | Cogham Village (842) | Bring the news | Mayor Jurgin | 55, 56 off | 56, 201; Red Negg; eye patch gone; village shops open again | Scene | Goal 84 |

**Part 6: the knighting**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.51 | Castle (1098) | Enter and walk to the throne room | King Skarl | 201 | 202, 28, then 622 (the short scene that opens the throne room doors), then 203 | Movie 8 | Goal 85 |
| 1.52 | Castle (1098), throne room | Turn round and walk back out of the throne room: the volume that starts the scene is at the doorway (z 53.2 to 60.4), and movie 8 leaves the hero inside the room, at z 84.2 | King Skarl | 203 | 204: Tor is a knight | Movie 9 | Goal 86 |
| 1.53 | Castle (1098), bed | Rest | - | 204 | 29, 205, 63; the bridge to the Glade is whole | Movie 10 | Goal 87 |
| 1.54 | Castle (1098), hall | Pass the Old Knight on the way out | Old Knight | 205 | 206 | Short scene | Goal 88 |

**Part 7: Illusen's Glade**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.55 | Meridell Plains (1230), the Glade road (706), Illusen's Glade (956) | Walk to the Glade | - | 205 | 62, 207 | - | Goal 89 |
| 1.56 | Glade (956) | Free four knights. Free order. For each: kill the guard, break the lock, Square at the cage | Sir Ebard, Sir Lawrence, Sir Cadmere, Master Torak; Werelupes | Nothing more | 208, 209, 210, 623; with the fourth, 211 | One scene each | Goals 90 to 93; SPEC-0043 |
| 1.57 | Glade (956) | Ride the lift up and walk off it | Lift | 211, 64 off | 212 | - | Goals 94, 95 |
| 1.58 | Glade (956), upper path | Long climb to the summit | - | 212, 214 off | Loads the arena | Movie 11 | Goal 96 |
| 1.59 | Glade summit (985) | **Boss: Gnarfas**, two phases | Gnarfas (225 health); Illusen and the Werelupe King look on | 214 off | 213, 214 | Movies 12, 13 | Goal 97; SPEC-0020 |
| 1.60 | Glade summit (985) | Walk ahead out of the arena | - | 214 | 64 | Movie 14 | Goal 98 |
| 1.61 | Glade (956) | Watch the darkness come | - | 214, 216 off | 216, 217, 10, 18, 30, 47 | Scene | Goal 99 |

**Part 8: the castle has fallen**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.62 | 706, 1230, 696, Meridell Village (1023), castle (1098) | Go back through the occupied land, enter the village by its north gate (invisible walls shut the other three ways) and enter the castle | Minions, Dark Knights. A few villagers are still there, at three places, one place at a time: near (193.0, 901.1) Tristan, Jervis and Corthos; near (446.5, 612.9) Rory; near (-107.4, 629.6), at the save point, Grizwuld and Wymond | 150 | Castle in its fallen state (30) | - | Goals 100, 101 |
| 1.63 | Castle (1098), second floor | Climb to the south end of the second floor | Six Dark Knights, best avoided | 216, 218 off | 218 | Movie 15 | Goals 102, 103 |
| 1.64 | Castle under attack (1174) | Run through the first two sections | The Darkest Faerie; Malice, Spite and Vanity | 218 | - | Scene | Goals 104 to 106; SPEC-0067 section 5.1 |
| 1.65 | Castle under attack (1174) | Let a Sister's shot fell the first pillar, climb it and cross the wall | As above | 1.64 | - | Scene | Goals 107, 108 |
| 1.66 | Castle under attack (1174) | Let a shot fell the second pillar, then run to the end | As above | 1.65 | 219, 220: Act 1 is over | Movie 16 | Goals 109, 110 |

**Check of the order.** Each "needs" entry above is given by an earlier row: 110 (1.2), 111 to 114 (1.3 to 1.6), 119 (1.8), 122 (1.11), 127 and 136 (1.14, 1.15), 138 and 139 (1.17, 1.18), the four parts (1.19, 1.20), 142 and 143 (1.22, 1.23), 145 (1.24), 147 (1.26), 150 (1.28), 152 (1.30), 22 and 632 (1.31, 1.32), 23 and 633 (1.33, 1.34), 162 and 630 (1.35, 1.36), 167 (1.37), 24 and 634 (1.38, 1.39), 174 and 179 (1.40, 1.41), 26 (1.42), 191 and 193 (1.43, 1.44), 53 to 55 (1.46 to 1.49), 201 (1.50), 203 to 205 (1.51 to 1.53), 211 and 212 (1.56, 1.57), 214 and 216 (1.59, 1.61), 218 (1.63).

**Steps the scripts do not force.** The fight of 1.49 tests only flag 55, and the road from Drackon Ridge reaches the Steppes without passing through the village. So 1.47 and 1.48 can be skipped; 1.50 cannot. Step 1.54 is not tested by anything later either, but he stands in the way out.

### Map of the act

"Closes" means closed until a later act. The table does not repeat one general closing: from 1.60 (flag 64) until Act 3 (flag 248) invisible walls also put every area beyond the west, south and east ways of the village out of reach (909, 951, 691, 934, 950, 955, 947, 1066, 1184, 1217, 1225, 893, 859, 851, 842, 800, 822, 837, 809, 816, the Cogham shops and 714).

**Areas on the way (27)**

| Area (pack) | Connects to | Open from | Closes |
| --- | --- | --- | --- |
| Ellis Family Farm (909) | 951, 955, 950, 691 | 1.1 | - |
| Farmhouse, no name shown (951) | 909 | 1.8 for the story | - |
| Farm Road (691) | 909, 934, 1066 | 1.12 | - |
| Meridell Outskirts (1066) | 691, 696 | 1.13 | - |
| Wilds round the village, no name shown (696) | 1066, 1023, 1056 (seen only, no way on foot), 1083, 1184, 1230, 893 | 1.13. The road that goes round the south-west of the village, from the Meridell road to Drackon Ridge, is walled off near (-300, 740) until 1.17 (flag 137). The ground of this area is in separate parts, so the way to the Plains (north gate) and the way to the farm side (west gate) join only through the village | - |
| Meridell Village (1023) | 696, 714, all town doors | 1.14 | Its west, south and east ways at 1.60; Tavern and Recruitment Centre at 1.61 |
| Armour shop (1131) | 1023 | 1.15 | - |
| Recruitment Centre (1148) | 1023 | 1.15 | 1.61 |
| Tavern (1150) | 1023 | 1.15 | 1.61 |
| Smithy (1133) | 1023 | 1.15 | - |
| Shadowglen Woods (1184) | 696, 1217, 1225 | 1.24 | - |
| The nest under Shadowglen, no name shown (1217) | 1184, 909 | 1.25 | - |
| Meridell Castle 1st and 2nd Floor (1098) | 1023, 1056, 1152, 1163, 1156, 1159 | 1.28 | After 1.61 only the ways to 1163, 1156 and 1159 open; the way back to the village is shut |
| Meridell Castle Courtyard (1056) | 1098, 1163 by doors; 696 seen only | 1.31 | Its castle doors at 1.61 |
| Storeroom and kitchen (1163) | 1098, 1056 | 1.29 | - |
| Guardroom, shown as Meridell Castle 1st Floor (1152) | 1098, 1173 | 1.29 | 1.61 |
| Sewer entrance, no name shown (1173; the food chute of Act 3) | 1152, 1171 | 1.29 | 1.61 |
| Meridell Sewers (1171) | 1173 | 1.36 | 1.61 |
| Drackon Ridge (893) | 696, 714, 851, 859 | By the village's south gate from 1.14 (Medium; computed from the ground, not played), by the direct road from 1.17 (flag 137), both as far as the bridge; the bridge from 1.44 | - |
| Approach to the village, shown as Cogham Village (851) | 893, 842, 800, 822 | 1.44 | - |
| Cogham Village (842) | 851, 855 to 858 | 1.44 | - |
| Cogham Steppes (800) | 851, 837 | 1.44 | - |
| Meridell Plains (1230) | 696, 714, 706, 699, 719, 721 | 1.14 | The way to the valley (714) is walled off from 1.60 |
| Road to the Glade (706) | 1230, 956, 984 | 1.14 as far as the broken bridge; beyond it from 1.53 | - |
| Illusen's Glade (956) | 706, 984, 985 | 1.53 | Lift at 1.60 |
| Glade summit (985) | 956 | 1.58 | 1.60 |
| Castle under attack (1174) | From 1098 only | 1.63 | 1.66 |

**Optional areas (29)**

| Area (pack) | Reached from | Open from | What is there |
| --- | --- | --- | --- |
| Farmer's fields on Farm Road (934) | 691 | 1.12 | Three farm errands, Claire's hiding game |
| Root Cellar (947) | 934 | Addison's errand | Spyders, treasure map |
| Cave under the farm (950) | 909, by a fall | 1.1 | 200 NP |
| Farm building (955, no name shown) | 909, door | 1.1 | 103 NP |
| Village arena (1176) | Shanra in 1023 | 1.14 (not during the chase), until 1.61 | Five fights |
| Food shop (1172), potion shop (1143), curio shop (1136), magic shop (1140) | 1023 | 1.15 | Shops |
| Castle library (1156) and a side room (1159) | 1098 | 1.29 | Nothing to win |
| Bandit Caves (1083) | 696 | 1.14 | Thieves, chests, the Golden Rose |
| Connecting valley with Drackonacks (714) | 1023, 893, 1230 | 1.14 | Up to eight Drackonacks, a dig |
| Haunted Tombs (1074) | 1230 by way of 719 | 1.14 | Skeletons, Magic Skull |
| Inner Shadowglen Woods (1225) | 1184 | 1.24 | Chests and digs |
| Mote shop (859) | 893 | When its door on the ridge is reached | Motara |
| Cogham armourer (855), smith (856), potion shop (857), food shop (858) | 842 | After the raid; shut between the raid scene and the last raider, and between 1.49 and 1.50 | Shops |
| Glade Negg shop (984) | 706, 956 | With the road | Shut from 1.60 |
| Canyon near Cogham, shown as Cogham Steppes (822), and its link (837) | 851, 800 | 1.44 | Growth Pod, Motes, chest |
| King's chambers, no name shown (1122), by the long stair (1121) | 1098, upper floor | 1.28 | Four people with talks, Treasure Map 20, a Potion of Revival; three enemies in the night of the escape. The guard room and the top floor stay shut |
| Meriload Mine (816) | 822 | 1.44 | A sealed chest, a Supernova Mote, things that break |
| Cogham Steppes, west end (809) | 822, by ladders and a jump | 1.44 | A Giant Drackonack, a Lava Mote |
| Western Brightvale, west bank of the broken bridge (699) | 1230 | 1.14 | A save point; the first look at the bridge sets 259 |
| Road to the tombs (719) | 1230, 1074 | 1.14 | Nothing |

Like 822, the two places behind it close at 1.60. The far bank at the bridge (699) and the Old Mine (by 908) can be seen but not used: the bridge is broken, and the mine door asks for a key of Act 3.

Save points: 699, 691, 934, 1066, 1023, 893 (three), 1184 (three), 1230, 706, 851, 822, 800 (two), 956 (two), 1056, 1098, 1074. None on the farm, in the burrow, the sewers, 985 or 1174.

### Enemies and bosses

| Where | Enemies | From |
| --- | --- | --- |
| Farm (909) | Flower Monsters | 1.1 |
| Farm Road (691) | Darrick (80 health), Sid (60), Drub (50): **compulsory**. A second Drub stays afterwards | 1.13 |
| Fields (934) | Flower Monsters and a Spore Monster, or three Crokabeks, each with its errand | The errand |
| Root Cellar (947) | Spyders, Poison Spyder, Giant Spyder | Addison's errand |
| Outskirts (1066) | Crokabeks | 1.13 |
| Plains (1230) | Crokabeks, Thieves, Bandits, Dumb Skeletons | 1.14 |
| Bandit Caves (1083) | Thieves, Bandits, Drackonacks | 1.14 |
| Haunted Tombs (1074) | Dumb Skeletons, Skeleton Fighters, Skeleton Wizard | 1.14 |
| Valley (714), Drackon Ridge (893) | Drackonacks, Giant Drackonacks; Poison Spyders on the ridge | 1.14, 1.17 |
| Shadowglen (1184, 1225) | Flower Monsters, Poison Flower Monster, Spore Monsters, Plant Gunner, Plant Monster | 1.24 |
| Sewers (1171) | 10 Tentacles, 8 Slorgs | 1.36 |
| Courtyard (1056) | Crokabeks round the nests | 1.40 |
| Cogham Village (842) | 7 Ixi Spearmen, 2 Ixi Archers; seven of the nine are **compulsory** for the raid | 1.46 |
| Steppes (800), canyon (822) | Ixi Henchmen, Ixi Spearmen and Archers, Mountain Crokabeks | 1.44 |
| Glade (956) | 15 Werelupe Bashers, 5 Werelupe Bone Throwers; the four guards are **compulsory** | 1.55 |
| After the darkness | Minion Archers in the Glade; Minions in 1230 (those of 1066 and 893 stand behind the invisible walls and are not met in this act); 22 Minion Archers and 4 Dark Knights in the village; 6 Dark Knights (150 health) in the castle | 1.61 |

| Boss | Step | Health | Spec |
| --- | --- | --- | --- |
| Juppie Monster | 1.26 | 190 | SPEC-0015 |
| Ixi Chieftain | 1.49 | 300 | SPEC-0014 |
| Gnarfas | 1.59 | 225, filled again for phase 2 | SPEC-0020 |
| Faerie Sisters and the Darkest Faerie (run only, cannot be hurt) | 1.64 to 1.66 | - | SPEC-0011, SPEC-0054, SPEC-0067 |

Common enemies: SPEC-0038, SPEC-0064, SPEC-0065. Boss places and starts: SPEC-0062.

### Items, abilities and upgrades

**On the way (required)**

| Item or ability | Where | Step |
| --- | --- | --- |
| Wooden Sword | Farmhouse chest | 1.10 |
| Light Mote (100) | After the road fight | 1.13 |
| Wooden Shield | Shop, 400 NP, or first arena win | 1.16 |
| Regulation Chainmail | Officer Kendrick | 1.28 |
| Fire Mote | Mote lesson | 1.39 |
| Red Negg (more health) | Mayor's thanks | 1.50 |

Tor can use every attack from the moment he has a sword. The lessons teach and test them; they unlock nothing.

**Optional gear**

| Item | Where | From | Price |
| --- | --- | --- | --- |
| Squire's Sword | Smithy (1133) | 1.15 | 500 NP |
| Iron Shield | 855 | Cogham | 800 NP |
| Knight's Sword | 856 | Cogham | 1,500 NP |
| Knight's Plate | Armour shop (1131) | 1.51 | 2,500 NP |
| Sorcerer's Wand, Enchanter's Wand, Wizard's Gown (for Roberta, no use in this act) | 1140, 856, 859 | 1.15, Cogham, 859 | 7,000, 2,000, 6,000 NP |

**Stat-up Neggs** (SPEC-0021 "Stat-up items"; each can be taken once per area)

| Negg | Where |
| --- | --- |
| Red Negg | Bush on the farm; dig on Farm Road (map 29); step 1.50; Elspeth's quest; chest in 1230; an urn in the Haunted Tombs |
| Golden Negg | Glade shop, 2,000 NP |
| Starry Negg | Potion shop in Cogham (857), 800 NP |

**Motes.** All twelve basic kinds can be had in this act. Light, Fire, Leaf, Fog, Water, Rock, Wind, Smoke, Shadow, Sun and Bubble Motes lie in the open; Lava is only sold (859, 260 NP). Nova and Supernova Motes lie in a few far corners.

### Optional things

**Side quests** (rules: SPEC-0049 "Side-quest steps")

| Quest | Where | From | Until | Reward |
| --- | --- | --- | --- | --- |
| Dangerous Weeds | Farmer Tessa, 934 | 1.12 | 1.23, start and reward alike | Four-Leaf Clover |
| Noises in the Root Cellar | Farmer Addison, 934 and 947 | 1.12 | 1.23, start and reward alike | 100 NP |
| Protect Boggs' Field | Old Man Boggs, 934 | 1.12 | 1.23, start and reward alike | Chokato |
| Arbendus Flower | Angus, 1143; flower in 1184 | 1.15; flower from 1.24 | 1.61 | 500 NP |
| Magic Skull | Mistress Morag, 1140; skull from the Skeleton Wizard in 1074 | 1.15 | 1.61, for good; earlier if the hero saves in the crypt after Dumb Skeleton 3, at (599.1, 221.4), was felled and before the Wizard is dead: the two share one kill mark, and the Wizard then never comes again (SPEC-0006, shared marks) | 750 NP |
| Spyder venom | Gamon, 1136; five vials from Poison Spyders on Drackon Ridge (a pick-up counts two up to the limit of five, so three vials picked up are enough) | 1.15 | Vials until 1.60, hand-in until 1.61 | 500 NP, Spyder Juice Elixir |
| Drackonack fangs | Douglas, 893 | 1.17 | 1.60; again in Act 3 | Paid by the total after each hand-in: up to 14, 100 NP for each fang handed in; 15 to 24, 50 NP each (this closes the quest); 25 or more, nothing, and fewer Drackonacks appear |
| Gelert prince | Prince Tourin, 1066; Golden Rose from a chest in 1083 | 1.14 | 1.60, when the way to 1066 shuts (from 1.61 he is not loaded there either); goes on in Act 3 | 350 NP; he hands the rose back for Princess Dona |
| Lady Prunella's Charm | Lady Prunella, 1056; charm in 1098 | 1.41 | First talk by 1.52 (the knighting, flag 204). Once she has asked, the charm can still be found and given to a knight after the knighting, until the castle changes at 1.53 (flag 29) | Silver Negg, from Sir Lawrence or Sir Cadmere, whichever you give it to |
| Twelve Motes | Motara, 859 | 1.44 | First talk by 1.60, or the quest is lost for good. Once begun it can also be finished in Act 3 | 500 Nova Motes |
| Growth Pod | Elspeth, 858; pod in 1184 or 822 | 1.50 | 1.60; again in Act 3 | Red Negg |

**Games**

| Game | Where | From | Until | Reward |
| --- | --- | --- | --- | --- |
| Arena ladder: Rogue, Ixi Henchman, Sludgy, Skeleton Fighter, Werelupe Elite | Shanra, 1023 | 1.14 | 1.61: in the darkened village (flag 10) neither Shanra nor Hawker Gamzan is loaded, so no fight can be started until the village is light again. Rounds not yet won stay open | Wooden Shield (300 NP if you have a shield), then 500, 750, 1,000 and 2,000 NP. No fee; losing costs nothing (SPEC-0063) |
| Prize wheel | 1023 | 1.14 | 1.60, until Act 3 is well on | Fee 15 NP; 20 to 80 NP, or 160 NP for five wins in a row (SPEC-0059) |
| Claire's hiding game | 934 | 1.12 | 1.60, for good (the fields are out of reach after it) | The clock runs down from 300 s and the prize goes by the time left. First prize, Smoke Mote: a find with 120 s or more left (found within 180 s). Light Mote: a first find with 60 to 120 s left (the Smoke Mote is then lost), or, once the Smoke Mote has been won, the next find with 60 s or more left of the new clock of 180 s. A time-out loses nothing. A find with less than 60 s left gives nothing and ends the prizes, so being quick pays (SPEC-0059, section 6) |

**Talk.** Sir Harlag in 1163 has a line about joining the ride (flag 195, goal 78) from 1.45. Nothing waits for it, but his journal entry stays open without it. The Old Knight stands in the Meridell Outskirts (1066) from the first load after 1.23 (flag 17) until the load after he has been spoken to once (flag 144), and no longer than 1.27 (flag 148). Bridge Builder Brendel stands there from the first visit until 1.24 (flag 145), with new lines after 1.14 (127) and 1.23 (143). Nothing waits for either.

**Treasure maps you can get and dig in this act**

| Map | From | Dig | Find |
| --- | --- | --- | --- |
| 13, 14 | Village map seller, 200 NP each | Drackon Ridge | Kauvara's Potion; Four-Leaf Clover |
| 16 | Village map seller, 300 NP | Illusen's Glade | 1,312 NP |
| 19 | 1136, 200 NP | Castle Courtyard | 798 NP |
| 22 | 857, 225 NP | Inner Shadowglen | 1,116 NP |
| 23 | Root Cellar chest | Inner Shadowglen | Four-Leaf Clover |
| 24 | Village map seller, 200 NP | Plains (1230) | 1,214 NP |
| 28 | Village map seller, 200 NP | Farm | Fyora's Potion |
| 29 | 857, 260 NP | Farm Road (934) | Red Negg |
| 46 | Village map seller, 200 NP | Valley (714) | 2,580 NP |

The map seller stops selling at 1.61. Unopened digs stay for later acts.

**Chests without a map:** 950, 955, 947, Drackon Ridge (four), 1230, 934, 1083 (four), 1056, 1171, 800, 822, 956 (three), 1074, 1225. The one in 822 is never remembered: it is closed and full again each time the area loads, with a new random drop (SPEC-0048, Lock chests).

**Shops.** Village: 1131, 1133, 1136, 1140, 1143, 1172 from 1.15. Drackon Ridge: 859, until 1.60. Cogham: 855 to 858, until 1.60. Glade: 984 until 1.60. Stock and prices: SPEC-0050.

**Petpets** (feed a wild one, SPEC-0047): Outskirts (1066, the first), Farm Road fields (934), Plains (1230), Steppes (800) and canyon (822). The Cogham approach (851) has petpet sets on the disc, but its script loads none of them. A Petpet leaves at the end of the act.

**Luck.** Four-Leaf and Twelve-Leaf Clovers: one Twelve-Leaf Clover lies in 1184, one in 706; clover beds give more (SPEC-0021 "Clover patches").

### Points where a player can get stuck or lose something

- The Whinnies must be penned in one visit. Leaving the farm early resets them.
- The Miamice too: leaving 1163 before the fifth starts the hunt again.
- Officer Kendrick needs the Wooden Shield, and Tor starts with no money. The arena is free and gives the shield, so nobody can be locked out.
- The three farm errands on Farm Road end the moment Kendrick takes the signed paper (1.23), even when the work is done and only the reward is missing.
- The darkness (1.60 and 1.61) closes the Glade shop, the venom vials, and the quests of Angus, Gamon, Morag and Motara.
- **After 1.60 most of the land is out of reach.** From flag 64 until Act 3 (flag 248) invisible walls shut the west, south and east ways of Meridell Village (1023) and the way from the Plains (1230) to the valley (714). At a wall of the village Tor stops and says that he has to finish his quest first. Only the north gate, from the Plains, stays open. The Outskirts, the farm and its fields, Shadowglen, Drackon Ridge, all of Cogham and the valley cannot be reached for the rest of the act: Douglas's fangs, Elspeth's Growth Pod, Motara, the Gelert prince, the hiding game, and every dig, chest and shop there must be done before Gnarfas or left for Act 3 (the hiding game does not come back, and Motara's Mote quest must have been begun before the darkness). High for the walls; Medium that no other way leads round them (computed from the ground, not played).
- Lady Prunella must have asked for the charm before the knighting (1.52). If she has, it can still be found and handed over until the night's rest (1.53); after that the journal entry stays open for good.
- After the darkness the castle is a trap: once inside, the way to the village stays shut. The bed still heals.
- Death with Tor alone is game over; play goes on from the last save. The burrow, the Glade summit and the escape have no save point.
- Three journal entries never appear in a game begun with New Game: "Even More Training" (the lunge lesson), "Chores" (talk to Chef Henry) and "Hungry Castle Guests". The flags that open them wait for each other. Nothing is lost by it.
- **Douglas's fangs.** Only the total after each hand-in counts, and at most 40 are taken. Pay stops at 25, and only a hand-in that ends at a total of 15 to 24 closes his quest. A hand-in that jumps over this band (all 25 at once, or 14 and later 11 more) pays nothing for those fangs, and the quest can then never be closed. Going straight from below 25 to 40 also leaves no Drackonacks in his area. It happens easily: one fang picked up counts two in the bag (SPEC-0021, Important-item double give), so eight pick-ups are enough for that jump. The Drackonacks of 714 drop no fang; those of 893 do, except entities 16, 17, 19 and 29. The story does not need this quest.
- **The Chieftain before the raid.** From 193 on the approach (851) leads straight to the Steppes (800), and nothing there asks for the raid. If the Chieftain is beaten before 54 is on, the raiders are gone for good and 54, 198 and 199 can never come on: the journal row of the raid (197 to 198) stays open for ever and the next two rows are never listed, the invisible walls east of the Mayor's yard stand for ever, and line 197 comes at every approach from the east. The main story is not harmed: the east gate gives the Red Negg, 56 and 201 as usual. High for the flags.
- In the escape, the walls between the sections open only when a Sister's shot hits the right pillar. Standing with the pillar between Tor and a Sister brings it down.

### What must be built for this act

| No. | Playable up to | Packs beyond earlier ones | Characters and systems beyond earlier ones | Specs | It works when |
| --- | --- | --- | --- | --- | --- |
| 1 | 1.1 | Front end, 909, 691 | Start pages, title menu, movies, New Game kit, act start, fades | 0026, 0035, 0053, 0021 | New Game shows movies 88 and 1 and Tor stands on the farm with control |
| 2 | 1.8 | - | Walking, camera, dialogue, story flags, journal, map, Whinny herding, pickups, Square triggers, block pushing, ladders, running jump | 0033, 0018, 0022, 0049, 0051, 0029, 0048, 0045 | The Pliers can be reached and flag 119 comes on |
| 3 | 1.12 | 951 | Interiors, doors, locked chest, item swap, equipment | 0006, 0021, 0048 | Tor leaves the farm with sword and parcel |
| 4 | 1.15 | 1066, 696, 1023 | Streaming between areas, first enemies, Tor's attacks, health and death, save points, villagers, the chase | 0006, 0036, 0038, 0055, 0025, 0045 | The parcel is back and the shop doors open |
| 5 | 1.23 | 1131, 1133, 1148, 1150, 1176 | Shops, Neopoints, enemy and breakable drops, one arena round | 0050, 0021, 0063, 0039 | The Letter of Consent is held; try it with bought and with won shield, and with the hilt bought and swapped |
| 6 | 1.28 | 1184, 1217 | Plant enemies, Tentacles, boss framework, Juppie | 0064, 0065, 0062, 0015 | Movie 6 plays and Kendrick gives the chainmail |
| 7 | 1.45 | 1098, 1056, 1163, 1152, 1173, 1171 | Rest prompt, chain, spin and charged attacks, Miamice, staged breakables, Mote equipping, shield reflect, ledge, wall and ceiling climbing, the Turtum's throw | 0036, 0021, 0033, 0047, 0048, 0029, 0044 | Flag 194 comes on without setting any flag by hand |
| 8 | 1.54 | 893, 851, 842, 800 | Ixi raiders, Drackonacks, Ixi Chieftain | 0014, 0038, 0041, 0045 | Movies 8, 9 and 10 play in order and the Old Knight speaks |
| 9 | 1.61 | 1230, 706, 956, 985 | World layouts chosen by flags, cages, lift, Werelupes, Gnarfas, darkness effects | 0020, 0042, 0043, 0034 | Movie 14 plays and the Glade is dark |
| 10 | 1.66 | 1174, fallen sets of 1023 and 1098 | Dark Knights, Minions, falling pillars, crumbling tiles, Sisters' shots, act change with Tor's things put away | 0011, 0054, 0067, 0053 | Movies 16, 89 and 18 play and Roberta stands in Faerieland |
| 11 | Everything optional | 934, 947, 950, 955, 1083, 714, 1074, 1225, 1136, 1140, 1143, 1172, 1156, 1159, 855 to 859, 984, 822, 837 | Side quests, wheel, hiding game, digs, Petpets, clovers, Negg bushes | 0059, 0047, 0060, 0049, 0032, 0037 | Every quest in the table pays once, and closes at its step |

### Unknown

- The order, flags, items and prices come from the level scripts and the disc. The walking lines and jumps in goals 10 to 13, 26 (the broken bridge), 71 and 96 and the pillar steps in 107 and 109 were computed and not played.
- Whether a player can jump past the rockfall in front of the mine lift of 822 in this act. The lift tests no flag and would load the Abandoned Mines. A rockfall lies across the only way up to it until the start of Act 3 and stops a walking hero (High). A narrow strip along its south edge may let a jump through (Low; computed, not played). Default for a rewrite: the way is shut until Act 3.
- How far one can walk past the Haunted Tombs link (719) and the small links 718 and 721: they have no script and no name, and their ground was not walked.

## Act 2: Roberta in Faerieland

"Pack" is the archive number of an area; "flag" is a story flag number (SPEC-0049). "Goal" numbers are the rows of SPEC-0058, "Goal list for an automated player (Act 2)". Build details for the whole act are in SPEC-0067.

### At a glance

- You play Roberta alone. She has come to Faerieland to warn Queen Fyora of the darkness over Meridell.
- The act is short and has no boss. The danger is in the second half, when the palace turns hostile and she has to escape.
- Big steps: 1. meet the council and learn that the Queen's council must finish first; 2. find three wand parts in the gardens; 3. get the wand and pass Seradar's magic lesson in the library; 4. go to bed in the palace; 5. wake to a palace full of minions and follow a cry for help; 6. make a noise in the clocktower as a distraction; 7. rescue the captive Aisha; 8. flee by the west stairs, the east door and the Endless Staircase; 9. leave from the library landing with Solarin.
- It ends at the library's landing door: Tor and Roberta come together and Act 3 begins on the coast of Brightvale.
- In numbers: 31 story steps, 6 required areas and 1 optional shop, no bosses, one compulsory kill (the practice book), 10 movies inside the act (one can be missed), plus 2 opening movies and 2 that open Act 3.

### Start and end

**Start.**

| Item | Fact |
| --- | --- |
| Event | Tor walks into the end rectangle of the castle escape (pack 1174; the last step of Act 1). The rectangle tests no story flag. |
| What happens, in order | 0.3 s fade to black; flags 219 and 220; movie 16 queued; Act 2 start applied; movie 89 (act card) queued; flag 221; movie 18 (audience with Fyora) queued. The movies play 16, 89, 18, then pack 1300 loads. |
| Start flag | 220 ("Act 2 has started"); it stays on for the rest of the game. |
| Start-menu entry | "Act 2 Start" (index 1) on the start-point chooser. The shipped menus never open that page (SPEC-0035, section 5). It would only set flags and select Roberta; it loads Tor's farm like every other entry and runs no act start, so it is not this start. |
| Hero | Roberta only. Switching is refused until the Act 3 start. |
| Place | Entry 0 of the Palace Gardens, the south end, facing the long way north. |
| Health and magic | Filled to her maximum: health 120 + 20 for each health stat-up of Act 1, magic 150 + 25 for each magic stat-up. Luck is shared and unchanged. |
| Taken away | Everything Tor carried and all his Neopoints go into a store (the "stash"). The live petpet is dismissed. |
| Given | 3 Red Juppies, 3 Purple Juppies, the Diplomat Dress (worn), 1,150 Neopoints. No weapon, no shield, no Mote. |

**End.**

| Item | Fact |
| --- | --- |
| Event | Square at the landing door of the library (door 0 of pack 1327) with flag 240 on and 245 off (step 2.31). |
| What happens, in order | Flags 245, 246, 247; flags 400, 223 and 397 where still off; movies 27 and 29 queued; Act 3 start applied (flag 248); flags 74, 57, 49, 93, 85, 31, 19, 11, 83 and 4; movies 90 (act card) and 30 queued. The movies play 27, 29, 90, 30, then pack 886 loads. |
| Heroes after it | Both, free switching, Tor selected, both healed in full. |
| Carried over | All of Roberta's items stay. The stash is merged back: Tor's equipment and items return and the two purses are added together. Items respect their carry limits. |
| Lost | The live petpet; the two side quests of the gardens close without a reward if they were not done. |

Details: SPEC-0067 sections 2 and 3, SPEC-0053 section 3.7, SPEC-0021 "Starting equipment".

### Story steps in order

"Needs" and "Changes" were compared with the level scripts of the packs. Every door is a Square press at the prompt "Enter".

**Part 1: the gardens and the library**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2.1 | Fyora's Palace Gardens (1300) | Watch the arrival scene | Seradar walks to the council | Act 2 start | Control returns. The scene plays again on every load of the gardens until step 2.2 is done | Scene | Goal 112; SPEC-0067 5.2 |
| 2.2 | Gardens (1300), north end | Walk into the council circle | Council Herald Kekou, Seradar, the Old Lady | Flag 222 off | 222 and 396 on; the library door opens; side quest Harris Rescue starts | Council scene | Goal 113 |
| 2.3 | Gardens (1300), top of the west hill | Talk to Painter Howell | Painter Howell | Nothing (no council test) | 399 on; Faerie Bottle received; side quest Faerie Dust Paint starts | Talk | Goal 114 |
| 2.4 | Gardens (1300), lower east lawn | Touch the glowing post by the faerie pool | The pool post | Faerie Bottle held, 227 off | Faerie Bottle becomes the Bottle of Faeriedust; 227 on (wand part 1) | One line | Goal 115 |
| 2.5 | Gardens (1300), entry terrace | Pick up the Stone of Illumination | - | Nothing | 226 on (wand part 2) | - | Goal 116 |
| 2.6 | Gardens (1300), west tree | Cross the west hill, climb the tree, drop onto the branch and take the Faeriewood Stick | - | Nothing; the hill is the only way into the walled west garden | 225 on (wand part 3) | - | Goal 117; SPEC-0067 11.2 |
| 2.7 | Gardens (1300), east door | Enter the library | - | 222 on | Library loads | - | Goal 118 |
| 2.8 | Fyora's Library (1327) | Talk to Seradar | Master Seradar | 222 on (he is present only then) | 224 on; journal rows for the parts still missing | Talk | Goal 119 |
| 2.9 | Library (1327) | Talk to Seradar again with all three parts | Master Seradar | 224, 225, 226 and 227 on | Stone and Stick taken, the bottle stays; Magic Twig (wand) and Book of Shields received, wand drawn; 228 and 229 on | Talk | Goals 120, 121 |

Order of 2.2 to 2.8: steps 2.2, 2.3, 2.5 and 2.6 can be done in any order; 2.4 waits for 2.3; 2.7 waits for 2.2; 2.8 waits for 2.7. The player may talk to Seradar first and return to the gardens for the parts. Step 2.9 waits for 2.4, 2.5, 2.6 and 2.8, and always takes a talk of its own after 2.8.

**Part 2: the magic lesson (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2.10 | Library (1327) | Lesson 1: press attack once (Circle or R2) | Seradar | 229 on | 1 s later 230 on | Talk | Goal 122; SPEC-0067 4.9 |
| 2.11 | Library (1327) | Lesson 2: hit the practice book once | Shooting Spellbook | 230 on | 231 on | Camera shows the book, talk | Goal 123 |
| 2.12 | Library (1327) | Lesson 3: hold attack for more than 30 ticks, then release | Seradar | 231 on | 1.5 s later 232 on | Talk | Goal 124 |
| 2.13 | Library (1327) | Lesson 4: press attack three times quickly (the count drops by one every 30 ticks) | Seradar | 232 on | 1 s later 233 on; 101 Fire Motes received in all | Talk | Goal 125 |
| 2.14 | Library (1327) | Lesson 5: destroy the practice book (35 health) | Shooting Spellbook | 233 on | 234 on; Neophyte Garb received; then 235 on; back in the gardens beside the council | Scene with the herald, movie 19 | Goal 127 |

**Part 3: the palace, the night and the cry for help (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2.15 | Gardens (1300), west door | Cross the west hill again and enter the palace | - | 235 on, 92 off | Palace loads | - | Goal 128 |
| 2.16 | Fyora's Palace (1335) | Climb the west lobby ramp and go to the bed. Kekou runs ahead as a guide; following him is not required | The bed (prompt "Sleep") | 235 on, 92 off | 236 and 92 on; 13 minions replace the townsfolk; the way back to the gardens shuts. She is not healed | Movie 20 | Goal 129; SPEC-0067 5.4 |
| 2.17 | Palace (1335), central hall | Walk into the hall | A woman's voice | 236 on, 237 off | 237 on. The hall lies across the only way to the next step, so it cannot be missed | Short scene | Goal 130 |
| 2.18 | Palace, north wing (1344), north-west pit | Go down the ramp into the pit, jump on the square pillar, run and jump to the block, pull up, then jump once on top of the block | The dark faerie and the captive Aisha, seen in the movie only | 237 on, 238 off; her own body, not a shot | 238 on; the south door opens | Movie 22 | Goal 133; SPEC-0067 5.5 |
| 2.19 | Palace (1335), south door | Go back to the hall and enter the clocktower | - | 238 on, 239 off | Clocktower loads | - | Goal 134 |

**Part 4: the distraction (free order inside)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2.20 | Fyora's Clocktower (1324) | Walk down the spiral to the lower floor | - | - | - | One hint line on arrival | Goal 135 |
| 2.21 | Clocktower (1324), lower floor | Pull the first big block two steps north onto its plate | Movable block | - | The plate's mark is held (no flag). Nothing visible changes yet: a beam for this plate shows only when the bells were done first | Short scene | Goal 136; SPEC-0048 |
| 2.22 | Clocktower (1324), lower floor | Slide the second big block three steps north, then push it two steps east onto its plate | Movable block | - | The second plate's mark is held (no flag); as in 2.21, no beam shows before the bells are done | Short scene | Goal 137 |
| 2.23 | Clocktower (1324), bell platform | Go up the ramp and push the three bells onto the three plates (6, 4 and 7 pushes) | Three bells | - | Each plate speeds the machine up (no flag) | Short scene for each | Goals 138 to 141 |
| 2.24 | Clocktower (1324) | The bells ring as soon as the last of the five pieces is in place | - | 2.21, 2.22 and 2.23 all done in one visit | 239 on | Movie 23 | Goal 141; SPEC-0041 pack 1324 |
| 2.25 | Clocktower (1324) | Climb back to the entrance and leave | - | - | Palace hall | - | Goal 142 |

Steps 2.21, 2.22 and 2.23 can be done in any order, and so can the bells.

**Part 5: the rescue and the escape (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2.26 | North wing (1344), west doorway | Walk to the closed doorway just past the seam | The Aisha, in the movie only | 239 on, 240 off | 240 on | Movie 24 | Goal 143 |
| 2.27 | Palace (1335), west stairs | Run to the west stairs | 14 new minions replace the old set | 240 on, 241 off | 241 on; the lobby below is walled off; the east door opens | Movie 25 | Goal 144 |
| 2.28 | Palace (1335), east door | Run to the far east side and use the door | - | 241 on, 242 off | 242 on; Endless Staircase loads | Movie 26 | Goal 145 |
| 2.29 | Endless Staircase (1299) | Break the loop by crossing the two invisible lines in the order lower, upper, lower, lower, upper. The first pass over the upper line on the way down, and the last pass over the lower line on the way out, do nothing | Two hidden gates; three Evil Harris on the way | - | The loop ends (no flag) | - | Goals 146 to 152; SPEC-0028 "Pack 1299 looping-door puzzle" |
| 2.30 | Endless Staircase (1299), bottom | Leave by the bottom door | - | 248 off (always so in Act 2) | 243 on; library loads at its inner door | - | Goal 153 |
| 2.31 | Library (1327) | Cross the hall to the landing door and use it | Five Biting Spellbooks | 240 on, 245 off | End of Act 2 (table above) | Movies 27, 29, 90, 30 | Goals 154, 155 |

**Check of the chain.** Start gives 221. 2.2 gives 222 for 2.7 and 2.8. 2.3 gives the bottle for 2.4. 2.4 to 2.6 give 225 to 227 and 2.8 gives 224, all for 2.9. 2.9 gives 229 for 2.10, and each lesson sets the flag of the next (230, 231, 232, 233), up to 235 in 2.14 for 2.15 and 2.16. 2.16 gives 236 for 2.17, which gives 237 for 2.18, which gives 238 for 2.19. 2.21 to 2.23 complete 2.24 (239) for 2.26 (240), for 2.27 (241), for 2.28 (242). 2.28 leads to 2.29 and 2.30, and 2.31 needs only 240, from 2.26. No step needs anything a later step gives.

### Map of the act

| Area (map name) | Pack | Connects to | Open from | Closes |
| --- | --- | --- | --- | --- |
| Fyora's Palace Gardens | 1300 | East door: library. West door: palace. Tower door: Vorsh's shop | Start | At step 2.16, for the rest of the act. Open again in the last chapter of Act 3 |
| Vorsh's shop (no name and no map page: the map does not open there) | 1433 | Gardens | Start; the tower itself is invisible, the door works | With the gardens |
| Fyora's Library | 1327 | Landing door: gardens (step 2.31: Act 3). Inner door: Endless Staircase, shut all act from this side | Step 2.2 | First visits end with step 2.16; one more visit from 2.30 to 2.31 |
| Fyora's Palace | 1335 | West door: gardens (until 2.16). South door: clocktower. East door: staircase. On foot: north wing | Step 2.14 | At step 2.28 |
| Fyora's Palace, north wing | 1344 | On foot: palace. Its inner gates to the Queen's chambers stay shut until Act 3 | Step 2.15; its minions are there from 2.16 | At step 2.28 |
| Fyora's Clocktower | 1324 | Palace | Step 2.18 | Once 239 is on and she has left (2.25), for good |
| Endless Staircase (map: Fyora's Library) | 1299 | Bottom door: library. Top door: shut in this act | Step 2.28 | At step 2.30; used again in Act 3 |

Save points: gardens (1), library (1), palace (2). None in the north wing, the clocktower, the staircase or the shop.

### Enemies and bosses

There is no boss. Only the practice book has to be destroyed; everything else can be avoided, and avoiding is the sensible way: magic does not come back above a small reserve.

| Where | From | Who |
| --- | --- | --- |
| Gardens; clocktower | - | Nobody hostile |
| Library | 2.11 to 2.14 | Practice Shooting Spellbook (35 health), compulsory. She cannot lose lessons 4 and 5: her health is refilled |
| Palace | 2.16 to 2.27 | 13 minions: 6 Grunts, 4 Magicians, 3 Archers, many of them hidden |
| Palace | 2.27 to 2.28 | 14 minions: 2 Grunts, 4 Magicians, 8 Archers |
| North wing | 2.18 to 2.27 | 9 minions: 3 Grunts, 2 Warriors, 4 Archers. A Warrior stands on the route; the wand cannot kill Warriors |
| Endless Staircase | 2.29 | 3 Evil Harris (75 health) |
| Library | 2.31 | 5 Biting Spellbooks (35 health); they bite when she looks away |

Killed minions come back when a movie reloads their pack. Numbers and behaviour: SPEC-0067 section 8, SPEC-0064, SPEC-0065.

### Items, abilities and upgrades

| Item | Where | From | Required |
| --- | --- | --- | --- |
| Diplomat Dress, 3 Red Juppies, 3 Purple Juppies, 1,150 Neopoints | Start kit | Start | Automatic |
| Faerie Bottle, then Bottle of Faeriedust | Howell, pool post | 2.3, 2.4 | Yes |
| Stone of Illumination | Gardens | 2.1 | Yes |
| Faeriewood Stick | Gardens, west tree | 2.1 | Yes |
| Magic Twig (first wand: ranged attack, held full shot, quick volley) | Seradar | 2.9 | Yes |
| Book of Shields (guard; takes 20 off a blocked hit) | Seradar | 2.9 | Yes |
| Fire Motes, 101 | Lesson 4 | 2.13 | Given; equipping them is optional |
| Neophyte Garb (outfit) | After lesson 5 | 2.14 | Given |
| Potion of Power | Harris Rescue | 2.2 | Optional |
| Twelve-Leaf Clover (luck +3 for both heroes, once) | Clover bed, west garden, small chance while walking in it | 2.1 | Optional |
| Loose Motes in the gardens | 2 Light, 6 Bubble, 3 Fog; by luck 2 Wind, 1 Nova, 1 Fog | 2.1 | Optional |
| Smoke Mote | Library, a standing jump by the south-east gallery | 2.7 | Optional |
| Speckled Negg; Wind Mote | Palace, east side; near the bed | 2.15 | Optional |

The Nova Mote, Sun Mote and second Book of Shields on the library's upper floor cannot be reached. There are no chests and no dig sites in this act.

### Optional things

| What | Where | From | Until | Reward |
| --- | --- | --- | --- | --- |
| Harris Rescue (side quest): climb the east tree to the pet Harris | Gardens | 2.2 | 2.16, for good | One Potion of Power |
| Faerie Dust Paint (side quest): return to Howell with the filled bottle | Gardens | 2.4 | 2.16, for good | A painting scene; no item |
| Hidden tower: bring a Meowclops to the tower's circle in the west garden | Gardens | 2.1 | 2.16; possible again in the last chapter of Act 3 | The tower becomes visible; nothing else |
| Meowclops petpet: feed the wild one | Gardens | 2.1 | 2.16; again in Act 3 | +1 magic per second while it stays; it also shows the hidden tower |
| Noil petpet: feed the wild one | Clocktower, lower floor | 2.20 | 2.25, for good here | +1 health per second while it stays |
| Garden stalls: Fizlar (3 potions) and Visal (5 foods) | Gardens | 2.1 | 2.16 | 20 to 500 Neopoints each |
| Vorsh's shop | Tower door, west garden | 2.1 | 2.16; again in Act 3 | Potions, Neggs, a wand and a dress for 1,500 to 8,000 Neopoints, more than the start money; the Golden Shield is refused until Act 3 |
| Coin bush (3 plants) | Gardens, beside the pool post | 2.9 (needs the wand) | 2.16 | About 10 Neopoints a cut at luck 0, more with luck; grows back in 73 s |
| Seeing the captive's cry: walk to seated Seradar near the bed | Palace | 2.16 | 2.28 | Movie 21; nothing else |
| Book stations | Library (13), palace (1) | 2.7, 2.15 | Library: not lost | Reading only |

There is no minigame in Act 2. Act 1 side quests stay in the journal but cannot be advanced here. Details: SPEC-0067 section 9, SPEC-0047, SPEC-0050.

### Points where a player can get stuck or lose something

- **The bed is the point of no return.** After step 2.16 the gardens and the friendly library are gone, and with them both side quests, the stalls and the coin bush.
- **Any death is game over.** Roberta cannot be replaced or revived. The game goes back to the last save or load; nothing is saved automatically. Save at the palace points before 2.18 and before 2.28.
- **Magic is limited.** After the lesson about 100 remains, and it refills by itself only to about a tenth of the maximum. A magic Juppie, food or a Meowclops is the only way back up.
- **The clocktower and the staircase forget.** Neither puzzle is saved. Leaving the clocktower before it is solved puts its blocks and bells back, which is also the way out if they are in a bad place. The staircase cannot be left before it is solved.
- **Step 2.18 is easy to misread.** Standing on the block does nothing; she has to jump on it. From step 2.18 until 2.24 a line about needing noise repeats once a minute while she is in the main palace area (1335); it does not play in the north wing or the clocktower.
- **Arrival in Act 3.** The first floor of pack 886 is a small safe patch in deadly water; a wrong step is game over.
- No way to block the story for good is known in this act: nothing can be sold in this game, and every door that shuts leaves the way forward open.

### What must be built for this act

Each milestone adds to the ones before it.

1. **Playable up to 2.1.** Act 2 start (hero change, stash, kit, swap lock), queue of several movies with a return area, gardens (1300) with the arrival scene. SPEC-0053 3.7, SPEC-0021, SPEC-0026, SPEC-0045, SPEC-0067 sections 3 and 5.2. *Works when:* after movies 16, 89, 18 Roberta stands in the gardens with exactly the kit and 1,150 Neopoints, and switching is refused.
2. **Up to 2.6.** Council scene; Howell, the Old Lady, stall keepers and guards; the pool post; per-tick check for the three parts; wall climbing; the invisible west garden wall. SPEC-0022, SPEC-0033, SPEC-0018, SPEC-0067 11.2. *Works when:* 222, 225, 226, 227 and 399 are on, whatever the order.
3. **Up to 2.9.** Library (1327), its five staff and Seradar with his part-by-part hints, two journal states. SPEC-0044, SPEC-0056, SPEC-0049. *Works when:* the second talk with all parts takes two of them and gives wand and shield book.
4. **Up to 2.14.** Roberta's wand combat, target choice, magic cost, guard; the practice book; five lessons; Motes. SPEC-0036, SPEC-0040, SPEC-0065, SPEC-0067 4.9. *Works when:* each lesson ends only by its own action and movie 19 returns her to the gardens.
5. **Up to 2.17.** Palace (1335), its townsfolk by zone, Kekou's tour, the bed, change of characters and music, first minion set (Grunt, Magician, Archer), drops. SPEC-0043, SPEC-0038, SPEC-0064. *Works when:* sleeping fills the palace with 13 minions and the west door only shows a line.
6. **Up to 2.19.** North wing (1344) as a neighbour area walked into without a load; Warriors; ledge hang and pull-up; feet test of the trigger box. SPEC-0006, SPEC-0030, SPEC-0039, SPEC-0067 5.5 and 6. *Works when:* standing on the block does nothing, a jump there plays movie 22, and the 9 minions appear only once she is in the wing after the bed.
7. **Up to 2.25.** Clocktower (1324): push, pull and slide blocks, plates, bells, turning machine. SPEC-0048, SPEC-0041. *Works when:* the puzzle finishes with the bells last and with a big block last.
8. **Up to 2.28.** Rescue trigger, west stairs, second minion set, east door. *Works when:* movies 24, 25 and 26 follow in that order and each door shows its refusal line when used too early.
9. **Up to 2.30.** Endless Staircase (1299): same-area gates that also move the camera and nearby characters; Evil Harris. SPEC-0028, SPEC-0037. *Works when:* the order lower, upper, lower, lower, upper lets her walk out at the bottom and a wrong crossing costs one step.
10. **Up to 2.31.** Library in its dark state with Biting Spellbooks; Act 3 start with the stash merge; pack 886 arrival. *Works when:* four movies play, both heroes are present, Tor is selected, and both purses are added.
11. **Side content.** Harris Rescue, painting scene, hidden tower, petpets, stalls, Vorsh's shop, bush and clover, book stations, save points in all states. SPEC-0067 section 9, SPEC-0047, SPEC-0050, SPEC-0060, SPEC-0025.

### Unknown

- The climbs and long walks (steps 2.6, 2.18, the east tree, the door of Vorsh's shop while the tower is invisible) were worked out from the level geometry, not played. The rules and positions are firm; how forgiving they feel is not known.
- What the movies show is known only from their place in the story, their length and the journal texts, so the Aisha, the dark faerie and Solarin are named here from the journal.

## Act 3: Tor and Roberta win back Meridell

"Pack" is the archive number of an area; "flag" is a story flag number (SPEC-0049). "Goal" numbers are the rows of SPEC-0058, "Goal list for an automated player (Act 3)"; goals 500 to 514 stand at the head of its Act 4 list. NP is Neopoints.

### At a glance

- You play both heroes and change between them at any time, except during one short part in the Werelupe burrows.
- They land in Brightvale. Meridell is held by the Darkest Faerie's minions, and King Skarl and Queen Fyora are prisoners.
- This is the longest act and the only one with a large free part.
- Big steps: 1. clear the landing and ask King Hagen for help; 2. read four books in his library; 3. beat the Plague Serpent and get the Bogshot bridge mended; 4. free Market Town from the Black Knight; 5. free Tor's farm from the Juppie monster; 6. free the miners of Cogham; 7. win Illusen's Charm from the Werelupe King; 8. save Illusen; 9. bribe a way into the occupied town and go through the dungeons to Fyora's Rod; 10. free King Skarl from the three Faerie Sisters, return to Faerieland and spring the trap in Queen Fyora's chambers.
- After step 2 the player may do 3, 4 and 7 in any order; 5 and 6 wait for the bridge. From step 8 on the order is fixed.
- It ends when the trap is solved: Queen Fyora is free and the heroes are sent to Altador.
- In numbers: 72 story steps, 65 area packs on the required way and 58 optional ones, 8 bosses and one boss trap, 23 movies inside the act, plus 2 opening movies and 3 at the change to Act 4.

### Start and end

**Start.**

| Item | Fact |
| --- | --- |
| Event | Square at the landing door of the library (door 0 of pack 1327) with flag 240 on and 245 off (step 2.31). |
| What happens, in order | Flags 245, 246, 247; flags 400, 223 and 397 where still off; movies 27 and 29; Act 3 start (flag 248); flags 74, 57, 49, 93, 85, 31, 19, 11, 83 and 4 (they turn on the "occupied" state of the regions); movies 90 (act card) and 30. Then pack 886 loads. |
| Start-menu entry | "Act 3 Start" (index 2) on the start-point chooser, which the shipped menus never open (SPEC-0035, section 5). It is not this start: it runs no act start, and it also sets flag 298. |
| Heroes | Both. Free switching (L1 and R1 together); Tor is selected. |
| Place | Entry 0 of pack 886, a small safe patch of shore in deadly water. |
| Health and magic | Both full, all status effects cleared. Base values: Tor 150 health and 90 magic, Roberta 120 health and 150 magic, plus the stat-ups found so far (Tor 25 and 15 each, Roberta 20 and 25 each). |
| Items and money | Roberta's things stay. Tor's stored things come back within the carry limits, and the two purses are added. |
| Taken away | The live petpet. |

**End.**

| Item | Fact |
| --- | --- |
| Event | A hero walks into the exit sphere in the Queen's chambers (pack 1428) with flag 330 on (step 3.72). |
| What happens, in order | Flag 331; both figures of the trap are removed; movie 56; Act 4 start (flag 332: both heroes healed, free switching, petpet dismissed); movie 91 (act card); flag 333; movies 57 and 58. Then pack 1411 (Altador) loads. |
| Carried over | All items and Neopoints, all stat-ups, the Sorcerer's Wand (in place of Fyora's Rod), the Rope Gun, the Sword of the Ancients. |
| Used up on the way | The three Bogberries, the Werelupe Fang Necklace, the Golden Trove of Riches, 1,000 NP, Fyora's Rod. Illusen's Charm stays with the heroes in normal play. |

Details: SPEC-0053 section 3.7, SPEC-0049 "Act-start setup", SPEC-0021 "Neopoints".

### Story steps in order

"Needs" and "Changes" were compared with the level scripts of the packs. Doors are a Square press at the prompt "Enter". Walks between neighbour areas are not listed as steps; the map section gives them.

**Part 1: Brightvale (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.1 | Western Brightvale, the landing (886) | Kill the three guards on the terrace | 2 Minion Archers (flying), 1 Minion Brute | 250 off | 250 on; the barrier on the road goes | Movie 32 | Goals 300 to 302; SPEC-0039 |
| 3.2 | Brightvale Outskirts (753) | Walk the castle road through Western Brightvale (704), the Crossroads (880, 702) and use the castle gate | - | 250 | 68 and 251 on; Brightvale Village loads | Movie 33 | Goals 303 to 305; SPEC-0042 |
| 3.3 | Brightvale Village (758) | Cross the village to the castle door | - | - | Brightvale Castle loads | - | Goal 306 |
| 3.4 | Brightvale Castle (777) | Walk up to the throne | King Hagen and his court | 252 off | - | Movie 34 | Goal 307; SPEC-0045 |
| 3.5 | Castle (777) | Walk back to the throne doors from the inside (movie 34 has put the hero in the throne room, and the doors are shut); the scene then puts him outside | King Hagen | Movie 34 seen in this visit, 252 off | 252 and 69 on; the castle road's side walls open for good; the castle exit shuts until step 3.10 | Movie 35 | Goal 308 |
| 3.6 | Castle library (777) | Step on the plate at the library entrance | Two sliding bookcases | - | A way up to book 1 opens. (The plate also turns 252 on, but it cannot be reached before 252 is on as long as the library doors are solid; Medium) | Short scene | Goal 309 |
| 3.7 | Library (777), south | Climb the ladder and press Square at book 1 | - | 3.6 in the same visit | 253 on; three bookcases slide | One line | Goal 310 |
| 3.8 | Library (777), north | Reach book 2 | - | 253 (only by reach) | 254 on; a bookcase slides | One line | Goal 311 |
| 3.9 | Library (777), west | Reach book 3 | - | 254 (only by reach) | 255 on; a bookcase slides | One line | Goal 312 |
| 3.10 | Library (777), middle | Reach book 4 | - | 255 (only by reach) | 256 on; the castle exit opens | One line | Goal 313 |
| 3.11 | Castle, village, Outskirts (777, 758, 753) | Leave; the heroes are met on the road just outside the gate | A Gelert Assassin (800 health). Short live fight between movies 36 and 37; it ends at more than two counted hits on him, at the selected hero below 0.55 of full health, or when the hero leaves the circle | 253 to 256 on | 258 on | Movies 36 and 37 | Goals 314 to 317 |

**Part 2: the free part**

Groups A, B and C can be done in any order, also mixed. Groups D and E need the bridge of group A and can also be done in any order. The Glade (part 3) waits for A, C and D; the way into the dungeons (part 4) waits for all five.

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **A** | **Bogshot: the bridge** | | | **252** | | | |
| 3.12 | Bogshot Swamp (735), north end | Pick up the White Bogberries | - | - | Item held | Short scene | Goal 323 |
| 3.13 | Bogshot Swamp (735), west side | Pick up the Red Bogberries | - | - | Item held | Short scene | Goal 325 |
| 3.14 | Bogshot Swamp (735), the pit | Jump to the ring and beat the Plague Serpent | Plague Serpent (boss) | 263 off | 263, 75, 50 and 70 on; a walkway rises | Movie 38 | Goals 326 to 329; SPEC-0016, SPEC-0044 |
| 3.15 | Swamp pit (735) | Take the Black Bogberries from the islet in the pit | - | 263 | Item held | - | Goal 330 |
| 3.16 | Apothecary's house in Bogshot Village (745, door of 722) | Give the berries (by talking, or just by walking in with them) | Apothecary Fautt | 75 on, 76 off, all three berries | One of each berry taken; 264 and 76 on; the villagers' words change at once, but the healthy people stand there only after 722 has been loaded afresh (walked far away, or saved and loaded) | Talk | Goals 331 to 333; SPEC-0043 |
| 3.17 | Bridge builder's house (752, door of 722) | Talk to the builder | Bridge Builder Brendel | 76 | 265 on | Talk | Goals 334, 335 |
| 3.18 | Western Brightvale, the bridge (699) | Cross the mended bridge into Meridell Plains (1230) | - | 265 on when 699 loads | 266 on; the deck is whole: the only land way to Meridell | - | SPEC-0042 (699) |
| **B** | **Market Town: the treasure** | | | **252** | | | |
| 3.19 | Crossroads (880), road to Market Town | Kill the three guards | 3 Dark Knights | 296 off | 296 on; the town door opens | - | Goal 336 |
| 3.20 | Market Town (991) and Black Keep Grounds (986) | Go through the town and climb the keep to the door at its top | Many Dark Knights, Minion Warriors and Magicians | 296 | - | - | Goals 337, 341, 342; SPEC-0042 (986) |
| 3.21 | Top of the keep (989, no name shown) | Beat the Black Knight | Black Knight (boss) | 298 off | 51, 298 and 86 on; Market Town is free, its prices fall to normal | Movies 46 and 47 | Goals 342 to 345; SPEC-0012 |
| 3.22 | Trader's Guild in Market Town (1017) | Enter, watch the scene, then talk to the guild master | Guildmaster Marl | 298 on, 299 off | 300 on, then 299 on; **Golden Trove of Riches** received | Scene, talk | Goals 346, 347; SPEC-0044 |
| **C** | **Werelupe Woods: Illusen's Charm** | | | **252** | | | |
| 3.23 | Werelupe Graveyard (1257), through Werelupe Woods (1250) | Walk in; go to the first crypt door. The scene can be passed by: its box (x 1630 to 1656, z -1832 to -1804) lies north of the direct way from the entrance and the save point to that door (Medium-High, computed) | A Gelert Assassin, in the scene only | - | 267; 676 with the scene. Only the scene itself asks for 676, so 3.24 does not need it | Scene | Goals 368, 371, 372; SPEC-0039 |
| 3.24 | Crypt of the Fallen (1247) | Step on the first plate, push the block onto the second plate | Skeletons | - | The way to the altar opens | Short scene | Goal 374; SPEC-0041 |
| 3.25 | Crypt of the Fallen (1247), altar | Kill the Death Knight and take what he drops | Death Knight | 3.24 | **Werelupe Fang Necklace**; 78, 269 and 270 on | Scene | Goals 375, 376 |
| 3.26 | Werelupe Woods (1250), the grave | Walk to the grave with the necklace | - | Necklace, 77 off | 77 on; necklace gone; the ground opens to the burrows | Scene | Goals 381, 382; SPEC-0042 |
| 3.27 | Werelupe Burrows Upper (1244) | Walk in; Roberta goes on alone | Roberta, then Werelupes | 272 and 273 off | 271 on; switching locked to Roberta | Scene | Goals 383, 384; SPEC-0039 |
| 3.28 | Burrows Upper (1244), west end | Reach the narrow end and break through | Roberta | 3.27 | 272 on; Tor is active, switching locked to Tor | Two scenes | Goals 385, 386 |
| 3.29 | Werelupe Burrows Upper (1244), Middle (1245) and Lower (1246), joined by 1255 | With Tor, walk down through the middle burrows to the lair. Tor cannot go back up to the woods before the King is beaten | 37 Werelupes; none has to be killed. 1244 on Tor's side: 2 Bashers. 1245: 10 Bashers, 4 Bone Throwers. 1246 before the lair: 11 Elites, 2 Bone Throwers; in the lair 8 Bashers | 272 | - | Movie 41 | Goals 387, 388 |
| 3.30 | The lair (1246) | Beat the Werelupe King; stay in the arena or step back in | Werelupe King (boss) | Movie 41 | 273 on; free switching again; **Illusen's Charm** | Movie 42 | Goals 389 to 391; SPEC-0019 |
| **D** | **Tor's farm: the Rope Gun** | | | **265, 266** | | | |
| 3.31 | Shadowglen Woods (1184) | Walk up to the burrow entrance | - | 277 off | 277 on; the ground at the entrance changes and lets the hero in | Movie 40 | Goals 348, 349; SPEC-0042 |
| 3.32 | Shadowglen Woods (1184) to the nest (1217, no name shown) | Go through the sinkhole: from 1184 (movie 40) fall into 1220, walk to its end, come out in the upper part of 1184 and enter the burrow | 15 Flower Monsters in 1220; farm people held captive | 277 (by the ground) | - | Scene | Goals 350, 351; SPEC-0045 |
| 3.33 | The nest (1217) | Beat Juppie; only Roberta's shots at the mouth hurt it | Juppie monster (boss), Tentacles | 278 off | 278, 84, 5 and 6 on; the farm people are free | Scene | Goals 352, 353; SPEC-0015 |
| 3.34 | The nest (1217) to Ellis Family Farm (909) | Go to the farm by the exit on the farm side of the nest, the only one the win opens (the vines on the woods side stay for good). The farm's script does not ask which way he came | Papa Hubert and family | 6 on, no Rope Gun held | **Rope Gun**; 279 on | Scene | Goal 354; SPEC-0043 (909) |
| **E** | **Cogham: the cloak** | | | **265, 266** | | | |
| 3.35 | Drackon Ridge (893), Cogham Village (851), Cogham Steppes (822), Abandoned Mines (861, 864) | Go down into the mines | Drackonacks, Dark Ixi | - | 287 and 60 on | - | Goal 355; SPEC-0044 (864) |
| 3.36 | Abandoned Mines (864), the smelter floor | Beat the Ixi Chieftain | Ixi Chieftain (boss) | 287 | 293 on | Scene | Goals 361 to 364; SPEC-0014 |
| 3.37 | Abandoned Mines (864) | Walk to the exit south-west of the arena | Mayor Jurgin (absent if he was talked to in the furnace zone) | 293 | 58 and 288 to 292 on; the hero stands in the Steppes (822) | Scene | Goal 365 |
| 3.38 | Cogham Village (842) | Walk into the village | The freed villagers | 58 on, 59 off; 56 on if 55 is on (always so after Act 1) | 59 on; **Tattered Cloak** | Scene | Goal 366; SPEC-0045 |

**Part 3: Illusen's Glade (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.39 | Illusen's Glade (706, 956) | Go in and walk to the foot of the broken lift | - | Illusen's Charm (a barrier in 706 stands without it) | 65, then 281 and 66 on | Movie 43 | Goals 395, 396; SPEC-0043 |
| 3.40 | Glade (956) | Climb the lift shaft with three Rope Gun shots | - | Rope Gun (by the ground), 281 on | 282 on | - | Goal 397; SPEC-0033 |
| 3.41 | Glade top (985) | Walk onto the high ledge; beat the assassin and his doubles | Gelert Assassin (boss) | 66 on, 283 off | 284 and 301 on; the wall opens; the cloud walls round the town are gone | Scenes | Goals 398, 399; SPEC-0013 |
| 3.42 | Glade top (985) | Walk through the opened wall | Illusen the Earth Faerie | 284 | **Illusen Faerie Globe**; 67, 283 and 302 on | Movie 44 | Goal 400 |

A leftover of the script: 65 units past the ledge lies a second trigger which, with 282 on and 284 off, would finish 3.41 and 3.42 at once without a fight (284, 67, 20 and 302, movie 44, the globe in exchange for the charm). Normal play cannot use it. The only way to it leads through the fight trigger on the ledge, and the fight loads after about 1.1 s, long before the hero is there; after the fight 284 is on and the trigger does nothing (High for the flags, Medium for the ground; computed, not played).

**Part 4: into the occupied town (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.43 | Meridell Village (1023) | Put on the Tattered Cloak (item screen) and stay unseen; pay for a way in | Rory the Shady Guy | 284 (else a cloud wall shuts the town); cloak worn; 304 off; 1,000 NP | 303 on (wearing it), 13 on; 1,000 NP gone | Scene, talk | Goals 401 to 405; SPEC-0045 |
| 3.44 | Village (1023) to the thieves' den (1139, no name shown) | Use the den's door | - | 13 | 304 on | - | Goal 406; SPEC-0039 |
| 3.45 | Thieves' den (1139) | Talk to the head thief | Heermedjet | 678 off | 678 on | Talk | Goal 407 |
| 3.46 | Thieves' den (1139) | Talk to him again with the treasure | Heermedjet | 678; Golden Trove of Riches | Treasure gone; the heroes are dropped into the sewers, whose start sets 35 and whose arrival step sets 305 (the den sets neither) | Movie 49 | Goals 408, 409 |

**Part 5: the dungeons (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.47 | Ancient Sewers (1129) | Pull the gate lever (21), then the water lever (22), and cross the corridor between the halls with two Rope Gun shots. The west lever (2) only opens a short cut to the town. The script takes any order, but block 27 stands before lever 22 until lever 21 is pulled (Medium-High) | Tentacles, Slorgs | Rope Gun (by the ground) | 36 and 307; 38 and 308; 306 for the short cut | Short scenes | Goals 410 to 412; SPEC-0042 |
| 3.48 | Ancient Sewers (1130) | Set the gears: lever 7, 6, 7, 5, then the main switch (the test button) | - | 675 off | 675 on; the main door opens | Movie 50 on arrival | Goals 413 to 418; SPEC-0041 |
| 3.49 | Ruined Caves (1080), corridor (685, no name shown), Oubliette (1078) | Cross the corridor by its rope target, or by its side slabs, and walk into the Oubliette | Spyders, spirits | 675 | 39 and 309, then 310: the gate falls shut behind the hero | Short scene | Goals 419, 420, 422, 423; SPEC-0032 |
| 3.50 | Oubliette (1078) | Push the first crate onto the plate that holds the first door, then go down to the sunken channel | - | - | Way to the channel | - | Goals 421, 426; SPEC-0041 |
| 3.51 | Sunken channel (685) | Kill the Restless Spirits until one drops the key | 5 Restless Spirits | - | **Knight's Crypt Keys**; 312 (and 311, if still off) on as soon as the hero is back in 1078 with the key | - | Goal 421 |
| 3.52 | Oubliette (1078) | Pull the lever at the channel's end | - | 3.50 | 670 on; the way back opens | - | Goal 425 |
| 3.53 | Oubliette (1078), the gate | Open the gate with the key. Trying it without the key only sets 311 | - | 310; 312 or the key | The gate is open | - | Goals 424, 427 |
| 3.54 | Ruined Caves (1079) | Open two gates with the key and walk through each before it falls | - | Key (kept) | - | - | Goals 428, 429; SPEC-0042 |
| 3.55 | Knights Crypts (1081) | Survive the closed room | 3 Death Knights | 41 off | 313 and 41 on; **Sword of the Ancients** | Scene | Goals 430 to 432 |
| 3.56 | Knights Crypts (1081) | Go on to the vault | - | 41 | 314 and 315 on; 44 on when the vault loads | Movie 51 | Goals 433, 434 |
| 3.57 | Meridell Treasure Vault (1096) | Beat the Draik by throwing its breath back with the shield and a matching Mote | Undead Draik (boss) | A shield; Water and Lava Motes lie in the vault | 45 and 316 on; the east room opens | Scene | Goals 435, 436; SPEC-0029 6.12 |
| 3.58 | Vault (1096), east room | Take the wand | - | 45 | **Fyora's Rod**; 317 on; the tower door opens | Scene | Goals 437, 438 |
| 3.59 | Vault tower (1096) | Climb: a rope shot, three levers with lifts, a rope shot | - | Rope Gun, 317 | 318 on | - | Goal 439; SPEC-0041 |
| 3.60 | Vault tower (1096), top | Leave by the top exit | - | - | 319 on; the food chute (1173, no name shown) loads | - | Goal 440 |

**Part 6: Meridell Castle (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.61 | Food chute, castle ground floor (1152), great hall (1098, no name shown), 2nd floor stair (1121) | Walk up through the castle | Valrigard (in the food chute); three Minion Grunts in 1152, six Dark Knights in 1098 | - | - | - | Goals 441 to 444; SPEC-0043 (1173), SPEC-0037 (1152), SPEC-0045 (1098) |
| 3.62 | King's chambers (1122, no name shown), middle floor | Beat three waves behind a closed gate | Waves of 3, 3 and 2 minions | 320 off | 320 on; the gate opens | Scenes | Goals 445 to 447 |
| 3.63 | King's chambers (1122), top floor | Walk into the west wing | Vanity, Spite and Malice; King Skarl | 320 and 31 on | The fight starts; both heroes are healed | Movie 52 | Goal 448; SPEC-0011 |
| 3.64 | King's chambers (1122) | Hit one sister with a shot of Roberta to break the shield, then beat all three | Faerie Sisters (boss) | 3.63 | 321, 93 and 322 on | Movies 53 and 54 | Goals 449, 450 |

**Part 7: back to Faerieland (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.65 | Fyora's Palace Gardens (1300) | Cross the gardens to the library door | Minion Warriors, Magicians, Brutes | 222 on, 94 off | Library loads. The palace door of the gardens stays locked | - | Goals 500, 501; SPEC-0045 |
| 3.66 | Fyora's Library (1327) | Cross to the inner door | 14 minions | 93 on, 94 off | Staircase loads | - | Goal 501; SPEC-0044 |
| 3.67 | Endless Staircase (1299; map: Fyora's Library) | The hero comes in at the top. Break the loop again as in step 2.29 (lower, upper, lower, lower, upper line; it starts afresh at every load), then use the door at the foot. The door beside the arrival leads back to the library | Three Evil Harris on the way | 248 | Palace loads | - | Goal 501; SPEC-0028 "Pack 1299 looping-door puzzle"; SPEC-0037 |
| 3.68 | Fyora's Palace (1335, 1344) | Walk north through the two double doors to the Queen's chambers | Minions | 322 (the doors) | - | - | Goals 501, 502; SPEC-0039 |
| 3.69 | Fyora's Tower (1428) | Walk into the hall | Queen Fyora, the Darkest Faerie | 322 | 326 on; Fyora's Rod becomes the **Sorcerer's Wand**; the hall closes | Movie 55 | Goals 503, 504; SPEC-0041 |
| 3.70 | Tower, east side (1428) | With Roberta, hit the small target ten times within 10 s | Darkest Faerie, summoned Minion Warriors | 326; Roberta | 327, then 328 on | - | Goals 505 to 508; SPEC-0054 |
| 3.71 | Tower, west bay (1428) | Walk to the three switches; press the first twice and the third once | - | 328 | 329, then 330 on | - | Goals 509 to 512 |
| 3.72 | Tower, east bay (1428) | Walk into the exit sphere | - | 330 | End of Act 3 (table above) | Movies 56, 91, 57, 58 | Goals 513, 514 |

**Check of the chain.** Part 1: 3.1 gives 250 for the road of 3.2; 3.5 gives 252 for groups A to C and shuts the exit; 3.6 to 3.10 each open the way to the next book and give 253 to 256 for 3.11. Group A: 3.14 gives 263 for the third berry (3.15) and 75 for 3.16; 3.12, 3.13 and 3.15 give the berries; 3.16 gives 76 for 3.17; 3.17 gives 265 for 3.18, which opens Meridell for D, E and all later parts. Group B: 296 (3.19), then 298 (3.21), then the treasure (3.22) for 3.46. Group C: necklace (3.25) for 3.26, open ground for 3.27, 271 and 272 for 3.29, movie 41 for 3.30, which gives the charm for 3.39. Group D: 277 (3.31), 278 and 6 (3.33) for the Rope Gun (3.34), used in 3.40, 3.47 and 3.59. Group E: 287, 293 and 58 lead to the cloak (3.38) for 3.43. Part 3: 281 and 66 (3.39) for 3.40 and 3.41; 284 (3.41) for 3.42 and 3.43. Part 4: 13 (3.43) for 3.44, 678 (3.45) and the treasure for 3.46. Part 5: 675, the key, 41, 45 and 317 each come from the row before their use. Part 6 needs 320 from its own first fight and 31 from the act start. Part 7 needs 93 and 322 from 3.64, 222 from Act 2 and 248 from the act start, then 326 to 330 in turn. Nothing is needed that a later row gives.

### Map of the act

"Open from" is the first step after which the hero can get in. "Closes" is empty when the area stays open to the end of step 3.64. After step 3.64 the heroes are in Faerieland and no Meridell or Brightvale area can be reached again in this act.

**Required areas**

| Area (map name) | Pack | Connects to | Open from | Closes |
| --- | --- | --- | --- | --- |
| Western Brightvale, landing | 886 | 704, 699; 717 from 3.5 | Start | |
| Western Brightvale, road | 704 | 886, 880 | 3.1 | |
| Crossroads | 880, 702 | 704, 753; Market Town (door); 1238 from 3.5 | 3.1 (south part from 3.5) | |
| Brightvale Outskirts | 753 | 702; Brightvale Village (gate); 703 from 3.5 | 3.1 | |
| Brightvale Village | 758 | Outskirts, castle, six houses | 3.2 | |
| Brightvale Castle | 777 | Village; 793 | 3.3 | |
| Western Brightvale, bridge | 699 | 886; Meridell Plains from 3.18 | 3.1 | |
| Western Brightvale, south road | 717 | 886, 1250 | 3.5 | |
| Steppe Plateau | 1238 | 702, 713 | 3.5 | |
| Bogshot Village | 713, 722 | 1238, 735, five houses | 3.5 | |
| Apothecary; bridge builder (no name shown) | 745, 752 | 722 | 3.5 | |
| Bogshot Swamp | 735 | 713; one-way in from 796 | 3.5 | |
| Market Town | 991 | Crossroads (door), 705, guild, five shops | 3.19 | |
| Trader's Guild (no name shown) | 1017 | 991 (two doors) | 3.19 | |
| Black Keep Grounds | 705, 986 | 991; the keep's top; its dungeon | 3.19 | |
| Top of the keep (no name shown) | 989 | 986 | 3.20 | After 3.21, for good: its door in 986 then only gives a line |
| Werelupe Woods | 1250, 1255, 1256 | 717, 1257, burrows, witch, sinkholes | 3.5 | |
| Werelupe Graveyard | 1257 | 1256, three crypts | 3.5 | |
| Crypt of the Fallen | 1247 | 1257 | 3.5 | |
| Werelupe Burrows Upper, Middle, Lower | 1244, 1245, 1246 | 1255 (it joins all three) | 3.26 | If the grave is visited after 3.30 (flag 275) |
| Meridell Plains | 1230 | 699, 696, 714, 706, 719 | 3.18 | |
| Crossing round the town (no name shown) | 696 | 1230, 893, 1066, 1184, the town | 3.18 | |
| Shadowglen Woods | 1184 | 696, the nest, burrows 1220, 1225 | 3.18 | |
| The nest (no name shown) | 1217 | 1184, 909 | 3.31 | |
| Ellis Family Farm | 909 | 691, its house, the nest | 3.18 (by road) or 3.33 | |
| Farm Road; Meridell Outskirts (the road back from the farm) | 691, 1066 | 909, 934, 696 | 3.18 | |
| Drackon Ridge | 893 | 696, 714, 851, 908, 859 | 3.18 | |
| Cogham Village | 851, 842 | 893, 822, 800, four shops | 3.18 | |
| Cogham Steppes | 822 | 851, 861, 809, 816, 837 | 3.18 | |
| Abandoned Mines | 861, 864 | 822, 874 | 3.18 | |
| Illusen's Glade | 706, 956 | 1230; the high ledge | 3.30 with 3.18 | |
| Illusen's Glade, high ledge | 985 | 956 | 3.40 | After 3.42 |
| Meridell Village | 1023 | 696, 714, the den, the sewers | 3.41 | |
| Thieves' den (no name shown) | 1139 | 1023, 1129 | 3.43 | |
| Ancient Sewers | 1129, 1130 | 1023 (ladder), den, 1080 | 3.46 | |
| Ruined Caves | 1080, 1079 | 1130, 685, 1081 | 3.48 | |
| Corridor (no name shown), Oubliette | 685, 1078 | 1080 | 3.48 | |
| Knights Crypts | 1081 | 1079, 1089; the vault | 3.54 | |
| Meridell Treasure Vault | 1096 | 1081 side, food chute | 3.56 | |
| Food chute (no name shown) | 1173 | 1152, 1171 | 3.60 | |
| Meridell Castle, 1st and 2nd floor | 1152, 1098, 1121 | 1173, 1056, 1163, 1122 | 3.60 | |
| King's chambers (no name shown) | 1122 | 1121 | 3.61 | After 3.64 |
| Fyora's Palace Gardens | 1300 | Library; Vorsh's shop | 3.64 | At the act's end |
| Fyora's Library; Endless Staircase | 1327, 1299 | 1300, each other, 1335 | 3.65 | At the act's end |
| Fyora's Palace | 1335, 1344 | 1299, 1428 | 3.67 | At the act's end |
| Fyora's Tower | 1428 | 1344 | 3.68 | At the act's end |

**Optional areas**

| Area (map name) | Pack | Reached from | Open from |
| --- | --- | --- | --- |
| Brightvale houses and shops (no name shown) | 776, 783, 786, 787, 788, 789 | Brightvale Village | 3.2 |
| Brightvale Castle, Princess Dona's rooms | 793 | Brightvale Castle (777) | 3.3 |
| Brightvale Outskirts, coast road | 703 | 753 | 3.5 |
| Brightvale Coast; the lighthouse (no name shown) | 772, 784 | 703 | 3.5 |
| Mountain Passage | 796 | 703 | 3.5 |
| Dungeon Ruins | 790 | 703, on foot at its north edge | 3.5 |
| Rathbone Family Crypts | 757, 799 | 772 | 3.5 |
| Bogshot houses (no name shown) | 748, 749, 750 | Bogshot Village | 3.5 |
| Finn's cellar (no name shown) | 732 | 735 | 3.5 |
| Market Town shops (no name shown) | 1005, 1008, 1011, 1014, 1020 | Market Town | 3.19 |
| Black Keep Dungeon | 990 | A second door of 986, not the top door; before 3.21 it only gives a line | 3.21 |
| Witch's hut (no name shown) | 1251 | Werelupe Woods | 3.5 |
| Werelupe Sinkholes | 1253 | Werelupe Woods | 3.5 |
| Crypt of the Sentries; Crypt of the Exiled | 1248, 1249 | Werelupe Graveyard | 3.5 |
| Farm Road, the farms; farmhouse rooms (no name shown) | 934; 950, 951, 955 | 691; 909 | 3.18 |
| Haunted Tombs, with its road | 1074, 719 | 1230 | 3.18 |
| Drackon Ridge, lower road | 714 | 1230, 893 | 3.18 |
| Bandit Caves | 1083 | 696 | 3.18 |
| Shadowglen Burrows; second Woods part | 1220, 1225 | 1184 | 3.18 |
| Cogham shops (no name shown) | 855, 856, 857, 858 | Cogham Village | 3.38 (from the Act 3 start, flag 57, until the Ixi Chieftain's mine is freed at 3.37, flag 58, all four doors only show a refusal line) |
| Magic shop (no name shown) | 859 | Drackon Ridge | 3.18 |
| Meridell Village shops (no name shown) | 1131, 1133, 1136, 1140, 1143, 1172 | Meridell Village (1023) | As soon as the hero is in the occupied village; tavern and recruitment centre stay shut |
| Old Mine, with its road | 906, 908 | Drackon Ridge | 3.18, once Grimnar has given the mine key (405) |
| Root cellar | 947 | Farm Road, the farms (934) | 3.18, only if Addison's errand was taken in Act 1 (374); else shut for the whole act |
| Yard inside the village gate, shown as Brightvale Outskirts | 797 | Brightvale Village, on foot | 3.2 |
| Hollows round the sinkholes, shown as Werelupe Sinkholes | 1254 | Werelupe Woods, on foot | 3.5 |
| Meriload Mine | 816 | Cogham Steppes | 3.18 |
| Cogham Steppes, side parts | 800, 809, 837 | 822, 842 | 3.18 |
| Abandoned Mines, west part | 874 | 864 | 3.18 |
| Ancient Castle Spires | 1089, 1090, 1091 | 1081 | 3.54 |
| Meridell Sewers | 1171 | Food chute | 3.60 |
| Castle Courtyard; other castle rooms | 1056; 1163, 1156, 1159 | 1098 | 3.60 |
| Vorsh's shop (no name shown) | 1433 | Palace Gardens | 3.64 |

**Three rules of the map.**

- Until 252 is on (step 3.5) invisible walls shut every side road; only the way from the landing to Brightvale Castle and the road to the broken bridge are open.
- The bridge of 699 is the only link between the Brightvale side and the Meridell side.
- The castle cannot be entered from the town: its gate needs flag 15, and in this act only a lever inside the great hall (1098) sets it. After that the town, courtyard and castle are joined.

Save points: 1023, 1066, 1074, 1079, 1081, 1091, 1098, 1056, 1230, 1238, 1245, 1246, 1257, 1300, 1327, 1428, 691, 706, 722, 758, 822, 851, 880, 886, 934, 990 and 991 have one each; 699, 735, 753, 800, 861, 956, 1078, 1080, 1129, 1244, 1250 and 1335 have two; 796, 893, 986 and 1184 have three; 864 has four. There is none in the vault, the food chute, the king's chambers, the nest, the top of the keep or the Crypt of the Fallen.

### Enemies and bosses

| Where | From | Who |
| --- | --- | --- |
| Western Brightvale (886) | Start | 3 guards (compulsory); minions, Rogues, Thugs and a Bandit in other parts |
| Crossroads, Outskirts | 3.1 | Minions, Mountain Crokabeks, Dumb Skeletons; 3 Dark Knights on the town road (compulsory) |
| Mountain Passage | 3.5 | Spyders of three kinds |
| Steppe Plateau | 3.5 | Minion Warriors, Archers and Artillery; Flower Monsters, Drackonacks |
| Bogshot Swamp | 3.5 | Swamp Tentacles, Swamp Crokabeks, Sludgies; Minion Archers |
| Market Town, Black Keep | 3.19 | Dark Knights, Minion Magicians and Warriors, until 3.21 |
| Black Keep Dungeon | 3.21 | Skeletons, Slorgs, Restless Spirits |
| Werelupe Woods, burrows | 3.5 | Werelupe Bashers and Bone Throwers, Elites in the lair; Poison Spyders, Sludgies |
| Werelupe crypts | 3.5 | Skeletons, Restless Spirits; Death Knight (compulsory); Skull Spirits and Spirit Swords (1248) |
| Meridell Plains, Outskirts, Farm Road | 3.18 | Minions of every kind, Crokabeks, Thieves, Bandits |
| Shadowglen | 3.18 | Flower Monsters, Spore Monsters, Tentacles, a Plant Gunner, Minion Wizards and Grunts |
| Drackon Ridge, Cogham, mines | 3.18 | Drackonacks and Giant Drackonacks, Ixi and Dark Ixi, Minion Grunts, Brutes and Archers, Giant Spyders |
| Illusen's Glade | 3.39 | 7 Minion Warriors and 8 Minion Wizards (956); two Minion Grunts on the approach (706) |
| Meridell Village | 3.41 | 11 Minion Wizards and 11 Minion Brutes; one Dark Knight, for the scene only. The script takes the 22 guards away while the hero wears the cloak |
| Ancient Sewers, Ruined Caves | 3.46 | Tentacles, Slorgs, Spyders, spirits |
| Oubliette, Knights Crypts, Spires | 3.49 | Dumb Skeletons, Skeleton Archers, Restless Spirits, Spirit Swords; 3 Death Knights (compulsory) |
| Vault | 3.56 | Slorgs, Giant Slorgs, Sludgies |
| Castle | 3.61 | 3 Minion Grunts (1152), 6 Dark Knights (1098); in 1122 the three waves (compulsory): 3 Warriors, 3 Brutes, 2 Artillery |
| Gardens, library, palace, tower | 3.65 | Minion Warriors, Magicians, Brutes, Grunts, Archers, Artillery; 4 Warriors called into the trap |

Kinds, health and behaviour: SPEC-0064, SPEC-0065.

| Boss | Step | Health | Special rule | Details |
| --- | --- | --- | --- | --- |
| Plague Serpent | 3.14 | SPEC-0016 | Stand on a pillar top, guard its lunge, then strike the head; three platforms rise as it weakens | SPEC-0016 |
| Black Knight | 3.21 | 350 in six weak points | Avoid or block two swings in a row to open a weak point | SPEC-0012 |
| Juppie | 3.33 | SPEC-0015 | Tor clears the Tentacles; only Roberta's shots at the mouth count | SPEC-0015 |
| Ixi Chieftain | 3.36 | 300 | Either hero; hit him from the side or behind while he guards; lava | SPEC-0014 |
| Werelupe King | 3.30 | SPEC-0019 | Tor only (switching is locked) | SPEC-0019 |
| Gelert Assassin | 3.41 | SPEC-0013 | Doubles appear as he weakens | SPEC-0013 |
| Undead Draik | 3.57 | 200 | Cannot be beaten without throwing its breath back: guard with a Water or Bubble Mote against ice, a Lava or Fire Mote against fire | SPEC-0029 6.12 |
| Faerie Sisters | 3.64 | 400 each | Nothing hurts them until one shot of Roberta touches any of them | SPEC-0011 |
| Trap with the Darkest Faerie | 3.69 to 3.72 | None to remove | Solved by target, switches and exit | SPEC-0054 |

Start places and winning sequences side by side: SPEC-0062.

### Items, abilities and upgrades

| Item | Where | Step it is got in, or first can be | Required |
| --- | --- | --- | --- |
| White, Red and Black Bogberries | Bogshot Swamp | 3.12, 3.13, 3.15 | Yes |
| Golden Trove of Riches | Guildmaster Marl | 3.22 | Yes |
| Werelupe Fang Necklace | Death Knight, Crypt of the Fallen | 3.25 | Yes |
| Illusen's Charm | Werelupe King | 3.30 | Yes |
| Rope Gun (hook shot at marked anchors). Needed for the Glade shaft (3.40), the corridor between the sewer halls (3.47, Medium-High) and the vault tower (3.59); 3.49 has rope targets too | Farm scene | 3.34 | Yes |
| Tattered Cloak (halves the chance to be noticed in clear sight; behind a wall the wearer is never noticed, nearer than the near edge always; it does not stop enemies that wake by distance; it comes off by an attack or any hit; SPEC-0021, SPEC-0038 Behavior 3) | Cogham Village | 3.38 | Yes |
| Illusen Faerie Globe | Illusen | 3.42 | Given; no later step of the act tests it |
| Knight's Crypt Keys | Restless Spirit in the channel | 3.51 | Yes |
| Sword of the Ancients (Tor) | Knights Crypts | 3.55 | Automatic |
| Fyora's Rod, then Sorcerer's Wand (Roberta) | Vault; the trap | 3.58; 3.69 | Yes |
| Kreludan Blade (Tor) | Grimnar, Bogshot | 3.16 | Optional |
| Battle Blade (Tor), Magician's Wand (Roberta), 4,000 NP each | Market Town | 3.19; normal price from 3.21 | Optional |
| Golden Shield 2,000 NP, Royal Armour 4,500 NP (Tor); Noble Dress 6,500 NP (Roberta) | Market Town | As above | Optional |
| Knight's Shield 1,500 NP (Tor), Magic Robes 2,000 NP (Roberta) | Brightvale shop (776) | 3.2 | Optional |
| Witch's Wand, 10,000 NP or 3,000 NP after the wartroot errand | Sophie's hut | 3.5 | Optional |
| Defender's Armour (Tor) | Ingmar, Cogham | 3.18 | Optional |
| Stat-ups: Red, Starry and Golden Neggs, clovers | Shops, side quests | 3.5 | Optional |
| Gilded Plate (Tor) | Chest in the vault | 3.56 | Optional |
| Motes, also the greater kinds | Loose, chests, shops | Start | A Water or Bubble and a Lava or Fire Mote are needed in 3.57; the vault holds both kinds |

### Optional things

All of these end at step 3.64 unless a line says otherwise, because Meridell cannot be reached from Faerieland. Prices and rewards are in Neopoints.

| What | Where | From | Until | Reward |
| --- | --- | --- | --- | --- |
| Sick apothecary, first talk (flag 260); the swamp elder scene (261); the broken bridge (259) | 745, 735, 699 | 3.5 | 3.16 | Journal only |
| First visit scene of the guild (297) | 1017 | 3.19 | 3.64; meant to be seen before 3.21. If the guild is first entered after 3.21, this scene and the scene of 3.22 run side by side; nothing is lost and nobody gets stuck (SPEC-0044, pack 1017) | Story only |
| Kreludan sword: get the mine key, fetch the metal from the Old Mine | Grimnar, 748; 906 | 3.16 and 3.18 | 3.64 | Kreludan Blade |
| Gelert prince: carry the rose to Princess Dona, the letters back | Prince Tourin, 1066; the rose from 1083; Dona, 793 | 3.18 | 3.64 | 350 NP, 1,019 NP; a barrier in 1066 goes |
| Family crypts: find the family tree | Prince Tourin, 991; 757, 799 | 3.22 and the end of the prince quest | 3.64 | Four-Leaf Clover |
| Worried sister | Marion, 783; Primrose, 750 | 3.5 | 3.64 | Striped Negg, Silver Negg |
| Message to Motara | Tallwick, 786; Motara, 859 | 3.16 for Tallwick; Motara from 3.18 | 3.64 | Supernova Motes, Starry Negg |
| Mote quest: hold all twelve kinds | Motara, 859 | Only if it was taken on in Act 1 (flag 506 on): from 3.18. After the darkness of step 1.61 (flag 47) she no longer offers it, for good | 3.64 | 500 Nova Motes; one more Mote on sale |
| Cinthia's Noil: bring a Noil | Cinthia, 758 | 3.5 (the first wild Noils) | 3.64 | Four-Leaf Clover (nothing if the clover bed in the village has already given one: once per area, SPEC-0021 "Stat-up items") |
| Dark lighthouse | Isaac, 772; 784 | 3.5 | 3.64 | 400 NP |
| Finn's missing kid | Finn, 722; 732 | 3.16 | 3.64 | No item; Haplo's races open |
| Poison seeds: four seed pods | Fautt, 745; 1238 | 3.16 | 3.64 | 750 NP |
| Pink posies | Josh and Nina, 1014; 1238 | 3.21 | 3.64 | Silver Negg |
| Guild: creepy package | Guinoch, 1017; Sophie, 1251 | 3.22 | 3.64 | 400 NP |
| Guild: spare parts and spyglass | Fearghas, 1017; Papa Hubert, 909; Douglas, 893 | After the creepy package is delivered (586), with 3.18 and 3.33 | 3.64 | 2,000 NP |
| Guild: Red Jack and the traitor; ends with five Thugs and Rogues in Brightvale Castle | Griselda, 1017; Red Jack, 784; Sir Kaherdin, 772; 777 | After the spyglass is delivered (589), so not before 3.22, 3.18 and 3.33. The three guild jobs are one chain in this order | 3.64 | Two Silver Neggs |
| Swamp witch: Wild Wartroot from the sinkholes | Sophie, 1251; 1253 | 3.5 | 3.64 | Witch's Wand for 3,000 NP |
| Hammer of Thunder | Ingmar, 855; 861 | 3.38 (his door is locked before that, because Cogham is dark; the hammer itself can be picked up in 861 earlier, and then the second talk already pays) | 3.64 | Defender's Armour |
| Growth pod | Elspeth, 858; 822 or 1184 | 3.38 (her door is locked before that). If she was already asked in Act 1, a pod can be fetched from 3.18 on. The pod in 822 lies there with or without the quest; plants in 1184 drop one only after her first talk | 3.64 | Red Negg |
| Broken watch | Mayor Jurgin, 842; 816; 909 | 3.38 and 3.33 | 3.64 | Twelve-Leaf Clover |
| Lodestone | Giovanni, 842; Gershwin, 893 | 3.38 | 3.64 | 1,600 NP |
| Drackonack fangs (from Act 1) | Douglas, 893 | 3.18 | 3.64 | As in Act 1, by the total: 100 NP a fang up to 14, 50 NP for 15 to 24, nothing from 25 |
| The five trapped miners (288 to 292) | 864, 874 | 3.35 | 3.37 | A few words; the end scene frees them anyway |
| Two more crypts (79, 80) | 1248, 1249 | 3.5 | 3.64 | Chests only |
| Time trial, three times: 180, 90 and 45 s | Brightvale Village | 3.2 | 3.64 | 500, 1,000 and 2,000 NP |
| Prize wheel, 25 NP a turn | Brightvale Village | 3.2 | 3.64 | 45 to 325 NP |
| Mortog race, 50 NP a bet | Haplo, 722 | After Finn's quest | 3.64 | 100 NP times the odds |
| Shops | 745, 749, 750, 776, 783, 786, 787, 789; Market Town; Cogham; 859; 1251 | See the map | 3.64 | SPEC-0050 section 10 |
| Treasure maps, 250 to 500 NP | Gord the Merchant, 880 and 1230; 991, 749, 787, 1011 | 3.1 | 3.64 | 34 dig places lie in areas of this act; up to about 4,100 NP each |
| Chests | Most caves, crypts and side rooms | - | 3.64 | Coins, potions, Motes; the vault holds 25,000 and 6,000 NP. The chest on the ledge of the vault tower (1096; money or one random item) and the one on the middle floor of the king's chambers (1122; 100 to 400 NP) share one mark, so only the first one opened pays; nothing unique is lost (SPEC-0048, Lock chests) |
| Oubliette treasure rooms (four more levers, plates and crates) | 1078 | 3.49 | 3.64 | Chests |
| Crusher room and Spires | 1089, 1090, 1091 | 3.54 | 3.64 | Chests |
| Castle Courtyard, side rooms, sewers | 1056, 1163, 1171 | 3.60 | 3.64 | Loose items, chests |
| Petpets: feed a wild one | 706, 753, 758, 772, 796, 822, 886, 934, 1066, 1130, 1230, 1250, 1257 and others | 3.1 | The act's end (it is dismissed) | Small standing bonuses, SPEC-0047 |
| Closing the burrows (275) | Grave, 1250 | 3.30 | 3.64 | Scene |
| Vorsh's shop | 1433 | 3.64 | Act's end | Golden Shield now on sale; Faerie Dress 8,000 NP, Golden Negg 5,000 NP |
| Hidden tower with a Meowclops | 1300 | 3.64 | Act's end | The tower becomes visible |

Not possible in this act: the find game on Farm Road, the arena and the prize wheel of the occupied town, the magic skull quest of Act 1, and Kescher's vermin job in Brightvale Village (his job and pay lines are on the disc, but no talk ever reaches them, so nothing is paid; SPEC-0021, Sources). Details: SPEC-0049 "Side-quest steps", SPEC-0059, SPEC-0050, SPEC-0051.

### Points where a player can get stuck or lose something

- **The landing.** The ground of 886 round the arrival point is deadly water; one wrong step is game over.
- **Forgetting the farm** cannot happen. The Glade shaft (3.40), the sewer corridor (3.47) and the vault tower (3.59) cannot be passed without the Rope Gun, but the win over Juppie opens only the farm-side vines of the nest. The woods side stands after it and at every later visit, so the winner always reaches the farm at once and gets it. A rewrite must keep the woods side shut (High).
- **The second wave in the king's chambers (3.62).** The third Brute gets no order from the script, yet the wave does not end until he is dead. He is seen for 93 ticks at the start, then hidden, and stays so until he notices the hero. Walk near (19.9, -171.1): within 3.5 units of a standing hero he passes his test 64 times in 100, every 62 ticks. Not a dead end (High for the rule, Medium-High for the walk; computed).
- **Spending below 1,000 NP.** Rory's price is fixed and there is no other way in. Money can always be earned again, so this only costs time. Pay only once: until the den has been entered (304 off) Rory asks again at every talk with a cloaked hero, and a second yes takes another 1,000 NP and gives nothing new, because he does not test whether 13 is already on (High).
- **The cloak comes off** at every attack and every hit, and a load takes it off Tor when he is the selected hero, as he always is after switching the console on (SPEC-0025). While it is on, body armour gives no protection (an armour Mote still does; SPEC-0021). It must be put on again before talking to Rory.
- **Roberta down in three fights.** Juppie, the Faerie Sisters before their shield breaks, and the trap before flag 328 need her. If she dies there with no Potion of Revival, the game locks to her or is over.
- **The swamp pit.** Falling off the ring, or either hero dying during the Plague Serpent fight, is game over.
- **Fights that do not move by themselves.** The Plague Serpent, the Undead Draik and the Faerie Sisters take no harm until the player finds the right action (last column but one of the boss table). No timer helps.
- **No save near three long fights.** The last save before the Draik is in the Knights Crypts, before the waves and the Sisters in the great hall (1098), before the trap in the entry corridor (1428).
- **Market Town before step 3.21** charges four times the normal price.
- **Point of no return: step 3.64.** After the Sisters every side quest, shop and chest of Brightvale and Meridell is out of reach for the rest of the act.
- **The library cannot be left** between 3.5 and 3.10. That is no trap as long as the bookcases are solid and move as they do in the original.
- **The Crypt Keys and a save in the wrong moment (3.51).** A save made after the carrier's death and before the keys are held blocks the story for good. It is hard to do. See "Ways to get stuck", at the end.
- **The mines after the Chieftain (3.36, 3.37).** Walk into the exit scene before saving. A save at (-899.5, 41.4, 2217) after the fight blocks the story for good in the original; the other three save points of the mines do not. High for the script, Medium for the ways. See "Ways to get stuck".
- No required item can be sold, dropped or used up too early.

### What must be built for this act

Each milestone adds to the ones before it and to Acts 1 and 2. After milestone 2, milestones 3, 5 and 6 can be built in any order; 7 and 8 need 4.

1. **Playable up to 3.2.** Act 3 start with stash merge and free switching; both heroes alive at once, partner rules on death; 886, 704, 880, 702, 753; Minion Archer and Brute. SPEC-0053, SPEC-0055, SPEC-0021, SPEC-0039, SPEC-0064. *Works when:* killing the three guards in any order plays movie 32, and the side roads are shut.
2. **Up to 3.11.** Brightvale Village and Castle (758, 777), villagers by zone, sliding bookcases with solid sides, plate, books, shut exit; ambush scene. SPEC-0045, SPEC-0042, SPEC-0048. *Works when:* the books can only be reached in the order 1 to 4, the exit refuses until then, and 252 opens all side roads.
3. **Up to 3.17 (Bogshot).** 1238, 713, 722, 735, 745, 752; swamp enemies, deadly floor, breaking platforms; Plague Serpent with guard and stun; talks that take items. SPEC-0037, SPEC-0043, SPEC-0044, SPEC-0016. *Works when:* the bridge builder speaks of the bridge only after the berries are given.
4. **Up to 3.18.** The mended deck in 699 and the first load of the occupied Meridell: 1230, 696, 714 with cloud walls. SPEC-0042, SPEC-0006. *Works when:* the bridge is broken on every load before 265 and whole on every load after it.
5. **Up to 3.22 (Market Town).** 991, 705, 986, 989, 1017, five shops with the fourfold price; Dark Knights; the climb; Black Knight. SPEC-0045, SPEC-0042, SPEC-0041, SPEC-0012, SPEC-0050. *Works when:* prices drop after movie 47 and the treasure is given exactly once.
6. **Up to 3.30 (Werelupe).** 717, 1250, 1255 to 1257, 1247, 1244, 1245, 1246; ghost knight, block and plate, hero lock both ways; Werelupe King. SPEC-0042, SPEC-0039, SPEC-0041, SPEC-0034, SPEC-0019. *Works when:* the lock goes free, Roberta, Tor, free, and the charm comes with movie 42.
7. **Up to 3.34 (farm).** 1066, 691, 934, 1184, 1217, 909 in their Act 3 state; Juppie in its Act 3 form; the farm scene that gives the Rope Gun on any arrival with 6 on and no Rope Gun held. SPEC-0045, SPEC-0042, SPEC-0043, SPEC-0015. *Works when:* the win opens only the farm side of the nest, the farm gives the Rope Gun once only, and no arrival before 3.33 does.
8. **Up to 3.38 (Cogham).** 893, 851, 842, 822, 861, 864; Dark Ixi, Drackonacks; Ixi Chieftain in his mine form. SPEC-0044, SPEC-0045, SPEC-0041, SPEC-0014. *Works when:* the cloak is given in 842 only after the mines' end scene.
9. **Up to 3.42 (Glade).** 706, 956, 985; Rope Gun aiming, flight and landing; Gelert Assassin with doubles. SPEC-0043, SPEC-0033, SPEC-0041, SPEC-0013. *Works when:* the barrier stands without the charm, the shaft cannot be climbed without the Rope Gun, and the cloud walls are gone afterwards.
10. **Up to 3.46 (town).** 1023 occupied, cloak and enemy notice rules, paid prompt, den 1139, movie with an arrival by a long fall. SPEC-0045, SPEC-0039, SPEC-0021, SPEC-0029. *Works when:* Rory sells only to a cloaked hero with 1,000 NP and the thief takes the treasure on the second talk.
11. **Up to 3.56 (dungeons).** 1129, 1130, 1080, 685, 1078, 1079, 1081; rising water, gear puzzle, crates and plates, held gates, a key dropped by one marked enemy, ghost knights. SPEC-0042, SPEC-0041, SPEC-0032, SPEC-0048. *Works when:* lever order 7, 6, 7, 5 opens the main door of 1130, any other order can be undone, and the key comes from exactly one spirit.
12. **Up to 3.60 (vault).** 1096; Undead Draik with breath reflection by Mote; tower with lifts and two rope shots. SPEC-0029, SPEC-0041, SPEC-0036. *Works when:* the Draik loses no health in its first stage without a reflected breath and can be beaten with only the Motes of the vault.
13. **Up to 3.64 (castle).** 1173, 1152, 1098, 1121, 1122; three waves; Faerie Sisters with shared shield. SPEC-0043, SPEC-0037, SPEC-0045, SPEC-0011. *Works when:* each wave starts only when the last is dead, and movie 53 comes with Roberta's first shot that touches.
14. **Up to 3.72 (Faerieland).** The dark state of 1300, 1327, 1299, 1335, 1344; 1428 with the ten-hit meter, the three linked switches, Act 4 start. SPEC-0045, SPEC-0044, SPEC-0037, SPEC-0043, SPEC-0039, SPEC-0041, SPEC-0054. *Works when:* the gardens' palace door stays locked, the solution first, first, third switch opens the exit, and Altador loads after four movies.
15. **Side content.** Optional areas, side quests, shops, treasure digging, time trial, wheel, race, petpets, chests. SPEC-0049, SPEC-0050, SPEC-0051, SPEC-0059, SPEC-0047, SPEC-0048. *Works when:* a side quest given in 3.x pays once and its flags survive a save and load.

### Unknown

- The routes that depend on jumping, climbing and pushing (books, keep, crate puzzle, rope climbs, vault tower) were computed from the level geometry and scripts, not played. How forgiving they feel is not known.
- Movie 48 (the cloud wall) plays once, when a hero walks up to one of the cloud walls round the town before step 3.41 (flag 301 still off). It depends only on where the player walks; no step needs it.
- The eastern edge of Market Town borders the bridge road (699), but no walkable ground joins them; the way out is the door to the Crossroads (Medium; computed from the ground data, not played).
- Flags 268, 280, 285, 294 and 295 belong to journal rows of this act, but nothing turns them on, so those rows never close by themselves.

## Act 4: Altador and the last fight

"Pack" is the archive number, "flag" is a story flag number (SPEC-0049), "Goal" numbers are the rows of SPEC-0058's list. "Part" with a letter is a part of SPEC-0069, the Act 4 build guide; the last column of the step tables names the part for each step. Every enemy of the act is in part H, the engine rules the act depends on in part I, people, shops, journal, music and light in part J, and the ways to get stuck in part K.

### At a glance

- Who: Tor and Roberta together. The player switches freely, except in one shrine room and in the last fight.
- Where: Altador, a city of heroes: a hall, a hub, four districts, four shrines, an old temple; then the final arena and Fyora's Palace Gardens.
- What about: the Darkest Faerie holds the city in the dark. The heroes wake the four legends and then Jerdana, whose orb can stop her.
- Big steps: 1. rebuild the mosaic in the Hall of Heroes; 2. win the wave trial in the Coliseum; 3. solve the Treasury; 4. cross the Sewer Shrine; 5. herd the animals of the Park Shrine; 6. take the Altadorian Sword; 7. open the way through Heroes Rest; 8. light six pedestals with six kinds of Mote; 9. beat the Darkest Faerie in 180 seconds; 10. walk through the thankful gardens to the credits.
- Steps 2 to 5 may be done in any order. Everything else is in a fixed order.
- It ends with the credits. The game then goes back to the title; there is no play after them.
- In numbers: 46 story steps; 20 areas on the required way and 9 optional ones; 1 boss (and the wave trial); 13 movies inside the act, 4 at its start, 1 only for a lost final fight.

### Start and end

**Start.**

| Item | Fact |
| --- | --- |
| Event | Step 3.72: a hero walks into the exit sphere in Fyora's Tower (pack 1428) with flag 330 on. |
| What happens, in order | Flag 331; movie 56; the act start; movie 91 (act card); flag 333; movies 57 and 58; pack 1411 loads. |
| Start flag | 332. It also shuts all of Act 3's world for good. |
| Start-menu entries | "Act 4 Start", and "Act 4 Districts Done" (all four legends awake, next is Jerdana). The page is not opened by any shipped menu, and its entries load Tor's farm, not Altador (SPEC-0035, SPEC-0049). |
| Hero | Both. Free switching. The hero selected before stays selected. |
| Place | Hall of Heroes (pack 1411), first arrival place, facing east. |
| Health and magic | Both heroes are healed. |
| Kept | Items, outfits, weapons, Motes, the purse and all permanent upgrades. |
| Taken away | A petpet that is with the hero leaves. Fyora's Rod was already taken by the trap (step 3.69). |
| Given | Nothing at this moment. Roberta already has the Sorcerer's Wand from the trap. |

**End.**

| Item | Fact |
| --- | --- |
| Event | Step 4.46: a hero walks back north through the middle of the gardens (pack 1300) with flag 367 on. |
| What happens, in order | Movie 83; flag 368; the credits, about 235 s, which cannot be left early; the world is taken down and every flag is cleared; logos and title. |
| What carries over | Nothing: no save is offered or written at the end. An older save still loads as it was. A game saved in the gardens holds 94, 365 and 366 with 367 off, all items and free switching; loading it resumes the walk of 4.45 at the save point with all doors shut, and the end can be reached again. That save can only be made before movie 79: the save point (15.4, 1514.5, 101.3) lies inside the band that starts movie 83 once 367 is on (High for the volumes and flags, not played). |
| The other ending | If the clock of the last fight reaches zero, movie 80 plays and the game is over. |

### Story steps in order

**Part 1: Hall of Heroes (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4.1 | Hall of Heroes (1411) | Arrive. Optional: a short view of the hall starts at a ball of radius 8.4 round (-54.5, 146.0, 129.3), on a terrace on the +z side, 98 units from the arrival place and not straight ahead (+x) | - | 332 | Flags 95, 99, 101, 103 and 105 are on from arrival; the view sets 703, and nothing waits for it | Short view of the hall, once | Goal 515; SPEC-0044; SPEC-0069 part C |
| 4.2 | Hall of Heroes (1411) | Pick up the three mosaic pieces on the upper terraces, any order | - | - | Three pieces held | One line when all three are held | Goals 516 to 518; SPEC-0069 part C |
| 4.3 | Hall of Heroes (1411) | Stand on the floor mosaic with all three | - | Three pieces, placed in one visit | 334 on. The block in front of the exit corridor rises | Movie 60 | Goal 519; SPEC-0069 parts C and K. Do not save with only one or two placed (see "Ways to get stuck") |
| 4.4 | Hall of Heroes (1411) | Use the exit door (Square) | - | 4.3 (the corridor; the door itself tests nothing) | Pack 1363 loads | - | Goal 520; SPEC-0069 part C |
| 4.5 | Park District (1363), Altador (1370) | Step off onto the hub plateau; stairs lead down to the four districts | - | - | - | - | Goal 521; SPEC-0069 part C |

**Part 2: the four legends (any order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4.6 | Arena District (1350) | Reach the Coliseum door past the minions; Square | - | 4.5 | Pack 1371 loads | - | Goals 522, 523; SPEC-0069 part A |
| 4.7 | Coliseum (1371) | Step on the first wave gate; beat six minions | 1 Brute, 3 Warriors, 2 Grunts | 100 off | 342 on | Gate scene | Goals 524, 525; SPEC-0069 part A |
| 4.8 | Coliseum (1371) | Second gate; beat six minions | 1 Brute, 1 Warrior, 2 Wizards, 2 Magicians | 342 | 343 on | Gate scene | Goals 526, 527; SPEC-0069 part A |
| 4.9 | Coliseum (1371) | Third gate; beat the six placed minions | 3 Brutes, 3 Wizards; up to 4 Grunts are thrown in and need not be beaten | 342, 343 | 344 on | Gate scene | Goal 528; SPEC-0069 part A |
| 4.10 | Coliseum (1371) | Walk to the middle of the lower floor, then onto the dais | Torakar the Gladiator | 342, 343, 344 | **345 and 100 on**; back to 1350, which is now friendly | Movie 61 | Goal 529; SPEC-0069 part A |
| 4.11 | Money District (1358), Library (1414, no map name) | Enter the Library by its ground door, cross it, leave by the upper east door onto the raised roads | Hostile minions in both | 4.5 | - | - | SPEC-0043, SPEC-0041; SPEC-0069 part E |
| 4.12 | Money District (1358) | Follow the raised roads to the Treasury door; Square | - | 4.11 (the raised roads) | 348 on; pack 1397 loads | - | Goals 530, 531; SPEC-0069 part E |
| 4.13 | Treasury (1397) | Push the block into the doorway; then pull the two wheel levers: first the one that turns the maze by 60 degrees, then the one that turns it by 45 degrees, which pays the coins and sets 698 | - | - | 687, then 698 on; 21 coins of 100 Neopoints | Short scenes | SPEC-0042, SPEC-0048; SPEC-0069 part E |
| 4.14 | Treasury (1397) | Six buttons: press the 1st, 3rd and 6th. The others call an archer | Minion Archers | 698 | 699 on | - | Goal 532; SPEC-0069 part E |
| 4.15 | Treasury (1397) | Four statues: leave the first, turn the second three times, the third twice, the fourth once; then pull the check lever | - | 699 (the way) | 700 on | - | Goal 533; SPEC-0069 part E |
| 4.16 | Treasury (1397) | Push three blocks onto three plates, each block on its own plate, in a fixed order; each raises a lift | - | 700 (the way) | The hall to the end is whole | Three short scenes | Goal 534; SPEC-0048; SPEC-0069 parts E and K |
| 4.17 | Treasury (1397) | Walk to the end of the hall, take the coins, walk out | Gordos the Treasurer | 4.16 (the way) | **102 and 349 on**; 12 coins of 100 Neopoints; back to 1358, now friendly, at the lower street door. That door still refuses until the Treasury's own floor door has been used once from inside (flag 695); this walk out does not set it | Movie 63 | Goals 534, 535; SPEC-0069 part E |
| 4.18 | Bazaar District (1353) | Turn three statues: 2, 6 and 7 presses; step into the opening | - | 4.5 | 694 on; pack 1392 loads | Door scene | Goals 536 to 539; SPEC-0069 part F |
| 4.19 | Sewer Shrine (1392, 1395) | Cross three sinking floors, each with a lever that makes it safe, and use the side levers for the gates | 16 Minion Grunts | - | 696 on at the far end | Long fall on arrival | Goal 540; SPEC-0041; SPEC-0069 part F |
| 4.20 | Sewer Shrine (1393, 1396) | Five guard rooms: stand on the plate to open the door, avoid the alarm | 5 Warriors, 3 Brutes | - | 697 on (opening scene) | Opening scene | Goals 541, 542; SPEC-0044; SPEC-0069 part F |
| 4.21 | Sewer Shrine (1394) | Falling door: the door to the shrine room comes down while a 50 s clock runs. Four levers, 50 s each; the game changes the hero after each lever. Nothing comes down on the heroes | Tor and Roberta in turn | - | The exit opens | Short scenes | Goals 542 to 547; SPEC-0069 part F |
| 4.22 | Sewer Shrine (1394) | Walk into the shrine room, then to its centre | Kelland the Quick | 4.21 (the way) | **104 and 353 on**; back to 1353. It turns friendly; the shrine closes for good | Movie 65 | Goals 548, 549; SPEC-0069 part F |
| 4.23 | Park District (1363) | Herd four Mortogs onto the round plate so that all four rest there together | 4 Mortogs | 4.5 | 692 on; the shrine door works | Short scenes | Goal 551; SPEC-0069 parts D and K |
| 4.24 | Park Shrine (1398) | Enter; cross the trap hall to the far plate | Drackonacks | 692 (first entry) | 355, then 720 on | - | Goals 552, 553; SPEC-0043; SPEC-0069 parts D and K |
| 4.25 | Park Shrine (1398) | Beat three guards | 3 Minion Warriors | 720 | 721 on | Short scene | Goal 554; SPEC-0069 part D |
| 4.26 | Park Shrine (1398) | Catch four Miamice and drop them into the cage | 4 Miamice | 721 | 722 on | Short scene | Goal 555; SPEC-0069 part D |
| 4.27 | Park Shrine (1398) | Walk into the arena, where a gate falls shut behind the hero. Make each of six Evil Harrises run through the beam; the gate opens after the sixth | 6 Evil Harrises | 722 | 723 on | Scene after each | Goal 556; SPEC-0069 parts D and K. Walk in; do not shoot through the gate with Roberta first (see "Ways to get stuck") |
| 4.28 | Park Shrine (1398) | Herd four Whinnies onto four plates; walk out | Fauna the Petpet Handler | 723 | **724, 356 and 106 on**; the Park turns friendly | Movie 67 | Goals 557 to 559; SPEC-0069 part D |

**Order of part 2.** The four groups (4.6 to 4.10, 4.11 to 4.17, 4.18 to 4.22, 4.23 to 4.28) do not depend on each other and can be done in any order. Inside a group the order is fixed, except: the three statues of 4.18 can be turned in any order, the four statues of 4.15 too, and the four Mortogs, Miamice and Whinnies and the six Harrises of each stage.

Not every group can be left half done:

- *Coliseum:* once inside, the hero cannot leave before 4.10 (the door only shows its locked line while flag 100 is off) and there is no save point, so 4.7 to 4.10 are done in one go. A game over goes back to the last save or load, and all waves are lost. Save at the save point in front of the Coliseum door first.
- *Sewer Shrine:* the only way out is 4.22; the save points inside keep the place reached.
- *Treasury and Park Shrine:* both can be left by the way in, except while the arena gate of 4.27 is shut.

What a load keeps: the Treasury stages 687, 698, 699 and 700, and the Park flags 692 and 720 to 724, one by one. What a load loses: the three blocks and lifts of 4.16 (done again until 102 is on), turned statues of 4.18 before all three are right, a half-done stage of the Park Shrine, and the falling-door room of 4.21 for a game saved before its exit. The save point of 1394 stands past that exit, so a game saved there goes on with 4.22 (High for the rules, not played).

**Part 3: Jerdana (fixed order, except 4.31)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4.29 | Park District (1363), Hall of Heroes (1411) | Go back through the door on the hub plateau | - | 100, 102, 104, 106 (any may be missing for the door itself) | 96 and 335 on | The four statues light up | Goal 560; SPEC-0069 part C |
| 4.30 | Hall of Heroes (1411) | Walk to the west end | King Altador, the legends | 335 | 336 and 97 on; **Altadorian Sword** for Tor; the west passage opens | Movie 69 | Goal 561; SPEC-0069 parts C and K |
| 4.31 | Altador, any district | Hold one Mote of each: Fire or Lava, Bubble or Water, Leaf or Rock, Fog or Wind, Smoke or Shadow, Light or Sun. Handy, not required: see 4.36 | - | Any time before 4.34 | - | - | Goal 562; SPEC-0069 part C |
| 4.32 | No map name (1391), Heroes Rest (1381) | Walk down the west passage to the round hub | Nobody in the passage; 3 Minion Archers in the hub | 336 (the passage) | - | - | Goal 563; SPEC-0042; SPEC-0069 part G |
| 4.33 | Heroes Rest (1381) | Six rooms by warp pad: solve each room's block, then push the block it gives onto its pad in the hub. Any order of rooms | 3 Minion Warriors in room 0 and 3 in room 5 | - | 708 to 713 (rooms) and 714 to 719 (hub) on; the south gate opens | Gate scene | SPEC-0042, SPEC-0048; SPEC-0069 part G |
| 4.34 | No map name (1391) | Walk south and ride the lift down | - | 4.33 (the south gate) | Pack 1382 loads | Lift scene | Goals 564, 565; SPEC-0069 part G |
| 4.35 | Heroes Rest, temple (1382) | Step on six floor switches, any order. The middle is an open pit with a deadly floor: a fall into it is game over. Each switch closes it by one solid ring of floor, from the outside in (camera scene, hero held). After stepping off the sixth, walk onto the closed middle | Minions: Archers, Grunts, Wizards, Warriors, Artillery; one Warrior, in the room of switch 7, shows no name | - | A platform takes the place of the rings and sinks with the hero to the pedestals | Short scenes | Goals 566, 567; SPEC-0069 part G |
| 4.36 | Heroes Rest, temple (1382) | Light six pedestals, any order: hold the right Mote in the weapon and strike. A strike with a wrong Mote or none makes the pedestal drop its lesser Mote, once a visit. Each lit one wakes two guards. At the pedestals of Fog or Wind and of Bubble or Water one of the two is a reserved record without a place: it wakes far away at (0, 0), so only one guard comes there | Jerdana the Sorceress | 4.35 | **98 and 337 on** when the sixth is lit | Movie 70 | Goals 568 to 573; SPEC-0069 part G |
| 4.37 | Heroes Rest, temple (1382) | Walk to the centre of the ring | - | 4.36, same visit | Pack 1411 loads | - | Goal 574; SPEC-0069 part G |

**Order of part 3.** 4.29 waits for all four legends. Motes (4.31) can be picked up from step 4.4 on, and Motes brought from Act 3 count. The temple has no way out before 4.37, but each pedestal can supply its own Mote once a visit, so a missing kind does not block the story. A dropped Mote used up in fights before its pedestal is lit blocks this visit ("Ways to get stuck").

**Part 4: the last fight and the endings (fixed order)**

| Step | Place (pack) | What the player does | Who or what | Needs | Changes | Movie or scene | Details |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4.38 | Hall of Heroes (1411) | Walk to the group in the west of the hall | Jerdana and the legends | 337 | 338 on (journal: the orb is found) | Movie 71 | Goal 575; SPEC-0069 part B |
| 4.39 | Hall of Heroes (1411) | Step into the ring in the middle. **Point of no return** | - | 338 | Pack 1432 loads | Movie 72 | Goal 576; SPEC-0069 part B |
| 4.40 | Final arena (1432, no map name) | Walk east into the barrier | Darkest Faerie | - | 364 and 358 go on when the pack loads, and both heroes are healed and their magic refilled at the first tick of the 90-tick opening. At the barrier nothing is refilled: movie 78 plays, Tor is selected, hero switching is locked, then the 180 s clock runs | Movie 78 | Goals 577, 578; SPEC-0054; SPEC-0069 part B |
| 4.41 | Final arena (1432) | Tor: turn back an orb with the shield so that she is stunned, then land a strong hit. Three times | Darkest Faerie, 4 Minion Warriors | Shield and shield Mote equipped | Roberta takes over | Swap scene | Goal 579; SPEC-0069 part B |
| 4.42 | Final arena (1432) | Roberta: three shots into the floating Faerie | Darkest Faerie, 3 Grunts | 4.41 | She falls to the floor | - | Goals 580, 581; SPEC-0069 part B |
| 4.43 | Final arena (1432) | Stand close to her within 15 s | - | 4.42 | **94 and 365 on**; pack 1300 loads | Movie 85 | Goals 582, 583; SPEC-0069 part B |
| 4.44 | Fyora's Palace Gardens (1300) | Arrive on the north stairs | - | 365 | 366 on | - | Goal 584; SPEC-0045; SPEC-0069 part B |
| 4.45 | Fyora's Palace Gardens (1300) | Walk south to the end of the gardens | Guests from earlier acts | 366 | 367 on; a farewell group of seven appears: six in a row south of the place where the scene started (x -14.5 to 14.5, z 219 to 223, facing north), and Queen Fyora alone in the middle of the gardens at (0.1, 1514.1, 82.0), past the line where the end begins, so she cannot be reached | Movie 79 | Goal 584; SPEC-0069 part B |
| 4.46 | Fyora's Palace Gardens (1300) | Walk back north | - | 367 | 368 on; the end | Movie 83, credits | Goals 585, 586; SPEC-0026; SPEC-0069 part B |

**Check of the chain.** 332 comes from 3.72. The pieces (4.2) give 334 and the open corridor (4.3) for 4.4 and 4.5, which open all four groups. Coliseum: 342, 343 and 344 each come from the wave before their use; 4.10 gives 100. Treasury: 698, 699 and 700 open the way stage by stage; 4.17 gives 102. Bazaar: the statues (4.18) open the shrine; the solved falling-door room (4.21) opens the way to 104 (4.22). Park: 692, 720, 721, 722 and 723 each come from the row before; 4.28 gives 106. Part 3: 100, 102, 104 and 106 give 335 (4.29) for 4.30; 336 opens the passage (4.32); the six blocks (4.33) open the way to the lift (4.34); 4.35 and 4.36 follow on the spot and give 337. Part 4: 337 for 4.38, 338 for 4.39, then 365, 366 and 367 in turn. Nothing is needed that a later row gives.

**Journal.** Main rows: "Find Jerdana's Orb", "Where Are We?", "Awaken the Legends", "Awaken Jerdana", ten rows for the four legends, and "The Darkest Faerie" with its last part. The signs in the Hall of Heroes open the legends' first rows (flags 340, 347, 351, 354) before the shrines are entered; reading them is optional. Two rows (the first Gladiator row and the first Rogue row) never close and two (the second of each) never open, because nothing sets flags 341 and 352. The original has this fault.

### Map of the act

| Area (map name) | Pack | Joined to | Open from | Closes |
| --- | --- | --- | --- | --- |
| Hall of Heroes | 1411 | Park District (door); passage 1391 on foot | 4.1 | At 4.39 |
| Altador (hub) | 1370 | All four districts, on foot | 4.5 | At 4.39 |
| Park District | 1363 | Hub on foot (solid walls stand between neighbouring districts); Hall of Heroes, Park Shrine, three shops | 4.4 | At 4.39 |
| Arena District | 1350 | Hub; Coliseum, sewers, two shops | 4.5 | At 4.39 |
| Money District | 1358 | Hub; Library (two doors), Treasury (two doors), two shops | 4.5 | At 4.39 |
| Bazaar District | 1353 | Hub on foot; Sewer Shrine, armourer | 4.5 | At 4.39 |
| Coliseum | 1371 | Arena District | 4.6; as a fighting ladder from 4.10 | At 4.39. Its door in the Arena District tests no flag, so the empty Coliseum can also be visited between the rounds and after the fifth; only the arena master's challenge ends with the fifth win (600) |
| Library of the Money District (no map name) | 1414 | Money District, ground and raised roads | 4.5 | At 4.39 |
| Treasury | 1397 | Money District; its lower door opens from inside | 4.12 | At 4.39 |
| Sewer Shrine | 1392, 1395, 1393, 1396, 1394 (in this order) | In from the Bazaar by a fall; out from 1394 only | 4.18 | At 4.22, for good |
| Park Shrine | 1398 | Park District | 4.23 | At 4.39 |
| Passage and lift (no map name) | 1391 | Hall, Heroes Rest hub, temple (lift down) | 4.30 | At 4.39 |
| Heroes Rest (hub of six rooms) | 1381 | 1391, north and south | 4.32 | At 4.39 |
| Heroes Rest (temple) | 1382 | In by lift; out to the Hall when done | 4.34 | At 4.37 |
| Final arena (no map name) | 1432 | None on foot | 4.39 | At 4.43 |
| Fyora's Palace Gardens | 1300 | All doors shut | 4.43 | At 4.46 |
| Secret Sewers (optional) | 1369 | Arena District | 4.5 | At 4.39 |
| Shops (optional, no map names) | 1407, 1419 (Arena); 1417, 1421 (Money); 1405 (Bazaar); 1409, 1423, 1425 (Park) | Their district | 4.10; 4.17; 4.22; 4.28 | At 4.39 |

No way leads from Altador back to Faerieland or Meridell.

Save points: Hall of Heroes (1); Arena District (1, on the way to the Coliseum door, at (0.0, 1.6, -277.1)); Bazaar (2); Money District (1, on the Treasury slab); Treasury (2); Sewer Shrine (1 each in 1395, 1393, 1396, 1394); Park Shrine (2); Heroes Rest hub (1); Fyora's Palace Gardens (1). None in the Park, hub, Library, Coliseum, 1392, passage 1391, Secret Sewers, temple 1382 or the final arena (High).

### Enemies and bosses

| Where | Until | Who |
| --- | --- | --- |
| Arena District | 4.10 | 9 Minion Brutes, 6 Magicians, 2 Wizards, 4 Grunts |
| Money District | 4.17 | 3 Brutes, 3 Wizards, 5 Archers, 3 Magicians |
| Library (1414) | 4.17 | 2 Artillery, 2 Warriors, 2 Archers |
| Bazaar District | 4.22 | 6 Brutes, 6 Artillery, 3 Warriors |
| Park District | 4.28 | 3 Wizards, 12 Grunts, 12 Archers, 6 Brutes |
| Coliseum, wave trial | 4.9 | See 4.7 to 4.9 |
| Treasury | Always | 8 Minion Archers, called by wrong buttons or standing guard. After a save made at a save point inside the Treasury is loaded, Archers 0 to 4 are gone for the rest of that game; a wrong button still brings 0, 1 or 2 |
| Sewer Shrine | 4.22 | 16 Grunts (1392); 5 Warriors, 3 Brutes (1393) |
| Park Shrine | 4.27 | Drackonacks, 3 Minion Warriors, 6 Evil Harrises |
| Heroes Rest hub and rooms (1381) | Always | 3 Minion Archers in the hub, 3 Minion Warriors in room 0, 3 in room 5. None in the passage (1391) |
| Heroes Rest temple | 4.36 | Archers, Grunts, Wizards, Warriors (one of them, in the room of switch 7, shows no name) and Artillery. A set of two flyers of 700 health is on the disc, but nothing loads it |
| Secret Sewers | Always | 7 Tentacles, 6 Giant Slorgs |

Each district turns friendly as a whole when its own legend wakes; the townspeople, shops and stalls appear then.

**Boss: the Darkest Faerie (1432).** No blow takes health from her. Tor turns back her orbs with a shield that holds a Mote (a Nova Mote answers every colour), and hits her while she is stunned: the third blow of a chain, a gesture attack or the plunge from the air. After three stuns Roberta has 50 s for three shots, each within about 3 s of the one before, and then 15 s to stand near her. If either time runs out, control goes back to Tor and he needs three new stuns; the 180 s clock runs on through both windows. The whole fight has 180 s. Coming closer than 10 units while she casts gets a hero thrown down. Her bolts call Minion Warriors, who drop Nova Motes. Any hero death is game over. Values and timing: SPEC-0054; place in the list of bosses: SPEC-0062.

### Items, abilities and upgrades

| Item | Where | From | Required |
| --- | --- | --- | --- |
| Three mosaic pieces | Hall of Heroes | 4.2 | Yes |
| Altadorian Sword (Tor; the only one) | Hall of Heroes, scene | 4.30 | Given; using it is optional |
| Six kinds of Mote | On the floor in Altador, or bought | 4.4 (two kinds lie in the Hall itself) | Used in 4.36; each pedestal also gives its own once a visit |
| Shield with a Mote | Brought along; Legendary Shield in the Bazaar | - | Yes, for 4.41 |
| Wand of the Ancients (4500), Razor Sword (4000) | Smithy Magnar, 1407 | 4.10 | Optional |
| Altadorian Plate (6000), Legend Robes (5500) | Armourer Tharbad, 1405 | 4.22 | Optional |
| Legendary Shield (2500) | Bazaar stall | 4.22 | Optional |
| Potion of Revival (150) | Potion-Maker Symond, 1417 | 4.17 | Optional |
| Second Sorcerer's Wand | Hall of Heroes, lying free at (55.4, 166.3, 47.8) | 4.1 | Optional |
| Four-Leaf Clover (400), Starlight Potion, Potion of Power | Bazaar stalls | 4.22 | Optional; permanent or short effects, SPEC-0021 |

Floor Motes: Hall of Heroes: Smoke, Fire, Supernova. Arena: Leaf, 2 Rock, Lava, Shadow, Fire, Sun, Nova. Bazaar: Fog, Smoke, Supernova, Fire, Lava, Shadow, Rock, Water. Money: Shadow, 2 Bubble, Light, Leaf, Wind, Water, and four Neggs. Park: Bubble, 2 Leaf, Rock, Fog, 2 Water, Wind. Seventeen of these need the luck draw when the pack loads and are never there while the hero's luck is 0 (SPEC-0021, Pickup dispatch): in the Park Bubble, Rock, Fog and the Leaf at (-129.8, 505.4); in the Arena Leaf, Lava, Shadow and the Rock at (115.7, -153); in the Bazaar Fire, Lava, Shadow, Rock and Water; in the Money District Leaf, Wind, Water and the Bubble at (-330, 296). The others are always there on the first visit, and they still cover all six kinds needed for 4.36 outside the shrines, so no money is needed.

No new ability is learnt in this act.

### Optional things

All of these end at step 4.39.

| What | Where | From | Reward |
| --- | --- | --- | --- |
| Arena ladder: five rounds for Sevaric, the arena master | Arena District, fought in the Coliseum | 4.10 | 500, 750, 1000, 1500 and 2000 Neopoints, each with 2 Ergyfruit. Leaving the wave trial by the dais already counts as the first win, so four rounds are left. Leaving by the arena door instead gives nothing, and all five rounds remain; the dais does nothing on a later visit. A lost round costs nothing, and opponents beaten in it stay beaten in the next try; with all of them beaten the next try is won at once and pays as usual. SPEC-0059 |
| Package Delivery (side quest): carry parcels for Postmaster Tilbar, seven tasks. In ordinary play of the original it cannot be started, because walking up to him swaps him out for other townsfolk (SPEC-0059, section 7); a rewrite that wants it must keep both sets of people loaded | Money District | 4.17; two tasks each also wait for the Arena, the Bazaar and the Park | The receiver gives one item each: Potion of Meerca Speed, Lava Mote, Sun Mote, Silver Negg, Potion of Power, Shadow Mote, Starlight Potion. SPEC-0021, SPEC-0059 |
| Prize wheel, 100 Neopoints a turn | Money District | 4.17 | By luck. SPEC-0059 |
| Treasure maps: ten digs (Arena 2, Money 2, Park 4, Bazaar 2) | Maps: seven in shops and stalls, three from Rogin the Wretched in the Bazaar (he is not there before the district is friendly) | 4.22 for Rogin's | Neopoints up to about 3000 a dig, potions, Supernova Motes. SPEC-0050 |
| Eight sealed chests, each opened by a hit with the right Mote | 1411, 1363, 1369, 1371, 1382, 1392, 1397, 1398 | With each area | SPEC-0048, SPEC-0050 |
| Two plain chests | 1369, 1392 | With each area | SPEC-0050 |
| Secret Sewers: one lever, one gate | Under the Arena District | 4.5 | 16 loose Neopoints, a Red Negg and a rolled drop from its two chests |
| Shops: eight indoors, stalls in the Arena and the Bazaar | See the map | 4.10, 4.17, 4.22, 4.28 | Motes, potions, Neggs, food, maps, weapons, outfits. SPEC-0050 |
| Wild Petpets to feed | Arena, Bazaar and Money Districts, Library | With each area; one in the Money District from 4.17 | A petpet that follows. SPEC-0047 |
| Shortcut gate: one lever | Park District, middle | 4.4 | Opens for good; not needed |
| Coins of the Treasury | Treasury | 4.13, 4.17 | 33 coins of 100 Neopoints |

In the gardens after the fight (4.44 to 4.46) the player can talk to the guests, buy from the garden stalls, save and keep a petpet. Some guests appear only if side quests of Act 3 were finished. The library, the palace and Vorsh's shop stay shut. Nothing found there can be used for anything later.

### Points where a player can get stuck or lose something

Everything that can block the story, with a default for a rewrite, stands in "Ways to get stuck" below. In this act two cases are permanent:

- **The mosaic (4.3).** Placing one or two pieces, then saving and loading, leaves the exit shut for good. Collect all three first.
- **The Evil Harrises (4.27).** Walk into the arena. If a shot of Roberta starts it from outside the gate, a save or a way out after the first and before the sixth pass blocks the story for good.

What else can go wrong or be lost:

- **The Sewer Shrine closes.** Its two chests are lost after 4.22. It also has no way back up to the Bazaar before it is solved.
- **Treasury coins.** Coins not picked up are gone after leaving.
- **Temple 1382 (4.35, 4.36).** Nothing is saved and there is no save point; the last one is in the hub at (25.74, 0.82, -67.61). The pit in the middle has no rail and kills both heroes until all six rings are in. After a game over or a load, all six switches and pedestals have to be done again. The lesser Mote of a pedestal falls once in a load; if it is used up before the pedestal is lit, the last save must be loaded.
- **The ring in the hall (4.39) is the point of no return.** All shops, digs, chests and side quests end there. The hall's save point is the last one; a lost fight goes back to the last save or load.
- **The last fight without a shield.** Tor cannot turn an orb back without a shield and a shield Mote, and nothing in the arena gives a shield.

### What must be built for this act

Each milestone adds to the ones before it.

1. **Playable up to 4.1.** Act start (heal, free switching, petpet leaves), four movies in a row, arrival in 1411 with its short scene and signs. SPEC-0049, SPEC-0026, SPEC-0044. *Works when:* both heroes stand in the hall with all their items, and 332 and 333 are on.
2. **Up to 4.5.** Mosaic, the block of the exit corridor, the Park and hub on one shared ground plan with the four districts. SPEC-0044, SPEC-0006, SPEC-0028. *Works when:* the exit cannot be reached before movie 60, a save made with one or two pieces placed can still be finished (with the default of "Ways to get stuck"), and every district can be walked to without a load screen.
3. **Up to 4.10.** Dark and friendly state of a district, minion families Brute, Warrior, Wizard, Magician, Grunt; wave gates; result handed from the Coliseum to the district. SPEC-0042, SPEC-0041, SPEC-0064. *Works when:* the gates fire only in their order, the Coliseum door stays shut until flag 100 is on, and a game over during the waves goes back to the last save with 342 to 344 as they were then.
4. **Up to 4.17.** Library with two levels, raised roads, second Treasury door; pushed blocks, wheel levers, buttons, turned statues, lifts, floors that change under blocks; coins. SPEC-0043, SPEC-0042, SPEC-0048. *Works when:* the block room, the levers, the buttons and the statues (687, 698, 699, 700) each survive a save, the three blocks on plates start over on a load until 102 is on, and the lower door opens only after it was used from inside.
5. **Up to 4.22.** Bazaar statues; the long fall; sinking floors; gates; alarm rooms; the room with the falling door and its clock, forced hero changes and revival of dead heroes. SPEC-0041, SPEC-0044, SPEC-0055. *Works when:* a round lost to the clock starts again without a game over.
6. **Up to 4.28.** Herding of Mortogs, Miamice, Harrises and Whinnies; the trap hall. SPEC-0041, SPEC-0043, SPEC-0029. *Works when:* the five stages run in order and each is remembered, no attack harms an animal, and a shot through the gate does not start the Harris arena (with the default of "Ways to get stuck").
7. **Up to 4.32.** Lights of the four statues, sword scene, west passage, second set of people in the hall. SPEC-0044, SPEC-0037. *Works when:* the passage is shut with three legends and opens with the scene after the fourth, whatever the order.
8. **Up to 4.37.** Warp pads, six block rooms and the hub blocks; lift between packs; switches, the deadly pit closed by six floor rings, sinking platform, Motes tested by a strike; flyers. SPEC-0042, SPEC-0048, SPEC-0041, SPEC-0021. *Works when:* the south gate opens with the sixth block and either Mote of a pair lights its pedestal.
9. **Up to 4.43.** The boss with its orbs, shield and Mote rule, stun, hero change, float and fall, clock, both endings of the fight. SPEC-0054, SPEC-0036, SPEC-0055, SPEC-0039. *Works when:* the fight can be won in under 180 s, and a clock at zero gives movie 80 and game over.
10. **Up to 4.46.** Gardens after the fight with guests by area, farewell group, credits, clean return to the title. SPEC-0045, SPEC-0026, SPEC-0035. *Works when:* a new game started after the credits has no flag left from the old one.
11. **Side content.** Arena ladder, deliveries, wheel, digs, chests, shops, sewers, Petpets. SPEC-0059, SPEC-0050, SPEC-0021, SPEC-0047. *Works when:* each reward is paid once, and nothing of this can be reached after 4.39.

### Unknown

- Long walks, falls and the ways that blocks and gates shut were worked out from the level geometry and the scripts, not played. This covers the exit corridor (4.3), the west passage (4.30), the raised roads (4.11) and the south gate (4.33).
- Whether a hero can drop past the closed hub of Heroes Rest straight to the lift is open. The load below tests no flag, so such a fall would skip 4.33. The normal way on foot needs all six blocks.
- That nobody can walk past the shut gate of the Evil Harrises (4.27), from either side, was computed from the ground and object data, not played (Medium). The two permanent stuck cases of this act (4.3 and 4.27) follow from the scripts (High), not from play.
- What the movies show is known only from their place in the story, their length and the journal texts.

## Ways to get stuck

This section is about one question for all four acts: can the player lose something the story needs, and for how long? SPEC-0069, part K, has the long form for Act 4, with tests. High unless a line says otherwise; the cases come from the scripts and the disc data and none was played.

- **Permanent:** a save can be made from which the story can never be finished. Only an older save helps.
- **Until a reload:** the way is blocked for this visit. Leaving the area and coming back, or loading the last save, puts it right.
- **Not real:** it looks like a trap, but the original's rules prevent it.

**The common cause.** A save holds the story flags, the inventory, how many of each item were ever obtained, and which placed characters are gone (killed, or removed by the script). It does not hold block places, lever and plate states, items on the floor, or the counts of a level script. A trap arises where something remembered (a character gone, an item obtained) is counted by something forgotten (a script count, an item on the floor).

### Permanent

**1. The mosaic in the Hall of Heroes (4.3, pack 1411).**

- *What happens.* While the hero's body is in the cylinder at (40.0, 129.6, 48.0), radius 10.7, every piece he holds (items 25, 26, 27) is taken and shown in the floor, without a button. The script counts the placed pieces from 0 in each load, and only at exactly three sets 334 and opens the way out.
- *The trap.* A placed piece is gone from the inventory and was obtained up to its limit, so it never appears again. Placing one or two pieces, saving at (-59.6, 130.5, 14.6) and loading that save, at once or after a game over, leaves fewer than three to place. The corridor stays shut and there is no other way out.
- *Safe.* Placing the pieces one by one within one load; a save made before any piece is placed.
- *Default.* Keep one mark for each piece in place of the count. At each load with 334 off, mark a piece that was obtained and is not held, and show it. The mosaic is complete when all three marks are set. Test for that at the load too, because an old save may hold all three used up; then set 334 and raise the block.

**2. The six Evil Harrises, when a shot starts the arena (4.27, pack 1398).**

- *What happens.* Each Harris that runs through the beam is removed and remembered as gone, while the count to six starts from 0 at each load. A save or a way out after the first and before the sixth pass leaves too few, and 723 can never come on.
- *A hero who walks in is safe.* The gate at z 988 to 991 falls behind him and shuts off the exit and both save points until the sixth pass. A game over goes back to a save made before the first one was gone.
- *The trap.* The start volume (x -44 to 45, z 1007 to 1080) also answers to a shot of Roberta. If she shoots north through the open gate, the arena starts, the gate falls, and she stands outside. The Harrises wander and now and then run through the beam by themselves. If she waits until all six have done so (some minutes, Medium), 723 comes on, the gate opens and nothing is lost. If she saves at (0, -2.2, 741) or leaves the shrine in between, the act can never be finished.
- *Default.* Two locks: let only the hero's body start the arena, and forget the removal of the six on every load while 723 is off. The second also heals old saves.

**3. The Knight's Crypt Keys (3.51, pack 685).** Narrow: it needs a deliberate run.

- *What happens.* The Oubliette's gate has shut behind the hero. The keys drop from one Restless Spirit of the channel, which starts at (-349.1, -12.2, -706.3). Left on the floor they reach the party by themselves after about 11.2 s, or after 4.5 s when the hero is within 25 units.
- *The trap.* A save made after the kill and before the keys are held stores the dead spirit and no keys. After a load of it, 312 cannot come on and the gate stays shut for good.
- *How it can be done (Medium, computed, not played).* It takes a kill at or near the foot of the stair out of the channel, and then a run of about 182 units (9.4 s) straight on to the save point (-377.0, 1.7, -434.0) with the keys left behind, and a save within the next 2 to 5 s. The nearer save point (-395.0, 1.7, -698.0) does not help: walls up to y 14.3 and the floor close the rooms above against the channel, so no shot reaches it from there. The spirit follows the hero inside the area x -449 to -309, z -745 to -606, which holds the foot of the stair, and gives up on the stair above it, so he can be brought there and the trap is real (Medium-High).
- *Default.* At a load with the carrier dead, 312 off and the keys not held, give the keys; or refuse to save while a required item lies on the floor.

**The mines after the Ixi Chieftain (3.36, 3.37, pack 864).** The defeat stores 293 (and 668, which nothing asks for) and marks the Chieftain as killed. 58 and 288 to 292 come only from the exit scene. The exit sphere (centre (-898.8, 47.4, 2159.2), radius 6.29) does not fill its platform: a strip 2.9 to 6.4 units wide stays free all round it. From the west rim the hero can leap about 10 units, 2.8 up, to the mines side at about (-922, 50.2, 2157), and from there drop over 18 units, 8.4 down, to the platform with the save point (-899.5, 41.4, 2217). A save made there cannot be finished. After the load the Chieftain is gone, the walkway is up, but the two blocks that lead to the exit hang high again. The start scene plays without him, the walkway sinks, and no fight and no end scene follow. No jump leads from the platform or the arena to other ground. Death, the partner, another save there and the lift do not help; only an older save does. A save at one of the other three points of the mines is harmless: the leap back to the exit platform works and the exit scene plays. How likely: possible, but it takes two leaps away from the sparkling exit. Default: at each load of the pack with 293 on and 58 off, do not start the start scene and do not hold the fight; leave the walkway up, put the two blocks in their fallen place, show the sparkle and keep the exit armed. The hero then walks from the save point over the walkway and the arena and by the blocks to the exit. This uses only the two flags, so it also repairs a save already made, and it changes nothing on the normal way, which has no load between the two steps. It is a change to the original. Playing the end scene again when the Chieftain falls does not help, because he never comes back. High for the script and the stored state, Medium for the ways (computed, not played).

No other permanent case of the story is known.

### Until a reload

| Place | How | Default for a rewrite |
| --- | --- | --- |
| Mortog plate (4.23, 1363) | A Mortog that is taken out of play while it holds (the hero goes more than 280 units away) leaves the count raised. The gate needs exactly four, so five or more cannot open it in that visit | Lower the count when a holding Mortog is taken out of play |
| Treasury, block 2 (4.16, 1397) | If it stands on the west edge of bridge 1, or at most places on the last row before the pit, when plate 10 fires, it ends in the pit at about y -60 and plate 9 cannot fire. The hero can still walk out | Keep, or set the block down on the ground under its centre |
| Trap hall (4.24, 1398) | A shot of Roberta into the end volume (z 689 to 701) ends the hall while its doors are shut again; the plate then does nothing. 720 is on, so the doors stand open at the next load | Keep, or let only the hero's body end the hall |
| Sword scene (4.30, 1411) | A shot of Roberta into the box starts the scene from afar. The walk to (-71.7, 135.7, 48.3) that follows has no time limit, so she can walk against a rail for ever (Medium). Nothing of it is stored | Let only the hero's body start it, and end a waited walk after 10 s by putting the hero on its point |
| Keep ledge (3.20, 986) | A shot of Roberta from the plateau (y 207.8, x 1046 to 1066, z 226 to 262, in the aiming view) into trigger 6 starts the scripted walk toward locator 13, which has no time limit. She walks against the wall under the ledge, 4.7 to 7.1 short of the point, for ever; Start, Select and the hero change are shut meanwhile. Only a hit that hurts or throws her ends it, else a console reset. Nothing of it is stored (High for the rule, Medium for the resting place; computed) | Only the hero's body starts it |
| Temple pedestals (4.36, 1382) | Each pedestal drops its lesser Mote once a visit. If it is used up in fights before its pedestal is lit and none of the pair is held, no second one falls and this visit cannot be finished, unless a killed enemy drops the right one (High for the rule; unlikely in play) | Let a pedestal drop its Mote again when none of the pair is held |
| Last fight (4.41, 1432) | Tor without a shield, or without a Mote on it, cannot turn back an orb. The clock runs out, and Continue goes back to a save before the ring | Keep, or say so before the ring |

Half-done puzzles that simply start afresh (blocks, levers, plates, the falling door, the switches of the temple, the clocktower and the staircase of Faerieland, the herds of the farm and the castle) block nothing.

### Not real, as long as the rule is kept

- **The animals (1.33, 4.23, 4.26, 4.28) cannot be killed.** No blow, shot or Mote effect touches a Mortog, a Miamouse or a Whinny, because each carries the number of a wild petpet (1368, 1350, 2335) and those are never hit candidates (SPEC-0036, Hittable predicate). They have only 20, 5 and 7 health and no spare one is placed, so a build that lets them die makes a permanent trap. A stage left half done starts again with all of them.
- **A Miamouse let go over the deadly pools of 1398** is put back at its starting place on the next tick. Keep that rule (Medium-High for the whole, computed).
- **Groups that must be dead** (guards, waves, raiders) are asked for one by one, and a remembered kill counts, so a half-beaten group can always be finished.
- **Kelland's levers (4.21).** A leap past the last two levers loses nothing: no flag belongs to a lever.
- **The library of Brightvale Castle (3.5 to 3.10)** can be finished as long as the bookcases are solid and move as in the original.
- **Items and money.** No quest item can be sold or thrown away, and Rory's 1,000 Neopoints can always be earned again.

### If a rewrite saves by itself or lets the player save anywhere

The places of the save points are what keeps most players out of these traps. Such a rewrite needs the defaults of the permanent cases, and also:

- **First road ambush (678), 124 on and 126 off:** play the scene again. The fight is started only by the scene that sets 124.
- **Gelert Assassin on the road (753), movie 36 seen and 258 off:** start the scene by flag 258, not by the list of movies seen. 258 changes talk, the journal and the rules the Gelert Assassin follows: clear on the road, set in the glade (SPEC-0013, 4.3).
- **End of Act 3 (1428), 327 on and 328 off:** start the ten-hit meter at the load.
- **Coliseum (1371), a wave won and 100 off:** at a load with 344 on and 345 off show the north door open, and clear the remembered kills of a wave whose flag is still off.

General rules: a shot may start a scene, a lever or a fight only where the game means it as a target; a waited scripted walk ends after a time limit.
