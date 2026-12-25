# SPEC-0004: Static models and meshes

- Answers: D1049; R-0004; R-0109 (Roberta type-33 block and visible outfit geometry); R-0126 (Roberta head leaves, the program-6 head dome with alpha 0, and the head cover with the chains at rest); R-0128 (the head dome is drawn solid: program 6 is drawn with texture function highlight 2, so its vertex alpha is an additive amount and not an opacity); R-0119 (type-29 second-table count, offset, stride and shared-model handle interpretation); R-0138 (a two-pass character part); proactive (open close-out); proactive (open question sweep, collision and pickup); proactive (open question sweep, rendering); proactive (draw program read); R-0280 (the aim marker star model, role 29 of resource 9; answered from the code and disc data); R-0290 (one skin path for every model; how the Sludgy's stretched poses draw); R-0289 (type-3 nodes of level trees: not nested; which block gates the second world's tree); R-0285; R-0283; G-017 (two-pass held item models); whole-area pass 2026-11-28 (whole-area check); correction pass 2026-11-28 (hero model draw height); correction pass 2026-11-29 (attach offset lanes); correction pass 2026-11-29 (zero skin weights and disc examples); D165; D187; D771; D781; D813 (R-0377); D957; D986; D994
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: per section. Container, node tree, packet and vertex layouts, strip rule, bounds and material binding: High. Load status of mesh resources: Medium (per line). Load-time handling of type-8 containers: High, including what each child code stores. World placement: High for the level mesh, Medium-High for placed objects. Vertex program choice, batch tag fields, two-pass batches, skinning arithmetic, the absence of back-face culling and multi-packet leaves: High. Vertex colour scale: High; unlit overflow: Medium-High; lighting: Medium-High (the light model is in SPEC-0046). Vertex pass size (128 positions per pass): Medium-Low. Coordinate handedness: High. Type-33 block: High, including the facing flag, the triangle indices and the bank index mapping. Packet pointer relocation at load time: High. Item model registry key and the disc id mapping: High. Attach-point table and per-frame attach matrices: High; attach-point roles: High.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (guesses) Two-pass note narrowed to character models; held item models can be two-pass.
- (correction pass) Test vector of a real mesh leaf: the batch is layout C (lit, no skin weights), not layout A
- (correction pass) Item model registry key: the registered-root rule also covers every model registered under a global id, with counts; the zone column at the top of such a tree never hides the model
- (correction pass) Edge cases: what the loader does with an incomplete, ninth or malformed character model set (none on disc)
- (correction pass) Packet, counting basis: the trees of the breakable records are named as left out of the totals, with their own count
- (correction pass) Skin weights do not always sum to 1: 1,244 disc vertices have all three weights 0 (whole triangles, hidden in the near state, on bone 0 in the far state), and 28 of them have zero normals.
- (correction pass) Load status: the remaining mention of 13 water leaves now says glow-pulse leaves.
- (correction pass) Disc corrections: two leaf boxes are not exact; the decoded-leaf example's triangle pattern (not every third vertex); the type-33 example's two bent side faces and rounded distances; the 0.1 to 3.3 height span holds for the heroes only.
- (correction pass) Zero skin weights: resource 1315 (292 vertices) was missing from the list of the 1,244.
- (correction pass) Unlit overflow: the reddish 1.2 scale wraps 27 level vertices (red 214 or more), not 30; red 213 still gives 255.
- (correction pass) Program-6 texture function: the 145-group count covers only groups outside the type-32 containers; 62 nested groups are the same.
- (correction pass) Mesh-leaf unused floats: the quoted counts covered only container and standalone leaves; counts for all 105,368 leaves added.
- (correction pass) Standalone type-13 chunks: the seventeen non-group LOD targets are all mesh leaves.
- (correction pass) Placed objects second table: its entries are offsets from the start of that table (not from the payload start), each naming a breakable record with record-relative offsets; the pack 735 example record is at file offset 0x170230, not 0x10960.
- (correction pass) Where it lives: the mesh-container row counted only top-level type-8 chunks; nested counts added.
- (correction pass) Placed objects: the +0x0C0 matrix is only the rest matrix; the drawn matrix at +0x100 multiplies its axes by the scales at +0x140 (not 1 in 1,075 objects) and is then driven by the motion pose; objects start hidden. The old text said to apply the stored matrix exactly.
- (correction pass) Attach-point matrices: corrected where the root rows come from (motion record rows and world position, then the render object's copy and root matrix), not the hero's lagged follow point.
- (correction pass) Batch, tag, layout, program and skinned-vertex totals restated on a stated counting basis that includes nested model sets (the old figures left them out or could not be reproduced); the never-drawn mismatch batches are 52, not 26; five layout-A batches use the unskinned lit program.
- (correction pass) The boot load of resource 9 is confirmed (its models register from id 283).
- (correction pass) The 13 CPU-animated leaves of resource 9 are Tor's Mote glow models, not water.
- (correction pass) Character colour slot: the grey-only vertex colour statement now applies to untextured parts on slots above 0; slot-0 untextured parts mostly carry their own hue.
- (correction pass) Attach-point matrices: same correction for the fourth offset value.
- (correction pass) Packet header is 32 bytes in two-pass packets; some one-tag layout batches also carry doubled UV arrays; smallest batch is 3 vertices; placed-object count runs from 0 to 723; one placed object is mirrored and three are more skewed than stated; some level and placed batches turn alpha blending off (PRIM 0x21C) and must draw opaque.
- (correction pass) Some standalone model chunks link their detail level straight to a mesh leaf; the size record's fourth value is not always 1.0; 18 degenerate shadow triangles have zero normals.
- (correction pass) Type-33 triangle index word: confirmed in every triangle on the disc, not only two units.
- (correction pass) Type-33 unit sphere centre raised to High (the stored radius is the exact largest distance from it to any hull point); vertex-pass size step labelled High for caller and data.
- (correction pass) Packet of the 13 pulse leaves: word 0 is the vertex count (not a quadword count of 0); the four small tables and the two draw packets are described (colour offsets, neutral colours, texture offsets, original texture coordinates) with the per-vertex write the animator makes; confidence raised for the relocation of these packets.
- (correction pass) Node offsets in a placed object's mesh count from the mesh's own type-12 payload.
- (correction pass) Every engine routine of models and meshes compared with the text. Added: how one model set is read (order of its pieces, dropped textures, first child is the main mesh, roles 10 to 20 to attachment slots, a refused set takes no number). Replaced the Low section on draw pages, which was wrong, by the two real limits of the draw list: 50 tinted colour records per frame (a 51st still passes, later tinted colour changes are skipped) and 15,999 queued items per frame. The open question on draw pages is resolved.
- (correction pass) Type-33 triangle facing flag was reversed: 1 means facing away from the light (extruded cap), 0 means facing it.
- (correction pass) Pet packages are also loaded when a fed wild petpet joins.
- (correction pass) Labels raised to High: bone counts and bank index, dome and outfit loads, packet relocation, handedness, child roles, type 2001 pointer.
- (correction pass) Character draw mask: a record mask of 0 or -1 is ignored, not ORed with the region's word.
- (correction pass) Labels raised to High: registered root of an item model, attach-point roles, pass-byte order, unread neutral colour table.
- (whole-area pass) Noted that the Draik model is made only of five layer groups, so its stage mask hides parts of it.
- (R-0283) Corrected the material bucket order: within one shader list the texture chunks draw in index order, not in the order of first use (R-0283).
- (R-0285) Attach-point table: point 7 is also a character's default target point for lock, camera and aim, so it moves with its bone.
- (R-0289) Type-3 node: never nested in level trees; the second world's tree is gated in the current grid's block keyed by that world.
- (R-0290) Added that every model uses one skin path with no bone or stretch limit, and how the Sludgy's stretched poses and opaque materials draw.
- Corrections from the 2026-11-14 verification pass that had not reached that copy (each statement was re-checked against the game then). Sections: Mesh container (chunk type 8); Node tree.

## Summary

All drawable geometry is stored as **node trees**: hierarchies of group nodes and mesh leaves with exact bounding volumes. Each mesh leaf owns one **packet**, a prebuilt PS2 vector-unit (VIF) command stream. It holds a series of triangle-strip **batches** of at most a few dozen vertices each. A batch stores its vertex attributes as separate arrays (all positions, then all colours, and so on), and the order of the arrays identifies which of three vertex layouts it uses. A per-vertex flag says whether that vertex completes a triangle. Each mesh leaf names one material group from the shader list (SPEC-0003), which supplies its textures, its blend state and the vertex program (unlit, lit, or skinned and lit) of each pass. Level geometry is stored in world coordinates. Characters, props and placed objects are stored in their own model space and placed by a 4 × 4 matrix. Held items (weapons, shields and other carried items) are standalone model-space trees registered by item id and placed on one of nine per-character attach points. With this spec the clean side can turn every mesh on the disc into indexed triangle lists with positions, normals, UVs, colours and skin weights, and draw a static level.

## Where it lives on the disc

Node trees are found in four places, all inside IDM chunk files (SPEC-0002):

| Where | Chunk | Space | Seen on disc |
| --- | --- | --- | --- |
| Mesh container ("core object") | type 8, whose children are type-13 (or type-12) chunks, each one node tree | model space | 214 top-level type-8 chunks with 1,459 children (191 in world packs); another 1,339 inside model sets, 182 of them in model sets nested in type-32 chunks, with 1,652 children (1,553 chunks and 3,111 children in all) |
| Level display tree (world packs) | type 3, payload is one node tree; the u16 at chunk header byte 14 picks one of five display-tree slots (above 4 counts as slot 0; SPEC-0006) | world space | 191 world packs |
| Placed objects (world packs) | type 29, each object holds an inline node tree | object space + matrix | 121 packs, 3,524 objects |
| Instanced meshes (world packs) | type 20, each record holds an inline node tree | object space + per-instance matrix | 23 packs, 1,265 instances |
| Standalone type-13 chunks (resources 544–575, the held-item display models, and resource 7) | type 13, one node tree per chunk (see "Standalone type-13 chunks") | model space, placed by an attach-point matrix, a held-entry or world-item matrix, or the item showcase | 65 chunks, 208 mesh leaves |

A model set (chunk type 18 with children; SPEC-0002) groups one model's pieces as its own chunk chain: shader list (2), texture chunks (4), skeleton table (a flat type-18 chunk; SPEC-0005), mesh container (8), and, in 571 of the 1,339 model-set wrappers that have IDM children (43 %), a type-33 chunk (see "Optional per-model block (type 33)"). The character outfit resources 504–519 use the same pieces as a flat top-level chain: 2, 4, 18, 8, 33.

**Reading one model set (High).** The region loader walks a wrapper's children in file order. The shader list is prepared when it is met. Texture chunk *i* of the wrapper (counted from 0) becomes texture *i* of that list; a texture chunk that comes before the list, or at or beyond the list's own count, is counted but dropped with a message. The bone table, the type-33 block and an effect-definition chunk (type 34; none in a wrapper on disc) are noted. In the mesh container the first child is always the main mesh, whatever its role id; each later child goes to attachment slot role − 10 when its role is 10 to 20 and is ignored otherwise. A child chunk of any other type stops the walk with a message. At the end the set is stored only if it has a bone table, a main mesh and a shader list, and only as one of the first eight. A set that fails either test is reported and takes no number, so the sets after it would move down by one. On disc none of this happens: all 1,339 wrappers with children have the three pieces and one mesh container, whose first child has type 13 and role 1, and store the list before the textures. In 7 of them the number of texture chunks differs from the list's count, which by itself only prints a message.

**Character regions keep their materials inside the model sets (High).** A character region (a resource with a type-36 table; 575 on disc) has no top-level shader list, texture chunk, mesh container or type-33 block. Its chain is the skeleton and animation chunks 22 to 27, then the model sets, then the type-36 table. Every top-level type-18 chunk of a region is a model-set wrapper (1,157 in all; 10 regions have none, one has 8). A kind-3 record's model-set index (SPEC-0006, data +0xA4) is the position of its wrapper among the region's top-level type-18 chunks in file order, counted from 0, and at most 7. Inside a wrapper the children come in this order: shader list, its texture chunks (their count is the list's own count B), the flat bone table, the mesh container and, in some, a type-33 block. The texture chunks of a wrapper belong to the wrapper's own shader list in file order; no other list is searched. A reader that looks for the shader list and textures at the top level of a region, as it can for an outfit, finds none, and then every part of every region character is drawn with no material: no texture and no colour. This is the first thing to check when region characters are white and untextured while the heroes (flat outfit chain) are fine. All 1,157 wrappers and all 16 outfits have a type-13 first mesh child, which is the condition for the per-part colour slots (SPEC-0040, Behavior 26, item 9).

## Layout

All values are little-endian. Offsets inside a node tree are **relative to the start of the payload that holds the tree** (the payload of the type-13/12 child or of the type-3 chunk; a placed object's mesh is such a type-12 chunk inside the type-29 payload, and its node offsets count from that type-12 payload, not from the type-29 payload). Offset 0 means "none".

### Mesh container (chunk type 8)

- The payload starts with 0, 8 or 12 zero bytes (the chunk's extra-header length E), then a chain of child chunks of type 13 (or 12), back to back, then a 16-byte IDM end marker (type 0).
- Each child's header bytes 14–15 hold a u16 **role id**. The child payload is one node tree with its root at payload offset 0.
- 64 type-8 chunks on the disc have no children (just the end marker). They are empty slots in world-pack chains; skip them.
- A character's main mesh is the first child. Later children with role ids 10–20 are optional extra parts that the game attaches by role. World packs register each child (other than role 401) under its role id as a **global model id** of the shared common-object registry: id 0 to 97, 98 to 190, 191 to 282 or 283 to 322, with the index inside the range being the id minus the range start (an id above 322 registers nothing, though the child is still relocated). Role 401 is the separate special path: its tree is relocated with no shader list (so no CPU vertex animator is ever bound to it) and is held as the world's single special model instead of being registered. A child of chunk type 1 is skipped silently; a child of any other type besides 12 and 13 is reported and skipped. The models are then found by id: item models (SPEC-0021, Item model registry), flowers and other placed models (SPEC-0028, section 16) and the model particles of effects (SPEC-0034, section 2.3). Across the world packs, 150 distinct role IDs occur: ordinary IDs run through 282, plus the separate special role 401. The same ordinary ID in two packs is the same model slot. Role meanings for character containers are in Child role dispatch below.
- **Load-time handling (High)**: when the world loader reaches a type-8 chunk, it walks the child chain. For ordinary type-12/13 children it applies the node-tree pointer fix-up to the child payload using that payload as the relocation base and passes the current shader list for mesh-leaf material handling (SPEC-0003). The fix-up applies to the child node tree; the type-8 container header/pad is not itself relocated by this handler. Empty containers are skipped. The walk order and the other chunk handlers are in SPEC-0006.
- **Child role dispatch (High)**: the book-page loader (the page models of resource 576, SPEC-0024, Book records; not the outfit loader) walks type-13 children inside the type-8 container and reads each child's role ID from header bytes 14–15 (+0x0E), separately from the child's chunk type at byte 4. It then acts on that role ID:
  - code 0: stores the child's 16-bit field at offset 0x5C (the group index) at page record +0x248. In a mesh leaf that field is the material group index (above); in every page record it is the paper picture's group (Resolved; High). The field is read from the child's mesh leaf, found by following first children down from the child's root.
  - code 100 (0x64): stores the child's node at page record +0x3c and its group index at +0x244. The child is the curved page sheet.
  - code 200 (0xC8): stores the child's node at page record +0x40. The child is the decoration mesh.
  - code 400 (0x190): stores the group index at page record +0x258, and copies 8 bytes from offset 0xE0 of that material group record (0x270 bytes, SPEC-0003; the group table is at +0x10 of the shader set) to page record +0x1b0 (High for the offsets).
- **Types 2000 and 2001 (0x7D0 and 0x7D1)**: the dispatcher links pointers and runs a fixup step for each of these two chunk types: 2000 only stores a pointer (page record +0x1a0); 2001 stores a pointer (+0x1a8), makes its word at +0x10c an absolute address, and points its first word at the field at page record +0x1b0 (the 8-byte value of code 400 lives there; High). They are the book text and book glyph layout chunks of resource 576. See SPEC-0024, "Book records", for their layouts.

### Node tree

Every node starts with an 80-byte common header:

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| 0x00 | 4 | u32 | Node type: 0 = group, 3 = group with a visibility selector, 4 = group with a distance cull, 1 = mesh leaf |
| 0x04 | 4 | f32 | Cull distance squared (see Behavior). 1e8 means "never". |
| 0x08 | 4 | f32 | Bounding-sphere radius R |
| 0x0C | 4 | f32 | 0 |
| 0x10 | 12 | 3 × f32 | Bounding-box minimum corner (x, y, z); +0x1C is 0 on disc (the node's box test writes 1.0 into it each time it runs, so it reads 1.0 at run time; High) |
| 0x20 | 12 | 3 × f32 | Bounding-box **size** (not the maximum corner); +0x2C is 1.0 except on some character mesh-container nodes (values 0.467 to 2.0) and two instanced-mesh nodes (0), so do not rely on it or use it as a size |
| 0x30 | 12 | 3 × f32 | Bounding-sphere centre |
| 0x3C | 4 | f32 | R squared |
| 0x40 | 4 | u32 | Offset of first child |
| 0x44 | 4 | u32 | Offset of next sibling |
| 0x48 | 4 | u32 | Offset of parent |
| 0x4C | 4 | u32 | Serial number; not needed |

Bounds are in the same space as the vertices below the node. They are exact: for every packet-kind-0 mesh leaf but two, the box equals the extent of its own vertex positions (the two, one level-tree leaf of resource 793 and one placed-object leaf of resource 1217, store a size that is larger by less than 0.005 on one axis), and the sphere is tight in every such leaf (the farthest vertex lies at R). For group nodes, they cover all descendant vertices. All 8,519 checkable nodes match.

Node sizes and extra fields:

| Type | Size | Extra fields |
| --- | --- | --- |
| 0 | 0x50 | none |
| 3 | 0x60 | +0x50 u32: **zone column** (only the low byte is used). In a level display tree the node and its whole subtree are drawn only while the zone-visibility query of SPEC-0006 (Binary grids) passes for this column with the active block (key −1; for the second world's tree that is the block of the current grid keyed by the second world's id); the query passes when no grid is loaded. Type-3 nodes are not nested: each of the 74,821 level-tree leaves has exactly one type-3 ancestor. 1,232 type-3 nodes occur in the level trees: the column is 0 in 175 of them and 1 to 73 in 1,057 (115 packs). It is not an always-visible selector, because column 0 is an ordinary column of the matrix. In all 120 packs that have a zone grid, every type-3 column is below the width of the grid's block 0; the 72 packs without a grid have only 0. +0x54..+0x5F zero |
| 4 | 0x80 | +0x58 f32: fade length F (0 or below = no fade); +0x5C u32: story-layer flags, a 32-bit mask (not u16; 0 in 19,445 of the 19,659 type-4 nodes of the level display trees; the layer rule is in SPEC-0046, Culling); +0x62 s8: **pass byte** (0 to 3 on disc; in the 19,659 level-tree type-4 nodes: 0 in 7,143, 1 in 4,649, 2 in 5,157, 3 in 2,710; the sky dome's translucent layer uses 2). In the level draw it chooses which of four ordered sub-lists of a material bucket the leaves below the node join (below, Drawing a node tree); +0x64 f32: fade end distance E; +0x70, +0x74, +0x78 u32: three more child offsets. Only the +0x78 link is ever non-zero on disc and only that link is walked. F and E give the distance fade of SPEC-0046 (Fade level quantizer and draw colour scale); the layer flags gate the subtree (SPEC-0046, Culling; in character models they are matched against the character draw mask, below); the other bytes are not read |
| 1 | 0x90, followed by its packet | see below |

Mesh leaf (type 1) fields after the common header:

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| 0x50 | 4 | u32 | Offset of the packet. It is always this node + 0x90. |
| 0x5C | 2 | u16 | **Material group index** into the shader list's groups (SPEC-0003). Always below the group count. |
| 0x5E | 1 | u8 | Packet kind: 0 = one packet (all but 13 leaves), queued with the number of tags per batch taken from packet byte 0x0D; 1 = CPU-animated, double-buffered leaf (see "Multi-packet leaves"); 2 = a raw vertex-program record, sent whole by its quadword count (none on disc). Any other value is treated like 1. |
| 0x64 | 4 | u32 | Total vertex count over all batches |
| 0x68 | 4 | u32 | Number of batches |
| 0x6C | 4 | u32 | 1 |
| 0x70 | 32 | 8 × f32 | **Not read by anything** (High): the level draw, the character draw, the held-item draw, the packet submit, the relocation pass and the vertex programs use only the packet offset, the material group index and the packet kind of the leaf. The values look like an exporter bound: a unit axis x, y, z with an angle in 0 to π (the angle is the fourth float), then a point x, y, z and a fourth float that is 0.5 in 101,705 of the 105,368 leaf occurrences on disc (812 resources). The axis has length 1 in every leaf; the angle is 0 in 1,937 leaves and at least 3.14 in 3,012; the point lies inside the leaf's bounding box (within 0.001) in 72,378. (For the 21,503 mesh-container and standalone leaves alone, in 771 resources, the same four counts are 20,595, 231, 63 and 15,189.) A rewrite may skip these 32 bytes and draw identically |

In a type-3 level tree, nodes are stored back to back, each mesh leaf followed by its packet. Walking the links reaches every node.

### Standalone type-13 chunks

Top-level type-13 chunks are mesh containers outside any type-8 container. There are 65 of them: one in each of resources 544–575 (32 chunks, each followed by bytes that are not chunks), and 33 in resource 7, which also holds a type-2 chunk before them and a type-4 chunk after them. In resources 544–575 the extra-header length E is 0. In resource 7 the first type-13 chunk has E = 12. The payload starts at chunk + 16 + E, and node offsets are payload-relative, as above.

Each payload is a node tree:

- The root is a group node (type 0) at payload offset 0, with cull value 1e8.
- Its first child is a visibility group (type 3). That group's first child is an LOD group (type 4).
- The LOD node's child offset at +0x78 leads to a second group node (type 0) in 57 of the 65 chunks; its children are mesh leaves (type 1), in 20 of them together with further group nodes, linked by first-child and sibling offsets. In the other 8 chunks the +0x78 link leads straight to a single mesh leaf. Each leaf's packet is at leaf + 0x90, as above.
- Some chunks hold a second LOD group in the upper part of the tree.

A walk from payload offset 0, following first-child, sibling and LOD child links and marking each node and packet, covers every payload byte of all 65 chunks (nodes and packets), with no uncovered bytes and no errors. There are 208 mesh leaves in total: 2 to 8 per chunk in resources 544–575, and 1 to 4 per chunk in resource 7. Every leaf uses packet kind 0. Across the leaves: material group index 1 to 180 (174 distinct values), vertex count 8 to 392 per leaf, batch count 1 to 9, and packet quadword count 15 to 1,141.

Resource 7 is loaded at boot as part of the item data (see "Load status of mesh resources"). Resources 544–575 are the held-item display models, loaded at run time by the item display slots (SPEC-0002 for the resource rule, SPEC-0021 for the slots).

Materials of resources 544–575 (High): these resources have no shader list of their own. When a display slot finishes loading one, it fixes the tree up against resource 7's material list, and every held-item draw uses that list (SPEC-0046, Held items and character attachments). Their mesh leaves use material group indices 1 to 5 and 74 to 180 of resource 7's shader list, which is loaded at boot. Resource 7's own 33 containers use indices 6 to 73; resource 575 also uses 6 to 8 and 35 to 39, shared with resource 7's containers. Both sets fit inside resource 7's list (112,996 bytes, about 181 groups of 0x270 bytes). So the clean side resolves a leaf's material group index in any of 544–575 against resource 7's shader list and its texture chunk.

Test vector: resource 544 holds one chunk of size 10,848 (payload 10,832 bytes).
- Root group at 0, first child at 0x50.
- Visibility group at 0x50, first child at 0xB0.
- LOD group at 0xB0, with its +0x78 child at 0x130.
- Group at 0x130, first child at 0x2410.
- Mesh leaves at 0x2410, 0x11D0 and 0x180, linked as siblings. The leaf at 0x180 has its packet at 0x210, with quadword count 252.
- The walk covers 10,832 of 10,832 payload bytes.

Confidence: High for the layout and the coverage; Medium for the node types of the upper tree, which are taken from the node format above.

### Item model registry key (High)

Every standalone type-13 tree is kept in the item model registry (SPEC-0021) under an item id. When a tree is registered, the registry keeps not the root but a node found by descending first-child links from the root: it stops at the first node that has two or more children, or that is a type-4 (LOD) or type-1 (leaf) node. That node becomes the registered root and its parent link is cleared. If the node it stops at is a type-3 node (it has two or more children), its type is reset to 0, which turns off its visibility selector. For the usual chain (root group, one type-3 group, one type-4 LOD group) the registered root is therefore the LOD group, and the groups above it are never drawn (High). A tree with no such node is registered unchanged under its own root, and a diagnostic is printed. **The same rule applies to every model registered under a global id (High):** the world-pack children of type-8 containers (Mesh container; role 401 excepted), resource 9's models and the boot models. Of the 1,417 such children in the world packs and resource 9, 1,329 keep their type-4 node (with one type-3 group left out above it), 81 keep a type-3 node with several children, which becomes type 0, and 7 keep a type-0 group with several children. So the zone column at the top of such a tree never hides the model; a rewrite that tests it would make placed models vanish in some zones. The id comes from the chunk header's u16 at byte 14 (+0x0E), the same header field that holds the role id of a type-8 container's children:

- **Run-time models (544–575).** When an item display slot finishes loading one of these resources, it checks that the chunk type is 12 or 13 (otherwise the slot stays empty) and registers the model under id = header u16 + the slot's id base. The base is 98 for the weapon slot and the shield slot, and 0 for the fixed slot and the world-item slot.
- **Boot models (resource 7).** The 33 containers are registered at boot under id = 98 + header u16.

Header values on disc, and the ids they give:

| Resources | Header u16 | Slot (base) | Registry ids | Items |
| --- | --- | --- | --- | --- |
| 544–551 | 0–7 | weapon (98) | 98–105 | Tor's swords |
| 552–559 | 13–20 | weapon (98) | 111–118 | Roberta's wands |
| 560–564 | 8–12 | shield (98) | 106–110 | shields |
| 565–574 | 50–59 | world item (0) | 50–59 | potions |
| 575 | 36 | fixed (0) | 36 | Rope Gun |
| resource 7 (33 models) | 37–41, 47–49, 51, 52, 54, 55, 57, 58–75, 77, 83 | boot (98) | 135–139, 145–147, 149, 150, 152, 153, 155, 156–173, 175, 181 | boot item models (156–173 are the Motes; 175 is the treasure map) |

So each run-time model registers under its own item id. In resource 7 the containers are stored in the order 47, 48, 49, 51, 52, 37–41, 58–75, 77, 83, 54, 55, 57, not in id order.

Slot buffer sizes (bytes): weapon 51,200; shield 47,104; fixed 20,480; world item 61,440. Each loaded resource fits its slot's buffer. The slot rules (when each slot loads, unloads and reloads) are in SPEC-0021.

### Load status of mesh resources

Facts about which mesh-bearing resources the game loads. "Reached" packs are the world packs that can be entered from the new-game start (SPEC-0006, Reach). SPEC-0006 gives 174 of 191 packs as reached, and the world-pack and character-region counts below use that reach (all but 15 world packs and 2 packs of a closed pair are reached). A character region is one of the resources stored after its world pack (SPEC-0006); it is loaded only by a region-slot load (SlotLoad) in a level script module. A region named only in a slot-buffer reservation (SlotCreate) is not loaded (SPEC-0006, Region slots).

- **Standalone containers.** Resource 7 holds 33 standalone type-13 containers and is loaded at boot as part of the item data (High). Resource 9 (a shader list, a type-8 container of 38 models, a type-34 effect-definition chunk and two textures) is loaded at boot as well, by the same item-data loader, which registers its models under the common-object ids that start at 283 (High). The 32 standalone type-13 containers in resources 544–575 are held-item display models, loaded at run time by the item display slots (SPEC-0002 rule; High). Resource 575 (the model of item 36) loads on the hero's first update; 544–564 load when the weapon or shield is equipped; 565–574 load when a potion is spawned as a world item. They are not unused.
- **Which models carry animated materials (High for the data).** Resource 9's 38 container models (roles 0 to 37) and the 50 type-12 children inside its effect-definition chunk draw with resource 9's own shader list (123 groups). Role 29 (registry id 312) is the star outline of the right-stick aim marker (one flat leaf of 48 vertices and 32 triangles, extent about 1.99 square, unlit white texture of group 6; SPEC-0033, Behavior 23; R-0280). Four of the 38 models use a scrolled material: roles 2, 30, 31 and 33 (a white bolt, a dust band, an ember column and a purple bolt; SPEC-0003, "Effect model particles"). Roles 16 to 28 are the 13 leaves with the CPU alpha-pulse animator (Tor's weapon and shield Mote glows; SPEC-0034 section 12), not water. Of the 50 effect children, 9 use scrolled materials (some with two groups), and one of the 9 also uses the flipbook flame sheet. Resource 7's shader list has 16 scrolled groups (speeds 0.001 to 0.0275 per pass): 11 are used by resource 7's own models and 5 by held-item or potion models of resources 559, 565, 570, 571 and 574. In level packs the scrolled materials sit on level display-tree leaves (SPEC-0003 counts: 445 groups in use over 112 packs), on leaves of placed objects (the small additive glow object, the speckle flipbook object, the lightning columns) and, once, on a leaf of an instanced mesh. No leaf of any model has a nonzero CPU animator byte except those 13 glow-pulse leaves.
- **Sky domes.** Resources 1–3 (a shader list, a mesh container with two mesh children, a texture chunk) are the sky domes; one is loaded on every world load, chosen by the world's slot index (SPEC-0002; High). Resource 0 is a byte copy of domes 1 and 2 and is never selected (High). Resource 528 has the dome layout (a mesh container with 13 mesh children) and no loader (High; SPEC-0002, Resources with no known loader).
- **Outfit chains** 504–519 are loaded in play by the outfit routine (base number plus an offset from the equipped item; High, SPEC-0002).
- **Character regions.** Of the 555 character regions stored after world packs, 436 are loaded in play by a region-slot load in a reached pack's level script, 59 only by scripts of packs that are not reached, and 60 by nothing. Every branch that reaches a load call counts (in pack 909 one call receives eight region indices from eight branches). Never loaded, for example: 700, 731, 817–821, 848, 915, 958, 1048, 1060, 1109, 1349 and 1383. Loaded only from a pack that is not reached, for example: 1304 and 1309 (named in a reached pack's reservation, but loaded only by pack 1259). Confidence: Medium for the counts (reach basis above); High for each script's region set.
- **Pet packages** 534–543 (one character each, for pet kind k at 534 + k) load only when a pet of that kind is activated: a saved pet restored at a load, or a wild petpet that the hero feeds and that joins the party (High; SPEC-0002).
- **Totals.** Of the 926 resources that hold a texture, a mesh or a skeleton (SPEC-0002):
  - 646 load in reached play: 174 world packs, 436 character regions and 36 fixed resources (among them the sky domes 1–3 and the item-36 model 575).
  - 132 fixed resources load when a play condition holds: 544–574 when the item is equipped or spawned in the world, and the front-end pictures 577–677 when their screen is opened (SPEC-0002). For 13 of them no route in reached play is established: 547, 551, 552, 553 and 562 belong to items that have sources only in packs that are not reached on SPEC-0021's own, narrower reach basis, and 589, 592 and 595–600 belong to front-end screens with no known route (SPEC-0035). Which of the area-map pictures 601–677 are shown depends on each area's map id.
  - 10 load only with a saved pet (534–543).
  - 61 load only from packs that are not reached (2 world packs, 683 and 1003, and 59 character regions).
  - 77 have no known load route: 15 world packs, 60 character regions, and the fixed resources 0 and 528.

  A coarser grouping of the same 926 resources gives 642 reached, 10 with a saved pet, 61 from packs that are not reached and 213 other. It differs from the classes above only in where it puts the 132 condition-loaded fixed resources and the fixed resources 1–3 and 575: it counts them as "other" (642 = 646 − 4; 213 = 77 + 132 + 4).

  Confidence: High for the per-resource content; Medium for the load classes (the world-pack and region counts use the 174-pack reach, an upper bound for play).

The clean side loads resources only on request, so these facts do not change any loader; they tell a tool which models it will never see in normal play.

### Packet

A packet is a header followed by a VIF command stream. The header holds the first batch's GIF tags, 16 bytes each, as many as byte 0x0D says: 16 bytes in a one-pass packet and 32 bytes in a two-pass packet, whose second tag (PRIM 0x05C) sits at packet offset 16. The VIF stream starts right after the last header tag (offset 16 or 32); reading codes from offset 16 of a two-pass packet takes tag bytes as commands (High; all packets on disc). The packet's total length, header included, is its quadword count × 16.

| Offset | Size | Meaning |
| --- | --- | --- |
| 0x00 | 16 | A GS GIF tag (public GS documentation) for the **first batch**: NLOOP (bits 0–14) = the first batch's vertex count; EOP (bit 15) = 1; PRE (bit 46) = 1; PRIM (bits 47–57); FLG = 0 (packed); NREG (bits 60–63) = 3; REGS (bits 64–75). |
| 0x02 | 2 | u16 **quadword count of the whole packet**, header included. It is stored in bits 16–31 of the tag, which the GS ignores. |
| 0x04 | 1 | u8 slot size N (tag bits 32–39): the number of entries in each attribute array of the batch, equal to the batch's vertex count |
| 0x05 | 1 | Bits 0–3 (tag bits 40–43): record kind, 4 (batch) in every batch tag on disc. Bit 4 (tag bit 44): "more passes follow". Bit 6 is the GS PRE bit. |
| 0x0C | 1 | u8 data offset (tag bits 96–103): quadwords from the tag to the first attribute array; 1 normally, 2 in two-pass batches |
| 0x0D | 1 | u8 number of GIF tags per batch: 1 normally, 2 for meshes whose material is mode 2 (two passes) |

The tag is also the vertex program's record header: the bits the GS ignores (bytes 0x02, 0x04, 0x05 bits 0–4, 0x0C and 0x0D) carry the fields above. All batch tags on disc have record kind 4. Counting basis for this spec's batch totals unless a line says otherwise: every mesh leaf of packet kind 0 reached by walking every node tree (type-8 container children, including those in model sets nested inside type-32 chunks; level trees; placed objects; instanced meshes; standalone containers; and the type-12 trees inside resource 9's effect chunk), once per resource that holds it. The 1,980 trees of the breakable records (Placed objects, second table; 4,696 more leaves) are not in this count; they follow the same layouts without exception, always in layout B with program 0 or layout C with program 1 or 4. That gives 105,355 leaves and 466,650 batches, equal to the sum of the leaves' batch-count fields; 4,390 of the batches have two tags, the first with the "more passes" bit (471,040 tags in all). A batch carries no choice of vertex program: the program comes from the pass's material record (see "Vertex program").

PRIM and REGS values seen:

- **Textured**: PRIM 0x25C (triangle strip, Gouraud shading, texture on, alpha blending on, context 2) or PRIM 0x21C (the same with **alpha blending off**), both with REGS ST, RGBAQ, XYZ2. Used exactly when the mesh's material group has mode 1 or 2. Which of the two follows the material (High for the data): 0x21C is used exactly by the first-pass tags whose material state has the alpha test switched off (814 batch tags counted over unique packets, all on level-tree and placed-object leaves, all with the ordinary source-alpha ALPHA value), and 0x25C by every textured material with the alpha test on. Draw a 0x21C batch opaque: no blending and no alpha test, so its texel alpha does not make it see-through (High for the state; Medium for the on-screen effect).
- **Untextured**: PRIM 0x24C (the same with texture off) with REGS NOP, RGBAQ, XYZ2. Used exactly when the material group has mode 0.
- Mode-2 meshes have a second tag per batch for the second pass: PRIM 0x05C (textured, context 1). Its material state is the group's second register set (SPEC-0003).

### Batches inside the VIF stream

The stream is plain VIF1 codes (public PS2 VIF documentation): u32 code = immediate (bits 0–15), num (bits 16–23), command (bits 24–30). Each batch is:

1. STMASK (command 0x20) with mask word 0x3F3F3F3F. This makes a "masked" UNPACK write only the W component.
2. One UNPACK (commands 0x60–0x7F) per vertex attribute. Every UNPACK of a batch has num = N, the batch's vertex count (N is 3 … 74 on disc), except that some UV arrays hold 2N entries: those of every two-pass batch (see "Two-pass batches"), and also those of some one-tag layout-C batches (High for the data): many placed-object batches and some level batches whose material is mode 1 with program 4, and a few untextured program-1 batches of standalone containers (resource 562, material group 177). A reader must take each array's length from its own UNPACK and must not require N. In a one-tag batch only the first N UV entries belong to the one pass (Medium-High). With d the tag's data offset (1, or 2 in two-pass batches), attribute array *k* goes to vector-unit address d + k·N. The masked flag UNPACK goes to address d, into the W lane of the positions. All UNPACKs have the FLG bit set (double-buffered addressing); ignore it.
3. MSCNT (command 0x17), which runs the vertex program on this batch. The last batch of a packet has no MSCNT; the engine starts it from outside. Don't use MSCNT to detect batch ends; use the next STMASK or the stream end.
4. Between batches: an UNPACK V4-32 to address 0 with num = the tag count (byte 0x0D). It holds the next batch's GIF tag(s), in the same form as the packet header. Its NLOOP is the next batch's vertex count.

Decode each attribute array with the standard UNPACK rules: V3-32 = 3 floats per vertex; V2-32 = 2 floats; V4-8 = 4 bytes (unsigned when the UNPACK's USN bit, immediate bit 14, is set, which it is on disc); masked S-8 = 1 signed byte.

### Two-pass batches (High)

A batch of a mode-2 mesh (two passes, SPEC-0003) differs from a one-pass batch as follows:

- It has two GIF tags (byte 0x0D = 2). The first has the "more passes" bit and data offset 2. The second has PRIM 0x05C and data offset 0.
- Its arrays start at vector-unit address 2 + k·N.
- Its UV array holds 2N entries: entries 0 to N − 1 are the pass-0 UVs and entries N to 2N − 1 are the pass-1 UVs. Every other array is shared by both passes.

Example (resource 0 group 2, a sky dome): a batch of 46 vertices has its positions at vector-unit address 2, its colours at 48 and its 92 UVs at 94.

Second example, a character part (R-0138; resource 741, the first nested model set, the slot-0 attachment of the Gelert Assassin, group 19): layout C, 24 vertices: positions at address 2, the masked flags at address 2, colours at 26, normals at 50 and 48 UVs at 74. UVs 0 to 23 belong to pass 0 (a 32 by 32 texture) and UVs 24 to 47 to pass 1 (an environment map into a 64 by 64 texture). Character main meshes are never two-pass; among character models only attachment parts of enemy model sets are, and the hero's held item models can be too (SPEC-0003, Characters and the second pass).

### Vertex layouts

The sequence of UNPACK formats identifies the layout. Counts are on the basis given under Packet, but with byte-identical duplicate resources counted once (451,181 batches):

| Layout | UNPACK sequence (attribute order) | Used for | Batches |
| --- | --- | --- | --- |
| A, skinned | V3-32 position · S-8 flag (masked) · V4-8 colour · V3-32 normal · V3-32 skin weights · V4-8 bone slots · V2-32 UV | characters and creatures | 200,894 |
| B, plain | V3-32 position · S-8 flag (masked) · V4-8 colour · V2-32 UV | level geometry (type 3), placed objects (type 29) and some containers | 232,930 |
| C, lit | V3-32 position · S-8 flag (masked) · V4-8 colour · V3-32 normal · V2-32 UV | lit props and objects | 17,357 |

(The masked flag UNPACK targets the same address as the positions and doesn't take an array slot. So in layout A the colours are at 1 + N, the normals at 1 + 2N, and so on.)

### Vertex program (High)

The vertex program that draws a batch is the pass's **material program word** (SPEC-0003, "Material record": group offset 0x44 for pass 0, 0x54 for pass 1). The layout does not choose it. Programs 0, 1, 2 and 6 read their arrays from fixed slots in a fixed order and ignore the pass's attribute mask; programs 4 and 5 (and the UV-mode handlers) place the slots by the mask. Any program value other than 0 to 6 ends the batch and nothing is drawn. Pairing by the first pass's program, counted once per resource that holds the batch (basis under Packet; a two-pass batch counts once):

| Layout | Program | Batches |
| --- | --- | --- |
| B | 0 (unlit), every B batch | 237,816 |
| C | 4 (unlit, skipping the normal slot) | 13,466 |
| C | 1 (lit) | 4,227 |
| C | 2 (never drawn, below) | 52 |
| A | 2 (skinned and lit): attribute mask 0x3B in 202,884, 0x3F in 3,635 | 206,519 |
| A | 6 (skinned and lit, with the specular alpha term of SPEC-0046) | 4,565 |
| A | 1 (lit, not skinned, below) | 5 |

These counts use a different basis from the layout table above, which counts byte-identical resources once.

Edge case (High for the data; Medium for the look): five layout-A batches name a program-1 material (attribute mask 0x27). Each is one batch of 24 vertices in the main mesh (child role 1, material group 0) of a model set in resource 791, 1081 (two sets), 1090 or 1248. These materials are drawn, so by the program rule the part is lit but not skinned: positions are used as stored (the bind pose) and, because program 1 reads its UVs from the fourth slot, the first two skin weights serve as its UVs. Default (rewrite choice): draw them that way (needs a runtime check).

Edge case (Resolved; High that they are never drawn): 52 layout-C batches name a program-2 material: 26 in top-level model-set wrappers of resources 697, 698, 865, 903, 904, 948, 1216 and 1265, and 26 in model sets nested inside type-32 chunks of resources 796, 947, 1080, 1244, 1245, 1250, 1253, 1255 and 1257. They are 26 copies of one small unskinned mesh (two batches of 37 and 39 vertices, identical in every owner) that is the second child of the set's mesh container, with child role 0; the main body is the first child. The character model-set loader makes only the first child the main mesh and keeps a later child only when its role is 10 to 20 (an attachment slot, Role ids of mesh-container children). A role-0 child is skipped and stored nowhere, so nothing draws these batches and the program-2 pairing never runs. For the record, program 2 would read the position, colour and normal arrays correctly, take its three weights from the UV array (u, v, 0), and take its bone bytes and UVs from the memory past the end of the batch (leftovers of earlier packets), so the picture would be unpredictable. Default (rewrite choice): do not draw a container child whose role is not 1 for the main mesh or 10 to 20 for an attachment slot.

Attribute meanings:

- **Position**: x, y, z as f32, in the node tree's space.
- **Flag**: bit 7 (value 0x80, so the signed byte is negative) = "no triangle at this vertex". Other bits are 0. About 35–39 % of vertices are flagged.
- **Colour**: 4 unsigned bytes R, G, B, A. The scale follows the vertex program, not the layout (High; the light block and the per-draw colour scale s are in SPEC-0046, "Light slots and the lit draw" and "Fade level quantizer and draw colour scale"):
  - Lit programs 1, 2 and 6: 16 means 1.0 (4.4 fixed point); most values are exactly 16 on textured meshes, and program-1 vertices have bytes of 16 or less in 98 %. The vertex program computes a lit colour L (0 to 255 per channel) from the normal and the draw's lights, then outputs RGB = min(255, L × (byte / 16) × s_rgb) and alpha = min(255, 128 × (alpha byte / 16) × s_a), each truncated to an integer.
  - Unlit programs 0 and 4: 128 means 1.0. This includes layout-C batches drawn with program 4 (their alpha byte is 100 or more in 95 % of about 566,000 vertices). In layout B, alpha is 128 in 99 % of vertices. The output is byte × s per channel, truncated, with no limit (see Edge cases for values above 255).
  - The GS then modulates the texture by output / 128 (TFX = modulate): 128 leaves the texture unchanged and values above 128 brighten, up to about 2.0. Program 6 is the exception: all its textured groups use the highlight-2 function, where the pixel colour is texel × output colour / 128 plus the output alpha (added to each of red, green and blue, then clamped to 255), and the pixel alpha is the texel alpha. So for program 6 the alpha lane is an additive highlight and never an opacity (High; SPEC-0046).
  - **Character meshes (High):** the draw colour scale s of a character part is not a constant. Before each part is drawn, s is set to the colour of the part's character colour slot (material group byte 0x27, SPEC-0003): (red, green, blue, 1.0) built from the character's colour word of that slot (SPEC-0040, Behavior 26). On an untextured NPC part that uses a slot above 0 the vertex colour is almost always a baked grey shade (mostly bytes 20 to 31, that is 1.25 to 1.94 after the divide by 16; the full range is 0 to 31) and carries no hue, so the whole hue of such a part is s. Untextured parts on slot 0 mostly carry their own hue in the vertex colour. Without it the part is white or grey. Textured parts are multiplied by s as well.
- **Normal**: unit vector. The only exceptions are 28 zero normals, 4 each in resources 773, 794, 997, 1071, 1072, 1287 and 1319 (basis under Packet).
- **Skin weights**: three f32 weights that sum to 1, sorted largest first in 99.8 % of vertices. The only exceptions are 1,244 vertices whose three weights are all 0 (High for the data): 292 each in resources 788, 999, 1293 and 1315, 48 in resource 1277, and the 28 zero-normal vertices above, 4 per resource. Every affected triangle has all three corners at weight 0. In the near state of Skinning and lighting in the vertex program such a triangle collapses to a single point and draws nothing; in the far state it follows the bone of its first slot (bone 0). Do not give these vertices a default weight, which would make the hidden piece appear near the camera.
- **Bone slots**: bytes 0–2 are matrix-palette addresses, always multiples of 3 (three rows per bone matrix). Bone index = byte / 3. Byte 3 is never read (High): the skinned vertex programs load only the first three bytes of each slot vector, in the three-bone path and in the first-bone-only path of both program 2 and program 6. On disc it carries no meaning: over 5,266,557 vertices in 211,089 layout-A batches (basis under Packet) it is 205 (the export fill byte) in 61.2 %, 63 in 10.0 %, 62 in 7.0 % and 0 in 5.0 %, with 73 distinct values in all; it equals byte 2 in 3.6 % of the vertices. Ignore it on load. Test vector: slot bytes (6, 3, 75, 62) select bones 2, 1 and 25; the 62 changes nothing. How bone indices map to the skeleton is part of SPEC-0005.
- **UV**: u, v as f32 in texture space. 0..1 spans the material's power-of-two sampling size (TW × TH, SPEC-0003). v = 0 is the texture's first (top) row (see Coordinate conventions). Values outside 0..1 are common and wrap or clamp per the material's CLAMP register.

### Placed objects (chunk type 29)

| Offset in payload | Size | Meaning |
| --- | --- | --- |
| 0x00 | 4 | s32 object count *N* (0 … 723; 0 in four packs, whose table offset is also 0; 723 in pack 1217) |
| 0x04 | 4 | u32 offset of the object offset table (0x10 in nearly all packs) |
| 0x08 | 4 | s32 count of the second table, the list of breakables (SPEC-0028 section 7, SPEC-0048); 2,073 entries in 79 packs |
| 0x0C | 4 | u32 payload-relative offset of the second table |
| 0x10 + 4k | 4 | u32 offset of object *k* |

Object record (offsets from the object's start; offsets it contains are payload-relative):

| Offset | Size | Meaning |
| --- | --- | --- |
| 0x000 | 64 | Not meaningful on disc (identity or fill); ignore |
| 0x0C0 | 64 | **Placement matrix**: 16 × f32, column-major. Columns 0–2 are the object's X, Y and Z axes; elements 12–14 are the translation; elements 3, 7 and 11 are 0 and element 15 is 1. |
| 0x1D0 | 4 | Offset of the object's node tree (a type-12 chunk; payload = tree), 0 = none |
| 0x1D4 | 4 | Offset of an inline type-5 model set, 0 = none |
| 0x1D8 | 4 | Offset of an inline type-11 header, 0 = none |
| 0x1DC | 4 | Count of 0x70-byte part records |
| 0x1E0 | 4 | Offset of the part-record array |

The loader needs the type-5 model sets and the type-10 table before it in the chain than the placed-object chunk. This holds in every pack that has a type-29 chunk (SPEC-0006 load order).

Second-table entries are 4-byte unsigned offsets measured **from the start of the second table itself**, not from the payload start (High; unlike the object offset table, whose entries are payload-relative). They are not first-table placed-object ordinals or archive resource ids. Each entry names a breakable record. The offsets inside such a record are relative to the **record's** start: +0x44 the record's node tree (a type-12 chunk; 0 = none, 93 records), +0x4C the count of 0x70-byte part records, +0x50 their offset, +0x60 a further block (SPEC-0028 section 7). All 1,980 non-zero +0x44 values on disc reach a type-12 chunk whose root is a group node. The type-40 kind-3 setup uses valid second-table entries as shared render-model handles. Pack 735 has 32 entries, the table beginning at type-29 payload offset 0x15F8D0; entry 3 holds 0x10960, so its record starts at payload offset 0x170230 and its node-tree chunk is 0xC0 bytes further on. Which look that record's tree gives the Baggus, and its ordinary unbroken draw path, belong to the Baggus trigger behavior (SPEC-0030, TriggerBaggus). Default if unresolved (rewrite choice): follow SPEC-0030 row 64 and do not draw the shared model at record transforms before it is triggered (needs a runtime check).

### Instanced meshes (chunk type 20)

One mesh drawn at many places, such as trees or rocks. 23 world packs, 67 records, 1,265 instances.

| Offset in payload | Size | Meaning |
| --- | --- | --- |
| 0x00 | 4 | s32 record count *N* (1 … 8) |
| 0x04 | 4 | u32 offset of the record offset table (0x10) |
| 0x10 + 4k | 4 | u32 payload-relative offset of record *k* |

Record:

| Offset | Size | Meaning |
| --- | --- | --- |
| 0x00 | 16 | Unused (fill or leftover words) |
| 0x10 | 4 | u32 offset of the near mesh chunk, relative to the record start (0x30 in all 67 records: the inline chunk below). The loader turns it into an address |
| 0x14 | 4 | u32 offset of an optional far mesh chunk, relative to the record start (0 in all 67 records: none). The loader turns a non-zero value into an address |
| 0x18 | 4 | f32 fade length F (0 in all 67 records) |
| 0x1C | 12 | 3 × f32 distances D1, D2 and a third. On disc D1 is 4000 in 52 records, 400 in 3, 300 in 3, 200 in 3, 600 in 2, 100 in 2, 250 in 1 and 1000 in 1; D2 is 200 in 66 records and 1000 in one; the third is 32 in all 67. D1 is the draw distance: an instance whose distance from the eye is D1 or more is not drawn. D2 is the near/far switch: from D2 on the far mesh is used when the record has one; with no far mesh (every record on disc) the near mesh is used at all distances. The third value is not read. With F = 0 there is no fade; with F above 0 an instance between D1 − F and D1 away is drawn with opacity (D1 − distance) / F. |
| 0x28 | 4 | s32 instance count *M* |
| 0x2C | 4 | u32 offset of the instance array, relative to the **record** start |
| 0x30 | | An inline type-12 chunk whose payload is the mesh's node tree (object space) |

Instance (0x50 bytes): a column-major 4 × 4 matrix in the first 64 bytes. Columns 0–2 are the axes, column 3 at +0x30 is the translation with w = 1. Then at +0x40 a byte **zone column** (0 to 57 on disc: 1 in 367 instances, 6 in 331, 7 in 210, 3 in 65, 8 in 61, 0 in 48, and the rest spread over about 30 other values; the other three bytes of that word are 0). An instance is drawn only while the zone-visibility query of SPEC-0006 (Binary grids) passes for this column with the active block (key −1); the query passes when no grid is loaded. The remaining 12 bytes hold the floats 1.0, 2.0 and 3.0 in all 1,265 instances and are not read. Draw test, in order: the zone query, then the distance test D1 (the frame position of this step is in SPEC-0046, Per-frame draw order). Unlike type 29, these matrices may scale: the axes are always orthogonal, but their lengths range about 0.54–4.5 and differ between axes in about 30 instances. Draw the record's mesh once per instance, with that matrix.

Reconciling older readings of the byte at +0x40: the ids of 1, 5, 6 and 7 that were first noticed are only the commonest values. All 1,265 instances carry a zone column, and the column is a zone number of the pack's own ground (zone numbers 0 to 23 and 48 to 57 occur on disc), not an object kind or a model choice. Packs with no zone grid (pack 1148) draw every instance.

Worked instance (pack 706, record 0). The record has D1 = 4000, D2 = 200, no far mesh, no fade and 9 instances; instance 0 has the matrix columns (−1.1513, 0, −0.2382), (0, 1.3057, 0), (0.2382, 0, −1.1513), translation (−99.0448, 53.368, 12.7303) and zone column 5. The axes have lengths 1.1757, 1.3057 and 1.1757 (a scale of 1.18 across the ground, 1.31 in height, turned about the vertical axis). The pack's zone grid has block 0 of 10 by 10 cells; its row 5 has a 1 at column 5, so the instance draws while the camera stands in zone 5; row 2 has 0 at column 5, so it is hidden while the camera stands in zone 2. An eye at (0, 50, 0) is 99.9 units from the instance, below D1, so it draws at full opacity when its zone passes.

The matrix at +0x0C0 is the object's **rest** matrix, not by itself what is drawn (High). At load the game builds the matrix it draws with, at +0x100, from the rest matrix: columns X, Y and Z are multiplied by the three scale values at +0x140, +0x144 and +0x148, and the translation is copied. Those scales are not 1 in 1,075 of the 3,305 objects with a node tree (values seen include 0, 0.01, 0.37, 1.76 and 3.52), and the block stored at +0x100 on disc is stale and is overwritten. Every placed object also starts hidden; once a script shows it, each pose evaluation of SPEC-0028 section 10 rewrites the matrix at +0x100 from the motion stream. World position of an object's vertex = current matrix (+0x100) × (x, y, z, 1); right after load that is rest matrix × scale × (x, y, z, 1). Do not orthonormalize the rest matrix. About 325 matrices have axes that are not quite orthogonal (determinant 0.95–1.0); three in pack 1217 are at 0.949, and object 1 of pack 1425 is mirrored (determinant −1, X axis reversed). Don't orthonormalize or un-mirror them. The 29 records whose bottom row is not (0, 0, 0, 1) all have no resolving node tree and draw nothing. 277 objects carry an identity matrix and are already in world space. Between 2 and 12 objects per field hold offsets that don't resolve (stale data); skip those references.

### Optional per-model block (type 33)

A type-33 chunk is a flat chunk with no nested tree. It sits in two places: as the last chunk of the outfit chains in resources 504–519 (16 flat chunks, one per outfit), and as a child of a type-18 model-set wrapper (571 of the 1,339 wrappers that have IDM children). All 587 chunks parse exactly to their payload end.

The type-33 block is shadow-volume input, not visible hair or cap geometry. Roberta's outfit also contains a visible type-8 model tree; its mesh leaves have no part labels in the asset, and the leaves have no labels, but their shapes in outfit 512 (bind pose, Y up, +Z forward) show the head: one flat-colour leaf of 548 vertices (material group 13, Y 2.83 to 3.21, Z −1.83 to 0.19, |X| up to 0.46) is two strips lying on the top-sides of the head and trailing back, covering |X| 0.10 to 0.46 for Z from −1.83 to 0.16 and leaving a central strip about 0.15 to 0.2 wide uncovered at the top; the leaf of 861 vertices (material group 12, Y 1.31 to 3.14, 128 × 128 texture) is the head itself, the dome that closes that strip, and it is drawn solid. Material group 12 draws with vertex program 6 and every one of its vertex alpha bytes is 0 (the same holds for Tor's head leaf and for every program-6 leaf of outfits 506 to 518; outfit 519's head leaf uses program 2 with alpha byte 16), but a vertex alpha of 0 does not hide it. Every textured program-6 group on disc has texture function 3 (highlight 2) with texture alpha on (145 groups outside the type-32 containers and 62 in model sets nested inside them): the GS output colour is texel colour × vertex colour / 128 plus the vertex alpha, and the output alpha is the texel's own alpha, not the vertex alpha. The vertex alpha of program 6 is therefore an additive specular amount, not an opacity (SPEC-0046, "Specular alpha term of program 6"). The dome's palette (all 16 colours used have alpha 128) is near-black blue-grey, about (21, 22, 26) to (49, 50, 59) with (29, 30, 35) on more than half of the texels: this is her black hair, and it covers the top, back and sides of the head. The draw has alpha blending on (PRIM bit 6), the blend (source − destination) × source alpha + destination, the alpha test "greater or equal 120" and the framebuffer-only fail rule; with texel alpha 128 the test passes, the blend factor is 1.0, and the GS writes the colour and the depth. Test vector: dome vertex at (0.016, 3.138, 0.319) with colour bytes (16, 16, 16, 0) and UV (0.292, 0.302) samples the texel (29, 30, 35, alpha 128); with lit output colour (128, 128, 128) and vertex alpha 0 the pixel is (29, 30, 35) written with depth; with lit output colour (200, 200, 200) it is (45, 46, 54); with a specular vertex alpha of 100 it is (129, 130, 135). No gap shows between the two strips of the other leaf, because the head leaf lies under them. No attachment, held-item model, face-family mesh or second draw with another node mask covers that area (the outfit has one core model child, its layer node has flags 0 and is always drawn, and the model-set slots serve hands, projectiles and the shield arm). With the chains in their rest pose (SPEC-0040, Behavior 25) the part of the strip leaf near the head (about 170 vertices, Z −0.4 to 0.19) stays on the head and the rest falls behind it to about Y 1.8; with the earlier wrong rest pitches the strips fold up and forward (Z up to 0.92, Y up to 3.54) and the strips stand about 0.4 apart instead of lying over the sides of the head top. Either way the solid hair-textured head leaf lies under the strips, so no opening shows at the top or back of the head; the earlier statement that the top of the head is open (the head leaf drawn see-through) was wrong. A hole, or the inside of the face showing through the back of her head, in a rewrite means the head leaf is being blended by its vertex alpha of 0 or discarded (High). Default if unresolved (rewrite choice): draw all leaves of the outfit as stored, give every program-6 group the texture function of its material (highlight 2) so that the vertex alpha is added to the colour and the output alpha is the texel alpha, and add no extra head geometry.

The block describes shadow-casting geometry for pieces of a character that are attached to bones. Each unit holds one piece: a bounding sphere, a list of the piece's edges, a list of its triangles, and its hull points, plus a bone matrix bank index. The size of each list is a count byte in the unit, so the whole layout follows from the counts.

Header (payload-relative offsets):

| Offset | Size | Meaning | Range and checks |
| --- | --- | --- | --- |
| 0x00 | u32 | n, the number of units | 2 to 40; never 0 |
| 0x04 | u8 | load guard (see "Load-time conversion" below) | 0 in all chunks on disc |
| 0x05 to 0x0F | | zero | zero in all chunks |
| 0x10 + 0x20k | 0x20 | unit k, for k = 0 to n − 1 (table below) | units follow each other with no gaps |

The lists that the units point to follow the unit table. Each list's length comes from its count, and the last list ends at the payload end.

Unit (0x20 bytes, unit-relative offsets):

| Offset | Size | Meaning | Range and checks |
| --- | --- | --- | --- |
| +0x00 | 3 × f32 | bounding-sphere centre (x, y, z), bone space | High: the stored centre is the sphere centre (the radius at +0x0C is the exact largest distance from this point to any hull point in all 14,741 non-empty units, and the shadow pass uses the pair as a sphere), not a mean of the points |
| +0x0C | f32 | sphere radius w: the largest distance from the centre to any hull point of the unit | exact in all 14,741 non-empty units; positive infinity in the 451 empty units |
| +0x10 | u32 | offset of the edge list | payload-relative on disc |
| +0x14 | u32 | offset of the triangle list | payload-relative on disc |
| +0x18 | u32 | offset of the hull point list | payload-relative on disc |
| +0x1C | u8 | edge count | 0 to 112 seen; 14 in the most common units |
| +0x1D | u8 | triangle count | 0 to 84 seen; 12 in most units |
| +0x1E | u8 | bone matrix bank index | 0 to 255 seen (62 distinct values in non-empty units); one bone index across three matrix arrays (see Bank index) |
| +0x1F | u8 | hull point count | 0 to 50 seen; 8 in most units |

Edge list: 4-byte records, count = unit +0x1C.

| Byte | Meaning | Range and checks |
| --- | --- | --- |
| 0 | first of the two triangles that share the edge | index into the unit's triangle list |
| 1 | second of the two triangles that share the edge | always different from byte 0 (checked on all edges) |
| 2 | first hull point at the end of the edge | index into the unit's hull point list |
| 3 | second hull point at the end of the edge | index into the unit's hull point list |

Triangle list: 32-byte records, count = unit +0x1D.

| Offset | Size | Meaning | Range and checks |
| --- | --- | --- | --- |
| +0x00 | 3 × f32 | unit normal of the triangle | length 1.0 in every triangle but 18, which hold a zero normal and are degenerate (they repeat a point index) |
| +0x0C | f32 | 0.0 | 0.0 in all triangles |
| +0x10 | 3 × u8 | indices of the triangle's three hull points | all below the unit's hull point count; 24 triangles on disc repeat an index |
| +0x13 | u8 | facing flag for the current frame: 1 = the triangle faces away from the light (its normal · L is 0 or more, L the direction the light travels), so its cap is drawn at the extruded place; 0 = it faces the light | 0 on disc; rewritten every frame (SPEC-0046, "Character shadow volumes") |
| +0x14 | u32 | index of this triangle within its unit | 0, 1, 2, … in all 196,618 triangles of the 587 chunks |
| +0x18 | 8 bytes | zero | zero in all triangles |

Hull point list: 16-byte records, count = unit +0x1F.

| Offset | Size | Meaning | Range and checks |
| --- | --- | --- | --- |
| +0x00 | 3 × f32 | hull point position, bone space | |
| +0x0C | f32 | w = 1.0 | 1.0 in all points |

Load-time conversion (once per chunk): when the guard byte at +0x04 is zero, each unit's three list offsets (+0x10, +0x14, +0x18) that are non-zero are changed to memory pointers by adding the start of the payload. The conversion then sets the guard byte to 1, so converting the same chunk again does nothing. Zero offsets are left as they are.

Empty units (all three counts zero, sphere centre zero, radius positive infinity) have no edges, triangles or hull points, and the per-frame shadow code adds nothing for them.

Test vector (resource 504, the top-level chunk with n = 19, payload 13,600 bytes), unit 0:

- Sphere centre (0.0431, −0.1329, 0.0779); radius 0.6228.
- Counts: edges 14, triangles 12, bank index 2, hull points 8.
- Lists at payload offsets 0x3010 (edges), 0x270 (triangles) and 0x24F0 (hull points). The triangle list starts at the end of the unit table (0x10 + 19 × 0x20 = 0x270).
- Hull points (x, y, z), numbered 0 to 7: (0.5420, −0.1524, 0.3812), (0.4124, 0.3036, 0.3010), (−0.3412, 0.3036, 0.3010), (−0.4708, −0.1524, 0.3812), (0.3226, 0.3036, −0.1650), (−0.2513, 0.3036, −0.1650), (−0.4708, −0.1524, −0.2452), (0.5420, −0.1524, −0.2452). Two levels in y and two in z: a skewed box.
- Distances from the centre to the points: 0.5842, 0.6137, 0.6228, 0.5970, 0.5724, 0.5799, 0.6074, 0.5948. The largest is point 2, which matches the stored radius 0.6228.
- Triangles (point indices), numbered 0 to 11: (0,1,2), (3,0,2), (1,4,5), (2,1,5), (5,4,6), (7,6,4), (7,0,3), (6,7,3), (7,4,1), (0,7,1), (6,2,5), (3,2,6). Triangle 0 has the normal (0.0000, 0.1732, 0.9849), the same as triangle 1. The twelve triangles make six four-sided faces, two triangles each: the pairs (0, 1), (2, 3), (4, 5) and (6, 7) are flat, and the two side pairs (8, 9) and (10, 11) are bent along their diagonal (normal dot product 0.966), so those two diagonals are in the edge list.
- First two edge records: (triangle 0, triangle 9, point 0, point 1) and (triangle 0, triangle 3, point 1, point 2). Triangle 0 and triangle 9 both contain points 0 and 1; triangle 0 and triangle 3 both contain points 1 and 2.

Bank index (High; the three arrays are the main, sub-part and face outputs of the shared pose pass, SPEC-0046): the byte b is one bone-matrix index counted across the render object's three bone-matrix arrays, taken in order. Let n0 be the first 32-bit word of the render object's first skeleton record and n1 that of its second skeleton record (their bone counts). If b < n0 the matrix is entry b of the first array; else if b < n0 + n1 it is entry b − n0 of the second array; otherwise it is entry b − n0 − n1 of the third. Each entry is a 4 × 4 matrix (64 bytes). The two thresholds are therefore the two counts, read from the render object each frame, not from the type-33 block. Test vectors with n0 = 30 and n1 = 10: b = 2 gives first array entry 2 (unit 0 of resource 504); b = 35 gives second array entry 5; b = 40 gives third array entry 0; b = 45 gives third array entry 5.

### Attach-point table (in the flat type-18 skeleton table)

Confidence: High for the layout (the 9-entry table, 0x30-byte entries and "negative bone index means not updated" confirmed 2026-11-09 by the per-frame rebuild) and for the roles.

The flat type-18 skeleton table (SPEC-0005) holds a 9-entry pose table at the payload offset stored at +0x24, with its entry count as a u16 at +0x3A (9 in every skeleton table on disc). This is the character's **attach-point table**: each entry names a bone and a fixed placement relative to it. Entry k is 0x30 bytes:

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| +0x00 | 4 | u32 | k, the entry's own index |
| +0x04 | 4 | s32 | bone index b; a negative value means the attach point is not updated |
| +0x10 | 12 | 3 × f32 | Euler angles (rx, ry, rz), radians |
| +0x20 | 12 | 3 × f32 | offset t in bone space; +0x2C is 1.0 |

Roles of the nine attach points:

| k | Role |
| --- | --- |
| 0 | Hand: the weapon in the hand, the held entry, a thief's stolen item; also the attack point for animation event bit 0x01 or when no event bit is set |
| 1–4 | Attack points for animation event bits 0x02, 0x04, 0x08 and 0x10 (SPEC-0005 events); bits are tested in that order and the first set bit wins |
| 5 | Shield on the arm (shield raised) |
| 6 | Weapon sheathed |
| 7 | Status display anchor above the head: the effects of the status display (SPEC-0034; effect definitions 0xBE to 0xCD) and the immunity-block effects start at its origin T_7 and follow it each tick (High). T_7 is also a character's default target point for the hero's lock, camera and aim (SPEC-0040 Behavior 20 item 6), so on a model whose point 7 hangs on a moving body part the target point moves with it (High) |
| 8 | Shield stowed on the back |

Attach point 0 is on the −X side of the skeleton (bone 19 in both heroes), which is the character's right side under Coordinate conventions (High). Characters that have no sheath or back slot (Roberta) store bone 0 with zero angles and a zero offset in those entries. How the draw uses points 0, 5, 6 and 8 is in SPEC-0046 (Held items and character attachments).

## Behavior

### Turning a batch into triangles

1. Read the N positions, flags and other attributes of the batch.
2. For each vertex *i* from 2 to N − 1 whose flag bit 7 is clear, emit the triangle (i − 2, i − 1, i).
3. Flagged vertices emit nothing but still advance the strip. Every batch is independent: strips never continue across batches.
4. The triangle's corner order within a strip alternates (98 % of strip runs are self-consistent under the usual even/odd swap). But the side the winding marks as "front" agrees with the vertex normals only about half the time. **Draw all meshes double-sided (no back-face culling; High).** No vertex program has a winding, area or cross-product test; the only per-triangle rejection is the clip test of SPEC-0046 ("Per-triangle clipping in the vertex program"). Use the vertex normals, not the winding, for lighting.

### Skinning and lighting in the vertex program (High for the arithmetic)

Programs 2 and 6 skin layout-A vertices. Let a vertex have bone-slot bytes b0, b1, b2, weights (w0, w1, w2), position p and normal n. Slot byte b addresses a bone matrix stored as three 16-byte vectors starting b quadwords after the bone-matrix base; vector j holds column j of the rotation in x, y, z and translation component j in w. So M_b p = col0 x + col1 y + col2 z + t, and R_b is the rotation part.

- Near state (far bit clear, SPEC-0046): P = w0 M_b0 p + w1 M_b1 p + w2 M_b2 p. The weights are not renormalised. The normal is n' = R_b0 n: the rotation of the **first** slot only, not blended and not renormalised.
- Far state (far bit set): P = M_b0 p and n' = R_b0 n.
- Both programs then light n' with the program-1 formula of SPEC-0046 ("Light slots and the lit draw"). Program 6 adds the specular alpha term of SPEC-0046 in the near state only; the GS adds that term to the colour (highlight 2), it does not make the surface translucent.

How the bone slots map to the skeleton is part of SPEC-0005.

**One skin path for every model (High).** No character has its own skinning path, a lower bone limit, a stretch cap or a distance test on edges. The palette holds three vectors for every bone of the skeleton (at most 89 bones; SPEC-0046, Skin palette), the slot byte is used directly as the vector offset into it, and the only switch is the near or far state above. A 51-bone model such as the Sludgy uses 153 vectors, and its highest vertex bone is 50.

**Stretched surfaces and the Sludgy (High for the data and the draw state; Medium for the appearance, which is worked out from the disc data under these rules and was not seen on screen in the original).** Some clips are built to stretch the mesh. In the Sludgy (the main part of the first mesh child of its model set: 2,540 vertices, program 2; a second 144-vertex leaf of the same child) between 22 and 784 of the body's 5,382 triangle sides (median 290) are more than twice their rest length over the 605 keys of its 24 clips, with the joints that clip 10 leaves out held at their values from clip 9 key 0 (SPEC-0005, Test vectors: the Sludgy rig). The original draws these as they come out:

- Walking and holding (clips 8 and 9 of its set): an upright mound with both arms raised to the sides and the mouth open, thin strands of slime drawn out between the upper and lower jaw and from the arms down toward the base.
- Swipe (clip 11): an arm reaches forward; the model extends to about 5.1 units ahead of its origin.
- Slam (clip 12): the upper body pitches forward and down to about 6.4 units ahead, with the back drawn out into a long smooth slope.
- Lob (clip 10): the model extends to about 4.2 units ahead.
- Hidden (clip 4): a flat puddle reaching about 1.74 units above and below its origin height; the ground covers what is below it.

Both body materials are opaque: every texel has alpha 128, vertex alpha 16 gives an output alpha of 128, the blend is the ordinary source-alpha blend, and the alpha test (at least 120) passes, so every pixel writes colour and depth. Triangles are drawn from both sides (no culling), and the depth test decides what is seen. Through the open mouth, between the strands, the inner surface of the mouth is visible; anywhere else an inner surface is hidden behind the nearer one. A see-through body in a rewrite therefore points to the draw state (depth not written, a vertex alpha of 16 read as an opacity, or culling) and not to the pose. The mesh container's second child (role 11) is the shot model of an attachment slot and is not part of the body.

### Attach-point matrices (per frame, High)

Each character render object keeps two banks of nine 4 × 4 matrices: the current attach matrices W_0 … W_8 and the previous frame's copies. Resetting the render object sets all eighteen to identity.

Each frame, after the skeleton pose is built, for each entry k below the entry count whose bone index b is 0 or more:

1. R = Rz(rz) · Ry(ry) · Rx(rx), with standard right-handed axis rotations: Rz maps X to (cos, sin, 0) and Y to (−sin, cos, 0); Ry maps X to (cos, 0, −sin) and Z to (sin, 0, cos); Rx maps Y to (0, cos, sin) and Z to (0, −sin, cos). An angle whose magnitude is at most 0.001 is skipped (that factor is the identity). The original's sine and cosine match the standard functions to float accuracy.
2. W_k = B · [R | t], where B is bone b's current world matrix (the animated bone pose times the character's world matrix). A point p in attach space goes to B(t + R p).
3. Before W_k is replaced, its old value is copied into the previous-frame bank, so the previous bank always holds last frame's W_k (the original uses it for swept tests).

Entries with a negative bone index keep their last value (identity after a reset). Confirmed 2026-11-09 (High; the per-frame rebuild was read in full): R is built as Rz · Ry · Rx in the column convention (the code builds the transposed row-vector forms Rx, Ry, Rz and multiplies them in front of the bone matrix, the same product); an axis whose angle is at most 0.001 in magnitude is skipped; the offset's four stored lanes enter the product, so the +0x2C value weights the bone's translation (it is 1.0, which gives B(t + R p) as stated), and the w of W_k's fourth column is then set to 1.0; B is the bone matrix times the root matrix of the owner's snapshot (the side, up and forward rows and the world position, from the motion record's +0x290, +0x2A0, +0x2B0 and +0x50, copied into the render object at +0x1880, +0x1890, +0x18A0 and +0x18B0 and then into its root matrix at +0x290; never the hero's lagged follow point of SPEC-0033, Behavior 7); the previous bank sits at +0x1630 (one bank of nine 0x40-byte matrices, after the current bank); the sine and cosine are the game's own odd-polynomial approximation (reduced to the first period), accurate to float tolerance. The on-demand attach-frame builder used by carry placement (SPEC-0005, Attach points and carrying) differs only in testing no angle threshold. The same per-frame routine also copies the root position row to +0x13D0 and updates the weapon swing trails (SPEC-0034): when the trail-request word (+0x1964) is non-zero and the instance id is 0 or more, p0 = attach matrix 0's position + 0.25 × the owner's attach offset and p1 = p0 + the owner's attach offset × the owner's class value (+0x264, argument 1); the trail (effect 0x129, handle at +0x1AFC) is created with endpoints p0, p1 when missing or when the trail-ready flag is 0, else a sample (p0, p1) is pushed; the request word is cleared. In the rest of this spec and in SPEC-0046, X_k, Y_k and Z_k are the first three columns of W_k (its axes) and T_k its fourth column (the attach point's origin).

### Packet pointer relocation (load time, High)

- Every mesh leaf's packet offset (+0x50) is turned into an address by adding the tree payload's base address. Nothing inside a packet of kind 0 or 2 is changed.
- For a kind-1 leaf (the 13 glow-pulse leaves) the loader also adds the packet's own address to each non-zero word at packet offsets 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20, 0x24, 0x28, 0x2C, 0x30, 0x34, 0x38, 0x3C, 0x40 and 0x4C. The word at 0x44 is then set to the vertex-animator routine for the material group's animator byte (SPEC-0003, group byte 0x29), or to 0 when that byte is 0 or below or when the tree is loaded with no shader list.
- A type-4 node's three extra child offsets (+0x70, +0x74, +0x78) are each turned into an address and their subtrees are relocated too, when non-zero; first-child, sibling and parent links are relocated for every node.
- The registration of a type-33 block adds the payload base to each non-zero list offset once (see Load-time conversion).

### Drawing a node tree

1. Start at the root (payload offset 0). Visit children via the first-child and sibling links. For type-4 nodes, also visit the extra child offset at 0x78, before the node's own children (the links at 0x70 and 0x74 are 0 on disc and are not walked).
2. **Distance cull** (type-4 nodes): let d be the distance from the camera to the node's sphere centre. Skip the node's whole subtree when its cull value (+0x04) is less than d² − R² (the camera is farther than the threshold from the sphere's surface). A value of 1e8 never culls. Type-4 nodes don't choose between their children; all visible children are drawn.
3. The type-3 zone column and the type-4 layer flags gate subtrees (for example parts that appear or disappear). A type-3 node is skipped, with its subtree, when the zone-visibility query for its column (the low byte of +0x50) with key −1 fails (SPEC-0006, Binary grids); when no grid is loaded the query passes. Layer flags of 0 mean "always visible". A type-4 node with nonzero layer flags is skipped, with its subtree, when its flags share no bit with the world layer mask, before its distance cull; the flags are read as a full 32-bit word, and the world layer mask (story layers from story flags, plus the world record's mask word) is in SPEC-0046 (Culling). Test vector: a type-3 node with column 5 under a camera whose zone row holds 1 at column 5 and 0 at column 6 is drawn; a sibling with column 6 is not.
3a. **Character models (type-13 trees of region and hero files).** The same layer-flag word is matched against the character draw mask, not the world mask. A type-4 node with flags 0 always draws its +0x78 subtree. With nonzero flags the +0x78 subtree is drawn only when the flags share a bit with the draw mask, and when it does not match the subtree is simply left out (type-4 nodes of character models have no children of their own). The draw mask of a region character is the region's mask word, which holds bit 30 (0x40000000) normally and bit 31 (0x80000000) while the region's colour override is on (SPEC-0040, colour presets and overrides), ORed with the character record's own mask (kind-3 record, SPEC-0006) only when that word is neither 0 nor −1. It is −1 on every record on disc, so the region's word alone is used; do not OR the −1 in, or both colour variants draw at once (High). The Draik enemy writes the record's mask at run time from its damage stage (kind-3 record, SPEC-0006). Its model (resource 1096) is built entirely of five type-4 groups flagged 0x2, 0x4, 0x8, 0x10 and 0x20, so the stage mask hides parts of the Draik as the fight goes on (SPEC-0029, section 6.4). On disc, 427 type-4 nodes in region character models carry flags 0x80000000 and 427 carry 0x40000000, so the two variants come in equal numbers: the bit-30 node is the normal part and the bit-31 node the part shown while the override is on. The focus hero and the active petpet are drawn with a mask of all ones, so every flagged part of their models draws. Test vector: a region at its normal mask 0x40000000 draws the 0x40000000 node and skips the 0x80000000 node; switching the override on draws the 0x80000000 node and skips the other.
3b. **Pass byte (level trees).** Mesh leaves are queued by material bucket: one bucket per shader list and texture chunk, at most 32. A shader list takes a block of consecutive buckets when its first leaf of the frame is queued, one for each of its texture chunks, and the buckets are flushed in rising number. So shader lists draw in the order they were first used, and within one list the texture chunks draw in index order (texture chunk 0 first), not in the order of first use (High; SPEC-0046, "Fade level quantizer and draw colour scale"). Each bucket keeps four sub-lists. The pass byte of the most recently entered type-4 node, 0 at the start of a frame, picks the sub-list of every leaf queued after it, and the flush draws sub-list 0 first and 3 last within a bucket, each in queue order (High). Test vector: leaves queued as A (pass 0), B (pass 2), C (pass 0) in one bucket draw in the order A, C, B.
4. Frustum culling by the node bounds is optional for the clean side. The bounds are exact, so they are safe to use. The original classifies the eight corners of each box: group nodes against all six sides (+x, −x, +y, −y, far, near), mesh leaves against every side except far, so a leaf partly beyond the far plane is not clipped; a box with all corners beyond one side is culled. The full rule is in SPEC-0046 (Culling).
5. Each mesh leaf draws its batches with its material group (SPEC-0003): textures, blend and alpha test. Mode-2 materials draw the mesh twice with the same positions, colours and normals: first pass with the group's first register set and the first half of the UV array, second pass with its second set (usually additive) and the second half (see "Two-pass batches").
6. **Vertex pass size (High for the caller and data, SPEC-0046; the 128 is only a scratch size).** The 128-position transform routine of the original is not part of the batch draw: it belongs to the character shadow volumes, where it moves the hull points of a type-33 unit (at most 50 per unit; SPEC-0046, Vertex pass). Batches of this spec are transformed by the vector-unit programs and have no 128-vertex limit. The draw order and per-frame culling that surround this step are in SPEC-0046.

### Spaces and placement

- Level display tree (type 3): vertices are already in world space. All 74,821 leaves lie within the root box; no transform is needed.
- Placed objects (type 29): multiply by the object's current matrix (+0x100): the rest matrix at +0x0C0 with the scales of +0x140 after load, then the motion-stream pose of SPEC-0028 section 10 (see Placed objects).
- Mesh containers inside characters and model sets: model space. Characters are skinned by their skeleton (SPEC-0005) before placement.
- Lighting: level geometry (layout B, program 0) is unlit; its vertex colours are baked. Batches drawn with the lit programs 1, 2 and 6 are lit per draw from the draw's light block, with the light directions given in the drawn model's space (SPEC-0046). Layout-C batches drawn with program 4 are unlit.

### Coordinate conventions

- **Y is up.** The hero skeletons span about 0.1 to 3.3 on Y (outfit 504) and 0.1 to 3.0 (outfit 512); other characters range from much smaller to much larger. Level floors lie along X–Z.
- Characters are mirror-symmetric in X, and **face +Z**: feet point toward +Z and tails extend toward −Z, in every outfit and character model set checked.
- Units are the game's own; Tor is about 3.3 units tall.
- Handedness (High: the camera draws the direction forward × up toward the right edge of the screen and world up toward its top): the space is right-handed with +Y up, and texture v = 0 is the top row of the image. No axis is mirrored. With Y up and facing +Z, the character's right side is at −X.
- Check: world pack 1023 (Meridell Village) has a shop sign whose texture carries readable text, placed in front of a sign board. Under the reading above the text reads correctly from the open side, with +u running to the viewer's right and +v running down the world Y axis, and the board lies behind the text. A left-handed reading mirrors the text. All three copies of the sign in that pack agree.

### Radius from a box (High for its foliage use)

For a foliage patch box with X and Z sizes W and D, the loader computes a base radius r = 0.7072 × max(W, D). Patch setup adds one half of the near model's bounding size to r and uses the result as the patch bounding-sphere radius for the per-frame foliage frustum test (SPEC-0006, Type 16; foliage draw in SPEC-0046). This is distinct from a mesh-leaf's stored sphere radius and squared-radius field in Node bounds. The constant is exactly 0.7072 in the computation; why that value was chosen is not encoded anywhere (0.7072 is close to the square root of one half, which is the half-diagonal of a unit square).

Synthetic check: W = 4, D = 2 gives base radius 2.8288. With a near-model bounding size of 2, the patch radius is 2.8288 + 0.5 × 2 = 3.8288.

### Draw list limits (High; replaces the earlier "Draw pages")

Two fixed limits of the original's draw list can change the picture when a frame is very full. There are no numbered pages with a set-up of their own.

- **Tinted draw colours.** When the draw colour changes to one that is not neutral (SPEC-0046, fade level and draw colour scale of the display-list walk), the walk that draws the queued leaves takes one 0x30-byte colour record from a list made for 50 records. There is one such list for each of the two frame buffers, emptied once per frame. The fullness test lets a 51st record through (it is written just past the list). After that no record is given: the colour change is skipped, and the leaves that follow draw with the colour sent last. The walk still counts the skipped colour as the current one, so the same colour is not tried again until another colour comes between. Neutral colours take no record. The return to the default colour at the end of the walk needs one too, when the last colour differs from the default.
- **Queued items.** A frame's draw list holds at most 15,999 queued items (mesh packets and state changes together). Later ones are dropped.

Whether a real scene reaches either limit is not known (Low). Default (rewrite choice): no limit. Test vector (synthetic): 60 leaves in one frame with 60 different tinted colours: leaves 1 to 51 draw in their own colour and leaves 52 to 60 in the colour of leaf 51.

## Edge cases and error handling

- **Empty mesh containers** (64 type-8 chunks with only the end marker): no geometry.
- **Incomplete character model sets (High; none on disc).** A set is stored only when its chain gave a flat bone table, a first mesh child and a shader list, and when fewer than eight sets are stored already; otherwise it is dropped with a message and takes no index, so later sets move down by one. A chunk of an unknown type ends the walk of the chain, and what was found before it still counts. A texture chunk beyond the list's own count, or before the list, gets no slot. Of two later children with the same role (10 to 20), the last one keeps the slot. All 1,339 sets on disc are complete, their first child always has role 1 and type 13, and no set repeats a role.
- **Multi-packet leaves** (packet kind 1; High): the 13 leaves are resource 9, type-12 children 16 to 28. Children 16–23 use material group 20 and children 24–28 group 21, both with CPU vertex animator 3 (the glow pulse of Tor's weapon and shield Mote glows, SPEC-0003, group byte 0x29). No other leaf names a group with a nonzero animator byte. The packet's first word (offset 0x00) is the vertex count N of the leaf, which equals the leaf's total vertex count at +0x64 (22, 20, 24, 38, 24, 22, 16, 20 for children 16 to 23 and 32, 28, 32, 40, 28 for children 24 to 28; High, D781, checked on all 13; it is not a quadword count and it is not 0). The words at 0x04 to 0x18 and 0x2C to 0x38 and 0x44 to 0x4C are 0 on disc. Pointer fields at packet offsets 0x1C, 0x20, 0x24, 0x28, 0x3C and 0x40 (offsets from the packet start before the load fix-up) lead to four small tables and to two byte-identical draw packets, which are a double buffer for the CPU rewrite. The tables, each with one entry per vertex (High, D781; the draw packets' layout was read for all 13 leaves):
  - 0x1C: N 32-bit offsets, each the position inside a draw packet of that vertex's colour quadword (four 32-bit words red, green, blue, alpha); the entries step by 16 bytes from the first one;
  - 0x20: N quadwords of four words each 128 (the neutral colour 1.0). None of the three vertex animators reads this table, and the draw queues only the packets themselves (High), so it may be ignored;
  - 0x24: N 32-bit offsets, each the position inside a draw packet of that vertex's texture-coordinate quadword (two floats s and t, then two zeros); again 16 bytes apart;
  - 0x28: N quadwords of four floats (s, t, 1.0, 0): the vertex's original texture coordinate (t is 0 or 1, the s values are the authored ones and are equal to the s stored in the draw packets on disc);
  - 0x3C and 0x40: the two draw packets (even and odd frame), equal in length (0x360 to 0x7F0 bytes) and equal in content on disc. The draw packet is an ordinary packet whose colour quadwords hold (128, 128, 128, 128) and whose texture quadwords hold the s and t of table 0x28.
  Per vertex i the animator writes into the draw packet of the current parity: the colour quadword at the table 0x1C offset becomes the chosen 16-byte preset (so red, green, blue come from the preset and alpha is the pulse), and the float s at the table 0x24 offset becomes (the s of table 0x28 entry i) + A, where A is the shared scroll phase of SPEC-0034 section 12. Only s moves; t is untouched.
  - at load, the fix-up relocates fifteen of the packet's pointer words (0x0C to 0x40 except 0x44, and 0x4C) and binds the group's CPU vertex animator into word 0x44 of the packet (see "Packet pointer relocation");
  - each frame, the animator rewrites the draw packet of the current frame parity, and the draw sends the packet whose pointer is at packet + 0x3C on even parity and at packet + 0x40 on odd parity.
  Each draw packet decodes as a normal packet. Its batches use V4-32 positions (w = 1.0) with V4-32 UVs (z = w = 0) and a zero second array. A clean side that does the glow pulse itself may draw either copy.
- Stream padding: after the last batch, a packet may contain zero or 0xCDCD fill up to its quadword count. Stop parsing at an unknown VIF command or at the packet end.
- A batch whose UNPACK sequence doesn't match layout A, B or C: skip it and log it. None occur on this disc apart from the multi-packet case above.
- A placed-object offset outside the payload: ignore that reference.
- **Layout-C batches with a program-2 material** (52 batches, never drawn) and **layout-A batches with a program-1 material** (5 batches): see "Vertex program".
- **Unlit colour above 255** (Medium-High): programs 0 and 4 output trunc(byte × s) with no limit. The GS (public PACKED RGBAQ format) keeps only bits 0–7 of each lane, so the value wraps modulo 256. For example, byte 200 with s = 1.5 gives 300, which the GS sees as 44.
  - On disc, level-geometry colour bytes are at most 245 (no 255s; 13.5 million vertices, 3.7 % with a channel above 127), so no wrap happens while every scale lane is at most 255 / 245 ≈ 1.041. The default draw colour gives 1.0.
  - The reddish negative-opacity scale (1.2 on red, SPEC-0046) would wrap the 27 level vertices whose red byte is 214 or more (213 × 1.2 still truncates to 255), if it were ever applied to level geometry; no such path is known.
  - Clean side: reproduce the wrap for strict parity; otherwise clamp to 255.

## Test vectors

Synthetic:

- Strip: 6 vertices with flags 0x80, 0x80, 0x00, 0x00, 0x80, 0x00 give triangles (0, 1, 2), (1, 2, 3) and (3, 4, 5). Vertex 4 emits nothing.
- A batch of N = 3 in layout B is: STMASK 0x3F3F3F3F; UNPACK V3-32 ×3 → address 1; masked S-8 ×3 → address 1; UNPACK V4-8 (unsigned) ×3 → address 4; UNPACK V2-32 ×3 → address 7.
  - As u32 codes: 0x20000000 followed by the mask word 0x3F3F3F3F; then 0x68038001, 0x72038001, 0x6E03C004, 0x64038007, each followed by its data.
  - (Command 0x68 = V3-32, 0x72 = masked S-8, 0x6E = V4-8, 0x64 = V2-32; immediate bit 15 = FLG and bit 14 = USN.)
- Packet header: u16 at 0 = 0x801A (EOP, NLOOP 26). u16 at 2 = 0x0105 (packet is 261 quadwords = 4,176 bytes). u32 at 4 = 0x312E441A (slot size N = 26 in byte 4; record kind 4 in the low nibble of byte 5; PRE = 1, PRIM = 0x25C, NREG = 3). REGS u64 at 8 = 0x0000_0101_0000_0512 (ST, RGBAQ, XYZ2). The bytes 0x0C = 1 (data offset) and 0x0D = 1 (one tag per batch) sit in the REGS bits the GS ignores.
- Disc packet header (resource 544, the leaf at payload offset 0x180, packet at 0x210): NLOOP 52 with EOP, quadword count 252, slot size 52, byte 5 = 0x44 (kind 4, PRE), PRIM 0x25C, data offset 1, one tag per batch.
- Two-pass batch, N = 46: first tag byte 5 = 0x54 (kind 4, "more passes", PRE), data offset 2; positions at 2, colours at 48 (layout B), UVs at 94; pass-0 UVs are entries 0–45, pass-1 UVs entries 46–91.
- Node bounds: a leaf whose vertices span x −1…3, y 0…2, z −2…0 has min (−1, 0, −2) and size (4, 2, 2). R is the largest distance from the stored sphere centre to any vertex, and +0x3C = R².
- Placement: matrix columns X = (0, 0, −1), Y = (0, 1, 0), Z = (1, 0, 0), translation (10, 0, 5) (a yaw of 90°) maps local (1, 0, 0) to world (10, 0, 4).
- Colour: lit programs (1, 2, 6) byte 16 → 1.0, byte 24 → 1.5; unlit programs (0, 4) byte 128 → 1.0, byte 64 → 0.5.
- Unlit overflow (programs 0 and 4): byte 245 with s = 1.0 gives 245. Byte 220 with s = 1.2 gives 264, which the GS sees as 8.
- Same layout, different program: a layout-C vertex with byte 128 drawn with program 4 and s = 1 gives 128. The same byte drawn with program 1 and L = 128 gives min(255, 128 × 8) = 255.
- Skinning (synthetic, identity rotations): bone b0 translates by (0, 1, 0), bone b1 by (0, 0, 2); p = (1, 0, 0), weights (0.5, 0.5, 0). Near: P = 0.5 (1, 1, 0) + 0.5 (1, 0, 2) = (1, 0.5, 1). Far: P = (1, 1, 0). With weights (0.5, 0.25, 0) the near result is 0.5 (1, 1, 0) + 0.25 (1, 0, 2) = (0.75, 0.5, 0.5): the weights are not renormalised.
- Lit vertex (the scene default lights of SPEC-0046, identity model rotation, colour scale (1, 1, 1, 1)): normal (0, 1, 0) and colour bytes (16, 16, 16, 16) give output RGBA (148, 148, 156, 128); normal (0, −1, 0) gives RGB (50, 50, 50), the ambient alone.
- NPC part (disc, region resource 1002, the first kind-3 record, "Lady Marissa", model set 0): leaf group 0 is untextured with slot 1, and the record's colour word 1 holds bytes 255, 152, 83. With vertex colour byte 20 (1.25), lit colour L = 128 per channel and s = (1.0, 0.59608, 0.32549, 1.0), the part's output is (160, 95, 52) in GS units, an orange part. With s left at (1, 1, 1, 1) the same vertex gives (160, 160, 160), grey-white.
- Unlit vertex, colour scale (1, 1, 1, 1): bytes (128, 64, 32, 128) give output (128, 64, 32, 128), so the texture is drawn × (1.0, 0.5, 0.25) with alpha 1.0.
- Handedness (synthetic): a quad with (u, v) = (0, 0) at (0, 1, 0), (1, 0) at (1, 1, 0) and (0, 1) at (0, 0, 0) has dP/du = (1, 0, 0) and dP/dv = (0, −1, 0). Its readable side faces dP/dv × dP/du = (0, 0, 1): a viewer on +Z looking toward −Z sees the text unmirrored, with u increasing to the right.

Attach points (disc; angles not listed are 0):

- Tor (resources 504 and 505, 58 bones): k0 bone 19, t (−0.184, −0.093, 0.059). k1 bone 11, t (0.184, −0.093, 0.059). k2–k4 bone 0, zero offset. k5 bone 10, t (0.300, 0.170, 0). k6 bone 33, rz −0.9312 (−53.35°), t (−0.186, 0.189, 0). k7 bone 6, t (0, 0.463, 0.306). k8 bone 33, ry π, t (0, −0.034, −0.117).
- Roberta (resources 512 and 513, 62 bones): k0 bone 19, t (−0.147, −0.085, 0). k1 bone 11, t (0.224, −0.074, 0). k5 bone 10, t (0.25, 0.15, 0). k7 bone 6, t (0, 0.366, 0.376). k2–k4, k6 and k8 are bone 0 with zero angles and a zero offset (no sheath and no back slot).
- Synthetic: with B a pure translation to bone 19's bind position (−1.558, 2.045, 0.078), Tor's T_0 is (−1.742, 1.952, 0.137). With B a pure translation to bone 33's bind position (0, 1.864, −0.208), Tor's W_6 has X axis (0.597, −0.802, 0), Y axis (0.802, 0.597, 0), Z axis (0, 0, 1) and origin (−0.186, 2.053, −0.208).
- Previous bank: after two frames with W_0 = A and then W_0 = A', the previous bank holds A.

Item model registry key: resource 549 has header u16 5 and loads into the weapon slot (base 98), so it registers as item 103 (Sword of the Ancients). Resource 561 has header u16 9 and loads into the shield slot, giving item 107 (Iron Shield). Resource 575 has header u16 36 and loads into the fixed slot (base 0), giving item 36.

### Test vectors: one real mesh leaf, decoded (disc)

- Resource 544 (Wooden Sword), the type-13 chunk at resource offset 0 (payload at 16). The mesh leaf at payload offset 0x180 has material group 119, packet kind 0, 106 vertices in 2 batches (52 and 54). Its packet is at payload offset 528 with quadword count 252.
- First batch (N = 52), UNPACK sequence after STMASK 0x3F3F3F3F: V3-32 positions to address 1; masked S-8 flags to address 1; V4-8 colours (unsigned) to address 53; V3-32 normals to address 105; V2-32 UVs to address 157; then MSCNT. This is layout C, lit without skin weights (colours at 1 + N, normals at 1 + 2N, UVs at 1 + 3N). The next batch (N = 54) uses addresses 1, 1, 55, 109 and 163.
- Vertices 0 to 5 of batch 0 (positions, flag, colour bytes, normal, UV, rounded to four places):
  - 0: (0.2816, -0.0717, 1.1821), flag 0x80, colour (12, 12, 12, 16), normal (0.3941, 0.9087, -0.1374), UV (0.0172, -0.0394).
  - 1: (0.2257, -0.0717, 1.0785), flag 0x80, same colour, normal (0.3869, 0.9210, -0.0460), UV (0.0243, 0.0330).
  - 2: (0.2125, -0.0563, 1.1424), flag 0x00, normal (0.2971, 0.9531, -0.0584), UV (0.1074, -0.0029).
  - 3: (-0.1834, -0.0710, 1.5369), flag 0x80. Vertex 4: (-0.0994, -0.0434, 1.4994), flag 0x80. Vertex 5: (-0.2953, -0.0717, 1.3850), flag 0x00.
- Triangles of this batch, one for each unflagged vertex: (0, 1, 2), (3, 4, 5), (6, 7, 8), (9, 10, 11), (12, 13, 14), (13, 14, 15), (14, 15, 16), (15, 16, 17), (18, 19, 20) and so on (short strips of one to five triangles). The batch has 22 flagged vertices among its 52 and so 30 triangles; batch 1 has 20 flagged and 34 triangles. The leaf draws 64 triangles from its 106 vertices.
- Bounds against vertices. Leaf box minimum (-0.2953, -0.1084, 0.2885) and size (0.5911, 0.0734, 1.4829); the vertices of both batches span exactly that box. Sphere centre (0.0955, -0.0713, 1.0075), R = 0.7724 (the farthest vertex lies at that distance), R squared = 0.5965.

## Open questions

Numbers of removed questions are not reused.

- Resolved: **Vertex colour scale**: it follows the vertex program. Lit programs 1, 2 and 6 use 16 = 1.0; unlit programs 0 and 4 use the byte times the per-draw colour scale with 128 = 1.0 (SPEC-0046, Light slots and the lit draw). **[High]**
- Resolved: **Handedness**: right-handed, +Y up, texture v = 0 the top row, no mirroring (see Coordinate conventions). **[High]**
- Resolved: **Mesh kind per path**: there is no per-packet mesh kind; the program is the pass's material program word (see "Vertex program"). **[High]**
- Resolved: **Skinned extra alpha term**: it is the specular highlight of program 6, near state only, with no header flag (SPEC-0046, "Specular alpha term of program 6"). **[High for the arithmetic]**
- Resolved: **Skinning**: the slot-to-matrix mapping is in SPEC-0005 and the vertex-program arithmetic is in "Skinning and lighting in the vertex program". **[High for the arithmetic]**
- **Layout-C batches with a program-2 material** (52 batches; the resources are listed under Vertex program; the load-route facts that follow cover the 26 batches in top-level wrappers): the load-route count rules out 697 and 698 (no SlotLoad route), 865 (its apparent owner-module loads use a slot word never assigned), and 1265 (its only loader is the unreached pack 1259). Resolved SlotLoad arguments in reached module 893 include 903 and 904; the reached pack 947 loads region 948 from its first slot. Region 1216 is never loaded either: no level script loads it, including those of module 1184 (SPEC-0006, never-loaded characters in visited areas; Resolved). Resolved: whichever of these resources load, all 52 batches are in the role-0 second child of each set's mesh container, which the model-set loader skips (only the first child and roles 10 to 20 are kept), so they are never submitted and the program-2 mismatch never shows. Default (rewrite choice): skip them. **[High that they are never drawn; Medium for load-route boundaries]**
- Resolved: **Alpha bytes of lit skinned vertices**: there are none of 100 or more. The old count of "about a third" came from reading the bone-slot array as if it were the colour array: a skinned batch (layout A) holds two arrays of four bytes per vertex, the colour first and the bone slots after the normals and weights, and the fourth byte of a bone slot is the fill value 205 (or 62, 63, 191 and similar), not an alpha. The colour array is the first four-byte array. Over all 5,150,265 vertices of the layout-A program-2 batches (basis under Packet) its alpha byte is exactly 16 in 5,150,249 and 0 in the other 16; its red, green and blue bytes are 0 to 31 (so at most 1.94 after the divide by 16). Over all 116,172 vertices of the program-6 batches the colour alpha byte is 0 and the colour bytes are 0 to 25. So the rule is the plain one: alpha out = min(255, 128 × (alpha byte / 16) × s_a) = 128 × s_a for a byte of 16, which is opaque (128 = 1.0) at the normal draw scale and changes only with that scale. Nothing saturates, so characters do not draw wrongly under the 16 = 1.0 rule, and no alpha test is needed to explain the data. Test vector: colour bytes (20, 20, 20, 16) with s = (1, 1, 1, 1) and L = 128 give RGB min(255, 128 × 20 / 16) = 160 and alpha 128. **[High]**
- Resolved: **Type-20 instance id and secondary distances.** The id at +0x40 is a zone column for the zone-visibility query, and the distances are D1 (draw), D2 (near/far switch) and an unread third value (Instanced meshes; SPEC-0046, Per-frame draw order). **[High]**
- Resolved: **Draw pages.** There are none: the records are the tinted colour records of a frame, with a visible effect only when one frame needs more than 51 of them (Draw list limits). A rewrite may use any draw-list scheme that keeps the order of SPEC-0046. **[High for the rule; Low for whether play reaches it]**
- **Role ids of mesh-container children.** Resolved in part: meanings depend on the consumer. Character attachments use roles 10–20 for slots 0–10; the book-page loader of resource 576 dispatches roles 0, 100, 200 and 400 as described under Child role dispatch (outside resource 576 those values are only registry keys, for example role 100 in resources 528, 856 and 1259). The sky-dome loader uses roles 1, 2, 3 and 10 for its layer slots; only roles 1 and 10 occur in the three loaded domes (SPEC-0046, Sky domes). World-pack children use role IDs as common-object registry keys, not as semantic names; the world-pack scan found 150 distinct IDs, with ordinary values through 282 and the separate special role 401. This count does not cover every type-8 resource. The role-id field is read only from the headers of type-8 children, so the type-5 model sets, the type-11 headers inside placed objects, the 0x70-byte part records and the second table of type 29 have no role ids (Resolved; Medium-High). The type-3 node selector is a zone column (Drawing a node tree). The type-4 layer flag values and their story-layer rule are in SPEC-0046 (Culling). [High for explicit mappings and count; Medium-High that no broader meaning is established.]
- **Multi-packet leaves**: the contents of the four small tables. Resolved (D781): the per-parity packet choice of the 13 glow-pulse leaves of resource 9 and the contents and use of the four tables (colour offsets, neutral colours, texture offsets, original texture coordinates) are in Edge cases, Multi-packet leaves. **[High]**
- Resolved: the mesh-leaf floats at 0x70–0x8F are read by nothing (Mesh leaf table). The type-4 distance fields that drawing does not use stay unread. **[High]**
- Resolved: **Vertex pass size** (see Drawing a node tree step 6): the 128-position pass is the shadow-unit transform of SPEC-0046, fed by type-33 hull points; it is only a scratch limit and does not apply to batches. **[Medium-High]**
- Resolved: **Object-level distance cull**: the 350-unit submit cull (SPEC-0046) applies to the character render objects of the frame's object lists; level geometry uses the node culls of Drawing a node tree. **[High]**
- **Resolved: type-8 child-payload fix-up.** The world type-8 handler does not relocate the container header or zero pad. It applies pointer relocation to ordinary child node-tree payloads, with each child payload as its own relocation base and the current shader list supplied for material handling. The special role-401 path remains separate. Whether a type-8 chunk can come before its shader list in a chain is not established here (SPEC-0006 open questions); the role of every relocated field is specified under Mesh container and Node tree.
- **Resolved: type-8 child dispatch source.** The values 0, 100, 200 and 400 are the child role IDs in header bytes 14–15 (+0x0E), not chunk types or payload codes. The values select the actions described under Child role dispatch. Resolved: the dispatch belongs to the book-page loader. Role 0 names the paper-picture material group (the count is that group index), role 100 is the curved page sheet, role 200 the decoration mesh and role 400 the glyph-sheet material; the first three also drive the page drawing described in SPEC-0024 (Book records) and SPEC-0035, section 6.1 (High).
- **Types 2000 and 2001**: their layouts are in SPEC-0024 ("Book records"). Resolved: their only stored pointers are the layout chunk's payload-relative pointer to the glyph records and the text chunk's in-place strings, both under Book records in SPEC-0024 (High for the layout chunk's pointer, which the loader turns into an address; Medium-High for the text chunk, whose strings the loader leaves alone).
- **Loader of the top-level type-13 chunks**: Resolved: resource 7 loads at boot with the item data, and resources 544–575 load through the item display slots, which register them as in "Item model registry key" (SPEC-0002, SPEC-0021). **[High]**
- Resolved: **Load status of computed loads.** Every computed region-slot load has a bounded set of region indices, so no region depends on an unknown run-time argument; a region named only in a slot-buffer reservation is not loaded (see "Load status of mesh resources").
- Resolved: **Load status recount.** The counts of "Load status of mesh resources" now use SPEC-0006's 174 reached packs: 174 world packs reached, 2 reachable only from the unreached pair 683 and 1003, 15 with no route; 436 character regions reached, 59 only from unreached packs, 60 never loaded. SPEC-0021 still counts on its own earlier basis. **[Medium]**
- Resolved: **Packet pointer relocation.** Only kind-1 packets are relocated beyond the leaf's own packet offset, and the relocated words and the animator slot are listed under "Packet pointer relocation". On disc only the words 0x1C, 0x20, 0x24, 0x28, 0x3C and 0x40 are non-zero: the animator uses 0x1C, 0x24 and 0x28, the frame-parity choice uses 0x3C and 0x40, and nothing needs 0x20 (Multi-packet leaves). **[High]**
- **Standalone type-13 chunks**: seventeen of the 74 LOD child links point to a node that is not a group node. Resolved: all seventeen targets are mesh leaves (the other 57 are group nodes) (High). Answered: where they are drawn is in SPEC-0046 (Held items and character attachments) and SPEC-0021, with resource 7's shader list. **[High]**
- Resolved: **Attach point 7**. It is the status display anchor: every status effect start, the per-tick follow of the shown status effect and the immunity-block effects read its origin T_7. **[High]**
- Resolved: **Type-33 bank index**. The byte is one bone index across the render object's three bone-matrix arrays; the two thresholds are the counts held at the start of its first and second skeleton records (see Bank index). The arrays are the main, sub-part and face outputs of the shared pose pass of the drawn character (SPEC-0046, Character part draw and the skin palette). Its use in the shadow behaviour is in SPEC-0046. **[High]**
- Resolved: **Type-33 edge lists**. In all 14,741 non-empty units the stored list holds every edge between two triangles whose normals differ, and leaves out only the edges between triangles whose normals agree (dot product 0.999 or more): the unlisted triangle edges number 50,217 of 294,873 shared edges, and none of them is bent. Every triangle edge is shared by two triangles. Use each unit's stored list as given; adding edges changes nothing. Worked example: unit 0 of resource 504 has 12 triangles, 18 distinct triangle edges, 14 listed and 4 unlisted flat diagonals (SPEC-0046). Three listed edges across the disc name two triangles that do not both contain the edge; they are used as listed. **[High]**
