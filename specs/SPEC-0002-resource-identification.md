# SPEC-0002: Identifying resource types in GAMEFILE.DAT

- Answers: R-0002; proactive (open close-out); proactive (load routes and walk steps re-check 2026-11-29); proactive (world walk and boot load re-check 2026-11-29); D142; D187; D771; D958; D986
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: per section. Chunk container layout: High. Family classification: High. Load routes of fixed resources: High. Meaning of each chunk type: High. Per-type steps of the chunk-tree walk (shader list, texture and object-container handlers): High. Boot pictures in the executable and the unused whole-resource expansion: High.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (correction pass) The clip chunks nested in type-32 containers hold 10,366 clip entries (not 290). No type-1 chunk occurs on the disc. The model walk inside a character region ends at an unknown chunk type instead of skipping it. The sky-dome loader uses child roles as dome parts. A pet package also loads when a fed wild petpet joins. Resource 7's top-level mesh chunks use the role id. Region tables also hold checkpoints. Type-12 mesh children exist only in resource 9 (character files hold only type 13). The chunk header's bytes 14-15 are a used field; type-4 and type-37 chunks use format byte 4.
- (correction pass) Chunk-type table: type 8 also occurs in the sky domes and resources 9, 528 and 576.
- (correction pass) Test vector for resource 504: the 208 trailing bytes start at the type-0 header, and 192 follow it.
- (correction pass) Texture packs: resource 594 is not followed by 0xEE filler; a reader must stop after the first chunk without testing the following bytes.
- (correction pass) Per-type chunk walk steps: confidence raised to High for the character outfit walk, which was checked step by step.
- (correction pass) Chunk walk: the world-pack walk confirmed (High); header byte 14 is read as the type-3 display slot and the type-8 child role id, so bytes 12 to 15 are not wholly unread.
- (correction pass) Never-loaded claim for resources 0 and 528: all routes that give a resource number are listed and none can give them; a force flag on an area-load request would read resource 0 but is never set. Map-picture numbering confirmed on the disc.
- (correction pass) Chunk-type table confidence raised where other specs settle the use: type 2 and 4 High; type 31 carries the same generic name on all 191 game-level packs and a different one on the front-end pack, and nothing selects behaviour by the name; type 33 is the stencil shadow hull block (SPEC-0046); the small world-pack effect groups of worlds 906, 1246, 1250 and 1254 are High. Resources 520 to 525 are the hero action tables, read by the hero resource set-up. Resources 492 to 503 are read six per hero; resource 526 is read right after header 492 by the skeleton loader as that skeleton's main clip group. The outfit loader pads its buffer reservation to the largest outfit resource of the ranges 504 to 511 and 512 to 519.
- (correction pass) Per-type steps, resources 504 to 519: The reservation was given in sectors; it is the size in bytes, sector count times 2,048, of the largest outfit.
- (correction pass) Chunk type table, row 34: It said nothing starts an effect from the groups of worlds 906, 1246, 1250 and 1254. Every definition is a standing effect of its world, shown while its zone is visible.
- (correction pass) Chunk type 18 is the skeleton table (model-set wrapper), not model geometry.
- (correction pass) Resource 491 identified: the memory-card icon file (standard save-icon format, one shape, one frame, 1,647 vertices).
- (correction pass) Labels raised to High: types 30, 32, 33, 40 and 41, the front-end walk of resource 532, resources 528, 544 to 575 and 576, music stream layout, sound banks, headerless sections; type lists of the item, dome and book loaders added.
- Corrections from the 2026-11-14 verification pass that had not reached that copy (each statement was re-checked against the game then). Sections: Behavior.

## Summary

Resources have **no single type tag**. The game knows what it is loading from *which* resource number it asks for. Every loader is written for one kind of data. On the disc, though, the bytes fall into a few recognizable families: a tagged chunk container ("IDM" chunk files, which hold models, textures, levels, and so on), two Sony ADPCM audio formats, sound banks, and a few headerless binary families. No whole resource is compressed. Chunk files, sound banks and audio are stored plain. Compression appears in one place only: a block inside an animation clip entry (see SPEC-0005). Such entries occur as top-level clip chunks, as clip chunks nested inside a type-32 container chunk, and in some headerless clip banks. Test facts: a scan of every 4-byte position in every non-empty resource found 51,048 compressed clip blocks and no other LZO1X block. Two more compressed blocks sit in the executable's own data: the two boot pictures (see Boot pictures in the executable). With this spec the clean side can classify every resource, walk chunk files, and route each chunk to a decoder by chunk type.

## Where it lives on the disc

Every resource is a sector-aligned slice of `GAMEFILE.DAT`, located through SPEC-0001. The table below lists the families by resource-number range on this build. The ranges were measured from the disc. Classify by bytes, not by range; the ranges are only a cross-check.

