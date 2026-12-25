# SPEC-0003: Texture chunks, palettes, and material texture state

- Answers: D1049; D1038; D575, R-0003, R-0008, R-0109 (1148 registration-desk material path); R-0138 (second pass and environment map on characters: only enemy attachment parts; the program-6 shine); proactive (verify pass: run-time upload builder destination and callers); proactive (open close-out); proactive (open question sweep, rendering); proactive (draw program read); R-0283; G-016; D958 (cell wrap of flipbook UVs); G-017 (two-pass held item models); correction pass 2026-11-28 (disc counts and variant-2 users); D142; D187; R-0316; D597 (R-0322); D697; D986; D994
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: per section. Texture chunk layout and decoding: High. Material (shader list) texture fields and the texture-chunk selector: High for layout and lookup, Medium for the meaning of filter and blend settings in a modern renderer. Material record (passes, vertex programs, attribute masks, UV modes): High for layout, counts and what each vertex program does. Billboard program 3: High, including the corner UV orientation. UV modes: High for the arithmetic; environment-map space High for level geometry and for the inputs of placed objects, Medium for the visible effect on placed objects. Load-time handling of shader lists and texture chunks: High, including the two shader-list fix-ups. Sub-texture frame addressing: High for the cell arithmetic, the output and the frame source of both variants. Texture residency: High for the rules and the queueing. Run-time upload packet builder: High. Transfer-word helper: High (it builds the draw tag of the billboard sprite packets). Material slot check: High. All are labelled in their sections.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (guesses) Flipbook region repeat: the chosen cell tiles across the mesh because the stored UVs are not limited to one cell (wrap formula, disc UV ranges, a vector; the variant-2 users need the same wrap inside cell 0). Corrected the claim that hero weapon, shield and Mote models are single-pass: most held item models have a second, environment-mapped pass.
- (correction pass) Mode 2 scroll: says what N counts. Texture animation: on characters the step runs only over the entity walk, so a bound character with a higher id is not stepped.
- (correction pass) Flipbooks during a freeze (game-state code 9): the two frame-parity copies of the material keep the cells of their own last pass, so the last two cells alternate; the older text said that one cell holds
- (correction pass) Shader list header: the texture-slot array offset is 0 in the six nested lists that use no texture; added after a check of every list on the disc
- (correction pass) Characters and the second pass (R-0138): the two-pass weapon part in resource 1260 and pack 989 belongs to the Black Knight, not to the Undead Draik, which has none; the parts and program-6 groups of the character sets embedded in world packs are listed.
- (correction pass) Unknown chunk types are reported and skipped (the model walk inside a region ends there). Seven nested shader lists carry one texture chunk more than their count; two nested groups of resource 1277 also have an unmatched second-context palette.
- (correction pass) Two-pass attachment parts: only the Thief and Drub sets of the bandit family have one; of the skeletons only the Skeleton Fighter (not Archer or Wizard); Death Knight and Spirit Sword groups and resources restated; 7 parts have no plain group and 8 have two.
- (correction pass) Unmatched-texture edge case: the three resource-528 groups have no TEX0 in state block 0 at all; their block 1 is normal and matches.
- (correction pass) Transfer-word helper resolved: it builds the draw tag of the billboard sprite packets (PRIM 0x25C as used); the open question is closed.
- (correction pass) Vertex animator 3 renamed from a water animator to the glow pulse of Tor's weapon and shield Mote glows; it is not a water effect.
- (correction pass) Disc counts corrected: texture chunks and shader lists also sit nested in model sets, including 182 lists in character records embedded in world packs; the variant-2 flipbook parts are the Undead Draik's (pack 1096 and exhibit resource 1260), not a Black Knight region; upload packet B is not A + 0x100 in resources 528 and 532; nested segments can be 64 wide; state block copies match in 15,587 groups; mip level bias K reaches -8; texture function and alpha test counts corrected; second register set blend counts added; resource 528 record headers differ.
- (correction pass) Billboard program 3: the two rotation lanes were named the wrong way round; lane a (centre vector) is the sine and lane b (extent vector) the cosine of the sprite angle, and the roles of the three extents at angle zero are stated.
- (correction pass) Billboard binding: the index comes from the mesh leaf of a node tree (not a draw context); the other two loaders skip negative indices. UV modes section now names the variant-2 flipbook users as the Undead Draik groups.
- (correction pass) Alpha-test-off materials are drawn with blending off, so their texels are written opaque.
- (correction pass) Effect model particles: the arc's groups 95 and 96 (beam tube and fins) and the sprite groups 94 and 76, with sizes and formats; stored scroll value 0.125 per pass.
- (correction pass) In the effect model particle paragraph, the texture scroll of the arc's tube and sheets is now stated: on the sheets v runs along the beam so the bolt streams along it; on the tube v runs round the ring (u does not scroll) so the veins turn about the axis by 32.5 degrees per pass.
- (correction pass) Run-time upload builder: one texture-cache flush closes the whole packet (not one per segment); the position words are stated; surplus row chunks repeat the last row count instead of being empty and some heights lose their last rows; the startup pictures go straight into the two display buffers; the table word at 0x04 is a flag.
- (correction pass) Texture residency: gave the actual block layout (display buffers 0 and 0xE00, depth 0x1C00, areas at 0x2A00 and 0x2E00) and stated that every main-loop pass forgets the resident chunk and restarts at area 0, with the first upload sent before the drawing list and later ones in order during it.
- (correction pass) Billboard corner texture orientation raised to Medium-High (upright at angle 0); picture buffer and dome buffer sizes raised to High; registration detail of the shader-list loader raised to High.
- (correction pass) ALPHA: added the seven numbered blend presets of a routine that is never called; the material records alone decide the blend.
- (correction pass) Selecting a material group for a draw, step 6: added: binding a shader list forgets the last selected group, so the first selection always sends its group; the texture chunk in video memory is still remembered.
- (correction pass) Render frame counter advances on every main-loop pass without a condition, and the corner texture orientation of the billboard program: both High. First-pass scroll offset default 0 stated.
- (correction pass) Front-end pictures: the menu driver uploads the picture and the front-end chunk on every frame it draws. Later texture changes: wait, interrupt and next upload stated.
- (correction pass) Labels raised to High: eye point of attachment parts, the environment-map animator's normal write-back, run-time upload builder.
- (R-0283) New section and disc test vectors for the wall-foot grass of pack 934: the blend and alpha states, the geometry (the flat strip shares the fringe's foot and runs away from the wall), its vertex shading, and the draw order (R-0283).
- (R6) ALPHA 0x58 entry now says the destination alpha is the alpha already stored in the frame at that pixel, with a pointer to the frame alpha plane section.
- (U9) Confidence header: the draw-tag helper is High (it builds the draw tag of the billboard sprite packets); the users of program-3 billboard nodes are Medium-High (particle sprite batches, far foliage sprites, the program-3 draw), no longer Low.
- Corrections from the 2026-11-14 verification pass that had not reached that copy (each statement was re-checked against the game then). Sections: Runtime upload packet builder (per upload segment); UV modes.

## Summary

Textures live in chunk type 4 inside IDM chunk files (SPEC-0002). A texture chunk carries one block of pixel data together with a table of sub-textures. The game never decodes pixels on the CPU. It copies the block, unchanged, into the PS2 Graphics Synthesizer's local memory as 32-bit pixels, then samples the same memory as 8-bit or 4-bit indexed textures with 32-bit palettes. The GS memory layout itself does the "unswizzling". So the clean side decodes by emulating GS local-memory addressing (public PS2 hardware documentation: the GS User's Manual's PSMCT32, PSMT8 and PSMT4 page, block and column arrangements). Models do not refer to sub-textures by index. Their materials (the shader list, chunk type 2) carry ready-made GS texture register values, and those name a texture, its palette and its mip levels by GS memory address. Each material also carries a small record for the vector unit: one or two render passes, a vertex program and attribute mask per pass, and a UV mode per pass (none, environment map, scroll, or flipbook cell). With this spec the clean side can turn any texture chunk into RGBA images and resolve a material's texture, palette, mip chain, wrap, filter, blend and alpha-test settings, its passes and its UV animation.

## Where it lives on the disc

- Any IDM chunk file (SPEC-0002) can hold type-4 chunks. 686 top-level type-4 chunks exist: 585 inside ordinary chunk files and 101 as the single chunk of the texture packs (resources 577–677, the front-end pictures; see "Texture contents of fixed resources"). A further 1,528 type-4 chunks are nested inside model sets: 1,292 in the model-set wrappers of character resources and 236 in the wrappers of the character records embedded in world packs (SPEC-0004). Counts in this spec that do not say otherwise cover the 686 top-level chunks.
- Shader lists (type 2) appear 1,372 times: 215 as top-level chunks and 1,157 inside model-set wrappers (SPEC-0004). Each is followed in the same chain by the texture chunks it uses. Counts below marked "top-level" cover only the 215 top-level lists (15,592 groups); the 1,157 nested lists hold 17,217 more groups (32,809 in all, counted per list occurrence). A further 182 lists with 2,112 groups sit one level deeper, in the model-set wrappers of the character records embedded in world packs (type-32 chunks; for example the boss sets of packs 989 and 1096). The counts of this spec leave those out unless they say otherwise; they use the same layouts.

## Layout

All fields are little-endian. "Payload" means chunk start + 16 + E, where E is the chunk's extra-header length (SPEC-0002).

### Texture chunk header bytes

- Chunk header bytes 12–15 are 01 01 00 00 in all 686 texture chunks. Nothing reads them; ignore them.
- The extra-header area (E bytes) is all zero except in the texture packs (577–677), where E = 112 and the bytes hold leftover build-tool values. Nothing reads them; skip them. E is not 0 in most texture chunks: it pads the payload to a 16-byte boundary of the file, so it runs from 8 to 124 in the chunks of model sets and outfits (for example 12, 28 and 108). Always locate the payload as chunk start + 16 + E; a reader that assumes the payload starts right after the 16-byte header sees a wrong texture table and finds no texture.

### Texture payload header (16 bytes)

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| 0 | 4 | u32 | Offset of the texture table, from payload start |
| 4 | 4 | u32 | Offset of the pixel block, from payload start |
| 8 | 4 | u32 | Offset of upload packet A, from payload start |
| 12 | 4 | u32 | Offset of upload packet B: A + 0x100 in every chunk but two, the top-level chunks of resource 532 (B = A + 0x180) and of the unused resource 528 (this word holds 11, less than A) |

The two upload packets are identical prebuilt GS transfer commands. At load the original points packet A at upload area 0 and packet B at upload area 1 (see "When textures are resident"). The clean side needs only two values from packet A, and both can also be derived from the texture table: see "Upload".

### Texture table

| Offset | Size | Type | Meaning | Seen on disc |
| --- | --- | --- | --- | --- |
| 0x00 | 4 | u32 | Upload segment count *n* | 1 in all 686 |
| 0x04 | 4 | u32 | Flag read by the packet builder: nonzero means the segment records are followed by a separate sub-entry table, so one more 48-byte record (plus the count at 0x0C) lies before the pixel data | 1 in all 686 (0 only in the two startup-picture records inside the boot program, see "Runtime upload packet builder") |
| 0x08 | 4 | u32 | Sub-texture entry count *m* | 2 … 291 |
| 0x0C | 4 | u32 | Added to the sub-texture entry count by the packet builder when it works out where the pixel data starts (pixel data starts 0x10 + 0x30 × (m + this word + (1 if the word at 0x04 is nonzero)) bytes after the table start); 0 in all 686 tables | 0 in all 686 |
| 0x10 | 0x30 × *n* | | Upload segments, 48 bytes each | |
| 0x40 | 0x30 × *m* | | Sub-texture entries, 48 bytes each | |

Note that the sub-texture entries start at table + 0x40 regardless of *n*. This is consistent only because *n* = 1 everywhere on this disc. If *n* > 1 is ever met, treat the chunk as unsupported.

### Upload segment (48 bytes)

| Offset | Size | Meaning |
| --- | --- | --- |
| 0 | 4 | Bits 0–13: destination base block address (the segment TBP). Bits 16–21: buffer width in units of 64 pixels (= segment width / 64). Bits 14–15 and 22–31 are 0. The upload packet's BITBLTBUF carries the same width in its DBW field. |
| 4 | 4 | Bits 0–11: width in pixels. Bits 12–23: height in pixels. Bits 24–31: GS pixel format (PSM) of the upload. |
| 8 | 40 | Unused (0) |

On this disc every segment is PSM 0 (PSMCT32, 4 bytes per pixel). Top-level segments are 128 or 256 pixels wide and 64 to 512 high; the nested chunks of model sets are 64 or 128 wide and 64 to 128 high. The pixel block is width × height × 4 bytes, row-major, starting at the pixel-block offset. It always fits inside the chunk.

The segment TBP is 0 in 584 chunks (every chunk that follows a shader list) and 0x2A00 in the 102 front-end chunks (resource 532 and the texture packs 577 to 677). In those 102 chunks every sub-entry TBP and every palette address is absolute (0x2A00 to 0x31F5), and so are the sprite or material register values that refer to them.

### Sub-texture entry (48 bytes)

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| 0x00 | 2 | u16 | Bits 0–13: base block address (TBP) in GS memory, in the same address space as the segment TBP (relative to the chunk's upload base where the segment TBP is 0; absolute in the front-end chunks) |
| 0x02 | 2 | u16 | Buffer width (TBW) in units of 64 pixels |
| 0x04 | 2 | u16 | Bits 0–11: real width in pixels. Bits 12–15: real height modulo 16. |
| 0x06 | 1 | u8 | Real height divided by 16, rounded down. Real height = 16 × this + (bits 12–15 of the previous field). |
| 0x07 | 1 | u8 | GS pixel format: 0x13 = PSMT8 (8-bit indexed), 0x14 = PSMT4 (4-bit indexed), 0x00 = PSMCT32 (a palette) |
| 0x08 | 8 | u64 | A GS TEX0 register value for this sub-texture: TBP, TBW and PSM equal the fields above. TW and TH (log2 of the sampling size) are the real width and height rounded up to a power of two. TCC = 1. TFX, CBP, CPSM, CSM, CSA and CLD are all 0. |
| 0x10 | 32 | — | Unused (0) |

This holds for all 22,606 top-level entries and the 13,275 nested ones.

Entry kinds:

- **Indexed textures**: PSMT8 or PSMT4.
- **Palettes**: PSMCT32 entries. They are always 16 × 16 (256 colors, for PSMT8 textures) or 8 × 2 (16 colors, for PSMT4 textures).
- **Mip levels** are ordinary entries too: each smaller level is its own entry with its own TBP.

Ordering: every table lists all texture entries first and all palette entries last (686 of 686 tables). The table itself does not say which palette goes with which texture. The material does (see below). One palette is often shared by several textures.

## Behavior

### Upload (how to build GS memory for one texture chunk)

1. Take a 4 MiB GS local-memory image, all zero. Use one image per texture chunk: sub-texture addresses are relative to the chunk's own upload base, and different chunks overlap in address.
2. Write the pixel block into it as a PSMCT32 image transfer: destination base block = the segment TBP, destination buffer width = segment width / 64, rectangle = segment width × height. Pixel (x, y) of the block is the 4 bytes at block offset (y × width + x) × 4, and it goes to the PSMCT32 address of (x, y). Equivalently, write at base 0 and subtract the segment TBP from every sub-entry address and every material or sprite register address before decoding. With base 0 and no subtraction, the 102 front-end chunks (segment TBP 0x2A00) decode from the wrong place. Upload packet A states the same destination width: its BITBLTBUF holds a DBW equal to width / 64, and its DBP is 0 on disc in the 584 ordinary chunks and 0x2A00 in the 102 front-end chunks.
3. Sub-textures and palettes are now read from that memory using their own TBP, TBW and PSM.

### Sub-texture frame addressing (cells of a grid)

Confidence: High for the cell arithmetic, the output and the frame sources. Both variants below use the same record shape and write the same output.

A texture can be cut into a grid of equal cells, for example the frames of one animation sheet. The hardware then shows one cell at a time (a flipbook). Each grid record is 16 bytes, read as four 32-bit floats, each converted to an integer by truncation toward zero:

| Offset | Size | Meaning | Notes |
| --- | --- | --- | --- |
| 0 | 4 | Frame count | Float. A count of zero or less changes nothing. |
| 4 | 4 | Grid rows | Float |
| 8 | 4 | Grid columns | Float |
| 12 | 4 | Frame divisor (variant 1) or table key (variant 2) | Float |

Disc examples: (16.0, 4.0, 4.0, 2.0) and (32.0, 4.0, 8.0, 1.0).

**Where the record and the output live.** The grid record for pass *p* (*p* = 0 or 1, see "Material record") is at group offset 0x00 + 0x10 *p*. The texture's own size is taken from the group's TEX0 for pass *p* (the first register set of the state block for pass 0, the second set for pass 1): bits 26–29 give log2 of the width (TW) and bits 30–33 give log2 of the height (TH). So texture width = 2^TW and texture height = 2^TH.

- Cell width = floor(texture width / columns). Cell height = floor(texture height / rows).
- A cell index *i* (from 0) gives column = *i* mod columns and row = floor(*i* / columns). Cell x = column × cell width; cell y = row × cell height.

**Which variant runs.** Group byte 0x2B (pass 0) and 0x2C (pass 1) hold the texture animator kind: 0 = none, 1 = variant 1, 2 = variant 2; any other value = none.

Output: a 64-bit GS CLAMP register value is written into the pass's UV-mode data of the material record for the current frame parity (group offset 0x60 + 0x10 *p* for parity 0, 0xB0 + 0x10 *p* for parity 1; see "Material record"):

| Bits | Field | Value |
| --- | --- | --- |
| 0–3 | WMS = 3, WMT = 3 | 0xF: region-repeat mode on both axes |
| 4–13 | MINU = cell width − 1 | U mask |
| 14–23 | MAXU = cell x | U fixed part |
| 24–33 | MINV = cell height − 1 | V mask |
| 34–43 | MAXV = cell y | V fixed part |
| 44–63 | Kept | Bits of the previous word, unchanged |

Each 10-bit value is taken modulo 1024. The following 64-bit word is set to the GS register number of the pass's CLAMP: 9 (CLAMP of the first register set) for pass 0, 8 (CLAMP of the second set) for pass 1. Region repeat samples texel ((u_t AND (cell width − 1)) OR cell x, (v_t AND (cell height − 1)) OR cell y), where u_t and v_t are the integer texel coordinates. So the chosen cell repeats (tiles) across the mesh: the stored UVs are not limited to one cell, and every texel coordinate, filtered neighbours included, is wrapped inside the current cell. For power-of-two cells this equals u' = cell x / texture width + frac(u × columns) / columns, and the same for v with the rows (frac(a) = a − floor(a)). Adding the cell offset to the stored UVs is not equivalent, because no disc user keeps its UVs inside the first cell (High, from the disc). U and V ranges in cell widths and heights: resource 1248’s 6 leaves u 2.5 to 5.9 and v 0.5 to 3.5; the resource 9 leaf u −12 to 14.2 and v 3.0 to 4.0; the variant-2 leaves of resource 1260 u −11.6 to 8.6 and v −6.4 to 6.3. The word reaches the GS through UV mode 3 (see "UV modes").

**When it runs.** Once per main-loop pass, during the game update and before the draw, over every loaded shader list (both world slots, the sky dome's list, the characters' lists and two other global lists; the characters are taken through the entity walk of SPEC-0038 (Behavior 47, item 8) and the pet and extra-character blocks, so a region character whose entity id is at or above the walk's limit is not stepped), for each group and each pass whose kind byte is nonzero, and only while the game-state code of SPEC-0026 (run-time word 0x35C9DC, recomputed each pass) is 0 to 8 (High). The draw therefore uses this pass's cell.
- Under code 9 (pause and the other freezing screens, and the streaming-load freeze) the animator does not run, so nothing advances. But each of the two frame-parity copies of the material record keeps the cell written in its own last pass, and the draw goes on using the copies in turn. With the last two animated passes at counters N − 1 and N, a variant-1 flipbook therefore shows cell(N − 1), cell(N), cell(N − 1) ... in turn, one per pass, for as long as the freeze lasts (High; original quirk). The picture stands still only when the two cells are equal: with divisor 2 that is when N is odd, and with divisor 1 it never is. A rewrite may hold cell(N) instead.
- The render frame counter is still incremented on every main-loop pass (High: it is raised at the end of the loop body without any condition). So UV scroll (mode 2), which reads the counter in the vector unit, keeps moving during a pause, and on resume a variant-1 flipbook jumps to cell floor(N / D) mod L.

**Variant 1 (frame passed in, with a divisor).**
1. If the count is zero or less, stop.
2. Divisor D = the record's fourth float, raised to at least 1.
3. Limit L = the smaller of the count and columns × rows.
4. Cell index = floor(N / D) mod L, where N is the render frame counter: an unsigned 16-bit counter (run-time word 0x3A4BB0, zero at boot) that increases by 1 at the end of every main-loop pass and wraps at 65536. At 60 passes per second a divisor D shows 60 / D cells per second.
5. Compute the column, row, cell x and cell y as above, and write the output.

**Variant 2 (frame index from a run-time table).**
1. If the count is zero or less, stop.
2. Store L − 1 (L as in variant 1) in the limit table under the key K (the record's fourth float).
3. Read the frame index from the frame table under K.
4. Column = index mod columns, row = floor(index / columns). There is no divisor and no modulo by the count.
5. Write the output as above.

The two tables are run-time integer arrays of the boot program, 4 bytes per key: the frame table at 0x36D020 and the limit table at 0x36D038. The frame table has room for 6 keys (0 to 5), so a key of 6 or more reads into the limit table: the frame read under key K ≥ 6 is the limit stored under key K − 6 (original quirk). Both tables are zero at boot. The only writers of the frame table are a routine that nothing calls (it would set a five-band damage stage of a character from its hit points, bands at 0.8, 0.6, 0.4, 0.2 and 0.0 of the maximum) and the Draik Skeleton's set-up, which sets keys 0 to 4 to 0. So in the original every variant-2 user always shows cell 0. Clean side: show cell 0, with the stored UVs still wrapped inside that cell (u' = frac(u × 8) / 8, v' = frac(v) for these 8 by 1 grids); sampling with the stored UVs unchanged would show the other cells. The intended design was probably that keys 0 to 4 follow the five hit-point bands (0.8, 0.6, 0.4, 0.2 and 0.0 of the maximum).

**Disc users of variant 2 (High for the groups).** 5 groups of the Undead Draik's body model set select variant 2 for pass 0. The set occurs twice: in the character record embedded in world pack 1096 (the Undead Draik arena, the copy met in play; SPEC-0029, Draik Skeleton) and in resource 1260 (an exhibit region of the unused developer world, SPEC-0066). Their keys are 0, 1, 3, 2 and 4 (groups 0, 1, 2, 3 and 5). Each grid record is 8 cells in 1 row by 8 columns, and the groups use vertex program 2 and UV mode 3. No top-level group selects variant 2.

**Disc users of variant 1 (High).** 2 groups, both pass 0 with UV mode 3:
- Resource 9 (item data) group 102: count 16, 4 × 4 grid, divisor 2, texture 128 × 128, so 32 × 32 cells; 30 cells per second, a 16-cell loop of 32 passes.
- Resource 1248 (a world pack) group 1: count 32, 4 rows × 8 columns, divisor 1, texture 256 × 128, so 32 × 32 cells; one cell per pass, a 32-pass loop.
The wrap of the 16-bit counter is seamless for both (65536 is a multiple of 32).

Test vectors (synthetic):
- Variant 1: count 6, rows 2, columns 4, divisor 1, texture 128 × 64 (TW 7, TH 6), N = 5. Limit = min(6, 8) = 6; index = 5; column 1, row 1; cell 32 × 32; cell x 32, cell y 32. Output word: 0x0000_0080_1F08_01FF (fields: width − 1 = 31 at bit 4, x = 32 at bit 14, height − 1 = 31 at bit 24, y = 32 at bit 34, low nibble F).
- Variant 1, divisor: same record, divisor 2, N = 7: index = floor(7 / 2) = 3; column 3, row 0; cell x 96, cell y 0.
- Wrap inside the cell: texture 256 × 128, grid 4 rows × 8 columns, N = 60, divisor 1: cell x 128, cell y 96. A vertex UV (0.4, 0.8) is texel (102.4, 102.4) and samples texel (6.4 + 128, 6.4 + 96) = (134.4, 102.4), that is UV (0.525, 0.8).
- Variant 1, clamp: count 20, 4 columns by 2 rows on a 128 × 64 texture, divisor 1, N = 9: limit = 8; index = 9 mod 8 = 1; column 1, row 0; cell x 32, cell y 0.
- Variant 2: key 2, count 6, 2 × 4 grid: the limit table gets 5 under key 2; frame table key 2 = 0, so cell 0. Key 7, with limit 3 stored earlier under key 1: the frame read is 3, so column 3, row 0.
- Region repeat: cell width 32, cell x 64. Texel u_t = 70: (70 AND 31) OR 64 = 6 OR 64 = 70. u_t = 100: (100 AND 31) OR 64 = 4 OR 64 = 68.

Test vectors (disc records, High):
- Resource 9 group 102. N = 0 and 1: cell 0, output 0x0000_0000_1F00_01FF. N = 2: cell 1 (x 32, y 0), 0x0000_0000_1F08_01FF. N = 8: cell 4 (x 0, y 32), 0x0000_0080_1F00_01FF. N = 31: cell 15 (x 96, y 96), 0x0000_0180_1F18_01FF. N = 32: cell 0. Register word: 9.
- Resource 1248 group 1. N = 7: cell 7 (x 224, y 0), 0x0000_0000_1F38_01FF. N = 31: cell 31 (x 224, y 96), 0x0000_0180_1F38_01FF. N = 33: cell 1.

### Runtime upload packet builder (per upload segment)

Confidence: High for the destination, the one calling routine (two calls), the order of the parts and the 32-bit chunking (checked on the two startup images, the only inputs); High from the code alone for the sizes of the 4-bit and 8-bit formats (no input on disc uses them).

The prebuilt packets in each texture chunk are one fixed transfer. A separate builder creates the same kinds of transfer packets from upload-segment records. Its only identified caller runs during graphics startup, before the main frame loop: it expands two images embedded in the boot executable and submits each transfer. For that caller the destination base is the segment record DBP field, used directly without adding either ordinary texture upload-area base. The two embedded records each describe one 512 x 448 PSMCT32 image; their DBPs are 0xE00 for the first one sent and 0 for the second, which are the starting blocks of the two display buffers (see "When textures are resident"), so each startup picture is written straight into a display buffer. This startup path is not an in-game texture residency path (High for the inputs, destinations and call order).

The two embedded records differ from disc texture tables in one word: the word at 0x04 is 0 and the count at 0x08 is 1, so the one record at 0x10 is the upload segment itself and the pixels start at 0x40.

For each upload segment, the builder emits one or more row chunks (see Chunking). Each row chunk holds these parts in this order:

1. Destination buffer: base block address and buffer width, both read from the first word of the segment record (bits 0–13 and 16–21), and the segment's pixel format.
2. Transfer position: source x and y 0, destination x 0, destination y = the chunk's first row (11 bits), pixel order 0 (left to right, top to bottom).
3. Transfer size: the segment width, and the chunk's row count.
4. Transfer direction: from the host into local memory.
5. Image data tag, followed by the pixel data for the chunk.

After the last segment one closing packet flushes the texture cache; there is no flush per segment or per chunk (High). The prebuilt packets use the same kinds of parts, wrapped in the DMA transfer records (Upload, above).

- **Chunking (High).** The unit is the 16-byte quadword of the image data. Let Q be the segment's size in quadwords and q its row size in quadwords (W / 16 for 8-bit indexed, W / 32 for 4-bit indexed, W / 4 otherwise; a row size of 0 counts as 1). The builder emits floor(Q / 0x7FFF) + 1 chunks. Each chunk is whole rows. A row counter starts at the segment height; while it is greater than floor(0x7FFF / q) a chunk takes floor(0x7FFF / q) rows and the counter drops by that many, otherwise the chunk takes the counter's value and the counter is left unchanged. The transfer height is the chunk's row count, its image data tag counts q × rows quadwords, and the next chunk starts that many rows lower. The load-time handling of the prebuilt packets counts chunks with the same Q (one pair of area 0 and area 1 records per chunk), and it sizes each segment with the same per-format byte counts as below, so both agree on how far the pixel pointer advances (High). The chunk count does not follow from the row split: if the formula gives more chunks than the rows need, each surplus chunk repeats the last row count further down and reads past the segment's pixels; if it gives fewer (for example 511 rows with q = 128: 2 chunks of 255 rows, 1 row unsent), the last rows are never sent (High; neither happens for any input on disc). Test vectors: each of the two startup images (512 × 448 32-bit, the only inputs on disc): q = 128, Q = 57344, 2 chunks of 255 and 193 rows, destination block address 0xE00 for the first image and 0 for the second, buffer width 8 (512 / 64); 256 × 256 32-bit: q = 64, Q = 16384, 1 chunk of 256 rows; 512 × 512 32-bit: q = 128, Q = 65536, 3 chunks of 255, 255 and 2 rows; 128 × 128 8-bit: q = 8, Q = 1024, 1 chunk; 64 × 64 4-bit: q = 2, Q = 128, 1 chunk.
- **Per-format size factor (High).** The data size is the segment's width times its height, times a factor from the pixel format byte of the segment: 1 byte per texel for the 8-bit indexed formats (0x13 and 0x1B); half a byte per texel for the three 4-bit indexed formats (0x14, and the high and low nibble formats 0x24 and 0x2C, which share the 4-bit size); 4 bytes per texel for every other format, including the 16-bit and 24-bit formats (quirk: they would be over-counted; the disc has only 32-bit segments, so this never matters). The source pointer advances by the same byte count per chunk and per segment. The graphics library's own transfer set-up, used elsewhere, sizes 16-bit formats at 2 bytes and 24-bit at 3 bytes per texel and refuses a transfer of 0x8000 quadwords or more; that path is not used for disc textures.
- **Sending.** When the builder has a target, it flushes the cache, then sends the packet by DMA. When there is no target, it only builds the packet, and it skips building when the packet-size word of the caller's record is already nonzero (High).
- **Callers.** The only caller sends the two startup pictures before the main loop; no gameplay caller exists (Resolved; see Open questions, run-time upload builder; High).
- **Not this builder: the read-back packet (High).** The graphics library's seven-slot "default transfer" packet builder (buffer description, position, size, finish marker, direction word 1) moves pixels from local memory to the host, not into it. Its only caller is the screenshot writer (24-bit pixels). It is not a texture upload and is not the builder described here.

### Transfer-word helper (High)

A small helper edits a 16-byte GIF tag in place, with one argument that selects between two forms. Its fields are those of a draw tag, not of an image-transfer register. Its only caller is the packet builder of the program-3 billboard sprites (SPEC-0034, section 16.4), which always passes 2:

- It sets bit 15 (EOP) and bit 46 (PRE), and clears bits 0–14 (NLOOP) and bits 58–59 (FLG).
- It sets bits 60–63 (NREG) to 9.
- It writes one of two fixed patterns into the PRIM bits (47–57), chosen by whether the argument equals 1.
- It clears bits 16–31 and writes a second word holding nine 4-bit register codes, in order 1, 2, 5, 2, 5, 2, 5, 2, 5. In the public register codes these are RGBAQ, ST, XYZ2 repeated, which is a draw-vertex list.

The two PRIM patterns are 0x05C (argument 1) and 0x25C (any other argument). The image-transfer packets in Upload use the A+D register list (BITBLTBUF, TRXPOS, TRXREG, TRXDIR) and contain no such list, so the helper is not part of the texture upload and the rewrite does not need it.

### Material slot check (camera-block resend test)

Confidence: High.

The check answers "does this draw need a new camera block for the vector unit" (the eye point and matrix that UV modes 1 to 3 use). Input: a group index and the frame parity *b*.
1. If no shader list is bound, the result is false.
2. Read the 16-bit UV-mode words of the group's material record for parity *b*: record offsets 0x1C and 0x2C (pass 0 and pass 1; group offsets 0x4C and 0x5C for parity 0, 0x9C and 0xAC for parity 1). If both are zero, the result is false.
3. Otherwise compare with the last camera block sent this frame for parity *b*: the result is true if there is none, or if the eye point differs (the sum of the absolute component differences is not zero).
4. With an equal eye point, the original returns true only when **all four** rows of the 4 × 4 matrix differ from the stored ones; if any one row is equal, it returns false (original quirk: a rotation that keeps one row, such as a turn about the up axis, keeps the old block).

When the result is true, the caller takes a new camera block (at most 32 per parity per frame; a 33rd request is reported as an error and gets no block) holding the eye point and the matrix, and sends it before the batch. Clean side: recompute the environment UVs from the current eye point and matrix on every draw; reproduce the quirk only for strict parity.

### GS local-memory addressing (PSMCT32, PSMT8, PSMT4)

Confidence: High. The rules below are the standard PS2 Graphics Synthesizer layout. Every format the disc uses is covered: PSMCT32 (upload images and palettes), PSMT8 and PSMT4 (textures). No other pixel format appears in a texture chunk. A renderer that keeps its own copy of the decoded pixels does not need this section at run time, but it needs it once to decode the stored block.

**Units.** Local memory is 4 MiB. A block address (TBP, CBP, DBP) counts 256-byte blocks, so the range is 0 to 16,383. A page is 32 consecutive blocks (8,192 bytes). A buffer width (TBW, DBW) counts 64-pixel units, for every format.

| Format | Block size (pixels) | Page size (pixels) | Pages per buffer row | Blocks per page across × down |
| --- | --- | --- | --- | --- |
| PSMCT32 | 8 × 8 | 64 × 32 | width value (at least 1) | 8 × 4 |
| PSMT8 | 16 × 16 | 128 × 64 | width value / 2, rounded down (at least 1) | 8 × 4 |
| PSMT4 | 32 × 16 | 128 × 128 | width value / 2, rounded down (at least 1) | 4 × 8 |

**Address of texel (x, y)** for a buffer with base block B and width value W:
1. Page number = (y div page height) × pages per row + (x div page width).
2. Block-in-page number from the block column bx = (x div block width) mod blocks-across and the block row by = (y div block height) mod blocks-down:
   - PSMCT32 and PSMT8: (bx AND 1) + 4 × ((bx div 2) AND 1) + 16 × (bx div 4) + 2 × (by AND 1) + 8 × (by div 2).
   - PSMT4: 2 × (bx AND 1) + 8 × (bx div 2) + (by AND 1) + 4 × ((by div 2) AND 1) + 16 × (by div 4).
3. Block address = B + 32 × page number + block-in-page number. The addition is plain; B need not be a multiple of 32 (disc values such as 592 are not).
4. Offset inside the block, from the in-block coordinates u = x mod block width and v = y mod block height:
   - PSMCT32 (a word is 4 bytes): word = (u AND 1) + 4 × (u div 2) + 2 × (v AND 1) + 16 × (v div 2). Byte offset = 4 × word.
   - PSMT8: let r = v AND 3 and c = v div 4 (0 to 3). Start from t = 4 × (u AND 1) + 16 × ((u div 2) AND 3) + 2 × (u div 8) + 8 × (r AND 1). If (c AND 1) differs from (r div 2), flip bit 5 of t (add or remove 32). Byte offset = 64 × c + t + (r div 2).
   - PSMT4: let r = v AND 3 and c = v div 4 (0 to 3). Start from t = 8 × (u AND 1) + 32 × ((u div 2) AND 3) + 2 × (u div 8) + 16 × (r AND 1). If (c AND 1) differs from (r div 2), flip bit 6 of t (add or remove 64). Nibble offset = 128 × c + t + (r div 2); a block holds 512 nibbles.
5. Byte address = 256 × block address + byte offset. For PSMT4, nibble address = 512 × block address + nibble offset; the byte is the nibble address div 2, and the index is the low four bits of that byte when the nibble address is even and the high four bits when it is odd.

**Segment seen as indexed texture.** A segment is uploaded as PSMCT32 with buffer width equal to its pixel width / 64 (4 for a 256-pixel segment). The sub-textures read the same memory as PSMT8 or PSMT4, and their TBW is twice that value (8 for a 256-pixel segment), because a PSMT8 or PSMT4 page is twice as wide in pixels as a PSMCT32 page. The pixels of the stored block are therefore not the texture image in raster order; only the memory-address mapping above recovers it.

**Palettes (CSM1).** A palette is a PSMCT32 image read with buffer width 1 from its CBP:
- 256 entries (for PSMT8) form a 16 × 16 image. Linear entry j is the pixel (j mod 16, j div 16). The colour for index i is linear entry e, where e is i with bits 3 and 4 exchanged (the swap in "Decode one indexed texture").
- 16 entries (for PSMT4) form an 8 × 2 image. Index i is the pixel (i mod 8, i div 8). There is no swap. CSA is 0, so the palette starts at its first entry.
- Each palette entry is the 4 bytes R, G, B, A (alpha 0 to 128).
- A PSMT8 texture uses a 16 × 16 palette and a PSMT4 texture an 8 × 2 one. The palette is the one the material's TEX0 names by CBP, not the first palette in the chunk.

**Register placement.** Each material group's state block carries its TEX0 as a register pair (see "Load-time handling of shader lists and texture chunks"). In a mode-1 group the pair numbered 7 is TEX0 (of the second GS drawing context). In a mode-2 group, pass 0 uses the pair numbered 7 and pass 1 the pair numbered 6 (TEX0 of the first drawing context). Find the pairs by register number. TBP, TBW, PSM, TW, TH and CBP come from that value and nowhere else.

**Warning: all-white or wrong-colour pictures.** Two shortcuts produce all-white or badly coloured textures. (1) Ignoring the segment base: in the 102 front-end chunks the segment TBP is 0x2A00 and every sub-entry and palette address is absolute, so the texture must be read relative to the segment, not at address 0. (2) Using a fixed or "first" palette instead of the group's own: the palette is the one whose address equals the CBP in the group's TEX0, and different groups of one chunk use different palettes (some share a texture with a different palette). Skipping the CSM1 swap gives correct shapes with scrambled colours.

### Decode one indexed texture to RGBA

1. For each texel (x, y), 0 ≤ x < real width, 0 ≤ y < real height: read the index at the PSMT8 (or PSMT4) address for (x, y) with base TBP and buffer width TBW, using the rules of "GS local-memory addressing".
2. Look up the palette (see below for which palette). Palettes are stored with the GS "CSM1" layout:
   - A 16 × 16 PSMCT32 palette: read its 256 colors in row-major order from the PSMCT32 image at (TBP, buffer width 1). Then swap the CSM1 order: index *i* uses linear entry *i* with bits 3 and 4 exchanged. In other words, entries 8–15 and 16–23 of every group of 32 swap places.
   - An 8 × 2 palette for PSMT4: read its 16 colors in row-major order from (TBP, buffer width 1). No swap.
3. Each palette color is 4 bytes: R, G, B, A. **Alpha uses the PS2 range 0–128, where 128 means fully opaque.** On the disc no palette alpha exceeds 128 (807,376 palette entries checked); 128 and 0 are by far the most common. Convert as A8 = min(255, A × 2), or keep A / 128 as a float.
4. Texels beyond the real size up to the power-of-two TW/TH sampling size exist in GS memory but carry no meaningful image. Repeat-wrapping samples the power-of-two size (see CLAMP).

### Materials: the shader list (chunk type 2)

A shader list holds material "groups". Each group carries complete GS texture register values that name its texture, palette and mip levels by GS memory address. Offsets are from the shader-list payload (E = 0 for all 215 on disc).

Shader list header:

| Offset | Size | Type | Meaning | Seen on disc |
| --- | --- | --- | --- | --- |
| 0x00 | 16 | — | Unused (zero on disc) | |
| 0x10 | 4 | u32 | Offset of the group table | 0x20 in all 215 |
| 0x14 | 4 | u32 | Group count *N* | |
| 0x18 | 4 | u32 | Offset of the texture-slot array = 0x20 + N × 0x270 | all 215; 0 in the six nested lists with *B* = 0 (no array) |
| 0x1C | 4 | u32 | Count *B* of texture chunks this list uses | 1 … 6 |

The texture-slot array is *B* u32 values. The engine fills it at load time; on disc it is just space. The payload ends right after it.

The *B* texture chunks are the next *B* type-4 chunks in the same chain, in order (all 215 top-level lists match). Of the 1,157 nested lists, 7 are followed by one chunk more than *B*: 6 with *B* = 0 and no textured group (model sets of resources 940, 946, 1012, 1013, 1034 and 1282) and one list of resource 1277 with *B* = 1; the extra chunk gets no slot (it is dropped and logged). The original reports an error if a texture chunk appears before any shader list, if more than *B* appear, or if fewer than *B* appear by the end of the chain.

### Selecting a material group for a draw

Confidence: High.

Inputs: a group index and the bound shader list.
1. If no shader list is bound, nothing happens.
2. The index is taken as an unsigned 16-bit value. An index of *N* or more is reported as an out-of-range error and group 0 is used instead.
3. The group address = group table + index × 0x270. If that group is already the selected one, nothing more happens.
4. If the group has texture state (mode byte 0x26 nonzero), the residency rule below runs for its texture chunk *k*.
5. The group is sent: first its material record for the current frame parity to the vector unit, then its GS state block for the current upload area (block 0 when the group has no texture state). A group that is the last one sent is not sent again. The selection writes nothing into the group.
6. Binding a shader list for a draw, even the same list again, forgets the last selected group, so the first selection after a binding always sends its group. The binding does not forget which texture chunk is in video memory, so it causes no new upload by itself.

### Binding a billboard node to its material group (load time)

Confidence: High for the binding and the writes. Resolved: the users of these nodes are the particle sprite batches (SPEC-0034), the far foliage sprites (SPEC-0060) and the program-3 draw of SPEC-0046 (Medium-High).

Three loaders of effect-node and world-node groups force program 3 on the groups they bind. One of them works as below; the other two make the same two writes.

Inputs: a node tree (the index comes from its mesh leaf, the "context" below) and the shader list (whose group table pointer is the list's header word at offset 0x10, after load fix-up).
1. If the tree or the list is absent, the binding fails (result 0) and nothing is written.
2. The group index is a signed 16-bit value read from the tree's mesh leaf at offset 0x5C. (The other two loaders keep a 32-bit index in their own records and bind nothing when it is negative.)
3. The bound group address = table pointer + index × 0x270.
4. The 16-bit field at offset 0x44 and the 16-bit field at offset 0x94 of the bound group are set to 3: the pass-0 vertex program of both parity copies of the material record becomes program 3, the camera-facing billboard program (see "Material record"). The write goes to the shared group entry itself, not to a copy.
5. The binding returns success (1) and the bound address is passed back to the caller.

### Billboard program 3

Confidence: High for the arithmetic and for the corner UV orientation: at angle 0 corner 1 is upper left with texture (0, 0) and corner 4 is lower right with (1, 1), because the view matrix negates world up, so screen y grows downward, and texture v = 0 is the top row.

The batch tag is followed directly by n elements, where n is the tag's NLOOP. Each element is three 16-byte vectors:
- q0: four RGBAQ integers, copied unchanged to every corner;
- q1: the centre (x, y, z) in the draw's model frame, and a in lane 4;
- q2: the extents (sx, sy, sz), and b in lane 4.

Let C = (VP · M)(x, y, z, 1) be the centre in clip space, with clip w = C.w, and let F = 512 (the camera focal length, SPEC-0046). With u = (a, b) and v = (−b, a), the pair rotates the sprite in screen space, where a = sin θ and b = cos θ for the sprite angle θ (SPEC-0034, section 16.1). So at θ = 0 (a = 0, b = 1) the sprite is upright: sz is the half-width to each side, sx the extent upward on screen and sy the extent downward. Corner offsets, in clip units:
- c1 = sz F v − sx F u
- c2 = sz F v + sy F u
- c3 = −sz F v − sx F u
- c4 = −sz F v + sy F u

Each corner's screen position is (C.xy + offset) / C.w, and its depth is C.z / C.w. Texture coordinates per corner, with Q = 1: c1 (0, 0), c2 (0, 1), c3 (1, 0), c4 (1, 1).

Each element is output as a 4-vertex strip; c1 and c2 always carry the no-triangle bit. The whole sprite is dropped (the no-triangle bit is also set on c3 and c4) when any of these holds:
- C.w ≤ 1;
- any corner has a GS x or y of 4094 or more;
- any corner has a GS x or y of 0 or less.

Size quirk: the sprite size uses F = 512 on both axes, while the 3D projection uses 409.6 horizontally and 477.87 vertically (SPEC-0046, Camera projection). So a billboard is 1.25 times as wide and 1.071 times as tall on screen as a 3D quad of the same world size.

### Load-time handling of shader lists and texture chunks

Each loader's chunk dispatcher handles these two chunk types as it walks its chain (SPEC-0006, "How the loader handles each chunk"; SPEC-0002, Per-type steps). Type 8 is handled by the same walks, and types 2000 and 2001 by the book loader; those are in SPEC-0004, "Load-time handling". A chunk type that a walk does not list is reported and skipped, and the walk goes on, except in the model walk inside a character region's type-18 chunk, which ends there (SPEC-0002). High confidence for the handling and the registration detail (Resolved, D697: there is no separate registration step; the area-base fix-up of the shader list is the registration, see Open questions).

- **Shader list (type 2)**: it becomes the current list for the chunks that follow. Its handler stores the list pointer and runs the offset fix-up when the list is loaded. The fix-up adds upload area 0's base to every address in state block 0 and upload area 1's base to state block 1, and stores the two bases at group offsets 0x22 and 0x24. The handling is one test with two actions (High):
  1. The list header's word at +0x0C is set to −1.
  2. When the header's group-array offset (+0x10) is nonzero, it is turned into an address (offset plus the list's own address) and the area-base fix-up above runs over every group (group mode byte +0x26 of 1 or 2). That fix-up skips every texture word whose pixel format is 0x1B.
  3. When the header's texture-slot-array offset (+0x18) is nonzero, it is turned into an address the same way. The character and world-pack walkers write the fixed-up type-4 payload value into the next slot while the observed texture count is below the capacity at +0x1C.
  4. Back in the loader, when the group array is present, a second fix-up runs over the same groups and touches only the texture words of format 0x1B: it adds the texture manager's current allocation position (its running block counter, in 256-byte blocks, read when the chunk chain starts) to the texture base and 0 to the palette base. Every base addition in both fix-ups is taken modulo 16,384 (14-bit block addresses): base 0x3FF0 plus 0x20 gives 0x0010. The first fix-up adds the area base to the texture address (bits 0–13 of TEX0), the palette address (bits 37–50) and the three mip addresses of MIPTBP1 (bits 0–13, 20–33 and 40–53); the buffer widths and everything else stay as stored.
  Test vector: a format-0x1B texture word with base 0x40 in a chain that starts with the allocation position at 0x1200 ends with base 0x1240 and an unchanged palette base; a format-0x00 word in parity record 1 gets area 1's base instead.
- **Texture chunk (type 4)**: its payload offsets are fixed up. For an ordinary chunk the destination of packet A is set to upload area 0 and that of packet B to upload area 1. The front-end chunks (segment TBP 0x2A00) are fixed up without changing their packets, so they upload at 0x2A00 as stored. The chunk is stored in the next free texture slot of the current list, in walk order. A texture chunk beyond the list's count *B* is dropped and logged, and loading goes on.
- A shader list must come before the texture chunks it uses. This holds in every pack that has both (SPEC-0006 count).

Group (0x270 bytes; group *g* at group table + g × 0x270):

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| 0x00 | 16 | 4 × f32 | Sub-texture grid record for pass 0 (see "Sub-texture frame addressing"); nonzero only where byte 0x2B is nonzero |
| 0x10 | 16 | 4 × f32 | Sub-texture grid record for pass 1 |
| 0x20 | 1 | u8 | Group index, equal to *g* |
| 0x22 | 2 | u16 | Written by the engine at load (upload area 0 base); ignore on disc |
| 0x24 | 2 | u16 | Written by the engine at load (upload area 1 base); ignore on disc |
| 0x26 | 1 | u8 | Mode: 0 = no texture state (670 top-level groups), 1 = one texture context (14,422), 2 = two texture contexts (500) |
| 0x27 | 1 | u8 | Character colour slot, 0 to 14. Used only when a character is drawn: the part that uses this group is drawn with the colour of that slot (colour word *j* of the character's record; SPEC-0040, Behavior 26, item 9). It applies to textured and untextured groups alike. Over the 1,157 character model sets (17,217 groups) 4,733 groups have a slot above 0; over the 16 hero outfits only 9 of 331 do, so a hero looks right even if the slot colour is ignored and an NPC does not. Level and prop groups leave it 0 |
| 0x28 | 1 | u8 | Texture chunk index *k*, 0 … B − 1: the group's addresses refer to the *k*-th texture chunk after this shader list. Always 0 when B = 1. |
| 0x29 | 1 | u8 | CPU vertex animator id: 0 none, 1 environment map, 2 UV scroll, 3 glow pulse (Tor's Mote glow models; see "UV modes"). 3 in 2 groups on disc (resource 9 groups 20 and 21), otherwise 0. |
| 0x2B | 1 | u8 | Texture animator kind, pass 0: 0 none, 1 variant 1, 2 variant 2. 1 in 2 groups; 2 in 5 nested groups of resource 1260 and in the same 5 groups of the set embedded in pack 1096. |
| 0x2C | 1 | u8 | Texture animator kind, pass 1. 0 in all groups. |
| 0x30 | 0x50 | | Material record for frame parity 0 (see "Material record") |
| 0x80 | 0x50 | | Material record for frame parity 1 (identical to parity 0 in 15,587 of the 15,592 top-level groups) |
| 0xD0 | 0xD0 | | State block 0 |
| 0x1A0 | 0xD0 | | State block 1, a copy of block 0 (identical in 15,587 of the 15,592 top-level groups; the 5 others are the groups of resource 528) |

Other group bytes are zero or not used. A group with mode 0 (no texture state) is not a missing material: it is a flat-colour part whose colour comes from the vertex colours and the character colour slot (see 0x27 above). The 17,217 groups of the character model sets split into 9,415 textured and 7,802 untextured (2,614 of them with a slot above 0); an NPC's skin, hair and clothes are mostly such untextured groups.

A state block is a GS register list. It starts with a 16-byte GIF tag. NLOOP is bits 0–14 of its first u16, and the tag uses packed A+D mode. After the tag come NLOOP pairs of 16 bytes: an 8-byte register value followed by an 8-byte register number (only the low byte matters). The clean side should read the pairs by register number, not by position.

- Mode 1 (NLOOP 6): TEX0 (register 0x07), TEX1 (0x15), MIPTBP1 (0x35), CLAMP (0x09), ALPHA (0x43), TEST (0x48).
- Mode 2 (NLOOP 12): those six, then a second set for the other GS drawing context: TEX0 (0x06), TEX1 (0x14), MIPTBP1 (0x34), CLAMP (0x08), ALPHA (0x42), TEST (0x47). The second set is the GS state of render pass 1 (see "Material record").
- One resource (528) has 5 groups whose block lacks the GIF tag and starts directly with register pairs. Treat a block as malformed if its first u64 does not look like a GIF tag with NLOOP 6 or 12, and skip those groups' texture state.

Blend, alpha test, wrap and filter come only from the state blocks. No field of the material record or of the group controls back-face culling or two-sided drawing, and no vertex program culls back faces (High): the only per-triangle rejection is the clip test of SPEC-0046 ("Per-triangle clipping in the vertex program"), which runs only while the model part's clip bit is set. Draw every material double-sided.

Register fields follow the public GS documentation. What they mean for this game's assets:

- **TEX0**: TBP (bits 0–13), TBW (14–19), PSM (20–25: 0x13 or 0x14 on disc), TW (26–29), TH (30–33), TCC (34, always 1: use texture alpha), TFX (35–36: of the 15,419 well-formed top-level register sets in a state block, 0 = modulate in 15,401 and 3 = "highlight 2" in 18), CBP (37–50: the palette's base block), CPSM (51–54, always 0: 32-bit palette), CSM (55, always 0: CSM1 layout), CSA (56–60, always 0), CLD (61–63: palette-load control for the hardware, irrelevant to decoding).
  - Take texture chunk *k* (group offset 0x28). In its table, find the texture as the sub-entry whose TBP and PSM equal the record's TBP and PSM, and the palette as the PSMCT32 sub-entry whose TBP equals CBP. Use the record's TW/TH as the sampling size. Checked: in all 14,419 well-formed mode-1 groups (13,300 of them in lists with B > 1), both the texture and the palette are found in chunk *k*. Searching by address alone would be ambiguous: in multi-chunk lists the same TBP/PSM appears in several chunks in about 6,000 groups.
- **MIPTBP1**: TBP1 (bits 0–13), TBW1 (14–19), TBP2 (20–33), TBW2 (34–39), TBP3 (40–53), TBW3 (54–59). These are the base addresses of mip levels 1–3. Each matches a sub-entry of the same PSM with half the previous level's size (5,767 of 5,768 levels on disc). All levels share the material's palette.
- **TEX1**: MXL (bits 2–4) is the number of mip levels beyond the base. It is 0 in about 12,400 materials and 1–3 in about 3,000. MMAG (bit 5) is 1 (bilinear magnification) in all records. MMIN (bits 6–8) is 4 (bilinear within the nearest mip level) in almost all; 5 (bilinear within a level, linear between levels) in a few. LCM (bit 0) and K (bits 32–43, signed fixed point with 4 fractional bits) set the level-of-detail rule:
  - LCM = 1 with K = −1/16: a fixed level, effectively always the base level. This is the most common (about 12,400).
  - LCM = 0 with K between −8 and −2 (all but 9 top-level register sets lie between −6 and −2; 8 hold −7 and 1 holds −8): the GS picks the level as LOD = log2(1/Q) + K, where Q is the per-vertex perspective term. A modern renderer can approximate this with its normal mip selection plus a bias. Exact parity is for the model/render specs.
- **CLAMP**: WMS (bits 0–1, U axis) and WMT (bits 2–3, V axis): 0 = repeat, 1 = clamp. On disc: repeat/repeat 28,835 records, repeat/clamp 450, clamp/clamp 422, clamp/repeat 134. A flipbook pass replaces this value with a region-repeat value for each batch (UV mode 3).
- **ALPHA** (blend Cv = ((A − B) × C >> 7) + D, using the public field meanings): 0x44 = (Cs − Cd) × As + Cd, ordinary alpha blending (29,067 records). 0x48 = Cs × As + Cd, additive (632). 0x58 = Cs × Ad + Cd (138). 0x64 with FIX 64 = (Cs − Cd) × 0.5 + Cd (4). 0x68 = Cs × FIX / 128 + Cd, additive with a fixed factor (54 second-set records in state block 0, FIX 86, 38 or 80; all on environment-map passes). The first four counts cover the first register set of both state blocks. The second sets of the 500 two-pass groups hold, per state block, 0x48 in 337, 0x58 in 108, 0x68 in 54 and 0x44 in 1. In every case alpha 128 means 1.0. In the 0x58 setting, Ad is the alpha already stored in the frame at that pixel (the fragment alpha of the most recent earlier draw there, or the clear value 128), not the pass's own alpha; see SPEC-0046, Frame alpha plane. The program also has a small routine that would fill this register from a mode number, but nothing in the boot program or the level modules calls it, so a rewrite does not need it (High). Its modes are: 0 = ordinary alpha blending; 1 = additive, Cs × As + Cd; 2 = subtractive, Cd − Cs × As; 3 = Cd × As; 4 = Cd × (1 − As); 5 = Cd × (1 + As); 6 = the even mix with FIX 64. Any other number leaves the register as it was. Modes 0, 1 and 6 equal the settings 0x44, 0x48 and 0x64 above; 0x58 and 0x68 have no mode.
- **TEST**: alpha test enabled (ATE = 1) in 15,332 of the 15,419 well-formed top-level register sets of state block 0; the method is GEQUAL with reference 120 (of 128) in all of these but one (below). AFAIL = 1 ("framebuffer only"): a pixel that fails the alpha test is still drawn and blended but does not write depth. Depth test is always on with method GEQUAL (the PS2 convention that a larger Z is nearer). In effect, texels with alpha ≥ 120/128 write depth, and softer texels blend without writing depth. When ATE = 0 (87 of those 15,419 top-level sets, and 6 of the 9,501 nested ones; every one holds the ordinary alpha setting) the stored method and failure rule are ignored: every pixel passes, so colour and depth are written for all texels, including nearly transparent ones. The first-pass mesh tags that use these materials also have alpha blending off (PRIM 0x21C instead of 0x25C; SPEC-0004, Packet), so the alpha setting has no effect there and the texels are written opaque. Ten of these records name the method NEVER with the failure rule "colour only", which has no effect while the test is off. One further record (an additive, one-pass, 32 by 32 material used by one level leaf) has the test on with method NEVER and the same failure rule: every pixel fails, so it writes colour only, with no depth write (and no alpha write), still depth-tested (High for the disc values).

**Translucency in the draw order is not material alpha (High).** The render pass that orders object draws (SPEC-0046, Sort order) tests a flag and a value below 128. Both belong to the character's off-screen composite record, not to any material: the flag means "fade active" and the value is the character's fade level, 0 to 128 (128 = fully opaque). A faded character is drawn into an off-screen buffer and then put on screen as one textured, screen-aligned rectangle with the ordinary alpha blend and source alpha = level / 128, so it fades as a whole silhouette. Materials are never sorted by alpha; a material's palette alpha and its ALPHA and TEST registers act only inside its own draw. The objects that fade this way are: the current hero's camera-near fade (SPEC-0027, zoom ramp), ghost monsters (their Ghost Opacity Min/Max monster data, SPEC-0029), the Gelert Assassin's fade-in (level rises by 1 per tick up to 128), and the Cloud Beast (level 129: drawn through the composite path but sorted opaque). The full rule is in SPEC-0046.

### Wall-foot grass: an upright fringe and a ground strip (pack 934)

Confidence: High for the disc values, the geometry and the draw rules; Medium-High for the described look (derived from the data and those rules, not compared with a picture of the original).

Pack 934 builds the grass at the foot of a low stone wall near (-1310, 39.5, 1125) from two level-tree leaves that share an edge. Both use texture chunk 3 of the pack's shader list, one pass, vertex program 0 (unlit), ordinary alpha blend 0x44, alpha test GEQUAL 120 with "colour only" on failure and depth test GEQUAL. No other leaf, node or register setting changes how they blend, and nothing sorts them by alpha.

| Part | Fringe | Strip |
| --- | --- | --- |
| Leaf (level-tree payload offset), material group | 0x0F5F80, group 14 | 0x0F5910, group 15 |
| Texture | 256 by 32, PSMT8, two mip levels beyond the base | same size and format |
| Texel alpha, 0 to 128, from the top row (v = 0) down | 0 at the top, ragged blades, 128 from about v = 0.63 | smooth ramp: about 3 in the top row, about 51 at v = 0.27, about 120 at v = 0.48, 128 from about v = 0.67 |
| Wrap | U repeat, V clamp | repeat on both axes (all mesh V lie in 0.025 to 0.987) |
| Shape | upright ribbon, 0.6 to 2.0 units tall (its box is 3.2 units high because the foot follows the slope) | ribbon about 2.5 units wide (its box is 72 by 24 units because it bends along the wall) |

**Which side is which.** The wall is two leaves of material group 5 (stone blocks); their faces run from y = 37.9 up to about 40.5. The strip's v = 0.987 edge is the fringe's foot: the two leaves share those vertex positions. That shared edge lies about 0.4 units in front of the wall face, and the top of the fringe leans to about 0.2 units from it. The strip's other edge (v = 0.025, almost transparent) runs about 2.5 units farther out, about 3 units from the wall. So the strip is on the open side of the fringe, never between the fringe and the wall. A distance measured from "the strip" to the wall finds the shared edge first.

**What the pair does.** The fringe's foot stands 0 to about 0.55 units above the ground leaves (group 0) under it. The strip slopes from that foot down to just above the ground and covers the gap, so without the strip the wall face shows below the fringe and the fringe looks as if it floats. The strip's colour texture is the same green as the ground texture (mean texel colours differ by less than 2 per channel). Its vertex colours (red channel) are 80 to 94 at the foot (v = 0.987), 95 to 111 in the middle row (v = 0.558) and 93 to 112 at the outer edge, against about 96 to 124 for the ground under it. The result is a shading that is darkest at the foot of the fringe and fades into the ground. It is not a lighter band: apply the vertex colours to blended world materials exactly as to opaque ones (byte 128 = 1.0).

**Draw order.** In this pack the ground (texture chunk 0) and the wall (chunk 2) are drawn before the fringe and the strip (chunk 3; SPEC-0046, "Fade level quantizer and draw colour scale", Material draw list), so every soft texel of the two blends over finished ground or wall. Both sit under one type-4 node with pass byte 0, cull value 12,100 and fade length 10 with fade end 110: they fade out between 100 and 110 units from the node's sphere and are not drawn farther away.

The same arrangement (upright cut-edge strip, a flat strip sharing its foot and running away from the wall or rock) holds for the matching pairs of packs 934 and 691: the median distance to the nearest steep surface is 0.3 to 0.35 units at the shared edge and 2.2 to 2.9 units at the far edge.

### Material record (group bytes 0x30 to 0xCF)

Confidence: High for the layout, the counts and the vertex programs.

Group bytes 0x30 to 0x7F are a 5-qword record for the vector unit; bytes 0x80 to 0xCF are a second copy. The copy for the current frame parity (0 or 1) is the one sent on every selection of the group, and the one the texture animator writes. Offsets below are record offsets; group offset = 0x30 + record offset for parity 0 and 0x80 + record offset for parity 1.

| Rec. off. | Group off. (parity 0) | Size | Meaning |
| --- | --- | --- | --- |
| 0x00 | 0x30 | 16 | Record header: u16 at +2 = 5 (qword count), byte +4 = 5, byte +5 = 3 (record key 0x300). The 5 groups of the unused resource 528 hold 12 in both count places |
| 0x10 | 0x40 | u32 | Number of passes, 1 or 2 (equals the context count: 2 exactly for mode-2 groups) |
| 0x14 | 0x44 | u32 | Pass 0 vertex program (below) |
| 0x18 | 0x48 | u32 | Pass 0 vertex attribute mask: bit 0 position, bit 1 colour, bit 2 normal, bit 3 skin weights, bit 4 bone palette, bit 5 UV |
| 0x1C | 0x4C | u32 | Pass 0 UV mode: 0 none, 1 environment map, 2 scroll, 3 flipbook region |
| 0x20 | 0x50 | u32 | Never read (Medium-High): the vector unit stores it but never reads that lane, and no CPU accessor of a group reads it. 7 in the 279 two-pass groups with programs (1, 1) and a pass-1 environment map; 3 in the other 307 two-pass groups; 0 in one-pass groups. Ignore it. |
| 0x24 | 0x54 | u32 | Pass 1 vertex program; 0xFFFF when there is no second pass |
| 0x28 | 0x58 | u32 | Pass 1 attribute mask |
| 0x2C | 0x5C | u32 | Pass 1 UV mode |
| 0x30 | 0x60 | 16 | Pass 0 UV-mode data: scroll speeds (su, sv) as two floats for mode 2, or the flipbook CLAMP value and its register number for mode 3. In program-6 groups (UV mode 0) lanes 3 and 4 (group offsets 0x68 and 0x6C) hold the specular offset z and power p of SPEC-0046 ("Specular alpha term of program 6"). |
| 0x40 | 0x70 | 16 | Pass 1 UV-mode data |

Vertex programs (value of the program word; High). The program word of each pass chooses the vertex program; the mesh batch carries no program choice (SPEC-0004, "Vertex program").

| Program | What it does |
| --- | --- |
| 0 | Unlit. Fixed slots: position, colour, UV (mask 0x23). Output = trunc(byte × s), no limit. |
| 1 | Lit. Fixed slots: position, colour, normal, UV (mask 0x27). |
| 2 | Skinned and lit. Fixed six slots: position, colour, normal, weights, bone slots, UV (layout A; mask 0x3B or 0x3F). Three-bone blend in the near state, first bone only in the far state; the same lighting as program 1. |
| 3 | Camera-facing billboard (see "Billboard program 3"). Never stored on disc; written at load by the billboard binding. |
| 4 | Unlit. Slot positions follow the pass's attribute mask, so a normal slot can be skipped (mask 0x27). |
| 5 | Lit. Slot positions follow the attribute mask. Unused on disc. |
| 6 | Program 2 plus the specular alpha term of SPEC-0046, near state only (mask 0x3F). |

- Any other value: the batch is not drawn.
- The attribute mask is read only by programs 4 and 5 and by the UV-mode handlers. Programs 0, 1, 2 and 6 ignore it.
- Every program-2 or program-6 group with a UV mode has mask 0x3F, so the UV-mode handlers find the UV slot where program 2 reads it.

Counts (High): 1,372 shader lists (215 top-level and 1,157 inside model-set wrappers) hold 32,809 group records counted per list occurrence (15,592 top-level and 17,217 nested). Pass-0 program counts:
- Groups with texture state: program 0: 13,696; 1: 957; 2: 9,024; 4: 515; 6: 145.
- Groups without texture state: 0: 491; 1: 29; 2: 7,951; 6: 1.

How a pass is drawn: for each mesh batch the pass count is read; pass 0 uses the pass-0 words and the first GS register set; then, if the count is 2, pass 1 draws the same positions, colours and normals again with the pass-1 words and the second GS register set (mode 2). Each pass first applies its UV mode to the batch's UVs, then runs its vertex program.

Pass-1 UVs (High). Pass 1 reads its UVs from the second half of the batch's UV array (SPEC-0004, "Two-pass batches"). The UV mode of each pass works on that pass's own half: an environment map writes its generated UVs into it, a scroll adds its offset to it in place, and a flipbook only sends the CLAMP value. So the two passes never share UVs.

Counts by UV mode, over all 32,809 group records:
- Pass 0: environment map 202; scroll 917 (482 top-level, and 435 nested program-2 groups with mask 0x3F); flipbook region 7 (the 2 variant-1 and 5 variant-2 users); none in every other group.
- Pass 1 (the 586 two-pass groups): environment map 438; scroll 139; none 9.

**Characters and the second pass (R-0138).** Which character models use a second pass or an environment map (High; the count covers all 1,434 resources, both top-level and nested shader lists):
- None of the 1,157 character main meshes (role 1 of the nested model sets) has a two-pass group or a pass-0 environment map. The 16 hero outfits (resources 504 to 519) and the NPC bodies are likewise single-pass, so neither hero's starting outfit, nor any region character's body, draws a second pass. The hero's held items are different (High, from the disc): they are item models, not character models, and many have two-pass groups whose pass 1 is an environment map (pass 0 UV mode 0, pass 1 UV mode 1, vertex program 1 in both). Resources 545 to 564 (every sword except 544, every wand, every shield), the potion models 566, 569 and 570, and the resource 7 models of registry ids 135 to 138, 145, 146, 149, 150, 152, 153 and 155 to 157 have at least one such group, drawn with both passes. Their environment-map inputs are the placing frame as M and the view point of the draw as E (for the focus hero's items, camera position minus hero position, SPEC-0046).
- Apart from the held item models above, the only models carried by characters with a second pass are the optional attachment models of enemy and boss model sets (roles 10, 11 and 16, SPEC-0004, slots 0, 1 and 6; SPEC-0046, Second walk and attachment slots): 59 children in 43 resources (26 slot-0 weapons, 25 slot-1 shot or dagger models, 8 slot-6 shield-arm models). Each is a small unskinned lit part (layout C, vertex program 1 in both passes, attribute mask 0x27) of 1 to 3 mesh leaves, with one or two two-pass groups and usually one plain textured group (none in 7 of the 59 children, two in 8). The two-pass groups have pass 0 UV mode 0 and pass 1 UV mode 1 (environment map), and the "never read" material word is 7. No character part has a pass-0 environment map or a pass-1 scroll. Which kinds carry them (resource ids are the packs or fight regions whose model sets hold the part; the part is one of the nested model sets of that resource):
  - slot 1 (role 11), two-pass groups 1 and 2 of a 19-group set: the model sets of the Thief and of Drub only. The other bandit-family sets (Bandit, Thug, Rogue, Darrick the Blade, Sid the Vicious, Kell the Beggar, Korvin the Krusher) have no two-pass part. Resources 679, 680, 682, 687, 688, 690, 692, 693, 695, 774, 898, 943, 1084 to 1088, 1231, 1232, 1276 and 1372.
  - slots 0 and 1 of the Gelert Assassin: slot 0 groups 19 and 20, slot 1 group 19. Resources 741, 755, 1258 (and 1266, whose set also holds Drackonack kinds).
  - slot 0 of the Dark Knight (one two-pass group, 18): resources 885, 987, 1000, 1029, 1030, 1099, 1100, 1124 and 1277.
  - slot 0 of the Ixi Chieftain (group 4): resources 806, 869, 1275.
  - slot 0 of the Black Knight (groups 18 and 19, the largest part, 31,728 bytes): the set embedded in pack 989, which is the copy met in play, and the same set in resource 1260 (an exhibit region of the unused developer world, which also holds an Undead Draik). The Undead Draik has no two-pass part: its set holds one main mesh and no attachment, in resource 1260 and in pack 1096.
  - slots 0 and 6 of the Skeleton Fighter (slot 0 groups 0 and 2 of an 18-group set, slot 6 groups 1 and 2): resources 791, 792, 1182, 1270 and 1375. The Skeleton Archer and Wizard sets have no two-pass part.
  - The counts and resource lists above are those of the fight regions stored as resources of their own. The character sets embedded in world packs hold the same kinds of part (High): 28 more parts in 13 packs, each of 1 to 3 mesh leaves, none with a pass-0 environment map, and no main mesh among them. Packs 757, 906, 1074, 1091, 1247 and 1249 (Skeleton Fighter), 879 (Ixi Chieftain), 985 (Gelert Assassin), 989 (Black Knight), 1081, 1090 and 1247 (Death Knight), 1081, 1090 and 1248 (Spirit Sword), and 1139 (the bandit-family set with groups 1 and 2).
  - slots 0 and 6 of the Death Knight (one two-pass group each: 5 and 8): resource 1270.
  - the Spirit Sword sets (one two-pass group per part): resources 791 and 1277 (slot 0 group 5 and slot 6 group 2), and a further 5-group set in 1277 (slot 0 group 1).
- Test vector (resource 741, the Gelert Assassin's first nested model set, slot-0 part): three leaves, groups 18 (one pass, texture 32 by 32), 19 and 20 (two passes). Group 19 batch: 24 vertices, UV array of 48 entries; pass 0 texture 32 by 32 (8-bit indexed), ALPHA blend (Cs - Cd) x As + Cd; pass 1 texture 64 by 64 (8-bit indexed), ALPHA Cs x As + Cd (additive), alpha test the same as pass 0. Group 20: same but pass-1 blend Cs x 86/128 + Cd (fixed alpha 86).
- Resolved: **environment-map inputs of the attachment parts (High).** The attachment draw is the common model draw, so the camera block takes the matrix M and the eye point E that the draw is given. M is the frame that places the part: the hand frame for slot 0 (SPEC-0046, Second walk and attachment slots), the shield-arm frame for slot 6, the chosen attach-point frame for slot 1, and the stored 64-byte frame for a thrown weapon; only its three rotation rows are used, with no translation. E is the draw context's current view point. A slot 0 draw sets it just before drawing to E = C − P, with C the camera's world position and P the character's world position (the position vector of its render object); it does not use the camera position alone and does not use an identity matrix. The thrown weapon, slot 6 and slot 1 draws do not set E: they use the value left by the previous attachment draw, which for a character that drew slot 0 this pass is its own C − P (slot 0 is drawn first), and otherwise that of the character drawn before it. The vertex is in the part's own space and the normal is not rotated by M, so D = vertex − E is about P − C (the view direction toward the character) plus the small vertex offset; M then turns the reflected vector, as in Mode 1 below.
- Test vector (attachment): camera C = (0, 6, −10), character at P = (0, 1, 0), so E = (0, 5, −10); M the identity; vertex at (0, 0, 0) with normal (0, 1, 0). D = (0, −5, 10), D · Nv = −5, R = (0, 5, 10), R^ = (0, 0.4472, 0.8944), so u = 0.0528 and v = 0.7236.
- Default if unresolved (rewrite choice): use E = C − P of the part's own character for every attachment draw, and the placing frame as M; this differs from the original only for a slot 1 or slot 6 part or a thrown weapon whose character drew no slot 0 in that pass.

**Shine on characters (R-0138).** The only highlight a character mesh gets from its material is vertex program 6, the specular alpha term (SPEC-0046, Specular alpha term of program 6), which needs no second pass. It is used by 146 groups in 56 resources: hero outfits 506 to 510 and 512 to 518 (Roberta's first outfit, 512, has one group; Tor's starting outfit, 504, and his cloak outfit, 511, have none, so Tor shows the highlight only with one of the outfit items 121 to 125 equipped; SPEC-0046 lists the groups), the skeleton and knight sets, and several boss sets. That count leaves out the character sets embedded in world packs, which add 63 groups in 16 packs (High): 757, 796, 906, 947, 989 (the Black Knight, 8 groups), 1074, 1080, 1091, 1244, 1245, 1247, 1249, 1250, 1253, 1255 and 1257; draw them by the same rule. Beyond that the only extra look is Tor's weapon and shield Mote glow model (SPEC-0046, Held items and character attachments), a separate model, and the hit-flash and status tints, which change vertex colour only (Medium: no other character shine rule was found).

### UV modes

Confidence: High for the arithmetic; environment-map inputs High for level geometry and for placed objects; Medium for the visible effect on placed objects.

Let N be the render frame counter (see "Sub-texture frame addressing", variant 1) as a float, 0 to 65535.

- **Mode 2, scroll (in the vector unit).** For every vertex of the batch: u' = u + (su × N − trunc(su × N)) and v' = v + (sv × N − trunc(sv × N)), with su and sv the pass's speeds. trunc rounds toward zero, so a negative speed gives an offset in (−1, 0]. UVs are in units of the texture's sampling size (1.0 = one texture width), and repeat wrapping does the rest. Speeds are per main-loop pass. N is the number of main-loop passes finished before the current one: the counter goes up by 1 as the last item of a pass, so every draw of one pass uses the same N, and the first pass after boot draws with offset 0 (High). Original quirk: the counter wraps at 65536, so the offset jumps once every 65536 passes (18.2 minutes at 60 passes per second) unless s × 65536 is a whole number. Users: 917 pass-0 passes (482 in top-level lists in 118 resources, and 435 program-2 groups with mask 0x3F in nested lists) and 139 pass-1 passes (70 resources). They include every sky dome (resources 0 to 3): group 1 scrolls one layer at (0.0000625, 0); group 2 is two-pass with two counter-scrolling cloud layers, pass 0 at (0.000125, 0.0000625) and pass 1 at (−0.0000625, −0.000125).
  - Speed per second (High): at 60 passes per second a stored speed s moves the texture by 60 s texture widths (or heights) per second. The scroll never reads game time, so it also runs during a pause and a cutscene and does not slow with any time scale. Test vector: s = (0.00125, −0.0005) moves the picture 0.075 widths per second in +U and 0.03 heights per second in −V; after 1 s (N = 60) the offset is (0.075, −0.03); after 16 s (N = 960) it is (0.2, −0.48).
  - What the scrolled materials are on disc (counts High; the names of the looks Medium, from the decoded textures). Over the 118 top-level resources, 445 scrolled groups are used by at least one level leaf. Speeds below are per second (60 × the stored value). (1) 120 groups in 67 packs: a small additive glow mesh (placed objects, 16 by 16 texture of vertical bands, one-pass, speed (0.075, 0)); (2) 58 two-pass water or river groups (128 by 128 in pass 0, pass 0 ordinary alpha; pass 1 plain additive in 44 and destination-alpha additive in 14; pass-0 speeds from 0.011 to 1.5 heights per second, pass 1 in the same direction in 54 of the 58 and slower in 52); (3) 82 one-pass 128 by 128 groups with ordinary alpha (haze, cloud and water sheets, speeds from 0.015 to 2.25 per second); (4) 82 two-pass 64 by 64 groups (pass 1 destination-alpha additive in all; pass-0 speeds 0.008 to 0.9 per second; the two layers move in opposite directions in 51, the same way in 24 and pass 1 does not scroll in 7; drifting cloud or mist); (5) 90 one-pass 64 by 64 or 64 by 32 groups (0.015 to 3 per second); (6) 12 further one-pass additive groups: the fastest are the purple lightning columns of one castle pack (64 by 128, 4.5 and 7.5 heights per second, 13 leaves each), an additive white column in the Heroes Rest packs (1.5 per second), a rising white-dot column (−2.25 per second, 12 leaves in one pack) and slow icy streaks in the palace packs (−0.105 per second). No level mesh scrolls a flame or lava picture (the only red scrolled level material is a flat-colour red additive 32 by 32 sheet at (0.045, 0.105) per second, 2 leaves in each of two packs, which shows no pattern as it moves): the only flame-looking scrolled or animated textures are in the shared effect model resource (see "Effect model particles" below). Pack 1174 has no scrolled and no flipbook group at all; its only additive group is a 16 by 16 pale-blue material on six small leaves far from the first room's doorway.
- **Mode 1, environment map.** The camera block holds the eye point E (the view point given to the tree draw) and a 4 × 4 matrix M (the matrix given to the tree draw; only its first three vectors are used, as columns, with no translation). For each vertex with position P and normal Nv: D = P − E; R = D − 2 (D · Nv) Nv; R' = M3 R; R^ = R' / |R'|; u = 0.5 (1 − R^z); v = 0.5 (1 + R^y). The UVs stored in the mesh are replaced.
  - Level geometry (High): M is the identity and E is the camera position in world space (the translation of the camera matrix). So the reflection is taken in **world space**, and the map does not turn with the camera.
  - Placed objects (High for the inputs; Medium for the visible effect): M is the object's current block, its model-to-world matrix (three scaled rotation rows). E is the object's own view-point vector, recomputed by each animation update as the object's position plus its mesh corner minus the camera's world position, so it has the opposite sign to the true offset from the object to the camera; it is the origin for an object that was never updated. The full rule, the quirk and a test vector are in SPEC-0046 (Placed-object draw frames).
  - Users: 202 pass-0 and 438 pass-1 passes; the top-level ones all have attribute mask 0x27 and program 1 or 4. Most are the second pass of a two-pass world material; the top-level pass-1 environment passes blend additively or by destination alpha (ALPHA 0x48: 292, 0x68 with FIX: 54, 0x58: 6).
- **Mode 3, flipbook region.** The pass's UV-mode data (the CLAMP value and register number written by the texture animator) is sent to the GS before the batch, overriding the state block's CLAMP for that batch. The mesh UVs are not changed. Users: the 7 groups of "Sub-texture frame addressing" (2 variant 1, 5 variant 2). The two variant-1 users are: (a) one material of the shared effect model resource, grid (16 frames, 4 rows, 4 columns, divisor 2) on a 128 by 128 alpha-blended orange-yellow flame sheet: 32 by 32 cells, 30 cells per second, a loop of 16 / 30 = 0.533 s; (b) one level pack's placed objects (6 leaves, one-pass, ordinary alpha, a 256 by 128 grey speckle sheet of 32 cells, grid (32, 4, 8, 1)): 32 by 32 cells, 60 cells per second, a loop of 0.533 s. The five variant-2 users are the Undead Draik's five body groups (pack 1096 and resource 1260; grid (8, 1, 8, key), 256 by 32, cells of 32 by 32; cell 0 shown on every tick).
  - **Effect model particles (High for the data; Medium-High that the particle draw runs these materials like any mesh).** An effect node with no sprite material may name a model instead (SPEC-0034); those models are mesh leaves with groups from the shared effect resource's shader list, so their scroll and flipbook run like any other mesh. On disc, 24 effect definitions use a model with such a material: (1) additive purple lightning columns, scroll (0, 7.5) per second on 128 by 128 and 64 by 128 sheets (definitions 426, 557 and 4009; stored 0.125 per pass; for 426 the groups are 95 and 96, the tube and fins of the beam model, SPEC-0013 "Light-arc beam: how it looks": on the fins v runs along the beam so the bolt streams along it, while on the tube v runs round the ring (u runs along it and does not scroll) so the veins turn about the axis, 32.5 degrees per pass; the sprite groups of the same arc, 94 (64 by 64, 4-bit, purple plasma ball) and 76 (32 by 32, 8-bit, grey starburst), are additive and unscrolled) and (0, −3) per second on a 128 by 128 sheet (4007, 4008); (2) an additive white bolt, 64 by 128, (0, 3) per second (1701 to 1707 and 4037); (3) an additive blue glow column, 64 by 64, (0, 0.9) per second (437); (4) alpha-blended orange ember column, 64 by 64, (0, 0.9) per second (436 and 548); (5) an alpha-blended dust or smoke band, 64 by 64, (3, 0) per second (115, 543, 555, 1626 and 1635, all the same model); (6) an alpha-blended purple column (546) and a dark swirl at (0.6, 0.3) per second (468); (7) definition 300: the flame flipbook above plus an additive orange 64 by 64 glow scrolling at (0.45, 0) per second. Only the white bolts are placed by a pack: 1701 to 1707 (Heroes Rest, six bolts on a ring of radius 47.4 about the origin, plus three sets of three in Fyora's Tower) and 4037 (Fyora's Tower); the rest are started by code or animation data. No effect sprite material has a UV mode or an animator byte (all 1,315 node materials are plain one-pass groups before the billboard binding), so sprite flames such as the placed fire plumes of effect 4029 get their motion from the particle system alone (High).

**CPU vertex animators (group byte 0x29).** A separate path rewrites the vertex data on the main processor, only for mesh leaves whose node byte +0x5E is 1. That byte is the packet kind of SPEC-0004: kind 1 is a CPU-animated, double-buffered leaf, and the animator rewrites the draw packet of the current frame parity (SPEC-0004, "Multi-packet leaves"). On disc exactly 13 leaves have kind 1: resource 9, type-12 children 16 to 28, which use groups 20 and 21 (animator 3).
- Id 1: the same environment-map formula as mode 1. Nothing is done unless the record's first vertex offset is between 1 and 0x40000 (High). The normal is not normalised, and its fourth component is written back as 0 (High). No group selects it.
- Id 2, scroll: offset = fmod(N2 × (s / (100 / K)), 1) per axis in float arithmetic (divisor first, then the division, then the product), with N2 the main-loop pass counter (run-time word 0x368F98, treated as an unsigned 32-bit value, not limited to 16 bits; High), K the boot data word at 0x2DCB24 (0.025, so the offset is N2 × s / 4000), and the speeds s from group offsets 0x60 and 0x64. The offset is added to the base UVs. No group selects it.
- Id 3, glow pulse (resource 9 groups 20 and 21; the 13 leaves are the shared models 16 to 28, which are Tor's weapon and shield Mote glows, SPEC-0034 section 12; it is not a water effect): a global phase u0 = fmod(u0 + 0.06, 1) is added to every vertex U; a second global phase p += 0.2 (never wrapped) gives an alpha a = 64 + (250 − 64) × (1 + sin p) / 2, rounded half up, written into the alpha byte of a 16-byte colour that is copied to every vertex colour. The colour comes from one of two run-time colour slots, chosen by whether the float at group offset 0x60 is nonzero. Data words of the boot program: 0x2DCA98 (U phase, 0.0 at boot), 0x2DCA9C (U step, 0.06), 0x2DCAA0 (alpha phase step, 0.2), 0x2DCAA4 (64.0), 0x2DCAA8 (250.0), 0x2DCAAC (alpha phase, 0.0 at boot). Both phases advance once per call, that is per mesh draw, not per pass (quirk: two meshes with this animator in one frame advance them twice). Both groups are one-pass additive 64 by 64 materials with alpha test on; group 20 has a zero float at its group offset 0x60 (first colour slot) and group 21 has 1.0 there (second colour slot). The sine is a polynomial approximation; use sin. Step by step: the alpha phase p after call k is 0.2 k, so alpha = round(64 + 186 (1 + sin(0.2 k)) / 2), which is 64 at the minimum and 250 at the maximum and repeats every 2 pi / 0.2 = 31.4 calls; the U offset repeats every 50 calls (50 × 0.06 = 3 whole turns, to single-precision accuracy).

### When textures are resident (for parity, not needed for decoding)

Confidence: High.

- GS memory has two texture upload areas: area 0 starts at the run-time VRAM texture base, and area 1 starts 0x400 blocks later (256 KiB, one 256 × 256 PSMCT32 segment).
- Memory layout of the normal 512 by 448 display (High): the two 32-bit display buffers start at blocks 0 and 0xE00, the 24-bit depth buffer at 0x1C00, and texture memory at 0x2A00. So area 0 is blocks 0x2A00 to 0x2DFF and area 1 is blocks 0x2E00 to 0x31FF.
- At load, packet A of each ordinary texture chunk is set to upload to area 0 and packet B to area 1, and the group fix-up rebases state block 0 to area 0 and state block 1 to area 1. So block *b* is the state to use while the chunk sits in area *b*. This is why block 1 is a copy of block 0 on disc.
- The engine keeps a "free area" index *f* and the most recently uploaded chunk. When a selected group with texture state names a texture chunk (slot *k*, group offset 0x28) other than the most recently uploaded one, that chunk's upload into area *f* is scheduled and *f* flips. The state block sent with a group is block *f* XOR 1, the area most recently filled. Only the most recently uploaded chunk counts as resident: going back to the previous chunk uploads it again, even though it may still be in the other area. At the start of every main-loop pass the remembered chunk is cleared and *f* is set back to 0, so the first textured chunk of each pass is uploaded again, into area 0. That first upload is held back until the pass's drawing is complete and is sent just before the drawing list is started; each later change is queued in order and sent when the drawing list reaches it, alternating area 1, area 0, area 1 and so on (High). For each later change the drawing list holds a wait for all earlier drawing followed by an interrupt; the interrupt handler starts the next queued upload and then lets the drawing list go on (High).
- Front-end chunks (segment TBP 0x2A00: resource 532 and the picture packs 577 to 677) upload at 0x2A00 as stored, and their users (front-end sprite asset records, picture sprites) carry absolute TEX0 values. Resource 532's chunk covers blocks 0x2A00 to 0x31FF (both in-game areas) and a picture pack 0x2A00 to 0x2DFF (area 0), so they overlap. The menu driver therefore uploads on every frame it draws (High): when the page's background widget names a picture, that picture pack is uploaded and the picture is drawn; then resource 532's chunk is uploaded and the rest of the page is drawn. A rewrite with separate textures needs no repeated upload.
- A modern renderer can keep every decoded texture resident and ignore areas.

### Texture contents of fixed resources (front-end pictures and sky domes)

Confidence: High for the layout (all 101 packs and the four dome-format resources checked on disc); High for the buffer sizes (D697: the front-end set-up gives the two picture buffers 267,776 bytes each, the second starting at the next 64-byte-aligned position after the first, and the boot dome buffer is 460,800 bytes; the 267,264-byte read length is the front end's own request).

- **Front-end picture packs (resources 577 to 677).** Which pack a screen shows is chosen by the rule in SPEC-0002 (picture = resource 575 + v). Each pack is one type-4 chunk whose table has two entries: one PSMT8 texture and one 16 by 16 PSMCT32 palette. The upload segment is 256 by 256 PSMCT32 (the pixel block of a 512 by 512 8-bit texture). The TEX0 sampling size is 512 by 512. The stored real size (sub-texture entry, offsets 4 to 6) is 512 by 448 in 97 packs and 512 by 440 in resources 586 to 588. Resource 594 is the exception: its segment is 256 by 128, and both its sampling size and real size are 512 by 128.
  - In 586 to 588 the u16 at entry offset 4 holds 33,280 (512 with bit 15 set). Under the entry layout above, bits 12 to 15 are the height modulo 16 (here 8), and with the byte at offset 6 they give a real height of 440. This bit is not a separate flag.
  - Resources 590 and 592 are byte-identical. Pack length on disc: 264,192 bytes (594: 133,120 bytes).
  - The front end reads a picture into one of two alternating buffers of 267,776 bytes each, and the read length it requests is 267,264 bytes, longer than a pack. The clean side should read the pack's own length. Only one picture read runs at a time (SPEC-0035).
  - These packs have segment TBP 0x2A00 and absolute sub-entry addresses (see Upload).
- **Sky domes (resources 1 to 3, and copy 0).** One texture chunk each, after the dome's shader list. Domes 1 and 2 (and resource 0): upload segment 128 by 192; three PSMT8 textures of 32 by 32, 256 by 256 and 128 by 128, and three 16 by 16 palettes. Dome 3: upload segment 256 by 128; the same three texture sizes with one 16 by 16 palette. The game reads a dome into a whole-resource buffer of 460,800 bytes, set up at boot; dome resources are 118,784 bytes (0 to 2) and 151,552 bytes (3). Their cloud materials scroll (UV mode 2, see "UV modes").
- **Resource 528 (dome layout, never loaded; SPEC-0002).** Upload segment 256 by 128; PSMT8 textures of 32 by 32, 256 by 256 and 32 by 32, one PSMT4 texture of 256 by 256, three 16 by 16 palettes and one 8 by 2 palette.

## Edge cases and error handling

- Upload segment count other than 1, a segment PSM other than PSMCT32, or a pixel block running past the chunk end: treat the chunk as malformed (none occur on this disc).
- A textured group with no usable TEX0 in state block 0: 3 groups on this disc (0, 3 and 4 of resource 528, which is never loaded). Their state block 0 is the malformed one and holds no TEX0 pair at all; their state block 1 is a normal block whose TEX0 texture and palette do match entries of the resource's texture chunk. Every well-formed top-level textured group (14,919) finds both its texture and its palette in its own chunk. Default (rewrite choice): draw a group with no TEX0 in block 0 untextured.
- For the primary GS context of well-formed groups, if the palette address does not match a PSMCT32 sub-entry in selected chunk *k*, or if *k* is >= B, decode with a gray ramp and log it. The mode-2 second context has the exceptions below.
- Mode-2 groups, second GS context (TEX0 register 0x06): five top-level groups have a texture address, palette address, or both that do not match chunk *k*. They are in resources 1148 (groups 86, 87, 89), 1247 (group 0), and 1327 (group 71); the records are duplicated in both frame-parity blocks. Two nested groups do the same for the palette only: in model sets of resource 1277, one group 1 and one group 2 (two different lists) name a second-context palette that lies in the list's second texture chunk while the group selects chunk 0 (for the group-1 list, *B* = 1, so that second chunk has no slot). The same default applies. Each unmatched address does match a texture or palette entry in another type-4 chunk following the same shader list. However, group byte 0x28 selects one texture-chunk slot, and load-time rebasing applies that slot base to both GS contexts; no separate second-context chunk selector is established. The second context is active state: mode-2 mesh packets include a pass-B tag that draws with GS context 1, and group 71 in resource 1327 is referenced by the resource's level tree and a type-13 mesh child. Thus the address words are consumed and cannot all be dismissed as dormant format residue or unused groups. The static path still does not establish which texture contents occupy an unmatched address at draw time, so the original's resolution needs a runtime check. Default if unresolved (rewrite choice): use the chunk slot selected by the group for both contexts and do not search other chunks as a fallback.
- TFX 3 and ALPHA values 0x48/0x58 are rare but real; support them or fall back to ordinary blending with a warning.
- Front-end chunks: decoding them with base 0 and their absolute addresses reads the wrong memory; use the segment TBP as the base (Upload).

- Run-time upload builder, chunk count: the formula floor(Q / 0x7FFF) + 1 can differ from the number of row chunks the height needs. A surplus chunk repeats the last row count below the picture (it is not empty), and a missing chunk leaves the last rows unsent (High; no input on disc does either). A clean upload may simply send exactly the segment's rows.
- Run-time upload builder, per-format factor: the rule gives 4 bytes per texel for every format other than the 8-bit and 4-bit indexed formats, so a 16-bit format would be sized as 4 bytes per texel. The disc uses only 32-bit segments, so this does not show on disc (High).
- Sub-texture frame addressing, zero grid: a record with zero columns or rows would divide by zero (the original divides without a guard). None occurs on disc. The clean side should treat such a record as invalid and leave the entry unchanged.
- Sub-texture frame addressing, handler lookup: the kind byte is treated as signed; a value of 0 or below, or a value with no registered handler (anything but 1 or 2), does nothing (High).
- Sub-texture frame addressing, rounding: when a texture size is not a multiple of the grid count, the cell size is rounded down and the remainder is unused.
- Sub-texture frame addressing, region-repeat bleed: the mask arithmetic is exact only when the cell size is a power of two and the cell origin is a multiple of it. A grid that does not divide the power-of-two size into power-of-two cells gives masked coordinates that bleed into neighbouring cells. Neither disc user hits this.
- Sub-texture frame addressing, frames: the variant 1 frame is the unsigned 16-bit counter, so it is never negative; it wraps from 65535 to 0.
- Variant 2, key of 6 or more: the frame is read from the limit table under key − 6 (quirk; the disc users have keys 0 to 4, so it does not show on disc). The limit table stores the limit minus one (the largest valid cell index); the frame table is read as stored, with no clamp to that limit (High).
- Variant 2 on disc: the 5 Undead Draik groups (pack 1096 and resource 1260) always show cell 0, because nothing in play writes keys 0 to 4 except the set-up that zeroes them.
- Flipbooks during a pause: under game-state code 9 the cells do not advance (the last two cells alternate, see "When it runs") while UV scroll keeps moving; on resume a variant-1 flipbook jumps to the current counter's cell.
- Skinned group with mask 0x3B and a UV mode: the UV-mode handlers place the UV slot by the mask, while program 2 reads fixed slots, so the handler would rewrite the bone-slot array. No such group exists on disc.
- Vertex program value above 6: the batch is not drawn.
- Billboard size (quirk): billboards are 1.25 times too wide and 1.071 times too tall compared with the 3D projection (see "Billboard program 3").
- UV scroll: the offset jumps when the 16-bit counter wraps (see "UV modes").
- Glow-pulse animator (id 3): its phases advance per mesh draw, not per pass.
- Material slot check: with an unchanged eye point, a matrix change that keeps any one row keeps the old camera block (quirk).

### Edge cases: material group selection and binding

- Draw selection: an index of *N* or more is reported and replaced by 0; index bits above 16 are ignored.
- Billboard binding: a negative index addresses memory before the group table. The clean side should treat it as invalid.
- Billboard binding: a null context or list writes nothing and returns 0.

## Test vectors

Synthetic values:

- A sub-entry with TBP 0x3C, TBW 4, width 32, height 17 and PSM 0x13 (PSMT8). The sampling size is 32 × 32.
- A sub-entry with width 8, height 2 and PSM 0 (an 8 × 2 palette).
- CSM1 swap, for a 256-color palette: index 8 reads linear entry 16; index 16 reads linear entry 8; index 7 reads 7; index 40 reads 48; index 255 reads 255.
- Alpha: palette alpha 0x80 → 255 (opaque); 0x40 → 128; 0x00 → 0.
- A TEX0 value with TBP 0x2C, TBW 4, PSM 0x13, TW 5, TH 5, TCC 1 and CBP 0x38 is 0x0000_0705_5531_002C. Decoding that value must give back the same fields.
- TEX1 K field 0xFC0 (12-bit) = −64 / 16 = −4.0; 0xFFF = −1 / 16.
- Upload segment word 0 = 0x0004_0000: TBP 0, TBW 4 (a 256-wide segment: bits 16–21 hold 4). Word 0 = 0x0004_2A00: TBP 0x2A00, TBW 4. Word 0 = 0x0001_2A00 would be TBP 0x2A00, TBW 1 (a 64-wide segment). In such a chunk a sub-entry with TBP 0x2A10 lies 0x10 blocks into the upload.

Taken from the disc (end to end, upload to colour):

- **PSMT8 texel from a world texture.** World pack resource 1327. The shader list's group 1 has mode 1 and a TEX0 value of 0x8000_6405_9932_0250: TBP 592, TBW 8, PSM 0x13, TW 6, TH 6, CBP 800. The group's texture-chunk slot is 0, the first type-4 chunk (starts at resource offset 4,721,200). Its segment is 256 × 256 PSMCT32 with TBP 0 and DBW 4; its pixel block starts at resource offset 4,725,312; the matching sub-entry is 64 × 64 PSMT8. Texel (4, 0): page 0, block column 0, block row 0, so block 592; in-block u = 4, v = 0 gives byte offset 32; GS byte address 151,584. That byte sits in segment pixel (164, 128), so the index is stored at resource offset 4,857,040 and equals 137. Palette lookup: 137 is 10001001 in binary; exchanging bits 3 and 4 gives 10010001 = 145, which is pixel (1, 9) of the 16 × 16 palette at block 800: block 802, byte offset 12, GS byte address 205,324. That entry is segment pixel (65, 201), resource offset 4,931,396, bytes 177, 122, 142, 128. Final colour RGBA = (177, 122, 142, 255). Texel (0, 0) of the same texture has index 36 (bits 3 and 4 clear, no swap effect) and palette entry (179, 125, 145, 128), RGBA (179, 125, 145, 255).
- **PSMT4 texel from a font sheet.** Resource 532 (front-end database), the type-4 chunk starting at resource offset 156,348. Segment TBP 0x2A00 (10,752), 256 × 512 PSMCT32, DBW 4; pixel block at resource offset 171,200. Font 0's texture value is 0x8006_3C26_2142_2A00: TBP 10,752, TBW 8, PSM 0x14, TW 8, TH 8, CBP 0x31E1 (an 8 × 2 palette). Texel (26, 7): page 0, block address 10,752; in-block u = 26, v = 7 gives r = 3, c = 1, t = 38 + 16 = 54, no flip (c odd and r div 2 = 1 agree), nibble offset 128 + 54 + 1 = 183, which is byte 91 of the block, high nibble. GS byte address 2,752,603, which is segment pixel (2, 3) byte 3, at resource offset 174,283. The stored byte is 0x2B, so the index (high nibble) is 2. Palette entry 2 is pixel (2, 0) of the 8 × 2 image at block 0x31E1, at resource offset 663,528, bytes 15, 14, 14, 128. Final colour RGBA = (15, 14, 14, 255). Texel (8, 7) of the same sheet has index 0 and palette entry (26, 25, 25, 0): fully transparent.

Count (check, on disc): in all 191 game world packs, the texture count *B* stored in each shader list is consistent with the number of texture chunks in its pack (SPEC-0006 count). The front-end pack has no shader list and one texture chunk.

### Test vectors: UV modes (synthetic N, disc speeds where stated)

- Scroll, dome group 2 (resources 0 to 3): N = 1000: pass 0 offset (0.125, 0.0625), pass 1 (−0.0625, −0.125). N = 20000: pass 0 (0.5, 0.25). Dome group 1 (0.0000625, 0): one full texture width every 16,000 passes (266.7 s).
- Scroll wrap quirk: N = 65535 gives su × N = 8.191875 for su = 0.000125 (offset 0.191875); the next pass has N = 0 and offset 0.
- Environment map, M = identity: D = (0, 0, −1), Nv = (0, 0, 1): R = (0, 0, 1), u = 0, v = 0.5. D = (0, −1, 0), Nv = (0, 1, 0): R = (0, 1, 0), u = 0.5, v = 1.0. D = (1, 0, 0), Nv = (0, 1, 0): R = (1, 0, 0), u = 0.5, v = 0.5.
- Environment map, level geometry (world space): vertex at (0, 0, 0) with Nv = (0, 1, 0), camera at (0, 10, −10). D = (0, −10, 10), D · Nv = −10, R = (0, 10, 10), R^ = (0, 0.7071, 0.7071), so u = 0.1464 and v = 0.8536.
- Pause: with variant 1, divisor 2 and limit 16, the last animated pass at N = 11 (N = 10 and 11 both give cell 5) leaves cell 5 standing through the pause; with the last animated pass at N = 10 the passes of the pause show cells 4 and 5 in turn (N = 9 and 10). The first update after the pause, at N = 100, shows floor(100 / 2) mod 16 = 2.
- Flipbook, disc values: the effect flame sheet (16 frames, 4 rows, 4 columns, divisor 2, texture 128 by 128, cells 32 by 32): N = 0 and 1 show cell 0; N = 10 shows cell 5, column 1, row 1, so the region is x 32 to 63, y 32 to 63; N = 31 shows cell 15 (x 96, y 96); N = 32 shows cell 0 again (30 cells per second, loop 0.533 s). The level pack's speckle sheet (32 frames, 4 rows, 8 columns, divisor 1, texture 256 by 128, cells 32 by 32): N = 9 shows cell 9, column 1, row 1 (x 32, y 32); N = 31 shows column 7, row 3 (x 224, y 96); N = 32 shows cell 0; at 60 passes per second the sheet runs at 60 cells per second.
- Scroll in words per second, disc values: a pass-0 speed of (0, 0.125) per pass is 7.5 heights per second; (0.00125, 0) is 0.075 widths per second, one full texture width every 13.33 s; (0, −0.015) with a second pass at (0, −0.01375) gives the two water layers 0.9 and 0.825 heights per second.

### Test vectors: billboard program 3 (synthetic)

Centre on the view axis at w = 10, so the screen centre is (2048, 2048); extents (1, 1, 0.5), a = 1, b = 0:
- c1 = (1996.8, 2073.6)
- c2 = (2099.2, 2073.6)
- c3 = (1996.8, 2022.4)
- c4 = (2099.2, 2022.4)

With a = 0, b = 1: c1 = (2048 − 25.6, 2048 − 51.2) = (2022.4, 1996.8).

A centre with C.w = 1 (or less): the whole sprite is dropped.
- Glow-pulse animator (id 3, disc data words): call 1: U offset 0.06, phase 0.2, alpha round(64 + 186 × 0.59933) = 175. Call 2: 0.12, phase 0.4, alpha 193. Call 17: U offset fmod(1.02, 1) = 0.02.
- CPU scroll (unused on disc): s = 40, N2 = 50: 50 × 40 / 4000 = 0.5.

### Test vectors: material slot check (synthetic)

- UV modes (0, 0): false.
- UV modes (1, 0), eye point moved: true.
- Eye point equal, matrix rows 0 to 3 all changed: true.
- Eye point equal, row 1 unchanged, the others changed: false (quirk).
- Eye point equal, no earlier camera block this frame for this parity: true.

### Test vectors: residency (synthetic)

Area base V. Ordinary chunk: packet A destination V, packet B destination V + 0x400; a state-block TBP of 0x40 on disc becomes V + 0x40 in block 0 and V + 0x440 in block 1.

Start with free area f = 0 and no chunk uploaded. Select a group of chunk X: X uploads into area 0, f = 1, block 0 is sent. Select another group of chunk X: no upload, block 0. Select a group of chunk Y: Y uploads into area 1, f = 0, block 1. Select a group of chunk X again: X uploads again, into area 0, f = 1, block 0. A group with no texture state: no upload, block 0.

### Test vectors: material group selection and binding (synthetic)

- Group table at base B: index 0 selects B; index 2 selects B + 1248 bytes (2 × 624).
- Draw selection with N = 4 groups: index 7 is reported and selects B (group 0).
- After the billboard binding of index 2, the 16-bit field at +68 and the 16-bit field at +148 of that group read 3 (pass-0 program 3 in both parity copies).

### Test vectors: sub-texture entries and a mip chain (disc)

- Entry size packing. Resource 504, the type-4 chunk at resource offset 9,412 (E 44, payload at 9,472): the table is at payload offset 512, the pixel block at 960 and the segment is 128 x 64 PSMCT32 with TBP 0 and buffer width 2 (32,768 bytes of pixels; 960 + 32,768 = 33,728 = the payload length). It has 8 sub-entries:
  - Entries 0, 1 and 2: the u16 at +4 is 0x0020 and the byte at +6 is 2, so width 32 and height 16 x 2 + 0 = 32; PSM 0x13. TBP 60, 44 and 36; TBW 4.
  - Entry 3: u16 0x0020, byte 4, so 32 x 64 (height 16 x 4); TBP 32, TW 5, TH 6.
  - Entries 4 and 5: u16 0x0040, byte 4: 64 x 64; TBP 16 and 0.
  - Entry 6: u16 0x0040, byte 2: 64 x 32; TBP 48, TW 6, TH 5.
  - Entry 7 (the palette): u16 0x0010, byte 1: 16 x 16, PSM 0, TBP 56, TBW 1.
- Height in the high nibble. Resource 678, the type-4 chunk at resource offset 1,978,432: entry 3 has u16 0x8008 and byte 0, so width 8 (low 12 bits) and height 16 x 0 + 8 = 8 (the nibble 8 is the height; it is not part of the width). PSM 0x13, TBP 135, TBW 8; its TEX0 value gives TW 3 and TH 3. Entries 40 to 46 of the same table have u16 0x2008 and byte 0: 8 x 2 palettes with PSM 0, TBW 2 and TH 1 (TW 3); entry 40 has TBP 613.
- Mip chain. Resource 1327, first shader list (127 groups, B = 3), group 4: mode 1, texture chunk index 0. TEX0: TBP 0, TBW 8, PSM 0x13, TW 7, TH 8, CBP 784. TEX1: LCM 0, MXL 3, MMAG 1, MMIN 4, K raw 4,016 = -80 / 16 = -5.0. MIPTBP1: TBP1 96, TBW1 8, TBP2 704, TBW2 8, TBP3 880, TBW3 8. The first texture chunk holds sub-entries at exactly those addresses: TBP 0 is 128 x 256, TBP 96 is 64 x 128, TBP 704 is 32 x 64 and TBP 880 is 16 x 32 (each half the previous size, all PSMT8). The palette at TBP 784 is 16 x 16 PSMCT32.
- Group 1 of the same list (the one in the PSMT8 texel vector above): MXL 1, so one mip level only. TEX1 K raw 4,032 = -64 / 16 = -4.0; MIPTBP1 holds TBP1 716 and TBW1 8, with TBP2 and TBP3 zero (unused). Sub-entry TBP 592 is 64 x 64 and TBP 716 is 32 x 32.

### Test vectors: wall-foot grass of pack 934 (disc)

- State words of groups 14 and 15: TEST 0x5178B and ALPHA 0x44 in both; CLAMP 4 (group 14) and 0 (group 15).
- Strip leaf (payload offset 0x0F5910, 58 vertices, 40 triangles), one cross-section:
  - foot (-1308.737, 39.360, 1124.745), v = 0.987, colour (84, 85, 92, 128), also a vertex of the fringe leaf; about 0.41 units from the nearest wall face;
  - middle (-1308.102, 39.002, 1125.356), v = 0.558, colour (103, 104, 104, 128); about 1.29 units;
  - outer (-1306.873, 39.032, 1126.541), v = 0.0255, colour (109, 110, 106, 128); about 2.99 units.
- The fringe vertex above that foot, (-1308.866, 40.412, 1124.620), v = 0.0255, is about 0.24 units from the wall face.
- Fringe leaf: 28 vertices, 20 triangles.
- Modulate check with the strip's mean texel (99, 117, 32): at the foot colour (84, 85, 92) it gives (64, 77, 23); at the middle colour (103, 104, 104) it gives (79, 95, 26). The ground's mean texel (101, 117, 32) with a colour of (103, 104, 103) gives (81, 95, 25).

## Open questions
- Resolved (R-0138; High): character models with a second pass or environment map are only the 59 attachment parts of enemy and boss model sets listed under "Characters and the second pass" (the hero's held item models, which are not character models, also have them); every character main mesh and hero outfit is single-pass, and the character shine comes from vertex program 6. The frame and eye inputs of their environment map are given in that section (the placing frame as M, E = camera position minus the character's position).

- Answered: material group choice by group index is specified in SPEC-0004.
- Resolved: group bytes 0x00 to 0xCF. They are the two grid records, the animator bytes and the two parity copies of the material record; 0x44 and 0x48 are the pass-0 vertex program and attribute mask, not culling or blend flags (see "Material record").
- Resolved boundary: the five top-level mode-2 second-context groups listed in Edge cases match texture and palette entries in other chunks of their shader list, but the group selects one chunk slot for both GS contexts. No separate context-1 selection rule exists in the data; the original's on-screen result needs a runtime check (default in Edge cases).
- Resolved: the texture-table word at offset 4 contributes the additional 48-byte record count in the packet-builder input layout; value 1 includes one record in the source-data prefix. Every on-disc texture table stores 1. The only identified caller handles decompressed startup-image buffers; no alternate value occurs on disc.
- How often the front end uploads the front-end pack (532) again over a picture (SPEC-0035). Answered (High): on every frame the menu driver draws, after the background picture (When textures are resident). Pack 532 uploads at 0x2A00 with absolute addresses and overlaps the picture area; the picture packs (577 to 677) are in "Texture contents of fixed resources".
- Resource 576 is 88 consecutive 76-sector book records, each with its own six-chunk chain and type-0 terminator. The earlier apparent extra TEX0 copies came from scanning past record 0 into the later records; no exact texture-entry TEX0 copies were found in the bytes after any record terminator. The 432-to-944 trailing bytes after each record's terminator are unused tail bytes of the last sector, left over from the build tools (SPEC-0001, Layout); nothing reads them.
- Resolved: **draw-order alpha**. The value compared with 128 is the character's fade level, not material alpha; no material sorts as translucent ("Translucency in the draw order"; SPEC-0046).
  - Resolved: **Shader-list texture-slot array and count**. The header owns the expected type-4 count at +0x1C and the texture-slot-array offset at +0x18. Both character and world-pack walkers relocate the array pointer, store each fixed-up type-4 value while below capacity, and log/drop overflow while continuing. Both walks log a final expected-versus-observed mismatch; this mismatch alone does not fail the character asset loader when its required records and capacity checks pass. The second register fix-up is the separate format-0x1B group pass gated by the group-array pointer at +0x10 (see Load-time handling, Shader list). **[High for the static loader paths]**
- Resolved: **texture-chunk destination**. Packet A uploads to area 0 and packet B to area 1 (see "When textures are resident").
- Resolved: **Shader-list registration**. There is no separate registration: the helper is the area-base fix-up itself, run when the group-array offset is nonzero, and the loader then runs the format-0x1B pass on the same condition. **[High]**
- **Chunk types not listed**: the dispatcher reports an unlisted chunk type as an error. Resolved: the type and size are logged and the chunk is skipped, and the walk continues (SPEC-0006; High).
- Resolved: **Run-time upload builder destination and reachability**. The one identified caller submits two embedded startup images before the main frame loop and uses the DBP stored in each upload segment directly (0xE00 and 0). It does not use either ordinary texture-manager upload-area base. No gameplay caller was found. The prebuilt texture-chunk packets serve the game asset path; this caller is a separate startup-image path. **[High for the identified caller]**
- Resolved: **Run-time upload builder, unit of the chunk size**. Quadwords; each chunk is whole rows (see Chunking). **[High]**
- Resolved: **Run-time upload builder, per-format factor**. The 4-bit high and low nibble formats share the 4-bit size; the 16-bit and 24-bit formats are counted at 4 bytes per texel (quirk, never reached on disc). **[High]**
- Resolved: **Run-time upload builder, base and placement**. The sole identified caller writes the DBP stored in each upload segment directly; these startup images do not use the ordinary texture-manager upload areas. No gameplay caller was found. (See "Run-time upload builder" above; High for the identified caller.)
- Resolved: **material slot check, record base**. The record is the group's material record at 0x30 (parity 0) and 0x80 (parity 1); record offsets 0x1C and 0x2C are the UV modes of passes 0 and 1.
- Resolved: **material slot check, match rule**. It compares the eye point and the four matrix rows with the last camera block of that parity (see "Material slot check").
- Resolved: **frame source (variant 2)**. The frame table at 0x36D020 is zero at boot and only an uncalled routine and the Draik Skeleton set-up (to 0) write it, so the 5 variant-2 groups of the Undead Draik (pack 1096 and resource 1260) show cell 0; keys of 6 or more read the limit table (quirk).
- Resolved: **Variant-2 parts (Undead Draik; pack 1096 and resource 1260)**. No routine reached in play writes frame-table keys 0 to 4. The only code that forms the frame table's address is the texture-animation reader, the five-band damage-stage writer (no jump, call or data word refers to it) and the Draik Skeleton set-up, which zeroes keys 0 to 4. So these five variant-2 groups show cell 0 on every tick (High). Test vector: any tick of the Undead Draik fight in pack 1096: the frame read for key 0, 1, 2, 3 or 4 is 0.
- Resolved: **Transfer-word helper**: it builds a draw tag, and its only caller is the program-3 billboard sprite packet builder (see "Transfer-word helper"). **[High]**

- Answered: the draw context that gives the billboard group index belongs to the model spec; see SPEC-0004 (mesh leaf field 0x5C, material group index).
- Resolved: **written fields 0x44 and 0x94**. They are the pass-0 vertex program words of the two parity copies; 3 selects the billboard program.
- Resolved: **material record word at group offset 0x50** (0, 3 or 7). It has no reader; the clean side ignores it (see "Material record"). **[Medium-High]**
- **Billboard program**: which effect and world-node meshes reach the three loaders that force program 3. Answered: the element layout, corner arithmetic and reject rules are in "Billboard program 3". **[High for the arithmetic; Medium-High for the users: the particle sprite batches, the far foliage sprites and the program-3 draw of SPEC-0046]**
- Resolved: **Environment-map space**: level geometry reflects in world space (M the identity, E the camera position). For placed objects M is the object's current block and E is the object's view-point vector (SPEC-0046, Placed-object draw frames). **[High for both inputs; Medium for the visible effect on placed objects]**
- Resolved: **Pack 1148 registration-desk front**: zero-based type-3 leaf ordinal 153 (one-based ordinal 154), whose stored bounds match the desk-front area, uses material group 63. The strongest desk-front candidate has bounds x = −10.747…10.377, y = 0…2.910, z = −33.292…−30.870; this is a geometric label, not an authored name. It is a one-context material selecting texture slot 1; its PSMT8 base and palette both match entries in that selected type-4 chunk: a 128×128 image at base 544 and its 16×16 palette at base 848. The slot-1 upload is 256×256 PSMCT32; slots 0 and 2 are 256×128 and 256×192. The material uses a 128×128 base-level sampling window, repeat wrapping on both axes, bilinear magnification and nearest-level bilinear minification. Its texture grid and animation fields are zero, and its mode-1 path has no per-batch region override. The separate secondary-context address exceptions belong to mode-2 groups and do not apply to this single-context material. The leaf's 60 UV pairs span U 0.7733–1.0783 and V 0.1216–0.7203, about 39 by 77 texels; repeat wrapping crosses U=1 by only about 10 texels. The palette-848 decode is an opaque gray/beige panel-and-border pattern; decoding with any other palette does not show this material. The slot-1 material selects a matched texture and palette from its own upload, and draw-side material-set selection schedules slot 1 before drawing after neighboring groups 61/62 select slot 2. Static data therefore excludes a stored sub-rectangle/CLAMP setting or broad full-page UV repeat as the cause of a visible stretch on the desk front. It does not establish the retail rendered pixels, camera visibility or room transform. **[High for material state, selected entries, UV extent and upload order; Medium-High for identifying the leaf as the desk front; final appearance remains open]**
- Resolved: **material palette**. The material uses the palette at CBP 848, not the first palette in the chunk (base 804); the panel is warm grey and beige with no green cast. The UV-window texels use 219 distinct indices; the referenced palette entries store alpha 128 and RGB ranges R 72–139, G 64–130, B 56–116. The mesh supplies 60 vertex colours with R 32–47, G 31–47, B 27–43 and alpha 128. The part uses the unlit textured program, so the GS modulates texture and interpolated vertex colour; level geometry does not receive the scene light block. Every sampled texture texel is warm-toned with R > G > B. Interpolated vertex tint can mathematically yield a green lead below 0.81 of one byte at some UV samples, but this produces only sparse one-level leads under nearest-byte rounding; it does not establish a visible green strip. Channel ratios or transparency derived from the base-804 palette do not apply to this material. Exact final pixel color still depends on the retail screen-space render and draw state; no retail capture is available. **[High for stored index/palette/vertex data and the static modulation path; final pixels remain unconfirmed]**
- Resolved: **culling**. No material field or vertex-program path culls back faces; the only rejection is the clip test of SPEC-0046 ("Per-triangle clipping in the vertex program"), and there is no far clip. **[High]**
- Answered: the world-state gate is the game-state code; see SPEC-0026, Game-state code (effect under code 9 in "When it runs"). **[High]**
- Resolved: **CPU vertex-animator enable**. Node byte +0x5E = 1 is the multi-packet leaf kind of SPEC-0004 (the 13 leaves of resource 9 that use animator 3). **[High]**
- Resolved: **program 2** is skinned and lit, not unlit. **[High]**
- Resolved: **Counter off-by-one**. The counter is raised by 1 and then sent to the vector unit as the very last step of a main-loop pass, after the pass's geometry is already in the draw chain, so the new value reaches the vector unit only after that geometry has run. Pass *k* (k = 0 for the first pass after boot) therefore draws with N = k in both the scroll mode and the flipbook cell choice, and the first pass sees N = 0. Test vector: at the end of the first pass the counter becomes 1; the second pass scrolls with N = 1 and a flipbook of divisor 2 shows cell 0, the fourth pass (N = 3) cell 1. **[High; only the scroll offset of the very first pass rests on the vector-unit memory being zero at boot, default 0]**
- Answered: the faded-character composite (buffer size, placement, depth) is specified in SPEC-0046.