| Family | How to recognize (first bytes) | Count | Resource numbers |
| --- | --- | --- | --- |
| Empty | index count = 0 | 76 | 4–6, 8, 275–346 |
| Chunk file, v1 | bytes 0–2 = ASCII `IDM`, byte 3 = 1 | 823 | 0–3, 7, 9, 504–519, 528, 532, 534–576, 678–1433 |
| Chunk file, texture pack | `IDM`, byte 3 = 4 | 101 | 577–677 |
| Chunk file, odd | `IDM`, byte 3 = 0xCD | 1 | 533 (design tables and path records; text is in their string pools, SPEC-0024) |
| Sound bank (v2) | first u32 LE = 1; ASCII `SBv2` at +0x20 | 134 | 10–143 |
| VAG mono ADPCM | ASCII `VAGp` | 21 | 144–145, 256–274 |
| Stereo ADPCM stream | ASCII ` KPV` (space K P V) | 110 | 146–255 |
| Sound block | first u32 LE = 3; ASCII `SBlk` at +0x18 | 144 | 347–490 |
| Headerless clip banks | none | 7 | 493, 495, 497, 499, 501, 503, 526 (843 clip entries; SPEC-0005) |
| Headerless skeleton headers | none | 6 | 492, 494, 496, 498, 500, 502 (SPEC-0005) |
| Plain ASCII text | none | 1 | 527 |
| Headerless hero action tables | none | 6 | 520–525 (role High: the six hero action tables, one per hero family of Tor and Roberta, 2,048 bytes each, read by the hero action-table loader; SPEC-0005) |
| Headerless save icon | u32 LE 0x00010000 | 1 | 491 (51,200 bytes, of which the first 49,858 are the file). It is the memory-card icon file `icon1.ico` in the console's standard save-icon format: one shape of 1,647 vertices, one animation frame, then a packed 128 by 128 picture. The game reads it once at start-up into a work buffer and writes it unchanged beside the save, and the card description names it for all three icon states (normal, copy, delete; SPEC-0025). The rewrite does not need it, because it writes its own saves; High) |
| Headerless item/drop configuration | no magic; little-endian item-record count 208 at +0x00 | 1 | 529 (format: SPEC-0021, “Item config table”) |
| Headerless species/monster table | little-endian row-type count 112 at +0x00, followed by 112 first-row indexes | 1 | 530 (row schema: SPEC-0024 and SPEC-0029) |
| Headerless villager/companion table | same count-and-index header; 0x60-byte rows | 1 | 531 (row schema: SPEC-0024) |

## Layout

### Chunk file ("IDM" container), Confidence: High

A chunk file is a chain of sibling chunks. The first one starts at resource offset 0. Each chunk has a 16-byte header:

| Offset | Size | Type | Endian | Meaning |
| --- | --- | --- | --- | --- |
| 0 | 4 | bytes | — | Tag. In the first chunk, bytes 0–2 are always `IDM` and byte 3 is a format byte (1, 4, or 0xCD; see the family table). Most child chunks repeat `IDM` + 1; every texture chunk (type 4), in packs and elsewhere, and every script chunk (type 37) uses `IDM` + 4, and the type-76 children of dialogue tables use `IDM` + `X`. The game checks only the 3 letters. |
| 4 | 2 | u16 | little | Chunk type (see below). 0 marks the end of the chain. |
| 6 | 2 | s16 | little | Extra header bytes *E*, a multiple of 4, seen 0…124 |
| 8 | 4 | u32 | little | Chunk size *S* in bytes, header included: the distance from this chunk's start to the next sibling. Always a multiple of 4. |
| 12 | 2 | u16 | little | Not used by any loader described here. Often a tool fill pattern (0xCDCD) or 0 or 1. Ignore it. |
| 14 | 2 | u16 | little | Role id of a mesh child, or the display-tree slot of a type-3 chunk (Behavior, Header bytes 12–15). Other chunk types ignore it. |

- Payload starts at `chunk + 16 + E` and ends at `chunk + S`.
- Next sibling = `chunk + S`.
- The chain ends when the next sibling's type field is 0 (the zero padding after the last chunk), or when the next header would run past the readable length (`count × 2048`). The original's loaders use only the first test: they have no length guard, and a first chunk whose type is 0 means an empty file. The three-letter `IDM` check is made on the first chunk only.
- Some chunk payloads hold their own nested chunk lists in the same format. For example, a type-8 chunk holds mesh sub-chunks of type 13 (and, in resource 9 only, 13 of type 12 beside them).

### Walk rules per container kind (from the real bytes)

- v1 chunk files: 791 of 823 end on a type-0 header. 32 (resources 544–575) end on their single type-13 chunk, followed by bytes that are not chunks. None ends exactly at the sector-rounded end.
- **Type-13 resources** are 33 resources holding 65 type-13 chunks in total. Resources 544–575 hold one chunk each, and whatever follows it is not chunk data. Resource 7 holds 33 type-13 chunks, after its type-2 chunk and before its type-4 chunk.
- **Texture packs** (`IDM` + 4) are a single type-4 chunk with E = 112. The bytes after it, up to the sector-rounded end, are not a chunk: on 100 of the 101 packs they begin with repeated 0xEE filler, and on resource 594 they are other leftover bytes. Never test for the filler; stop after the first chunk. Each pack's chunk holds one 512 by 512 texture with 8-bit indexed pixels and one 16 by 16 palette; resource 594 is 512 by 128 (High; SPEC-0003). The packs are the front end's full-screen pictures (see Behavior).
- Rule of thumb that matches every resource on the disc: walk siblings. Stop on type 0, on running past the readable length, or on an implausible header (size 0, size not a multiple of 4, or size past the readable length). Texture packs and resources 544–575 are walked with a one-chunk limit. Resource 7 has no one-chunk limit and is walked to its end.

### Chunk types seen

Counts are over all top-level chunks on the disc. The meanings come from loader behavior and diagnostics; confidence is noted for each.

| Type | Seen in | Meaning | Confidence |
| --- | --- | --- | --- |
| 1 | none on this disc (no chunk of this type occurs at any nesting level) | the outfit walk ignores it silently, and the world walk skips it silently among type-8 children | High |
| 2 | character files, world packs | shader/material list. It states how many texture bitmaps ("bits") it expects (count at +0x1C, relocated slot-array pointer at +0x18; see the shader-list open question below). | High |
| 4 | everywhere | texture bitmap (format: SPEC-0003) | High |
| 8 | character files, world packs, sky domes, resources 9, 528 and 576 | container whose children are chunk types 12 and 13. Each child header has a separate u16 role id at byte 14 (+0x0E); type 12 is a child chunk type, not a role id. On this disc type-12 children occur only in resource 9; every child in a character file is type 13. The outfit loader takes the first child's payload as the model core whatever its type. At most one type-8 container per chunk chain. | High |
| 13 | 544–575 (one chunk each), 7 (33 chunks) | mesh container: one node tree per chunk, in the SPEC-0004 node format (root group, visibility group, LOD group, mesh leaves). The SPEC-0004 node walk covers every payload byte of all 65 chunks. Not float data. Resources 544–575 are held-item display models drawn with resource 7's material list (see Behavior). | High (layout); High that resource 7 loads at boot with the item data; High for the 544–575 load rules |
| 18 | character files, model sets | not geometry: in an outfit file, and inside a model set, the skeleton table (SPEC-0004, SPEC-0005); at the top level of a character region, a wrapper whose payload is the nested chain of one model set (types 18, 4, 2, 33, 8 and 34) | High |
| 31 | world packs | world-pack header; carries an ASCII name: the same generic name on all 191 game-level packs and a different one on the front-end pack (resource 532); nothing selects behaviour by the name | High |
| 32 | 165 resources; 86 of them with clip children | container. Its payload is a nested chunk file. Its children include clip chunks (types 25, 26, 27; SPEC-0005): 289 such children (111, 85, 93), holding 10,366 linked clip entries between them. | High (the world loader hands the payload to the character-region walk) |
| 33 | character files and model sets (nested under type-18 wrappers in 571 of 1,339; flat in outfit resources 504–519) | optional per-model block, layout in SPEC-0004; its use is the stencil shadow hulls: each unit is one bone-attached hull of at most 50 points (SPEC-0046, shadow pass) | High |
| 38 | front-end pack (resource 532) | front-end database (SPEC-0035) | High (layout) |
| 15 | world packs | tagged lookup tables and the entity-id and placement-id tables (SPEC-0006) | High (layout) |
| 2000, 2001 | book records (resource 576) | book text (2000) and book glyph layout (2001); see SPEC-0024, Book records | High (layout) |
| 3 | world packs | level display tree, world space (SPEC-0004) | High |
| 5 | world packs, placed objects | model set: height patches and frame records (SPEC-0006, SPEC-0018) | High |
| 10 | world packs | ladders and climb panels (SPEC-0006) | High |
| 11 | world packs | object header: entry records, collision primitives and teleport planes (SPEC-0006, SPEC-0028) | High |
| 16 | world packs | box records, foliage patches (SPEC-0006, SPEC-0060) | High |
| 19 | world packs | spatial grid (SPEC-0006, SPEC-0018) | High |
| 20 | 23 world packs | instanced meshes (SPEC-0004) | High (layout) |
| 21 | 135 world packs | navigation meshes (SPEC-0018) | High |
| 22, 23, 24 | character regions | skeleton definitions: main, sub-parts, face (SPEC-0005) | High |
| 25, 26, 27 | character regions | animation clip entries paired with types 22, 23, 24 (SPEC-0005) | High |
| 28 | world packs | camera track records (SPEC-0052, SPEC-0028) | High |
| 29 | world packs | placed objects (SPEC-0028) | High |
| 30 | world packs | light sets, handed to the light scene that lights characters (SPEC-0028, SPEC-0046) | High |
| 34 | resource 9 and 4 world packs | effect definitions; resource 9 holds the shared table (SPEC-0034) | High (resource 9); High (the small world-pack groups: worlds 906, 1246, 1250 and 1254 hold 1, 4, 18 and 6 definitions, loaded into the world's own 56-byte effect group; every definition is a standing effect of its world, shown while its zone is visible and updated on every pass; SPEC-0006, SPEC-0034 section 6) |
| 35 | world packs | binary zone-visibility grids (SPEC-0006) | High |
| 36 | 575 character regions | character region table: characters, checkpoints, animation tables, items, effects (SPEC-0004, SPEC-0005, SPEC-0006) | High |
| 37 | 173 world packs | level script module, "SNR2" container (SPEC-0030) | High (container) |
| 39 | world packs | placed effect spawns (SPEC-0034, SPEC-0028) | High |
| 40, 41 | world packs | 40: the interaction records (chests, levers and other switch-keyed objects); 41: the atmosphere zones (SPEC-0028, SPEC-0006) | High |
| 42, 43 | resource 533 (17 and 3 chunks) | design tables (42) and path records (43) (SPEC-0024) | High (layout) |
| 1000 | world packs | dialogue line table (SPEC-0022, SPEC-0028) | High |
| 1001 | world packs | zone id lookup (SPEC-0006) | High |

Typical chains (type sequences):

- Character outfit: 2, 4, 18, 8, 33.
- Model set: 26, 23, 27, 24, 18, 36, or 25, 22, 18, 36, with repeats.
- World pack: 31, 2, 3, 8, 19, 5, 10, 11, …, 1000, 1001, …, 15, 32, then several type-4 textures.

### VAG (`VAGp`), Confidence: High for numbers 256–274

Header fields are **big-endian**:

- +0x04 version (32 in resource 144; 0 in resource 145)
- +0x0C ADPCM data size in bytes
- +0x10 sample rate (22,050 Hz in all 21)
- +0x20 a 16-byte NUL-terminated name

The ADPCM data starts at +0x30. For 19 of 21, `count == ceil((size + 0x30) / 2048)`. Numbers 144 and 145 have a VAG header that doesn't describe the whole resource; number 144 is 10,056 sectors long. Resources 144 and 145 are the emote clip banks: one VAG header, then many clips addressed by directory and position (SPEC-0009, Emote voice banks; SPEC-0024, Path records). Resource 145 also has header version 0 where the others have 32.

### Stereo stream (` KPV`), Confidence: High

Header fields are little-endian u32 (full layout in SPEC-0009):

| Offset | Value seen |
| --- | --- |
| +0x04 | *S*, the bytes per channel |
| +0x08 | 2048, the interleave block |
| +0x0C | 0xA000 (not needed) |
| +0x10 | sample rate: 22,050 Hz (104) or 44,100 Hz (6) |
| +0x14 | channel count: 2 in all 110 |

+0x20 to +0x7FF are zero and the sample data starts at +0x800; every one of the 110 resources is at least 0x800 + 2 × S bytes long.

### Sound banks and sound blocks, Confidence: High

Both families begin with a small little-endian u32 header followed by a tagged block:

- **Sound bank (v2):** the first u32 is 1. The third u32 is 0x20, which is where the `SBv2` tag sits.
- **Sound block:** the first u32 is 3 and the second is 2. The third u32 is 0x18, which is where the `SBlk` tag sits. Three ascending offsets come before the tag.

In both, the third u32 is the offset of the tagged section, and the whole headers are specified in SPEC-0031 (bank header and sound-block header); the first two words are fixed values on every disc resource of each family (134 of 134 banks, 144 of 144 blocks; High).

The sound system loads and streams these by resource number, and it treats them as banks. Resolved: the formats are in SPEC-0031 (sound banks and sound blocks) and SPEC-0009 (streams and clips) (High).

### Misc. headerless resources, Confidence: High

Seven headerless resources (493, 495, 497, 499, 501, 503, 526) are flat clip banks: a bank header at byte 0, then clip entries linked by next pointers, with no chunk header. They hold 843 entries, 148 of them LZO-compressed. Each compressed entry is one LZO1X block, and each decodes to exactly its stated size. Six headerless resources (492, 494, 496, 498, 500, 502) are skeleton headers with no wrapper (SPEC-0005). Resources 729, 1119, 1165 and 1166 are chunk files, not headerless. Resources 520–525 are hero action tables, and resource 491 holds no model: it is the save icon, read once at start-up (High). Resolved: an older count of 153 compressed entries included five blocks that are not clip entries of these banks; they sit in the unused tail bytes after the end of the chunk chain in resources 729, 1119, 1165 and 1166 (one, one, two and one), left over from the build tools, and no entry points at them (High).

## Behavior

- The game does **not** probe a resource's bytes to decide its type. Each loader asks for a specific resource number (a constant, or one taken from game data) and expects one kind of data there. So the clean side should model resource numbers as typed slots once later specs map them. Byte-based classification is for tooling and validation.
- **Resources that hold textures, meshes or skeletons** (counted by a walk of every resource with nested chunk files followed to depth 6; High): 926 resources. 882 hold texture chunks (type 4), 812 hold mesh chunks (types 8 or 13), and 679 hold skeleton data (chunk types 18 or 22 to 24, or one of the twelve headerless hero resources 492 to 503). Audio, text, save data and the item and monster tables are not among them.
- **Fixed resources and the kind of routine that loads them** (Confidence per line):
  - 492 to 503: loaded in play by the hero set-up. They hold the bone headers and clip banks of the two heroes' three families each. High: the hero set-up reads six resources per hero (a main skeleton header and its clip bank, then a sub-part header and its clip bank, then a face header and its clip bank), the numbers coming from a six-entry-per-hero table in the boot program's data.
  - 526: a clip bank with no bones and no mesh. It is read straight after header 492 by one skeleton loader that takes 492 as the skeleton definition and 526 as the main clip group of that skeleton; the loader runs in the same hero resource set-up that reads the action tables 520 to 525 (Tor's three, then Roberta's three). High.
  - 504 to 511 (first hero) and 512 to 519 (second hero): outfit chains, loaded by the outfit routine as a base number plus an offset taken from the equipped item. High (the outfit loader walks the chain with the character walk; when it is asked to size the hero's buffer it pads the reservation up to the size in bytes (sector count × 2,048) of the largest outfit resource of the two ranges 504 to 511 and 512 to 519, so any later outfit swap fits in place). Resolved: every offset 0 to 7 has an item (119 to 126 for the first hero, 127 to 134 for the second), but item 134 can never be put on, so the second hero's offset 7 shows only through the cloak (SPEC-0021, Outfit items; High).
  - 7 and 9: loaded at boot as part of the item data. Resource 7 holds 33 type-13 mesh containers; resource 9 holds five chunks in this order: a shader list, a type-8 mesh container, a type-34 effect-definition chunk of 837,856 bytes (SPEC-0034), and two textures (the effect sprite sheets). High for 7; High for 9.
  - 491: read once at start-up by the routine that begins creating the memory-card save file, together with the card-file description. It is the save's icon file (see the family table); the game itself never interprets its bytes. High.
  - 529, 530 and 531: read as whole resources by the item-data, monster-table and villager-table loaders (SPEC-0021, SPEC-0024). 520 to 525: read together by the hero action-table loader (six reads, one per table). 533: read by the design-table loader, which also builds the three secondary index tables of SPEC-0001. High.
  - 532: the front-end world pack, loaded by the front end (SPEC-0035). Its own walk takes the type-38 front-end tables and type-4 textures and skips every other type without a report. High.
  - 576: the book records, loaded by index by the book reader (SPEC-0024). High.
  - 534 to 543: pet packages, one per pet kind k at 534 + k, each holding one character's models, skeletons and clips. A package loads only when a pet of that kind is activated: when a saved pet is restored at a load pass, or when a wild petpet that the hero feeds joins the party. An activation requested while the pet slot's read is still running is ignored (High). Resolved: play can create a first pet (a fed wild petpet joins the party; SPEC-0047), so the packages for kinds 0, 1, 3, 6, 7 and 8 load in a normal game and the others never do (High; see Open questions). The pet buffer is sized at boot from the largest of 534 to 543, excluding 536. High for the size rule; Medium for the reason (kind 2 is never activated, so package 536 never needs to fit).
  - 1, 2 and 3: the sky domes. Each holds a shader list, one mesh container with two mesh children, and one texture chunk. The game loads one per world, chosen by the world's slot index (its row in the 193-row world table): dome 2 for slots 151 to 156 and slot 186, dome 3 for slots 157 to 185, dome 1 for every other slot. When the chosen dome equals the one already loaded, nothing is read. Resources 1 and 2 are byte-identical, so dome 2 looks the same as dome 1. High.
  - 544 to 575: held-item display models, one standalone type-13 mesh container each, drawn with the material list of resource 7 (SPEC-0004). Four display slots refresh them (SPEC-0021, "Equipment display indexes and item display models"). High for the rules and for the item kinds, which are the type words of the item table (SPEC-0021).
    - Weapon: index w = item id − 98 for ids up to 110, item id − 103 for ids 111 and above. For 0 ≤ w ≤ 15 the slot loads 544 + w (544 to 551 the eight swords, items 98 to 105; 552 to 559 the eight wands, items 111 to 118).
    - Shield: index s = item id − 106, used for 0 ≤ s ≤ 4; the slot loads 560 + s (items 106 to 110).
    - World item: when an item is spawned in the world and its index n inside its item-id range is 50 to 59, the slot loads 515 + n. The ten potions (items 50 to 59, n = id) give 565 to 574.
    - Resource 575 is the display model of item id 36. It is loaded once, on the hero's first update, whatever the inventory holds.
  - 577 to 677: the front end's full-screen pictures, one texture pack each (SPEC-0003). The front-end pack (resource 532) has an asset-path section of 136-byte records. A record whose field at +0x08 holds −1 is a picture not yet loaded, and its field at +0x0C holds the picture number v (2 to 102). The picture is resource 575 + v. 101 records carry such a v, each value once, so the 101 packs map one to one. 577 to 600 are menu and lead-in screens (options, inventory pages, title, load, save, game over, credits, controls, legal, logo); 601 to 677 are the 77 area-map backgrounds, picture 601 + map id (SPEC-0035; the 77 records with v = 26 + map id are consecutive on disc, asset records 268 to 344, and their stored picture names follow the map ids, for example id 8 the old farm road and id 76 the Altador transition). Resources 590 and 592 are byte-identical. High for the rule.
- **Resources with no known loader.** Only two fixed resources are requested by no load route, so on this disc they are taken as never loaded. The numbers that reach the archive reader are: the fixed numbers listed above, including the bases of the three sub-banks held in resources 144, 145 and 576; the hero tables (492 to 503); the outfit bases 504 and 512 plus 0 to 7; domes 1 to 3; held-item models 544 to 575; pictures 575 + v with v from 2 to 102; pet packages 534 to 543; world packs from the 193-row world table (data address 0x31EFA8, all rows 678 to 1433); and character regions, numbered world pack + 1 + region index. None can give 0 or 528 (High for these routes; sound and stream requests take their own numbers and expect sound data). One unused route would read resource 0: an area-load request with its force flag set loads pack number 0 into the transition or exterior buffer, but every place that makes a load request leaves that flag clear (High).
  - 0: a byte copy of domes 1 and 2. The dome rule never selects it (its smallest result is 1). High, also for "never loaded" (by the routes listed above).
  - 528: a chunk file with the dome layout (a shader list, one mesh container with 13 mesh children, two 256 by 256 textures and two 32 by 32 textures with palettes). Five of its material groups lack the GIF tag (SPEC-0003). No loader names it. High.
  The clean side should load them only on request, like any other resource.
- The character outfit and world loaders check that the first 3 bytes are `IDM`. If they aren't, the outfit loader reports an error (text not recorded) and loads nothing. Then they walk the sibling chain and dispatch on chunk type. The outfit loader reports and skips an unknown chunk type. Character regions use two walks: the region walk (types 18, 22 to 27 and 36) reports and skips an unknown type, and the model walk that it runs on the chain inside each type-18 chunk (types 18, 4, 2, 33, 8 and 34) reports an unknown type and ends there, going straight to its completion checks (High). A character file or model chain must contain a model (18), a core object (inside 8), and a shader list (2). The shader list must come before the textures, and the number of type-4 textures must equal the count the shader list states. Otherwise the loader reports an error.
- **Per-type steps of the chunk-tree walk** (Confidence: High). The other loaders walk the same way with fewer types: the item loader (resources 7 and 9) takes types 2, 4, 8, 12, 13 and 34; the sky-dome loader types 2, 4 and 8; the book loader types 2, 4, 8, 2000 and 2001 and has no three-letter test; each reports and skips any other type. Each chunk is handled when the walk reaches it, in chain order. The first three bytes are checked first (for a world pack, when its read completes; a buffer that fails the test is reported and not walked), then for each sibling:
  - **Type 2 (shader list).** It becomes the current shader list. Its offsets are fixed up. The texture count it states is kept, and it is checked against the number of texture slots filled by the type-4 chunks that follow it (the check described above).
  - **Type 4 (texture).** The texture is fixed up and stored in the next free texture slot of the current shader list, in walk order. The type-2 shader-list payload owns the texture-slot capacity at offset 0x1C and the relocated slot-array pointer at +0x18. Both world-pack and character-region walks log and drop a type-4 texture after capacity while continuing; both walks log a final count mismatch, which alone does not fail loading when required records and capacity checks pass (SPEC-0003 and SPEC-0006).
  - **Type 8 (object container).** Its children are chunk types 12 or 13. The character outfit loader walks the children. For a type-12 child, when no model core is set yet it sets the variant flag to 0; a second type-12 child only logs a message that the file has more than one core object and changes nothing. For any child that is not type 12 (type 13), it sets the variant flag to 1. In both branches the model-core pointer is set to the container payload plus 0x10, that is, the payload of the first child (assuming it has no extra header bytes), not the payload of the child that matched (High; so the last non-type-12 child only changes the flag). Character files on this disc hold only type-13 children, so the flag is always 1 there. A chunk of type 1 beside the container is ignored silently, and a chunk of type 0x21 (33) holds shadow-unit data that is handed to the model-attach step. This loader never reads child role ids. The world loader accepts types 12 and 13 alike, silently skips a child of type 1, and reports and skips any other child type. The chunk type is the u16 at header byte 4; the distinct role id is the u16 at header byte 14 (+0x0E). In the world loader, each ordinary child is relocated and registered under that role id; role-id values 1, 2, 3 and 10 are among the keys seen. Role id 401 takes a special world path. In the character loader, the first child becomes the root and later children with role ids 10–20 fill extra-part slots. Thus 1, 2, 3 and 10 are keys/role ids, not child chunk types; type 12/13 and role id are separate fields on a child. Role values 0, 100, 200 and 400 act as page parts only in the book-page loader of resource 576, and the sky-dome loader uses roles 1, 2, 3 and 10 to pick the dome part a child fills (a dome child with another role fills none). In the world and item loaders a role is a registry key (SPEC-0004, Mesh container).
  - **Other types.** The outfit loader reports the type and skips it; the model walk inside a character region's type-18 chunk reports it and ends the walk (see above). No shipped chain holds an unhandled type there.
  - Order: type 2 must come before types 4 and 29 (SPEC-0006 ordering rule).
  - **Relation to SPEC-0006.** SPEC-0006 ("How the loader handles each chunk") lists the world-pack handlers for types 2, 4 and 8 and the pack's order rules. This section gives the character walk's steps and the shared texture-slot overflow behavior; both walks log the final expected-versus-observed count mismatch. A type-4 chunk that arrives before any shader list is still fixed up and counted, but it is not stored; the character walk also reports it.
  - **Header fields.** The field at +6 is the extra-header length E in the layout table (payload = chunk + 16 + E). The sibling walk also treats it as the payload offset. Both describe the same two bytes; the layout table is authoritative.
- Two chunk types carry a data version. The original checks it, but a mismatch never stops a load: the warning goes to a print routine that does nothing in the retail build, and loading continues.
  - World-pack header (type 31): payload u32 at +0 is expected to be 2 and u32 at +4 to be 1. 191 of 192 type-31 chunks match. Resource 532 has 2 and 0 and loads anyway.
  - Front-end tables (type 38): payload u32 at +0x10 is expected to be 0x00050001 (shown as version 1.05). The only type-38 chunk (in resource 532) matches.
  - The clean side should log a mismatch and continue, the same as the original.
- Header bytes 12–15 are not a version field. They are build-tool fill (low half 0xCDCD) for most types, 1 or 0 for some, and 01 01 00 00 for every texture chunk. The one field of these bytes that loaders use is the u16 at header byte 14: the world-pack walk takes it as the display-tree slot of a type-3 chunk (a value above 4 counts as 0), and a child of a type-8 container, or a type-12 or type-13 chunk in resource 7's top-level chain, uses it as its role id (above). Nothing in these walks reads it as a version, and none reads bytes 12 and 13.
- A chunk with type 32 is a container. Its payload is a nested chunk file. In 86 of the 165 resources that hold one, its children include clip chunks (types 25, 26, 27). The container itself is not compressed.
### Boot pictures in the executable (High)

- The boot program's data holds two compressed blocks, reached through two pointers at data addresses 0x2DA304 and 0x2DA308 (blocks at 0x2E8F70 and 0x2DFB90; compressed sizes 8,544 and 37,847 bytes). Each starts with its decoded size and its compressed size, then one LZO1X block. Each decodes to 917,568 bytes.
- Decoded layout: a 64-byte upload header, then a 512 by 448 picture at 4 bytes per pixel (red, green, blue, alpha; alpha 0x7F throughout), 917,504 bytes. The header holds one upload segment: the video-memory destination (the second display buffer for the first block, the first display buffer for the second), the buffer width 512, the picture size 512 by 448, and a 16-byte source file name.
- Content: the first block is the "Sony Computer Entertainment America Presents" page (white text centred on black, 25 colours; source name sceapresents.tif). The second is the developer page: "Developed By" over the Idol Minds logo on a near-black background (255 colours; source name IdolMinds.tif).
- When they show is in SPEC-0026 (Visible boot order). The clean side may ship equivalent pictures as its own assets; it needs only the two pictures and their timing.

### Whole-resource expansion (High)

- The read queue has an expand-on-completion flag that would expand a finished read with the LZO1X rules. Every place that queues a read passes 0 for it (at every call site), so no load in this build expands a whole resource. Had it run, the expected input layout is the one of the clip blocks and boot pictures: decoded size, compressed size, then the block; a decode that does not return exactly the stated size is reported. This agrees with the disc scan: no resource is a whole-resource compressed block. The clean side needs no whole-resource expansion.

- Byte entropy of every resource is at most about 7.1 bits per byte (measured over all 1358 non-empty resources). That check cannot show that a compressed block is absent. The scan in the Summary is the stronger test, and it covers LZO1X only.

## Edge cases and error handling

- Chunk size 0, or a size that runs past the readable length: stop walking and treat the resource as malformed. The game has no guard and would read out of bounds.
- The chain end relies on zero padding after the last chunk. When the last chunk ends exactly at the sector-rounded end, stop at the buffer end. No resource on disc ends this way; the rule is a guard.
- Treat negative or odd *E* values as malformed. Only multiples of 4 from 0 to 124 occur.

## Test vectors

Synthetic:

- Bytes `49 44 4D 01 | 12 00 00 00 | 20 00 00 00 | 00 00 00 00 | <16 payload bytes> | 49 44 4D 01 | 04 00 08 00 | 30 00 00 00 | 00…` followed by a 16-byte header with type 0 gives:
  - chunk A: type 18, E = 0, size 0x20, payload at 0x10, length 16
  - chunk B at 0x20: type 4, E = 8, size 0x30, payload at 0x38, length 0x18
  - end of chain at 0x50
- A buffer whose first bytes are `49 44 4D 07 …` still passes the `IDM` check (the 4th byte is ignored).
- A buffer that starts with the ASCII tag `VAGp`, with a data size of 4096 at +0x0C and a sample rate of 22,050 Hz at +0x10, is a VAG with 4096 data bytes at 22,050 Hz.
- Shader-list count (synthetic): the type-2 payload states capacity 2 at +0x1C and has a texture-slot array pointer at +0x18. Following type-4 chunks A and B fill slots 0 and 1. A third type-4 chunk C is fixed up, dropped without a slot write, and logged; the observed count advances to 3, so the character walker reports expected 2 versus saw 3 when the chain ends. The character asset loader still returns success if its other required records and capacity checks pass.

Executable (High):

- Boot block 1: compressed 8,544 bytes, decoded 917,568 = 64 + 512 x 448 x 4. Its picture's most common pixel is black (0, 0, 0, alpha 0x7F), 224,624 of 229,376 pixels; it has 25 distinct pixel values.
- Boot block 2: compressed 37,847 bytes, decoded 917,568. Its most common pixel is (12, 12, 12, alpha 0x7F), 201,312 pixels; it has 255 distinct pixel values.
- Both headers start with the segment count 1; the destination of block 1 lies 917,504 bytes (one 512 by 448 by 4 picture) above that of block 2.

Disc scan (test facts for the compressed-block check, LZO1X only; High):

- Compressed clip blocks found: 51,048 in total. Resolved: 51,043 of them are the compressed entries that clip entries point at: 47,048 in top-level clip chunks, 3,847 in clip chunks nested in type-32 containers, and 148 in the seven headerless banks (SPEC-0005). The other 5 lie in unused tail bytes after a chunk chain ends (resources 729, 1119, 1165 and 1166) and are not used by any entry. The counts 1,786 and 289 are clip chunks, not entries; each chunk holds many entries (High).
- Scan of every 4-byte-aligned position in every non-empty resource (1,902,385,152 bytes), accepting a position only if the decoder gives exactly the decoded size and consumes exactly the compressed size: 51,048 hits. Limits: decoded size at least 64 bytes and compressed size at most decoded size.

### Test vectors: a real chunk chain (disc)

- Resource 504 (a hero outfit; the file is 329,728 bytes = 161 sectors) holds this chain. Each row is chunk type, extra-header length E, size, start offset, payload start, payload length:
  - type 2 (shader list), E 0, size 9,412 at 0; payload at 16, length 9,396.
  - type 4 (texture), E 44, size 33,788 at 9,412; payload at 9,472, length 33,728.
  - type 18 (flat bone table), E 0, size 5,152 at 43,200; payload at 43,216, length 5,136.
  - type 8 (mesh container), E 0, size 267,552 at 48,352; payload at 48,368, length 267,536.
  - type 33, E 0, size 13,616 at 315,904; payload at 315,920, length 13,600.
  - A 16-byte header of type 0 follows at 329,520, which ends the chain. From 329,520 to the end of the last sector there are 208 bytes (192 after that header).
- The chunk start offsets follow from the sizes alone: 0 + 9,412 = 9,412; + 33,788 = 43,200; + 5,152 = 48,352; + 267,552 = 315,904; + 13,616 = 329,520.
- The fourth tag byte is 1 in four of these chunks and 4 in the texture chunk, and the u16 at header byte 14 is 0 in all five; the walk uses neither.

## Open questions

- Resolved: the chunk types once listed as unidentified are identified in the chunk-type table, each with its owning spec. Resource 491's contents stay undecoded (it has a loader: card-file creation at start-up).
- The resource number → typed slot mapping (which loader asks for which number) for resources outside the fixed set, the world packs and the character regions. Answered for those: Behavior ("Fixed resources and the kind of routine that loads them" and "Resources with no known loader"), SPEC-0006 and SPEC-0004.
- Answered: the odd VAGs 144 and 145 are the emote clip banks; see SPEC-0009, Emote voice banks.
- Resolved: **Stereo-stream (` KPV`) data start and size relation.** The stream header and interleave layout are in SPEC-0009, “Stereo stream”; playable block boundaries and the observed audible tail beyond the nominal per-channel size are further bounded in SPEC-0031, “KPV silence.” The samples begin at byte 0x800. The header's size is bytes per channel; do not infer a resource length from `2 × S` because some streams contain additional audible blocks and all resources are sector-padded.
- Resolved: **Sound-bank (`SBv2`) format.** The complete bank header, section pointers, directory, voice records, sample extents and embedded music container are specified in SPEC-0031, sections 1–6 and 8. This identification section retains the short tag signature for classification.
- Resolved: resource 491 is read at start-up by the memory-card save-file creation (family table and Behavior); its contents stay undecoded and the rewrite does not need it. Earlier statements that no loader reads it were wrong (High that it is read).
- Resolved: resources 529–531 are headerless structured data, not IDM chunks: resource 529 is the item/drop configuration blob (SPEC-0021, “Item config table”); resource 530 is the species/monster table and resource 531 is its villager/companion table (SPEC-0024, “Species and villager tables”; row use is further specified in SPEC-0029 and SPEC-0038). Answered: 520–525 and 491 are identified in the format table; 729, 1119, 1165 and 1166 are chunk files, not headerless.
- Resolved for the pet packages: play can create a first pet. A wild petpet that the hero feeds joins the party, and a saved pet is restored at the next scene (SPEC-0047, Acquisition). So the packages of kinds 0, 1, 3, 6, 7 and 8 (resources 534, 535, 537, 540, 541 and 542) load in a normal game; resources 536, 538, 539 and 543 have no kind that activation can request and never load (High). Whether 528 was meant as a fourth dome or as front-end scenery is not encoded anywhere (no loader, no reference). Answered: 1 to 3, 544 to 575 and 577 to 677 have loaders (Behavior); 0 and 528 have none.
- Resolved: **Boot-time data.** The executable's two compressed blocks are the publisher page and the developer page, each a 64-byte upload header and a 512 by 448 picture uploaded to video memory at start-up (Boot pictures in the executable; High).
- Resolved: **Whole-resource expansion step.** No place sets the load job's expand flag; every queued read passes 0 for it, so the step never runs (Whole-resource expansion; High).
- Resolved: **Other whole-resource compressors.** None is needed. Every loader reads a resource as stored; the only expansion step in the load path is never enabled (Whole-resource expansion, above), and the only compressed data are the LZO1X clip blocks and the two boot pictures. Identified ADPCM families are audio encodings, not whole-resource wrappers (High).
- Resolved: **Nesting depth.** Across all 1,434 resource slots, 165 type-32 containers were found, all at resource top level. Their nested IDM chunk streams contain 925 direct child chunks and reach at most three child-stream levels below the container (848 chunks at level 2 and 284 at level 3); no fourth or deeper child-stream level occurs. All 529 nested streams end at a type-zero chunk terminator. [High for valid nested IDM streams in this disc build.]
- Resolved: **Shader-list texture count owner and extra-texture handling.** The type-2 payload owns the expected type-4 count at +0x1C and the relocated texture-slot array pointer at +0x18. The character walk fixes up every type-4 chunk, stores it while the observed count is below the capacity, and otherwise logs and drops the chunk while continuing the walk. At the end it logs an expected-versus-observed count mismatch; the world walk does the same. That mismatch alone does not fail the character asset loader: it returns success when its required records and capacity checks pass. The same count/capacity fields and slot behavior apply to the world-pack walk (SPEC-0003, Load-time handling of shader lists and texture chunks; static loader behavior, High).
- **Resolved: type-8 child terminology and role-id path.** Child chunk types 12/13 are read from header byte 4, while role IDs are read separately from header bytes 14–15 (+0x0E). World registration uses the role ID as its key; character extra-part slots use role IDs 10–20 after the first child is selected as root. The book-page values 0/100/200/400 and the sky-dome part numbers 1, 2, 3 and 10 are also role IDs (Per-type steps; SPEC-0004, Mesh container). In the world and item loaders role IDs are registry keys (SPEC-0004, Open questions).
- Resolved: **Type-2 second texture-register fix-up.** The character type-2 loader runs the same conditional second format-0x1B register pass as the world-pack handler, after the primary shader-list fix-up when the group-array pointer at +0x10 is nonzero. The pass adds the texture manager's current allocation position to the texture base and adds zero to the palette base. This condition is the group-array pointer, not the +0x18 texture-slot-array pointer (SPEC-0003, Load-time handling of shader lists and texture chunks; High).


