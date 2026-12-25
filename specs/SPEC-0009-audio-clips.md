# SPEC-0009: Audio clips, music streams and music selection

- Answers: D1120; D1080; D1073; D1076; proactive (open question sweep, world and talk); proactive; proactive (open close-out); R-0190 (the world-load audio reset after a movie: which loops survive and the music restart with the current world unchanged); proactive (spec consistency pass); proactive (sound driver read); proactive (death, geometry and movement check 2026-11-29); proactive (independent sound re-check 2026-11-29); D143; D186; D297; D294; D320; D343; D487; D499; D516; D526; D649; D697; D758; D950; D985; D992; D1029; D1057; D1066
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: World-item records (below): High that they are the world-item pool of SPEC-0021 and play no sound; timed queue High (it is the group alert board of SPEC-0029). VAG one-shots: High. Emote voice banks (resources 144 and 145): layout, directory positions and table values High; roll rule and directory lookup High; hero shift High; character stride and voice sets High; emote clip playback High; survey of reachable clips High for the bank counts; emote requests are described in SPEC-0022. Stereo streams: High. Music selection, the per-tick controller, the level-script override and its clears, the interactive segments, the two intensity inputs, the adventure zones, the missed-combat quirk, the world-load audio reset, the reverb pairs, the run-time flag's rule, the area-to-row rule, the volume ramps, the stream crossfade and the list of banks that nothing selects: High (the story wording of the flag's spans is orientation only). Stingers (clip mapping, bound, one at a time, cooldown, ducking): High. Pickup showcase task (formerly read as a track selector for tracks 163 to 166): High. The SetMusic host call: no script call site (High). Default cue volume and the area-slot users: High. Gain chain (Music, Sound-effects and Voice gains, start-up gains 1.0, emote-clip volume): High. Pause level and stream gate: High. Sound banks and sound blocks: SPEC-0031. Player audio slots: none exist; the routines once listed there are the trigger fire step (SPEC-0030) and movie-library code (SPEC-0008): High.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (correction pass) Music registers: the data of all 134 banks was parsed. It writes registers 0 and 1 (0 or 1) and 2, 3, 4 and 6 (only 0), so registers 3, 4 and 6 stay 0 and the parts waiting for another value never play. The text had only covered the game's side.
- (correction pass) Streams: a finished fade-out loses its voice record in the original; default: free it.
- (correction pass) Intensity inputs: added that the combat music of a paused fight goes on, and that the adventure level and its zones still run in a freeze.
- (correction pass) Overrides, Clears: the map page clears the overrides only when it is left with Select; Triangle on the map or in the journal clears nothing.
- (correction pass) Overrides and Intensity inputs: added the call in module 678 that sets the excite level to 80, and how long a script's excite level counts (one controller tick, with an adventure tail of about half a second for the top layer).
- (correction pass) Script cue ids: added pack 1250 (block 451, cue 7, four voices).
- (correction pass) Interactive segments: added that the combat pair and the exploration layers have equal tempo in 6 of the 93 banks.
- (correction pass) The driver puts stinger, emote, stream and music volumes on its squared curve: silent limit now 96 (102 for four banks), stinger line, stream start volume and the Level 700 example changed.
- (correction pass) Streams: the rise of a new ambient stream begins once the sound driver has answered the start. Effect and stinger index: pointer to the loudness rule, and that a volume above 1,024 is no louder than 1,024.
- (correction pass) Volume and ramps: the stop-row fades now give both the ticks until the volume reaches its end and the earlier tick on which the music falls silent.
- (correction pass) Mortogs and Miamice removed from the characters that raise the music when struck; pack 1411 has no fight; the selector of each Act 4 pack added, with the different keys of music and haze
- (correction pass) Stream 200 is played by rows with stream offset 54; a hero death or reset also reopens the combat window.
- (correction pass) The music controller uses the current world's music row (row 0 with no world), not a hero value; the order of the controller's steps restated.
- (correction pass) Disc corrections to music data: exploration window mixes (child 3 uses 70 to 100 in all 93 banks); banks 34 and 101 mute only channels 12 to 14; adventure zone radii are 0 to 500 outer and 3 to 200 inner; bank 78 is not reached by the default row and ten more flagged banks never play.
- (correction pass) Option-made gains are truncated single-precision products (cue volume 1023 and not 1024 at option 100); ducked and pause vectors corrected to 419 and 209; one level script passes a stinger factor of 1.2; excite value above 99 detail.
- (correction pass) Emote clips: the reachable hero positions are 3 to 170 and 186 to 353 for body requests and 9 to 179 for face requests; 255 is not tested by the lookup; face clip priority detail; empty stride offsets, hero median size and largest decoded stream wording corrected.
- (correction pass) Banks 34 and 101: their music never starts (name links fail), so the earlier note that only three channels are muted no longer describes what is heard.
- (correction pass) The list of stinger calls that play nothing now includes the hero hit, death, long-fall and attack requests.
- (correction pass) Pickup showcase task Retitled; the task is started by a thread-start routine and is live; fixed the state-word, camera-pair, wait and end-step sentences
- (correction pass) Summary, confidence, open questions, test-vector label Aligned with the corrected description
- (correction pass) Track row table: the stop values of the bank offset fade the playing bank to silence and do not unload it, and no table row uses the keep value -1; the old wording said the bank stops.
- (correction pass) Interactive segments: the bytes after the setup message of child 0 are one to four zero bytes of padding (not a stale copy of header data); the jump in the setup stops the child before it could read them.
- (correction pass) Interactive segments and Behavior: the start request of a bank carries a pending word of 0, while the channel's own start argument is the excite maximum M (100), which only clamps the global excite G; the earlier wording "start argument 0" was wrong.
- (correction pass) Intensity inputs: the active character list buffer has room for 45 entries (180 bytes) but the list builder has no bound check, so no code caps the list; the 89.75 floor holds for k up to 45 and the target stays above 50 up to k = 203.
- (correction pass) Volume and ramps: gains bullet now names the front-end fade step as the only other writer (lowers Music and Sound effects gains by 0.05 per tick, clamped 0 to 1).
- (correction pass) Effect and stinger index: the music-state reset of the world-load audio reset (synchronous world loads and the movie hand-off) sets the stinger-4 last-start time back to 0, so the 40 s limit forgets earlier stingers and stinger 4 can play again at once after such a reset. Pickup showcase task: remaining "track" wording for the pose codes 163 to 166 changed to "pose" so the section agrees with its own heading (no behavior change).
- (correction pass) Stream header bytes from 0x18 hold the same four values in every stream instead of zero; stinger clip lengths and the largest stream size corrected.
- (correction pass) The game sends the bank volume on the 1,024 scale and the driver applies the bank record's volume; a new area sound block and new stream wait until the new bank is playing; one stream channel falls per tick; both script exterior loads named.
- (correction pass) Re-checked against the disc and the music code with no change to the facts: stinger and stream headers, the stream header fields and silent padding counts, the emote bank directories and clip headers, table 4 value ranges and defaults, the progress-selector rules, the area-to-row examples and selector counts, the reverb and volume-ramp rules.
- (correction pass) Interactive segments: the equal-length rule is narrowed. In all 93 interactive banks children 1 to 3 share one length and tempo and children 4 and 5 share another; the combat pair differs from the exploration layers (equal length in 5 banks, shorter in 81, longer in 7), and the two layers of a two-layer bank differ in length and tempo. Pickup showcase task: the camera yaw offset is 0.9425 (the text gave 0.945 in one place), and the two "volume calls" are stinger requests with factor 1.0 (stinger 8 for pose 164, stinger 6 for poses 165 and 166, stinger 7 for the default pose with a cue value); a cue value on poses 164 to 166 does not request stinger 7. Intensity inputs: noted that a configured second intensity register would be written 0 while E is 1 or more and 1 otherwise; none is configured.
- (correction pass) Transitions: the whole-world teardown helper is called by the pause page after its memory-card job, by the credits state and by the game-over page (not only after a memory-card job); it runs the same audio reset and leaves the restart to the next world-load pass. The world-load reset clears the full per-block table of the music driver (four words per block for 144 blocks), while the movie hand-off clears only the count words, and the movie stop runs only when the queue holds a movie and no world slot is mid-read.
- (correction pass) Fights that never reach the combat segment: pack 989 has one row giving bank 39 and stream 166 with the run-time flag off and bank 106 and stream 221 with it on (block 417 either way); both banks are plain loops. The older text of an alternate row and a switch at a story flag is removed. The 25 packs and their banks were re-derived from the disc rows and match.
- (correction pass) Timed queue: the board's change counter steps on every post, including a refused one (the step comes before the capacity check).
- (correction pass) World-item records: the 0xB0 word is the item's serial number handed back by the find-by-id lookup, which itself matches the config record's item id; the give on reset needs a nonzero flag byte at +0x1F of the item's 0x34-byte text row (not exactly 1).
- (correction pass) Emote lookup and playback: added the dispatch of request kinds 0x10, 0x16, 0x17 and 0x18 (which table, which queue, which directory, when the offset applies, four-entry queue that drops the oldest); the directory bound passes a position equal to the entry count (no request on disc reaches it); the consumer's three clip tests. Volume and ramps: the outgoing-bank fall is trunc(tick length x 1,200), which is 20 per tick with a nearest divide and 19 with a truncating divide, with tick counts for options 100, 75 and 50 and the rise counts; stop-row fall table by Music option with residual volume (the fade can stop short of 0 but is inaudible). Transitions: stated the same-bank comparison rule. Run-time flag: added the script events that open and close each selector's span, from the level scripts' flag-setting calls.
- (correction pass) A change of reverb return volume alone is never sent; a playing stinger also speeds up bank-change and stop-row fades to about 6 ticks; the new bank is requested on the step that would reach 0; slots are cleared at a bank switch.
- (correction pass) Stop rows silence only the music bank; stream, area block and creature blocks run under a settled-bank gate that stays closed after a synchronous load into a stop row; bank value -1 keeps only the bank; the minimum fade step is 1.
- (correction pass) Adventure zones need a loaded area slot; at 0 HP the excite level rises without agro enemies.
- (correction pass) Stinger start gate: the third case is a failed bank load; stingers and emote clips are silent in a stop row reached by a synchronous load.
- (correction pass) The always-playing character emote rows use clip indices 8 to 74.
- (correction pass) On a music bank change the old bank is unloaded on the switch tick and the new bank's load is requested only after that unload; added the order of unload, music load, music start, new stream and area block request.
- (correction pass) Script cue ids: per-pack sound block table and cue shapes; pack 735 cue 10 and pack 990 cues 6 and 7 are silent.
- (correction pass) Music selector 6: the two extra sites that set progress bit 85 (packs 1017 and 991) are reached only after the Act 3 start has already set it, so the span never opens early in a normal play-through (Medium-High).
- (correction pass) Pickup showcase task: the two per-pose flags are the hero's weapon-out state (a change plays weapon-slot cue 0 unsheath or 1 sheath at the default cue volume), the "playback handle" wording was wrong, the pickup effect handle is separate, and the weapon stays drawn after poses 164 and 166; hero identity other than 0 or 1 and the uncapped wait raised to High; stinger 4 cooldown is stamped before the volume test; pack 532 area-key step uses its own pack number (row 193); header confidence for the timed queue corrected to High; sound-library-only items (KPV header words, clip header skipping) stated as rewrite choices.
- (correction pass) Per-tick controller, Settled-bank gate: the ended sound of the old music bank also counts as usable, so after a bank change without an audio reset the gate opens on the first pass that sees the new bank loaded, closes until the driver confirms the new music, then stays open; after an audio reset it opens only on that confirmation. Before, the text always waited for the new music to play.
- (correction pass) Per-tick controller, Music option 0: new paragraph. A bank loaded at Music gain 0 is never started; after an audio reset this keeps the area block, creature blocks, streams and emote clips silent until the Music option is raised. Test vector added.
- (correction pass) Volume and ramps, Bank change: the new music starts at volume 1, not 0, and is not started when its target volume is 0. The tick totals are unchanged.
- (correction pass) Streams: added that Sound effects option 0 does not silence a stream that is already playing, with the pause-menu case, the cut instead of a fade, the restart from 1/1024 and a test vector; the Gains test vector says the same.
- (correction pass) Streams: the condition that allows a new stream is that the disc file reader has no queued request; the former text named an unexplained count word.
- (correction pass) Transitions, Area change to a new bank and World-load order: rewritten in the order of the gate; creature blocks, stream, area block and the music start are requested on the pass that first sees the new bank loaded, or after the driver's confirmation when an audio reset came before.
- (correction pass) Transitions, Slots cleared at the switch: now High. States which slots are unloaded (from the lower of the area and music slots upward), why the main and hero blocks stay, and the skipped-slot quirk.
- (correction pass) Stinger and emote-clip rules: start gates now cover Music option 0 after an audio reset (stingers play, emote clips do not); added the quirk of a request at volume 0, which keeps an unmarked voice record.
- (correction pass) Emote clip lookup: event kind 0x17 adds the hero shift only when the hero's identity word is exactly 1; the text said any nonzero value.
- (correction pass) Combat music, who can count: corrected. The shared take-hit puts any region character into the fighting state, not only common enemies. So the Ixi Chieftain's fights have combat music from the first hit he takes, and a struck Target Dummy, Mortog or Miamouse starts it too. The text said bosses never count. Test vector added.
- (correction pass) Combat music, what ends the count: the 120-tick limit belongs to an enemy that searches the last seen place, of any approach kind, not to the strafe lock. The stunned state was added to the list.
- (correction pass) Script cue table: "loop and hold" was wrong for six cues. They are counted loops of 20 or 8 passes, two of which then stop themselves; random and in-turn variants are now told apart; pack 909's cues 9 and 10 have their real shape.
- (correction pass) Stereo stream header: the words at 0x18 are the volume and pan of each channel (first left, second right); the word at 0x0C is the library's buffer size.
- (correction pass) Emote clips: the sound library skips the 48-byte clip header; the text left this to a run.
- (correction pass) Bank change: the fall is 20 per tick; the variant of 19 is kept as one clause.
- (correction pass) Streams, transitions, per-tick controller, area-to-row rule, missed combat, unselected banks, stingers and showcase task raised to High. Camera yaw in the showcase question corrected from 0.945 to 0.9425.
- (correction pass) Class-17 state 20 does occur: it is the hold while a dialogue box or book page is open. These enemies stop counting for the combat music and return to their former state when the page closes. The two places that said it never occurs are replaced.
- (correction pass) The flags that start selectors 8 to 11 (248 and 332) are set in play by the act-start calls of Acts 3 and 4, not only by the stage table.
- (whole-area pass) Music override clears: the two unnamed screen exits are the game-over resume, the item screen's close and a successful load.
- (whole-area pass) Intensity inputs: a hero's default death or reset sets the excitement value and target to 0.
- Corrections from the 2026-11-14 verification pass that had not reached that copy (each statement was re-checked against the game then). Sections: Overrides (level scripts); Streams; Effect and stinger index.

## Summary

Two of the disc's audio families are plain Sony PS-ADPCM, a publicly documented 4-bit ADPCM format with 16-byte frames of 28 samples: **mono one-shots** (VAG) and **stereo streams**. With this spec the clean side can decode them to PCM and play them. Music is played from the sound banks (resources 10–143, SPEC-0031, section 8): a music row selects a whole bank, and the same row selects a stereo stream (resources 146–255) and a sound block. This spec describes the per-tick music controller, how the game's two intensity inputs (combat intensity and the adventure level) switch the interactive segments of a bank, the volume ramps and the stream crossfade, the level-script overrides and the pickup showcase task (earlier called a track selector for music requests; it chooses poses, not music) as far as they are known. The sequence format and the interactive-music commands are in SPEC-0031, section 8. Sound banks (resources 10–143) and sound blocks (347–490) use the sound driver's bank format and are in SPEC-0031.

## Where it lives on the disc

| Family | Resources (SPEC-0002) | Count |
| --- | --- | --- |
| VAG mono one-shots (stingers) | 256–274 | 19 |
| Emote voice banks (VAG-headed clips, no index table; see Emote voice banks) | 144–145 | 2 |
| Stereo streams (" KPV") | 146–255 | 110 |
| Sound banks used for music (MIDI container at the bank tail, SPEC-0031) | 10–143 | 134 |

Two design tables in resource 533 (SPEC-0024) drive the choices in this spec: table 4 (music row to bank, stream and block offsets) and table 14 (stinger clip choice). The area-to-row keys (a 1001 record in each world pack, a default record at boot-executable data address 0x2DA3D0, and two 193-slot tables at data addresses 0x31F2B0 and 0x31EFA8) are described under Music selection, Area to music row.

Resource 576 is not a sound bank. It holds 88 book records, which are not clips and are not decoded by this spec. It is not counted in any family in the table above.

## Layout

### PS-ADPCM frame (both families; public format)

16 bytes per frame, 28 samples:

- Byte 0: high nibble = filter index (0–4), low nibble = shift (0–12).
- Byte 1: flags. Bit 0 = loop end / end of data, bit 1 = loop repeat, bit 2 = loop start.
- Bytes 2–15: 28 signed 4-bit samples, low nibble first.

Decode with the standard filter pairs (0, 0), (60/64, 0), (115/64, −52/64), (98/64, −55/64), (122/64, −60/64), carrying two history samples per channel.

**Who decodes, and the predictor rounding (High that the game program holds no decoder; the hardware rule is the public one and is not on the disc: use it).** The game's own program has no routine that unpacks these frames: it holds no filter-coefficient table and no nibble-unpacking loop, and none of the sound modules shipped on the disc holds the coefficient pairs either. One-shots, bank samples, music blocks and streams are all passed to the sound modules and the sound chip as raw 16-byte frames, and the chip decodes them while it plays. The movie audio is a different codec (SPEC-0008). So the game has no software rule to follow, and the rule is the sound chip's. That rule is public: for each sample, take the signed 4-bit value, move it up by 12 bits, move the result down by the frame's shift with a sign-keeping shift, and add a prediction from the two previous output samples h1 (newest) and h2. The prediction is (c1 x h1 + c2 x h2 + 32) moved down by 6 with a sign-keeping shift, where (c1, c2) is the filter's pair in 64ths: (0, 0), (60, 0), (115, -52), (98, -55) and (122, -60). The sum is limited to -32768 to 32767 and becomes the new h1. This is the rounding form (the +32 before the shift), not plain truncation. A decoder in the rewrite should use it. Dropping the +32 changes a sample by a few units at first, growing to about 25 within one frame (see the real clip vector); the hardware figures cannot be measured from the disc, so this rests on the public documentation of the chip.

### VAG (resources 256–274)

Header fields are **big-endian**:

| Offset | Size | Meaning |
| --- | --- | --- |
| 0x00 | 4 | ASCII `VAGp` |
| 0x04 | 4 | Version (32) |
| 0x0C | 4 | ADPCM data size in bytes |
| 0x10 | 4 | Sample rate: 22,050 in all 19 |
| 0x20 | 16 | Name, ASCII, NUL-terminated (a short label such as "Revive") |
| 0x30 | | ADPCM frames |

Sample count = (data size / 16) × 28. All 19 use filters 0–4 throughout and contain an end flag. Lengths are about 2.7 to 8.5 s.

These 19 clips are the game's numbered effect clips (the stingers). Clip *n* (0–18) is at resource 256 + n. Which clip an effect index plays is set by design table 14 (see Effect and stinger index).

### Stereo stream (" KPV", resources 146–255)

Header fields are **little-endian** u32:

| Offset | Size | Meaning |
| --- | --- | --- |
| 0x00 | 4 | ASCII ` KPV` (a space, then K, P, V) |
| 0x04 | 4 | *S*: ADPCM bytes per channel |
| 0x08 | 4 | Interleave block size: 2,048 |
| 0x0C | 4 | 0xA000: the sound library's stream buffer size; a stream with another value would be refused (High; accept it without testing) |
| 0x10 | 4 | Sample rate: 22,050 (104 streams) or 44,100 (6) |
| 0x14 | 4 | Channel count: 2 in all 110 |
| 0x18 | 4 x u16 | 127, 270, 127 and 90, the same in all 110 streams. The sound library reads them as the volume and the pan angle of the first and then the second channel: full volume, first channel left (270), second right (90) (High). A rewrite plays the two channels hard left and right |
| 0x20 | | Zero up to 0x800 |

ADPCM data starts at byte 0x800. It is interleaved in 2,048-byte blocks: left, right, left, right… Each block holds 128 frames (3,584 samples) of one channel. A stream lasts about S / 16 × 28 / rate seconds.

Near the end, every stream contains silent padding: frames whose header byte is 0xC0 and whose other 15 bytes are zero (1,228 whole silent blocks and 164 partly silent ones over the 110 streams; no other invalid frames exist). Audible blocks can follow silent ones: in 106 of 110 streams, up to 6 audible blocks lie past 0x800 + 2S. The player stops after S bytes per channel (2S bytes of the interleaved data), so decode only that much (S / 16 frames per channel) and output silence for any frame with header byte 0xC0; the audible blocks that follow on disc are never played (SPEC-0031, KPV silence). Set the prediction history to zero after a silent frame. Trailing silence can be trimmed.

### Emote voice banks (resources 144 and 145)

Confidence: layout, counts and table values High; directory positions High; the only triggers are the emote control records in dialogue text (SPEC-0022, Dialogue control records) (High).

Resource 144 has 996 character emote clips with data, at 1,185 directory positions. Resource 145 has 358 hero emote clips with data, at 367 directory positions. Zero-length positions play nothing. The design-table resource (533, SPEC-0024) holds both directories as path records and names both banks by resource number, so they are not cut content. Their use is described under Emote clip lookup.

- The resources have no index, count or name table. Clip 0 starts at byte 0 of the resource.
- Each clip is a 0x30-byte header followed by its ADPCM frames. The next clip starts at the end of the previous clip, rounded up to a multiple of 2,048 bytes. So every clip starts on a 2,048-byte boundary.
- Synthetic example: a clip with data size 0x3F0 occupies 0x420 bytes, so the next clip starts at 0x800.
- Directory counts: resource 144 has 1,185 positions, 996 with a nonzero length and 189 with length zero. Resource 145 has 367 positions, 358 with a nonzero length. The positions are contiguous, and their lengths add up to the bank size in sectors (10,056 for 144 and 3,327 for 145), so each directory covers its whole bank.
- The directory for resource 145 is the path record in the design-table resource (SPEC-0024). It holds 367 entries of (start sector, length in sectors), starting at +0x104 of the record; the count 367 is the u32 at +0x100. Nine entries have length zero, at positions 9 to 11, 41 to 43 and 103 to 105 (High).
- Every clip, including the last one (position 366 of resource 145), has its own directory entry. A decoder reads each clip from its directory position, and a zero-length position plays nothing.

Clip header (big-endian, the same 0x30-byte shape as the VAG clips above):

| Offset | Size | Meaning |
| --- | --- | --- |
| 0x00 | 4 | ASCII `VAGp` in every clip |
| 0x04 | 4 | Version: 0x20 in 862 character clips; 0 in the other 134 character clips and in all hero clips |
| 0x0C | 4 | ADPCM data size in bytes, always a multiple of 16. Character clips: 2,192 to 134,944 (median 15,280). Hero clips: 3,328 to 83,312 (median 14,104, between the two middle values 14,080 and 14,128) |
| 0x10 | 4 | Sample rate: 22,050 in every clip |
| 0x20 | 16 | Name, NUL-terminated. Non-empty in 680 character clips; empty in every hero clip and in the other 316 character clips |
| 0x30 | 16 per frame | ADPCM frames, mono, 28 samples per frame (PS-ADPCM frame rules above) |

The clip names are labels for the emote, not for the character. A clip does not record which character it belongs to; the character comes from the index arithmetic in Emote clip lookup.

## Music selection

Confidence: High.

One music row chooses three things at once: a sound bank from the MIDI container of resources 10 to 143 (SPEC-0031, section 8), a stereo stream from resources 146 to 255, and a sound block (SPEC-0031). The stream is therefore selected by the same row as the bank. The game always starts a bank's music at child 0 of the bank's container; which of the other children sound is then decided by the music data and the game's two intensity inputs (see Interactive segments and Intensity inputs).

### Track row and its fields

Each music row is one record of table 4 of resource 533 (SPEC-0024). Table 4 has 194 records of 40 bytes. The controller reads the row of the current world: each loaded world carries its own music row, set when its pack is loaded (Area to music row), and the controller uses the current world's value on every tick. With no current world it uses row 0 (High). Row ids 0 to 192 are looked up. An id of 193 or more uses these defaults: bank offset 1, stream offset -1 (keep), block offset 1, level 1024, scale 1024, cap 0, reverb values 0.

| Field | Record offset | Meaning | Values in the table |
| --- | --- | --- | --- |
| Stream offset | +0x00 | Stream resource = this value + 146, plus 55 with the run-time flag. | 0 to 54; -1 keeps the current stream |
| Bank offset | +0x04 | Bank resource = this value + 10, plus 67 with the flag (so 77 to 143 with the flag). | 0 to 66; -1 keeps (no row uses it); -3600 or -6000 fades the playing bank to silence without unloading it (the value is the fade time in milliseconds) |
| Block offset | +0x08 | Sound block resource = this value + 395. | 0 to 59; -1 keeps; below -1 stops |
| Cap | +0x0C | Stream fade-in ceiling: the stream's volume rises to Cap x Sound-effects gain (see Streams). | 300 to 900 |
| Level | +0x10 | Target volume of the playing bank before the Music gain (see Volume and ramps). | 600 to 750 |
| Scale | +0x14 | Default sound-effect cue volume: each tick the controller sets the sound manager's default cue volume to trunc(Scale x sound-effect gain) (see Default cue volume). Not part of the bank volume rule. | 1024 in every row |
| Reverb pair 1 | +0x18 (effect type), +0x1C (effect return volume) | Reverb of the second SPU core (core mask 2). | Type 3 to 5 (5 is sent as 4); volume 12987 or 15185 |
| Reverb pair 2 | +0x20 (effect type), +0x24 (effect return volume) | Reverb of the first SPU core (core mask 1). | Type 3 to 5; volume 800 to 12987 |

The two reverb pairs are not MIDI channels or layers; see Reverb.

### Per-tick controller

Runs once per game tick (SPEC-0007) while music is active. The order of the work is: the first reverb pair, the bank volume and bank change, register 2 and the global excite, the creature sound blocks, the streams, the default cue volume, then the area sound block and the second reverb pair (High).

Pass gate (High): the controller and the per-pass voice update run on a pass when no movie is playing and either the world-enable word is set (play), or the title-start word is set and the game-state code is 9. The title sets the title-start word on its passes, and only the game-globals initialiser clears it. So from the first title pass on, the controller also ticks on every front-end pass (title, options, credits, pause). Before the first title pass (card check, logo, legal screens and attract movies) neither runs.

1. Read the row record for the current music row (defaults above for ids 193 and up).
2. Bank override: if an override is in force, it replaces the table bank offset for this tick (see Overrides).
3. Run-time flag: evaluate it (see Run-time flag). It adds to the table bank and stream offsets only, and it is added to negative offsets as well (see Edge cases). It is not added to an override, and it does not change the block.
4. Bank offset:
   - -1: keep the current bank (the stream and block follow their own fields). No table row uses it.
   - -3600 or -6000: fade the current music bank to volume 0 over that many milliseconds (see Volume and ramps). The bank is not unloaded: its music sound goes on silently. The stream (step 7) and the sound block (step 8) are not stopped by this value; each follows its own field of the row, under the settled-bank gate below.
   - 0 or more: the target bank is the offset + 10 (plus 67 with the flag). If it differs from the playing bank, ramp the playing bank down and then start the target at child 0 (see Volume and ramps, and Interactive segments).
5. Reverb: send the row's reverb pairs when they change (see Reverb).
6. Intensity: send register 2 and the global excite (see Intensity inputs).
7. Stream offset: if it is not -1, the stream resource is the offset + 146 (plus 55 with the flag), and the two stream channels crossfade to it (see Streams). If it is -1, the current stream is kept.
8. Block offset: if it is 0 or more, the sound block is the offset + 395 and it is queued into the current area slot (SPEC-0031, Sound slots and their blocks). -1 keeps the current block; below -1 unloads it. The default row gives block 396. A block change has no fade, but it is made only on a pass that passes the settled-bank gate (below): at once when the bank stays the same, and once the new bank has loaded when the bank changes (after an audio reset, once its music sound is playing).

Settled-bank gate (High). The start of a new stream, the loading and unloading of the area block (step 8) and the loading of creature sound blocks (SPEC-0031, Creature blocks and animation sounds) happen only on a pass where no world transition is busy and the music bank is settled: the target bank is loaded in the music slot (a stop row counts as settled) and the music channel holds a usable music sound, or the bank load has failed for good. The music sound is usable when the driver has confirmed its start, and also when it is the ended sound of the previous bank that has not been started again. So the first opening of the gate depends on what came before (High): after a bank change without an audio reset the ended old sound still counts, and the gate is open on the first pass that sees the new bank loaded; the start of the new music is sent off at the end of that same pass, and the gate then closes until the driver confirms that start, and stays open afterwards. After an audio reset (Transitions, World-load audio reset) the channel holds no sound, so the gate opens only when the driver has confirmed the start.

Music option 0 (High). At Music gain 0 the target volume is 0, and a music sound is started only when the volume has to change. So a bank that finishes loading at Music gain 0 is never started. After a bank change without an audio reset this does no harm (the ended old sound keeps the gate open). After an audio reset (a door from the exterior, a movie, a loaded save) the gate stays closed for as long as the gain is 0: no stream starts, the area block and all creature blocks stay unloaded, and no emote clip plays (Stinger and emote-clip playback), so the area, its creatures and the spoken lines are silent although the Sound effects and Voice options are up. Main-block and hero sounds and the stingers still play. Raising the Music option starts the bank from child 0 on the next pass and opens the gate. A clean side that prefers to have the other sounds may treat a loaded bank at gain 0 as settled (a deliberate difference). Test vector: Music 0, Sound effects 75, walk through an exterior door: footsteps are heard, torches and creatures are not; set Music to 10: the music fades in and the area and creature blocks load.

A stop row reached while a bank is still loaded (an area change without a synchronous world load) passes the gate: the old bank plays on silently, the row's stream crossfades in and the row's block loads. A stop row reached by a synchronous world load (a save load, the end of a movie, a door from the exterior) has no music sound, so the gate stays closed until a row with a bank is reached: no stream starts, the area slot stays empty and no creature sound block is loaded, so area and creature cues are silent there.

### Default cue volume and the area slot

Confidence: High.

- Default cue volume: each tick the controller sets the sound manager's default cue volume (the volume a cue call uses when it passes a negative volume, SPEC-0031, Cue playback) to trunc(row Scale x Sound-effects gain). Scale is 1024 in every row and for row ids 193 and up, so the default is trunc(1024 x gain): 1,024 at gain 1.0, 768 at 0.75, 512 at 0.5, 10 at 0.01 and 0 at 0. Before the first controller tick the default is 1,024. Because the controller runs on front-end passes once the title has been shown (Per-tick controller, Pass gate), front-end cues played through the cue call get trunc(Scale x Sound-effects gain) there too; before the first title pass the default is 1,024. 201 of the 204 gameplay cue sites use the default volume. A cue whose volume is below 1 is refused (no voice is taken), so at Sound effects 0 no default-volume cue plays. Front-end menu sounds from the front-end menu sound table use a fixed 1,024 and do not follow the gain.
- Area slot users: the area slot holds the row's block (395 to 454). It is played by the level-script sound calls (PlaySound, LoopSound, AddAnimObjSound, KillSound; small cue ids, 5, 7 and 11 the most common), by the movable-block sound that a level registers by cue index (played with the hero's pushing strain), and by the placed sound emitters of the world pack (SPEC-0031, Placed sound emitters). Nothing else plays on it.

### Interactive segments (which child plays)

Confidence: High. The sequence format, the timing and the command set are in SPEC-0031, section 8.

- Starting a bank always starts child 0 of its container; the start request carries a pending word of 0 (a helper that always returns 0 supplies it), and the channel's own start argument is the excite maximum M, which only clamps the global excite G (see Intensity inputs). Before the new bank starts, any music still playing is unloaded.
- Child 0 is a **setup segment** in all 134 banks. Its first event is one command message that defines the bank's channel groups and macros, sets registers, starts companion children, then jumps to child 1 and ends itself. The rest of child 0 never plays: after the setup message the child holds only one to four zero bytes (padding up to the next child), and the jump stops the child before it could read them.
- Children 1 and up are reached only through the commands. Every child loops forever: at its end of track it restarts at its own first event. There are no jumps inside a child; changes happen only at command events, which the data places on every beat (every 480 MIDI ticks, one quarter note) in all 93 interactive banks. In all 93 interactive banks children 1, 2 and 3 have equal lengths and equal tempo, so the three exploration layers stay aligned; children 4 and 5 (combat and accent) also have equal lengths and tempo as a pair, but the pair differs from the exploration layers in both (equal length in only 5 of the 93 banks and equal tempo in only 6; the combat pair is the shorter in 81 and the longer in 7). Two-layer banks do not align their layers: the two children there differ in length and tempo (bank 29: 65,280 and 84,480 ticks).
- The game drives only register 2 of the playing instance and the driver's global excite G (see Intensity inputs). All other registers are set only by the music data. Over all 134 banks the data writes only registers 0 and 1 (to 0 or 1) and 2, 3, 4 and 6 (always to 0), and no command counts a register up or down (High).

Templates on disc (child 0 is the setup in all 134 banks):

| Template | Banks | What plays |
| --- | --- | --- |
| Interactive (6 children) | 93: all banks not listed below | Setup clears registers 0, 1 and 2, starts children 2 and 3 and jumps to 1. Children 1, 2 and 3 are three synchronised exploration layers; each beat each one unmutes or mutes its own channels by the range of G. Child 4 is the combat segment, entered when register 2 = 1. Child 5 is a combat accent layer whose channels sound only when register 2 = 2. |
| Plain loop (2 children) | 26: 18, 21, 23, 30, 31, 32, 35, 39, 51, 54, 55, 59, 74, 85, 88, 90, 97, 98, 99, 102, 106, 118, 121, 122, 126, 141 | Setup jumps to 1; child 1 is a looping track with no commands. |
| Two layers (3 children) | 8: 29, 43, 50, 70, 96, 110, 117, 137 | Setup starts 2 and jumps to 1; child 1 sounds for G 0 to 49, child 2 for G 50 to 100. |
| Never-set registers | 7: 34, 101 (2 children); 52, 119 (5 children); 80, 81, 82 (5 children) | 34 and 101: by their command data child 1 would mute only its channels 12 to 14 unless register 3 is 1 to 100, but their music never starts at all because its name links fail (SPEC-0031, Music name links). 52 and 119: child 1 would switch to children 2 to 4 by register 6, so only child 1 plays; its channels 10 to 12 are muted in the same way by register 3. 80, 81 and 82: children 1, 3 and 4 are three G layers; child 2 is reached only when register 4 = 1. The game never sets registers 3, 4 or 6, and the music data only clears them: register 3 to 0 in banks 34, 52, 101 and 119, register 4 to 0 in 80, 81 and 82, register 6 to 0 in 52 and 119. So they stay 0 and the parts that wait for another value never play (High). |

Interactive template, per beat (all 93 banks; banks 75 and 142 order child 5's commands differently with the same effect):

- Child 1 applies its exploration group. When register 2 = 1 it sets registers 0 and 1 to 1 and jumps to child 4 (child 1 stops). While register 0 = 0 it starts child 3 if child 3 is not playing.
- Children 2 and 3 apply their exploration groups and jump to child 4 when register 0 = 1.
- Child 4 (combat): when register 2 = 0 it clears registers 0 and 1 and jumps back to child 1. While register 1 = 1 it starts child 5 if it is not playing.
- Child 5 (combat accent): applies its group on register 2 (audible only at 2). When register 1 = 0 it starts child 2; when register 2 = 0 it stops itself.

Exploration windows (values of G that unmute each layer's channels), by bank count: 44 banks use 0 to 49, 50 to 69 and 70 to 100 for children 1, 2 and 3; 17 use 0 to 49 and 0 to 69 (some channels each) for child 1, 50 to 100 and 70 to 100; 15 use 0 to 49, 50 to 100 and 70 to 100. Child 3 uses 70 to 100 in all 93 banks. The other 17 banks differ only in children 1 and 2: for 5 child 1 always sounds (0 to 100) and child 2 uses 50 to 100; for 5 child 1 uses 0 to 49 and child 2 mixes channels with 50 to 69 and 50 to 100; for 3 child 1 mixes channels with 0 to 49 and 0 to 100, child 2 using 50 to 100; for 2 child 1 mixes 0 to 49 and 0 to 100 and child 2 mixes 50 to 69 and 50 to 100; bank 25 has 0 to 69 and 0 to 100 with 50 to 100, and bank 94 has 0 to 69 and 0 to 100 with the two child-2 windows (High).

Result: at G 0 only child 1's channels sound; G 50 to 69 adds child 2's; G 70 to 100 adds child 3's. Combat begins on the first child-1 beat with register 2 = 1 and ends (children 1, 2 and 3 restart from their starts) on the first child-4 beat with register 2 = 0.

#### Same-tick order of children

Confidence: High.

- The driver keeps one list of active sounds. Each start (a game start, or a start or jump command) appends the new child at the end of the list, so the list is in start order.
- Every 1/240 s sequencer tick walks the list from the head. A child started during the walk is appended and is reached in the same tick; if its first delta is 0, its first events run in that tick.
- Interactive template: child 0 starts 2 and 3 and then jumps to 1, so the order is 2, 3, 1. Combat entry gives child 4, and child 4 starts child 5 after itself, so the order is 4, 5. Child 4 therefore always runs before child 5.
- On the combat exit beat, child 4 clears registers 0 and 1 and jumps to 1; child 5 then sees register 1 = 0, starts child 2 and stops itself. The exploration children restart in the order 1, 2, 3.

#### Missed combat (reproduce)

Confidence: High (the per-beat commands are the same in all 93 interactive banks).

- Child 1's per-beat macros test register 2 = 1 exactly: they set registers 0 and 1 and jump to child 4 only then. Children 1 to 3 have no command that reacts to register 2 = 2.
- Register 2 is 1 on ticks 1 to 43 after the first agro enemy appears (E = trunc(1.15 n), 1 to 49) and 2 from tick 44 (Intensity inputs).
- A fight in which no child-1 beat falls inside those 43 ticks never enters the combat segment while E stays at 50 or more, which holds for the whole fight because the target stays at least 89.75 while any agro enemy is left (Intensity inputs). Child 3's layer plays instead (G = 100).
- The window opens again only when X returns to 0: when k returns to 0 (X is then set to 0 at once, and the next agro enemy starts a new 43-tick window), or when a hero's default death or reset sets that hero's X to 0 (Intensity inputs). So a fight with a lull (every enemy dead, or all out of state 19 for a tick) gets a second chance; a continuous fight does not.
- With a uniform beat phase the miss share is max(0, 1 - 0.7167 / beat length in seconds). It is non-zero in the 22 interactive banks whose beat is longer than 0.7167 s (tempo above 716,667 microseconds per quarter: banks 10, 16, 25, 26, 27, 40, 41, 42, 58, 62, 63, 77, 83, 92, 93, 94, 107, 108, 109, 125, 129 and 130). Child-1 tempos on disc in those banks: 750,000 (banks 26, 42, 93, 109; share 0.044), 759,493 (10, 16, 77, 83; 0.056), 779,220 (41, 63, 108, 130; 0.080) and 800,000 (25, 27, 40, 58, 62, 92, 94, 107, 125, 129; 0.104). All other interactive banks have a beat of 0.7167 s or less and never miss.
- World packs whose row uses one of those banks (the same bank pair with the flag off and on): 720, 732, 796, 906 and 908 (banks 16 / 83, share 0.056); 721 (42 / 109, 0.044); 1083 (10 / 77, 0.056); 1090 (40 / 107, 0.104); 1091 (41 / 108, 0.080); 1300 (26 / 93, 0.044); 1324, 1335 and 1344 (27 / 94, 0.104); 1327 (25 / 92, 0.104); 1381, 1382 and 1391 (58 / 125, 0.104); 1392 (62 / 129, 0.104); 1393 to 1396 (63 / 130, 0.080).

#### Fights that never reach the combat segment

Confidence: High. The enemies named for each pack are for orientation (placements: SPEC-0029); the rule needs only the row.

The combat segment exists only in the interactive template. A fight in a pack whose row selects any other template, or a stop row, never switches music, whatever the enemies do:

- Plain loop banks (no reaction to register 2 or G): pack 985, Illusen's Glade (banks 31 / 98; the Gnarfas, Werelupe King and Gelert Assassin arenas); pack 989, the Black Knight arena (39 / 106); pack 1096, the Meridell Treasure Vault (23 / 90; Slorg, Giant Slorg and Undead Draik fights); pack 1174, Meridell Castle 1st Floor (30 / 97; any fight there); pack 1217, the Juppie arena (51 / 118); pack 1299, Fyora's Library (55 / 122; the Evil Harris fights); pack 1411, the Hall of Heroes (59 / 126; no fight and no enemy there); and packs 1323 and 1427 to 1433, Fyora's Tower and the final arenas (30 / 97; Minion Grunt, Minion Warrior, Vorsh and the Darkest Faerie).
- Two-layer bank 70 / 137: packs 1253 to 1256 (Werelupe Sinkholes and Werelupe Woods; Spyder and Slorg fights). A fight there holds G at 100, so child 2 (G 50 to 100) sounds, but no combat segment exists.
- Stop rows (music faded out): packs 797 (Brightvale Outskirts), 799 (Rathbone Family Crypts), 1082 (Meridell Village), 1089 (Ancient Castle Spires) and 1370 (Altador). Fights there have no bank music; whether the row's stream sounds depends on how the area was reached (Per-tick controller, Settled-bank gate).
- Pack 989 (Black Knight arena, selector 6): its one row (stream offset 20, bank offset 29, block offset 22) gives bank 39 and stream 166 with the run-time flag off, and bank 106 and stream 221 with the flag on (flag on while bit 85 is set and bit 298 is clear); the block is 417 either way. Both banks are plain loops, so the fight has no combat segment in either state (High for the row and the two banks).
- Pack 703 (Brightvale Outskirts, selector 6): bank 15 is interactive, but with the run-time flag on the row gives bank 82, whose layers are driven by G only, so a fight there has no combat segment while the flag is on.
- Boss-only fights in an interactive pack: a boss that no shared hit reaches never enters state 19, so there only class-17 adds start the combat segment. The Ixi Chieftain (packs 800 and 864, both interactive) is the exception: his fight music starts with the first hit he takes (Intensity inputs, Who can count).
- A fight that carries on across a bank change: see Transitions.

All other world packs (166 of the 191 with a type-1001 record) reach the combat segment unless the window is missed. Fourteen of them use bank 13, 14 or 15, whose flag-on bank (80, 81 or 82) has no combat segment, but their selector is 0, so the flag is never on there.

### Run-time flag

The flag is on when both of these hold. It is evaluated once per tick.

- Progress bit 216 is set.
- The selector test for the loaded world pack passes. The selector is a number from the pack's type-1001 record (see Area to music row).

Progress bits are a bitmap of 743 bits. Bit n is the n-th bit counting from the least significant bit of the bitmap's first byte. Selector meanings, as flag-number rules:

| Selector | The selector test passes when |
| --- | --- |
| 0 | Never. No progress bit is tested. Used by 58 packs (including pack 532). |
| 1 | Bit 83 is set and bit 5 is clear. |
| 2 | Bit 10 is set and bit 322 is clear. |
| 3 | Bit 64 is set and bit 283 is clear. |
| 4 | Bit 57 is set and bit 58 is clear. |
| 5 | Bit 74 is set and bit 263 is clear. |
| 6 | Bit 85 is set and bit 298 is clear. |
| 7 | Bit 92 is set and bit 94 is clear. |
| 8 | Bit 248 is set (no clear test). |
| 9 | Bit 332 is set and bit 100 is clear. |
| 10 | Bit 332 is set and bit 102 is clear. |
| 11 | Bit 332 is set and bit 104 is clear. |
| 12 | Bit 332 is set and bit 106 is clear. |
| 13 | Always. Not used on disc. |

Selector counts over the 192 world packs on disc: 0 (58 packs), 1 (13), 2 (45), 3 (6), 4 (16), 5 (14), 6 (19), 7 (6), 8 (4), 9 (3), 10 (2), 11 (6). Selectors 12 and 13 do not occur.

When the flag is on, the bank offset gets +67 and the stream offset gets +55. The block is not changed.

Story span of each selector (for orientation: the flag rule above decides everything; the setters of the bits are in SPEC-0049 and SPEC-0058). Bit 216 is set in the aftermath of the Gnarfas fight (walkthrough step 20) and is never cleared, so no pack plays the alternate music before that point. After that, a selector's span is from the story moment that sets its first bit until the moment that sets its second bit:

| Selector | Span in which the alternate music plays (progress bit 216 also set) |
| --- | --- |
| 1 | from the start of Act 3 (bit 83) until the Act 3 Juppie fight is won (bit 5) |
| 2 | from the aftermath of the Gnarfas fight (bit 10) until King Skarl is freed (bit 322) |
| 3 | from the Gnarfas defeat (bit 64) until the Gelert Assassin is beaten and Illusen revived (bit 283) |
| 4 | from the start of Act 3 (bit 57) until bit 58 is set by the exit cutscene after the Ixi Chieftain is beaten in the Cogham mines (walkthrough step 37; script trigger 22 of pack 864 with flag 293 on). Stage rows of stages 2 and 6 also set bit 58, so a game begun from start index 3, 7 or 8 never plays the alternate music of this selector (High) |
| 5 | from the start of Act 3 (bit 74) until the Plague Serpent is beaten (bit 263) |
| 6 | from the start of Act 3 (bit 85) until the Black Knight is beaten (bit 298) |
| 7 | from Roberta's night in Fyora's palace in Act 2 (bit 92) until the final fight is won (bit 94) |
| 8 | from the start of Act 3 (bit 248) to the end of the game |
| 9, 10, 11 | from the start of Act 4 (bit 332) until the legend flag 100, 102 or 104 is set (the Altador shrine legends) |

Script events that start and end the spans (from the level scripts' SetGameState calls, with their gating conditions; pack numbers are the script modules; the level specs own these calls):

- Bit 216 is set in pack 956 (Illusen's Glade) by the routine that also sets bits 10, 18 and 64; the routine runs only while bit 214 is set and bit 216 is clear, and it checks whether movie 14 has played. So selector 2's span opens on the same event as bit 216 itself, and selector 3's opens there too (bit 64). Bit 64 is also set in pack 985 just before movie 14 is started.
- Selector 1: bit 83 is set by the Act 3 start routine of pack 1327 (the routine that also sets 57, 74 and 85, gated by bit 240 set and bit 245 clear) and again in pack 1217 when bit 248 is set. Bit 5 (end) is set in pack 1217, gated by bit 83 being set.
- Selector 2: bit 322 (end) is set in pack 1122 without a condition, in the routine that also tunes the boss fight (boss fight 11, stage 1).
- Selector 3: bit 283 (end) is set in pack 985 without a condition, in the routine that also sets 302 and starts movie 44.
- Selector 4: bit 57 (start) is set by the pack 1327 Act 3 start routine (and in pack 809 only under the debug-mode test); bit 58 (end) is set in pack 864 when bit 293 is set and one script word is clear.
- Selector 5: bit 74 (start) is set by the pack 1327 Act 3 start routine; bit 263 (end) is set in pack 735 without a condition, in the routine that also sets 75 and 50.
- Selector 6: bit 85 (start) is set by the pack 1327 Act 3 start routine; it is also set in packs 1017 and 991 whenever it is clear (their start-up routines run on every load of the pack; the pack 991 site is followed by a debug-mode test). Resolved (D697): in a normal play-through pack 991 is entered only by the script load from pack 880 that needs flag 296, and pack 1017 only from pack 991, both in walkthrough step 35, after the Act 3 start (step 27) has already set bit 85. So these two sites never open the span early (the route is SPEC-0058's; the rule holds on any route). Bit 298 (end) is set in pack 989 without a condition, with bit 86.
- Selector 7: bit 92 (start) is set in pack 1335 when the confirm button is pressed with bit 235 set and bit 92 clear; bit 94 (end) is set in pack 1432 without a condition, with bit 365.
- Selector 8: in play bit 248 is set by the start of Act 3 (the act-start call with number 3, made by pack 1327); the stage table (stage 1) sets it only for a game begun from a later start index (High). The span has no end.
- Selectors 9 to 11: in play bit 332 is set by the start of Act 4 (the act-start call with number 4, made by pack 1428); the stage table sets it (with 330 and 331) only for a game begun from a later start index (High); the ends are bit 100 (set in pack 1371 only when bit 100 is clear and a run of bits starting at 342 is set, and in pack 1407 without a condition), bit 102 (pack 1397, while one script word is clear, then bit 349) and bit 104 (pack 1394, while one script word is clear, then bit 353). The legend bit 106 for selector 12 is not used.

Test vector (synthetic): a pack with selector 5, bits 216 and 74 set and bit 263 clear plays bank offset + 67 and stream offset + 55; when the Plague Serpent is beaten (bit 263 set) the next tick plays the plain row. A pack with selector 8 and bit 216 clear plays the plain row even when bit 248 is set.

Act 2 packs (High; from the pack records and table 4): the six packs with selector 7 are 1300, 1324, 1327, 1335, 1344 and 1299. They play their plain rows from the Act 2 start until the bed scene in pack 1335 sets bit 92 (rows: stream 158, 161, 161, 161, 161 and 158 with banks 26, 27, 25, 27, 27 and 55), and their flagged rows afterwards (streams 213, 216, 216, 216, 216 and 213 with banks 93, 94, 92, 94, 94 and 122). So the library (1327) and the gardens (1300) play banks 25 and 26 only until the bed scene; every later visit to them plays the flagged banks, and the story enters 1324, 1344 (for movies 22 and 24) and 1299 only after the bed. Packs 1098 and 1174 have selector 2 and flagged banks 112 and 97 from the end of the Gnarfas fight (bits 216 and 10) until bit 322. Test vector: pack 1300, bits 216 set and 92 clear: bank 26, stream 158; bit 92 set: bank 93, stream 213; after movie 20 the hand-off restarts the music, and pack 1335's own row then gives bank 94 and stream 216. The Act 2 packs have no level-script music call or override.

### Volume and ramps

Confidence: High.

- Gains: the Music gain is the Music option x 0.01, the Sound-effects gain the Sound effects option x 0.01 and the Voice gain the Voice option x 0.01, each clamped to 0 to 1 (SPEC-0035, Behavior 3). All three are 1.0 from start-up until the options are first applied (the first pass of the Audio page's Music row, the first pass of an invert row on the Controls page, or a slot load, whichever comes first), not 0.75 (SPEC-0035). The Music gain scales the bank music (through V below). The Sound-effects gain scales the stream ceiling, the stingers and, through the default cue volume (Default cue volume and the area slot), every sound-block cue played at the default volume. The Voice gain has one reader, the emote-clip player (Stinger and emote-clip playback). The only other writer of the gains is the front-end fade step (SPEC-0035), which lowers the Music and Sound effects gains by 0.05 per tick, clamped to 0 to 1.
- Gain arithmetic (High for the operations): each gain is the single-precision product of the option value and the single-precision constant 0.01, and every product here follows the platform rule of truncation toward zero (SPEC-0008, Platform arithmetic). So an applied option rarely gives an exact gain: option 100 gives a gain just below 1 and option 75 one just below 0.75. At options 100, 75 and 50 the default cue volume is 1023, 767 and 511; the target of a row with Level 750 is 749, 562 and 374. Only the start-up gains are exactly 1.0. The 0.7 of the ducking rule is also a single-precision constant below 0.7, so V = 600 ducks to 419. Examples elsewhere in this spec that name an exact gain such as 0.75 are arithmetic on that gain, not on option 75.
- Gain changes: sounds already playing keep the volume they started with; only sounds started afterwards use a new Sound-effects or Voice gain. The bank music moves toward its new target by at most 15 per tick. A lowered stream ceiling applies at once; a raised one is approached at 1 per tick (Streams).
- Target: the bank's target volume is V = row Level x Music gain, or the one-shot level override's value when one is set this tick. The game sends V to the driver as it is, with 1,024 as 1.0. The driver turns it into the music's master volume min(127, trunc(V x D0 / 1024)), where D0 is the bank record's own volume: 127 in 130 banks and 120 in banks 23, 54, 90 and 121 (SPEC-0031, Driver volume, pan and pitch).
- Same bank: the volume moves toward V by at most 15 per tick (900 per second).
- Bank change: the outgoing bank's volume falls by trunc(tick length x 1,200) per tick, where the tick length is the stored 1/60 word (SPEC-0008, Platform arithmetic) and the product truncates. The word is 0.016666668 (divide rounded to nearest), so the fall is 20 per tick (1,200 per second). Use 20. (Only if the console's divide truncated would it be 19; that is a property of the hardware, not of the disc.) The fall is the same for every row and does not depend on V. Ticks until the outgoing bank is unloaded, counting the unloading tick, are ceil(V / step): 38 (step 20) or 40 (step 19) at option 100 (V 749); 29 or 30 at option 75 (V 562); 19 or 20 at option 50 (V 374). The rise of a new or same bank is at most 15 per tick (a fixed 15, not tied to the tick length), so a bank reaches V from 0 in ceil(V / 15) ticks: 50, 38 and 25 at those options. On the tick whose step would take it to 0 or below, the outgoing bank is unloaded (Transitions, Slots cleared at the switch) and its sound stops. The new bank's load is requested on a later tick, once that unload has finished. Its music sound is started when the load has completed, from child 0, at volume 1 (of 1,024, inaudible), and after the driver's confirmation it rises toward its own V by 15 per tick (16, 31, 46, ...; the tick totals above are the same from 1 as from 0). With V = 0 (Music option 0) it is not started at all (Per-tick controller, Music option 0). A step below 0 is not sent. Example: from 100 the volume goes 80, 60, 40, 20, 0 and the old bank is unloaded; from 90 it goes 70, 50, 30, 10 and the old bank is unloaded on the next step with the volume still at 10 (High).
- Stop rows (bank offset -3600 or -6000): the volume falls by trunc(V / (|offset| x 0.06)) per tick, so the offset is a fade time in milliseconds at 60 ticks per second. Truncation makes the fade longer than nominal: offset -3600 at V 562 falls 2 per tick and takes 281 ticks instead of 216. The divisor is the offset times (60 x -0.001) in single precision with truncating products; it comes out as exactly 216.0 for -3600 and 360.0 for -6000, and the rounding of the tick-length divide does not change it, so this fall is the same under both divide readings. The fall is applied each tick until the next step would take the volume below 0; that step is skipped, so the volume stops at V mod fall (not always 0). All five stop rows have Level 750, so V = trunc(750 x Music gain). Ticks to the end of the fade (floor(V / fall)) and the volume left (V mod fall):

| Music option | V | -3600 (packs 797, 799, 1082, 1089): fall, ticks, left | -6000 (pack 1370): fall, ticks, left |
| --- | --- | --- | --- |
| 100 | 749 | 3, 249, 2 | 2, 374, 1 |
| 90 | 674 | 3, 224, 2 | 1, 674, 0 |
| 80 | 599 | 2, 299, 1 | 1, 599, 0 |
| 75 | 562 | 2, 281, 0 | 1, 562, 0 |
| 70 | 524 | 2, 262, 0 | 1, 524, 0 |
| 60 | 449 | 2, 224, 1 | 1, 449, 0 |
| 50 | 374 | 1, 374, 0 | 1, 374, 0 |
| 40 | 299 | 1, 299, 0 | 1, 299, 0 |

A left-over volume of 1 or 2 is inaudible: the driver squares its master volume, so any volume of 96 or below is silent (102 or below in the four banks whose own volume is 120; SPEC-0031, Driver volume, pan and pitch). A fade is therefore heard to end before V reaches 0. The volume itself takes the ticks of the table: a -3600 fade runs 249 ticks at option 100 (4.2 s), 281 at option 75 (4.7 s) and 374 at option 50 (6.2 s), and a -6000 fade 374 ticks at option 100 or 50 (6.2 s) and 562 at option 75 (9.4 s). The music is silent from the first tick on which V is 96 or below: for -3600 after 218 ticks at option 100 (3.6 s), 233 at option 75 (3.9 s) and 278 at option 50 (4.6 s); for -6000 after 327 ticks at option 100 (5.5 s), 466 at option 75 (7.8 s) and 278 at option 50 (4.6 s). These are for a bank whose own volume is 127; one of the four quieter banks falls silent 2 to 6 ticks earlier. Where the fall is 1 the volume takes V ticks to reach 0. A stinger that is playing replaces the fall by trunc(0.7 x V / 6) (Stinger ducking, below).
- Stinger ducking (High): while a stinger or emote-clip voice is still playing (they share one handle), the target is D = trunc(0.7 x V). The per-tick fade used by a bank change and by a stop row is then replaced by trunc(D / 6) (never below 1, like every such fade), instead of 20 or the stop-row rate. So a stinger that sounds during a stop-row fade, or during a bank change, makes the old music fade out in about 6 to 7 ticks. On the same bank the volume still moves toward D by at most 15 per tick. Test vector: V = 562, stinger playing: D = 393 and the fade is 65 per tick.

### Reverb

Confidence: High (the effect mode names are the public ones of the console's sound library; the sizes of the effects are in SPEC-0031).

- Reverb pair 1 (row +0x18 type, +0x1C volume) sets the effect of the second SPU core (core mask 2). Reverb pair 2 (row +0x20 type, +0x24 volume) sets the first SPU core (core mask 1).
- The type is clamped to at most 4 (there is no lower clamp). The volume is used when it is 0 to 0x7FFF; 0x8000 and above sends 0. The volume is written as both the left and the right effect return volume. Delay and feedback are 0.
- Type numbers follow the PS2 sound library's effect modes: 0 off, 1 room, 2 studio A, 3 studio B, 4 studio C. On disc the types are 3 to 5 (5 is sent as 4).
- Pair 1 is taken from the row when the effective bank offset (the row's, with the flag, or the bank override) is 0 or more; otherwise from the one-shot reverb overrides (third and fourth arguments of OverRideMidiSettings) when set, else the last values are kept. It is sent when the music voice is ready, and only when the type differs from the type last sent; the send carries the current volume.
- Pair 2 is taken from the row when the row's block offset is 0 or more. It is sent when the sound-block slot is ready, and only when the type differs from the type last sent; the send carries the current volume.
- Quirk (High): a change of the return volume alone is never sent, for either pair, because the game compares the new volume with a copy it has just overwritten with the same value. So after an area change to a row with the same type and another volume, the earlier volume stays in force. Both cached types are cleared to 0 at start-up, on a synchronous world load and for a movie, after which the next row's pair is sent in full. Types are compared before the clamp, so rows with types 4 and 5 differ and are re-sent.
- Test vector: row A pair 2 (type 4, volume 800) is sent; the hero moves, with no world load, to row B with pair 2 (type 4, volume 12987): nothing is sent and the effect stays at 800. Row C (type 3, volume 5000) then sends type 3, volume 5000.

### Intensity inputs (excite and adventure levels)

Confidence: High.

The game drives exactly two music inputs: **register 2** of the playing instance (combat intensity: 0 none, 1 low, 2 high) and the driver's **global excite G**, 0 to 100 (the adventure level). Both are read by the music data's commands (see Interactive segments).

Configuration, set once at start-up: excite maximum M = 100; adventure base B = 49; combat hold value H = 100; adventure range A = H - B = 51; intensity register 2; no second intensity register (a configured second register would be set to 0 while E is 1 or more and to 1 otherwise; none is configured, so the controller writes register 2 only). A further start-up value of 70 is stored with them; nothing reads it (see Open questions). The global excite sent to the driver is clamped to 0 to M.

- **Excite level E** (integer 0 to 99). SetMidiExciteLevel(n) stores n only when 0 <= n < 100; other values are ignored. The hero sets it every tick to trunc(X), where X is a float the hero keeps (start 0):
  - k = the number of entries of the active character list (the per-pass list, rebuilt every pass from the non-empty slots of the character blocks of the current world; SPEC-0029, Behavior 17; its buffer has room for 45 entries and the builder has no bound check, so no code limits the list and the original relies on an area never holding more than 45 active characters) whose AI state word (+0xA34) is exactly 19 (agro) and whose base action state (+0x144) is neither 16 (dead) nor 42 (parked) (High). These two values are base action states, not flags.
  - No distance, line-of-sight or facing test is applied in the count. Distance enters only through how a character reaches state 19 (High; the class states are SPEC-0038's, Behaviors 2 and 5):
    - A class-17 enemy that notices the hero (the Sense Min to Sense Max band, SPEC-0038) goes to the alerted state 2 (or 21) and enters state 19 when its alert animation has finished; the alert event and the end of the hurt sequence also lead to 19, the hurt sequence only when the hero is within 20 units.
    - SetAI_Agro sets state 2, so a script-alerted enemy also counts once it has passed through the alert step.
  - A character stops counting on every tick it is not in state 19, even while it is still fighting (High). The class-17 states that interrupt agro are: 4 (stunned; it returns to 19 when the stun ends), 18 (an attack chosen by the map search, not the normal attack, which stays in 19), 14 (the distance hide), 16 (the reanimation countdown), 22 (retarget) and 20 (the hold while a dialogue box or a book page is open, below). An enemy of any approach kind that has lost sight of the hero and is searching his last seen place drops to the default state 0 once its search counter passes 120 ticks (2 s), and must then notice the hero again before it counts. (A strafing enemy's 120-tick strafe lock only holds back its sideways steps; it does not end agro.) State 20 is entered by every class-17 character not in state 8 or 16 while the game-globals word +0x20 (run-time data 0x35C9A0) is non-zero. That word is on while a dialogue box or a book page is open: the main loop clears it once per pass, and the page that hosts the box and the book reader set it again later in the same pass. So while such a page is open these enemies do not count, and their share of the combat music ends. On the first tick on which the word is off, each returns to the state it had before (19 when it was in agro) and counts again. Characters that never read the word keep counting: the Ixi Chieftain and the training dummies (High).
  - Who can count (High). Five paths put a character in state 19: the class-17 common-enemy machine (its alarm-group check included), the wave spawner (straight into 19; invisible kinds into 21), the spyder nest's release of a spider, the end of a stun in class 17, and **the shared take-hit of every region character, whatever its class** (SPEC-0038, Behavior 37; SPEC-0029, Behavior 34). That take-hit sets 19 on any hit it accepts from a character that is not in 19 yet, even one that does no damage.
  - Characters whose own routine never reads the state word therefore keep 19 from their first hit until they die (base state 16), are stunned (state 4, until the next hit) or leave the character list. While one of them stands there, k is at least 1 and the combat music plays, however far away the hero is. This reaches: the Ixi Chieftain (combat music from the first shared hit of both his fights); the Target Dummies of the training courtyard (pack 1056, banks 44 and 111, both interactive: striking a dummy once starts the combat music, and it goes on while that dummy is in the area); the Werelupe King, and the Gelert Assassin after a returned dagger (no change is heard there, because pack 985's banks are plain loops). Reproduce.
  - The other bosses run their own state blocks and take their damage through their own routines, never through the shared take-hit (each boss spec, hit hook), so they never enter 19. In those fights combat music comes only from class-17 adds in agro.
  - Test vector: pack 1056, no enemies, exploration music; the hero hits a dummy: k = 1, X starts to rise by 1.15 per tick, register 2 is 1 on the next tick, and the next child-1 beat within 43 ticks enters the combat segment. The hero walks to the far side of the courtyard: the combat segment goes on.
  - Target: k = 0 gives 0, except 101 - h when h = HP / (0.15 x max HP) is below 1 and 101 - h is at least 101 (that is, only at HP 0). So while the hero is at 0 HP with no agro enemy, X rises toward 101 by the rule below and E behaves as in a fight (it stops at 99 or 98 as below), including register 2 = 1 on the way up. k = 1 to 3 gives 100. k of 4 or more gives 101 - 0.25 k. Because the list buffer holds 45 entries, the target for any k of 1 to 45 is at least 101 - 0.25 x 45 = 89.75 (it would stay above 50 up to k = 203 in any case).
  - X moves toward the target by +1.15 per tick upward (not past it) and -1.3125 per tick downward, but a target of 0 or less sets X to 0 at once. So E drops to 0 on the tick that no agro enemy is left.
  - A hero's default death (SPEC-0036, Health and death) and a hero reset set that hero's X and its stored target to 0 at once; the next hero update moves X up from 0 again (High).
  - Because 100 is refused, E keeps the last accepted value while X is at 100 or above: 98 on a rise from 0, and possibly 99 after X has dipped and risen again. A level-script SetMidiExciteLevel call is overwritten by the next hero update whose X is below 100; while X is at 100 or above the hero's value is refused and the script's value stays until X falls (High). In a pass the hero updates first, then the scripts, then the music controller, so with X at 0 a script's value counts for exactly one controller tick, and what is heard afterwards is the adventure counter it leaves at 100: G is 100 for that tick and the next and then falls by 1 per tick, so child 3's layer (70 to 100) is open for 32 ticks, about half a second, and child 2's (from 50) for 52.
- **Adventure counter C.** SetMidiAdventureLevel(f) sets C = trunc(B + A x f) (f = 1.0 gives 100, f = 0 gives 49). The call SetMidiAdventureLevel(1.0) in module 735 therefore sets C = 100. The adventure zones below also call it every tick.
- **Each tick while music is active:**
  - If E >= 1: C = H (100); register 2 = min(127, trunc(E / (M x 0.5)) + 1), which is trunc(E / 50) + 1: 1 for E 1 to 49 and 2 for E 50 to 99; G = 100.
  - If E < 1: register 2 = 0; G = C; then C decreases by 1 if it is above 0. So after combat G stays at 100 and then counts down by 1 per tick (60 per second).
  - Register 2 and G are sent only when they differ from the last values sent. A bank change resets the last-sent values to 0.
  - While the world is frozen (pause and the other screens of game-state code 9, SPEC-0026) this step and the adventure zones still run, but the hero does not, so E keeps its value (High). A fight that is paused therefore keeps its combat music for the whole pause, at the pause level under the pause page. With E = 0, C goes on counting down, unless the camera stands in an adventure zone. Which other sounds go on in a freeze is in SPEC-0031 (Sounds while the world is frozen).
- **Adventure zones.** The kind-8 volume records of the pack's type-11 chunk (fourth list; SPEC-0028, section 6) number 2,589. Byte +0x4E is 1 in 209 of them, over 56 world packs, and 0 in the other 2,380. Each tick, while the sound system is on and the area sound slot is loaded, the zone walk takes the grid cell at the camera position. For each record there with byte +0x4E = 1:
  - Gate: the sound listener (camera position + 5 x camera axis +0x20, SPEC-0031) must lie inside the zone sphere (centre +0x30, outer radius +0x3C) widened by 1.0.
  - Factor: d is the distance from the controlled hero's base position (the camera's focus character) to the centre, not from the listener; inner is the radius at +0x40. f = 1 when d <= inner; f = 1 - (d - inner) / (outer - inner) when inner < d < outer; and f = 1 when d >= outer (quirk). The game then calls SetMidiAdventureLevel(f).
  - So while the camera is still inside a zone but the hero has stepped past its outer radius, the adventure level jumps to 100.
  - On disc the 209 adventure records have outer radii 0 to 500 units and inner radii 3 to 200. In 6 of them the outer radius is smaller than the inner one; the factor of such a record is 1 at every distance (High). Records with +0x4E = 0 are positional ambient loops on the area slot (SPEC-0031, Placed sound emitters).
- Example: no enemies, inside a zone's inner radius: C = 100, G = 100, so child 3's layer sounds. After leaving the zone, G falls by 1 per tick: to 70 after 0.5 s and to 49 after about 0.85 s.

### Overrides (level scripts)

- **Bank override**: OverRideMidiSettings' first argument. It persists: it replaces the table bank offset every tick until it is cleared. The value 64 gives bank 74, and the flag adds nothing to it. The dialogue choice that calls OverRideMidiSettings(64, -1, -1, -1) is in modules 1023, 1358 and 758 (High). Bank 74 is a plain loop, so the choice replaces the area's music by one looping track. The other dialogue choice calls it with -1 in the first argument, which clears the override.
- **Level, reverb type and reverb volume overrides** (second to fourth arguments): each applies to the tick it is set on and is cleared at the end of that tick (the controller sets the three words to -1 after using them; the bank override is not cleared by the controller, High).
- **Pause level and stream gate.** Front-end table B states 5 and 7 (Resume Game focus and the pause page) write all four overrides each pass: level trunc(400 x Music gain), and -1 for the bank and both reverb overrides. Writing -1 to the bank override clears a level-script bank override, so the bank-74 choice ends as soon as the pause page runs. They also close the stream gate (controller +0x68), which skips the stereo-stream step. The gate opens on the first pass of play and closes at start-up, title entry and credits entry (SPEC-0035, Behavior 3b). High.
- **Clears.** All four overrides are set to -1 on every area activation (hero switch, area load and area transition) and when play resumes from these front-end screens: title start, new game, save (done or cancelled), the book reader, the map page left with Select, the lead-in pages (never reached), quit (through the area activation that follows), the game-over page when it resumes from the session snapshot, the item screen's close (Start or Triangle), and a successful load (which restores the world at the saved area or at area 68). The pause page and the Resume Game focus clear the bank override too (see Pause level and stream gate). Triangle on the map page or in the journal goes back to play and clears nothing. The 5-second logo countdown writes no override. So the bank-74 override from modules 1023, 1358 and 758 lasts until the next area activation, pause or front-end return. High (the screens are SPEC-0035's).
- **Front-end bank overrides.** Two front-end screens set the bank override on every pass instead of clearing it: the title sets 25 (bank resource 35) on every pass that does not start a game, and the credits set 8 (bank resource 18). Both values are table offsets, so the bank is the value plus 10, and the run-time flag adds nothing to them. The value 8 left by the credits stays in force on the Options page until the title or another writer replaces it (High for the writes; SPEC-0035, Behavior 3a).
- **SetMidiExciteLevel(22)** and **SetMidiAdventureLevel(1.0)**, called unconditionally inside a trigger callback in module 735, and **SetMidiExciteLevel(80)**, called once in the opening scene of module 678 just after its first fade in (SPEC-0042). These are the only such calls on disc. They set E and C (see Intensity inputs, which also gives how briefly a script's E lasts). They do **not** select a track, and E = 80 does not start the combat segment, because register 2 is then 2.

### Streams

Confidence: High.

- There are two stream channels. The target stream is row +0x00 + 146 (plus 55 with the flag); -1 keeps the playing stream.
- If a channel already plays the target stream, it fades in and the other channel fades out. If neither plays it and a channel is free, the target starts on the free channel at volume 51/1024. The start waits until the bank change has settled, no transition is running, and the stream gate (controller +0x68) is open, and the disc file reader has no request in its queue (the same condition allows a sound block load to start, SPEC-0031, Loading and addressing a bank; High); while the gate is closed the whole stream step is skipped (see Overrides, Pause level and stream gate).
- Fade in: +1/1024 per tick up to trunc(Cap x Sound-effects gain), where Cap is row +0x0C (300 to 900). When the ceiling is lowered (a lower gain), the volume drops to the new ceiling at once (except a ceiling of 0, next item). Fade out: -1/1024 per tick; at 0 the channel stops, and the original then loses that stream's voice record until the next audio reset (SPEC-0031, Lost stream records; default for a rewrite: free it). A cap of 700 at gain 1.0 is reached after 649 ticks (about 10.8 s). The rise begins once the sound driver has answered the start; until then the volume stays at 51 (High). How a stream volume becomes loudness and pan is in SPEC-0031 (Driver volume, pan and pitch, Disc-stream voices).
- Sound effects option 0 does not silence a stream (High for the rule; reproduce or decide). The ceiling is then 0 and the controller sets the channel's stored volume to 0, but a volume of 0 is never sent to the driver for a looping voice (SPEC-0031, Positional volume and pan, keep-alive and loop voices), and a channel that plays the target stream is not stopped. So the stream goes on at the last volume that was sent. The step is skipped while the stream gate is closed, so an option set to 0 in the pause menu leaves the stream at the loudness it had before the pause. A stream that starts while the gain is 0 stays at its start volume, 51/1024, which the driver's squared curve makes silent. It does not fade when the target changes: it goes on until the new stream is started (which waits for the settled-bank gate) and is then cut, on that tick when the new stream takes over its channel (the first channel counts as free because its stored volume is 0) and on the next tick when the new stream starts on the other channel. When the option is raised again, the volume restarts from 1/1024 and climbs by 1 per tick. Test vector: Cap 700 at gain 0.75, stream at 525; pause, Sound effects 0, resume: the stream still sounds at 525; the same with Sound effects at 1: it drops to trunc(700 x 0.01), 7 at an exact gain and 6 at the option's own gain, inaudible. A clean side that wants 0 to mean silence sends the 0.
- A channel that has a volume but is not playing is restarted at its volume.
- At most one channel falls per tick. While one channel holds the target, the other one falls; while neither does, the first playing channel falls and the second keeps its volume until the first has stopped. The fall is not held back by the settled-bank gate; only the start of a new stream is (High).

### Transitions

Confidence: High.

- Same-bank rule (High): each tick the controller compares the loaded bank with the row's target bank (bank offset + 10, plus 67 with the run-time flag; offset -1 names the loaded bank itself). When they are equal the bank is left alone: its volume moves toward V by at most 15 per tick, nothing is unloaded or restarted, and the stream and block fields follow the gate. A stop row never equals the loaded bank (it has no target bank), so it takes the fading path, but that path ends in silence and not in an unload. A change of the run-time flag changes the target bank number by 67 and so counts as a bank change.
- Area change with the same bank and no synchronous world load: the music continues uninterrupted; the segment, layers and combat state carry over. This covers ordinary overworld travel (the background streaming of the neighbour pack into the transition or exterior buffer) and both interior jobs (entering and leaving an interior by a door or by StartEnterInterior and StartLeaveInterior): none of these loaders stops the sound system (High).
- Area changes that are synchronous world loads (the world-load audio reset below): a door from the exterior or a transition into an exterior that is not resident, both level-script exterior replacement loads (StartExteriorReplacementLoad with its fade and StartExteriorReplacementLoadWithoutFade), the end of a movie, loading a save, and the front-end world (re)entry; also the whole-world teardown helper, which runs the same audio reset (stream channels, music object, area slot, hero voice slots, creature-block state, sound system stop) but is only called by the pause page after its memory-card job has finished, by the credits state and by the game-over page; it restarts nothing itself, so the sound system comes back on the next world-load pass (the restart rule below). After each of these the music restarts from child 0 and every sound block reloads (High).
- Test vectors: walking from pack 909 into the resident transition 691: no audio reset; when both rows name the same bank the music, layers and combat state carry over, otherwise the bank change fades as below. Entering an interior by a door: no audio reset; the new pack's row applies on the next controller tick (a bank change fades as below). StartExteriorReplacementLoad from an exterior: full audio reset, music from child 0.
- Area change to a new bank: the old bank fades (20 per tick), the new bank starts at child 0 (so exploration child 1 plays) and rises at 15 per tick. A playing stream that is not the new row's stream starts fading out on the first tick (1 per tick, Streams). The new stream and the new area sound block wait for the settled-bank gate (Per-tick controller): they start only after the old bank has faded out and the new bank has loaded. Until then the old area block stays loaded, up to the bank switch, which clears it (next item). Order of events: old bank fades; old bank, area block and creature blocks are unloaded; the new music bank loads; on the first pass that sees it loaded (and no world transition is busy) the creature blocks' loads are requested, the new stream is started, the new area block's load is requested and the new music sound is started, in that order in the same pass. If a transition is busy on that pass, they wait for the next pass on which the gate is open, which is after the driver has confirmed the music start. After an audio reset, too, they wait for that confirmation. Neither waits for the other, and the area block's cues can play only once its own load has finished. With the same music bank nothing is unloaded first: the stream and block change on the first pass that passes the gate. Test vector: leaving a row with Level 750 at Music gain 1.0 for a new bank, the old bank takes 38 ticks to reach the switch, so the new stream and block cannot start sooner than that plus the bank's load time (High).
- Slots cleared at the switch (High): once the old bank has faded out and its music voice is still playing or idle and ready, the controller unloads the sound slots numbered from S upward, S being the lower of the area slot and the music bank's slot (the music slot alone when no area block is loaded), clears the loaded marks of the creature blocks and forgets the area block. The creature blocks and the area block are then queued again on the pass that opens the gate; sounds playing on an unloaded slot stop. Which blocks this reaches follows from the order in which slots are taken, always the lowest free one: after an audio reset the main block and the selected hero's voice, weapon, shield and power blocks are queued first and take slots 0 to 4, and the music bank takes slot 5; a hero switch frees the outgoing hero's four slots before the incoming hero's blocks are queued. So the main block and the hero's own sounds stay loaded through a bank change, and the music bank, the area block and every creature block are unloaded. Quirk: the loop skips slot i when slot i - S holds no file, so a creature block above a gap in the slots can stay loaded with its mark cleared; its block is then loaded a second time into another slot and the old copy stays until the next audio reset (no audible effect).
- Bank change during a fight (High): staging a new bank clears the per-register cache of the music register setter to 0. The controller calls the setter on every tick, and the setter sends register 2 once the new music voice has its driver handle. A fight that is past its first 43 ticks has E of 50 or more, so the value sent is 2. Child 1 of the new bank enters combat only on register 2 = 1, so the new bank stays in exploration (with G = 100) until E falls to 0 and a new fight starts. If the value 2 reached the driver before the setup segment ran, the setup's clear leaves register 2 at 0 and the cache still holds 2, which gives the same result. The same holds after a synchronous world load during a fight, and when the run-time flag changes the bank mid-fight. A fight that changes bank inside its first 43 ticks sends 1 and can still enter combat on the new bank's next child-1 beat inside the window.
- Boss arenas have their own rows like any area (or a stop row). Combat music comes from the excite path (Intensity inputs, Who can count): class-17 adds in agro, and the Ixi Chieftain himself once hit. Stop rows fade the music out: packs 797, 799, 1082 and 1089 use 3.6 s, and pack 1370 uses 6 s.
- World-load audio reset (High). The flag that decides the reset is the sound system's on flag (set when the sound system starts). The per-frame world loader serves each pending load request with a synchronous load, and its teardown does the following whenever sound is running: resets the music state; stops both stream channels; clears the area slot; resets the music object; resets the per-block table of the music driver (144 blocks of four words each: a state word, a mark word set to -1 and two words set to 0, one of them the creature-block count; plus four trailing words set to -1; the movie hand-off clears only the 144 count words); resets both heroes' voice slots; and stops the sound system, unloading all 25 slots and freeing all 48 voices. At the end of the same frame step the sound system restarts with its stored values, the main block 347 is queued again and the area slot is -1. So after every such load the music restarts from child 0 and every sound block reloads.
- Load requests come from: loading a save, the front-end world (re)entry, the end of a movie, a world-changing hero interaction, and two level-script host calls (StartExteriorReplacementLoad and StartExteriorReplacementLoadWithoutFade).
- Movie end (R-0190; High). The movie hand-off does the stop itself, before the movies play: it stops both stream channels, clears the creature-block counts, resets the music object (no bank selected, no voice), sets the area slot to -1, sets both heroes' five sound slot ids to -1 and stops the sound system (every voice, all 25 slots). The next pass's world-loader step finds the sound system off and restarts it with its stored values, queues the main block again and leaves the area slot at -1. It runs only when the queue holds a movie and none of the three world slots is in the middle of a read; the chosen world is unloaded just before the audio stop. This happens whether or not the current world changes (in the common case the exterior stays current and only the transition buffer is reloaded). With no music bank selected, the music controller starts the area row's bank from child 0 on its next tick (the same start as an area change to a new bank, so exploration child 1 plays, see Transitions), and the area's sound block reloads for the area slot.
- What comes back by itself and what does not (R-0190). Back by itself: the music and the stream channels (the controller selects them again), the placed ambient sound emitters of SPEC-0031 (kind 8 starts on the third tick inside its sphere, kind 1 on its first frame inside, once the area block is loaded again), the save-point cue and every cue that a per-tick routine starts or refreshes with the same start routine (the hero's own loops). Not back: voices that are started once and later only refreshed, which are the LoopSound voices of level scripts (VisitLoopSound refreshes a found voice and starts nothing), a looping cue started by an animated-object sound slot and not yet stopped (a looped object re-fires its start when it next wraps), and a creature's animation keep-alive cue (High: the start is made once, when an animation begins, and later ticks only refresh a voice that exists); each stays silent until its owner starts it again. Test vector: before a movie, a script voice with cue 7 at locator 3 is kept alive by its script every tick; after the movie its refresh finds no voice and nothing plays, until the script calls LoopSound(7, 3) again; a kind 8 emitter whose sphere holds the hero starts again 3 ticks after the area block is loaded.

### Where the music runs

The sequencer, the command interpreter, the registers and the global excite live in the sound driver on the I/O processor, which runs the sequencer at 240 ticks per second (4,170 microseconds per tick; SPEC-0031, section 8). The game program only sends commands: start bank sound 0 with a volume, set volume, set register (instance, register 0 to 15, value 0 to 127), set global excite (0 to 127) and set reverb (core mask, type, volume). A clean side may run the sequencer in its own audio thread with the same rules.

Music register setter (High): setting register r of the playing music instance does nothing until the music voice has its driver handle (the driver has acknowledged the start). The value is clamped to 0 to 127 (a negative value becomes 0, a value above 127 becomes 127). The command is sent, and the value cached for that register, only when the clamped value differs from the cached one. Test vectors: a request of 200 is sent as 127; a request of -5 is sent as 0; a request equal to the cached value sends nothing.

### SetMusic host call

SetMusic(t) starts the sound bank whose resource is t + 10, with the loop flag set. It does not use table 4. It is never called (High): none of the 173 level modules on the disc lists SetMusic among its imported host calls, and the boot code has no call to it; its only reference is its entry in the host table. The bank-start routine it wraps has no other caller. So every bank that plays is chosen by table 4 (and the override value 64), never by a track number.

### Area to music row

A world pack's music row comes from the pack's own record. The area key is only a fallback.

Where the data lives:

- **Pack record**: each world pack (the game archive's world resources, numbers 532 to 1433, 192 packs) has one chunk of type 1001 except pack 532. The chunk's payload (after the chunk header and its extra bytes) starts with a 16-byte child header (magic IDMX). The pack record follows at payload +0x10: the key is the 32-bit word at record +0 (payload +0x10; only the low 16 bits are used) and the selector is the 32-bit word at record +8 (payload +0x18), 0 to 11 on disc. Both descriptions name the same word (High).
- **Default record**: at the start of every world load the record is reset to a default record in the boot executable at virtual address 0x2DA3D0 (key -1, selector 0). A pack without a type-1001 chunk keeps this default, so its selector is 0 (High).
- **Value table**: 193 slots of 32-bit values at virtual address 0x31F2B0 in the data of the boot executable (the game's ELF). A data address in the ELF is converted to a file offset with the program header of the segment that holds it: file offset = virtual address minus the segment's virtual address plus the segment's file offset (for this segment, virtual address - 0x100000 + 0x80). All values are distinct; the largest is 11070 (High).
- **Area key table**: 193 slots of 32-bit values at virtual address 0x31EFA8 in the same boot executable (it ends 4 bytes before the value table). Its values are the pack numbers 678 to 1433: 191 distinct numbers, two of which appear twice. Both table scans run 193 slots at a 4-byte stride (High).

How to derive the row:

1. Chunk key to row: the row is the index of the first value-table slot whose 32-bit value equals the key. If no slot matches, the row is 193 (the default row). The key matches for all 191 packs that have a chunk.
   - Example: pack 678 has key 11. Key 11 is found in slot 5, so its row is 5.
   - Example: pack 1077 gives row 109; pack 1432 gives row 191.
   - Example: pack 735 (key 207, selector 5) gives row 22, whose table 4 entry is stream 2, bank 2, block 2. That gives bank 79, stream 203 and block 397 while bit 74 is set and bit 263 clear, and bank 12, stream 148 after.
   - Act 4 packs by selector (High): 8 for 1350, 1371 and 1391; 9 for 1358, 1397 and 1414; 10 for 1363 and 1398; 11 for 1353 and 1392 to 1396; 0 for 1370, 1411 and the shops. So the Money District's tune changes with flag 100, the Park's with 102 and the Bazaar's with 104, while the Arena's never changes and keeps its dark tune. The haze zones use other keys (SPEC-0049): 9 (flag 100) in 1350 and 1371, 10 (102) in 1358, 11 (104) in 1353 and 12 (106) in 1363 and 1398, so except in the Bazaar a district's tune and haze do not change together.
   - Rows 187 and 191 are identical (stream 173, bank 30, block kept, selector 0); pack 1428 uses row 187 and pack 1432 uses row 191.
2. The chunk row replaces any row that the area key set earlier in the same load. Ten packs have a chunk row that differs from their area-key row, for example pack 678 (area-key row 0, chunk row 5).
3. Area-key fallback (only used when the pack has no chunk, which on disc is pack 532 only): the area id is looked up in the area key table. The row is the index k of the first slot holding that id. An id that is not in the table gives row 193. Pack 532 is not in the table, so its row is 193 (default: bank offset 1, stream kept, block 1). Its selector is 0, so the flag is never set for it.

### Script cue ids: which sound block each pack's cue numbers index (D649; High)

A cue number written by a level script (PlaySound, LoopSound, KillSound, VisitLoopSound, and the number given to AddAnimObjSound and RegisterMovableBlockSoundIndex) is the index of a cue in the area slot's sound block, which is the block of the pack's own music row: block resource = the row's block offset + 395 (a block offset of -1 keeps the previous block and none of the packs below has it). PlayMainSound and the hero sound calls use the main block 347 or the hero's own blocks instead. The ids have no names on the disc; the identity of a cue is its block and index. A cue index at or above the block's cue count plays nothing, and a cue with no commands plays nothing. The shape remarks count the cue's voice-start commands (a cue with a variant command plays only one of its variants per pass, so the count is not the number heard). "Loop" means an endless loop that runs until a KillSound or the area block changes; "N passes" means a counted loop that ends by itself after N passes; "random" and "in turn" say how a variant is chosen; "stops" means the cue ends itself with a stop record (SPEC-0031, section 7); "waits" means it waits for its first voices before starting the rest.

Block per pack and the cues its scripts name (call kind in brackets, P = PlaySound, L = LoopSound, K = KillSound):

| Pack | Block | Cues (voice-start commands) |
| --- | --- | --- |
| 735 | 397 | P 10: the block has 7 cues, so this call is silent |
| 758 | 398 | P 8 (2, 20 passes, then stops), P 9 (1, 8 passes) |
| 777 | 400 | P 8 (2), P 9 and K 9 (8) |
| 822 | 405 | P 14 and K 14 (4, loop) |
| 837 | 405 | P 13 (7) |
| 864 | 416 | P 14 (5, loop, in turn) |
| 909 | 443 | P 5 (5), P 9 (21; 5 passes one second apart with variants in turn, then a timed ending), P 10 (4, stops 1,000 driver ticks after the last voice starts), P 12 (6) |
| 934 | 411 | P 9 (2) |
| 956 | 414 | P 8 and K 8 (7) |
| 990 | 418 | P 4 (3); P 6 and P 7 are empty cues, so those two calls are silent |
| 1023 | 425 | P 10 (2, 20 passes, then stops), P 11 (1, 8 passes), P 12 (4) |
| 1077 and 1129 | 428 | P 7 (2), P and K 11 (7), P and K 13 (2) |
| 1096 | 421 | P 7 (5, waits) |
| 1130 | 428 | P 7 (2) |
| 1171 | 428 | L and K 11 (7) |
| 1173 | 424 | P 11 (2) |
| 1174 | 424 | P 5 (4, in turn), P 6 (6), P 7 (3), P 8 (2), P 9 (9, both kinds of variant), L, K and refresh 4 (4) |
| 1176 | 347 (main) | PlayMainSound 142 |
| 1217 | 431 | L, K and refresh 8 and 9 (4 each, loop, in turn), P 6 (4, random), P 10 (3), P 11 (2) |
| 1244 | 448 | P 7 and 9 (6 each, both with K), P 8 (4) |
| 1248 | 449 | P 15 and P 16 (1 each) |
| 1250 | 451 | P 7 (4) |
| 1324 | 412 | P and K 4 (3, loop), P and K 5 (1, loop), P and K 9 (6) |
| 1353 | 433 | P and K 7 (5), P 8 (3) |
| 1358 | 437 | P 6 (2, 20 passes, then stops), P 7 (1, 8 passes) |
| 1363 | 438 | P 7 (2), P 8 (2), P and K 11 (2) |
| 1371 | 432 | P 9 (3), P and K 10 (3) |
| 1381 | 434 | P 5 (2), P 9 (3); PlayMainSound 169 |
| 1382 | 453 | P 4 (2), P 5 (2), P and K 6 (4), P 7 (3) |
| 1392 | 439 | L and K 5 and 6 (4 each), P 7 (2), P and K 13 (5) |
| 1393 | 440 | P 5 (2), P 7 (6), P 12 (2) |
| 1394 | 440 | P and K 4 (4, loop), P 5 (2), P and K 6 (3) |
| 1397 | 442 | L and K 4 (4) and 5 (5); P 6 (5), 7 (2), 8 (4), 9 (3), 11 (3), 12 (2), 13 (5), 14 (5), 15 (7), with K on 6, 9, 11, 13, 14 and 15 |
| 1411 | 435 | P and K 5 (3), P and K 6 (6) |

Test vector: pack 735 has music row 22 (SPEC-0009, Area to music row); its block offset is 2, so its area block is resource 397 and cue 10 is past its 7 cues, so its PlaySound(10) makes no sound. Packs 1171, 1077, 1129 and 1130 share block 428, so the same cue number 11 or 7 there is the same cue. Several packs hold the animated-object sound numbers in their own data tables, which is why they have no row here.

### Banks not selected by known code (High)

Sound banks are resources 10 to 143. Known code reaches them as follows:

- Flag off (bank = table offset + 10): 10 to 76, except the 9 banks listed below. Bank 74 (offset 64) is reached only by the level-script bank override. Banks 35 (offset 25) and 18 (offset 8) are reached only by the front-end bank overrides of the title and the credits (Overrides; High for the writes). The controller ticks on those screens once the title has been shown (Per-tick controller, Pass gate), so both banks are heard (High).
- Flag on (bank = table offset + 77): 77 to 143, except the 12 banks listed below.
- Bank 11 is reached by the default row (offset 1) and by packs whose own row has offset 1. The default row never gives bank 78 (its pack's selector is 0); bank 78 is played by the packs with offset 1 and selector 5 (722, 745, 748 to 750 and 752) while their flag is on (High).
- Ten further flagged banks pass the offset rule but never play from the disc data, because every pack whose row uses them has selector 0: banks 80, 81, 109, 126, 134 and 137 to 140 and 142 (High).

Twenty-one banks are not reached by any known code: 21, 29, 32, 34, 43, 50, 52, 54, 64, 85, 88, 96, 99, 101, 102, 110, 117, 119, 121, 131 and 141. They are the banks of the twelve table offsets 8, 11, 19, 22, 24, 25, 33, 40, 42, 44, 54 and 64, which no world pack's rows use (the plain banks are offset + 10 and the flagged banks are offset + 77), less banks 18 and 35, which the front end reaches. The flagged banks of offsets 8 and 25 (85 and 102) stay unreached, because the run-time flag is not added to an override.

By template (see Interactive segments), these 21 banks are mostly non-interactive: 9 plain loops (21, 32, 54, 85, 88, 99, 102, 121, 141), 6 two-layer banks (29, 43, 50, 96, 110, 117), 4 that depend on never-set registers (34, 101, 52, 119) and 2 interactive banks (64, 131) (High for the templates). Banks 18 and 35 are plain loops.

No code selects them (High): a bank is queued only by the per-tick controller, by SetMusic and by a reload of the bank already chosen. The three routes once left open are closed: SetMusic is never called (High; see SetMusic host call), and the routine once read as a track selector for tracks 163 to 166 is the pickup showcase task, which starts poses and not music (see Pickup showcase task). The remaining possible route, the area-key step run for the second world slot at a save load, is closed too: the pack's own row replaces its result (see Area to music row).

The music sequences themselves do not provide another bank-selection route: none of the 529 playable children contains a MIDI bank-select controller, and their embedded commands operate on children, channel groups and per-instance registers. This rules out a selected bank's sequence switching playback to one of these banks; the area-key row path cannot select one either.

### Pickup showcase task (earlier text called it a track selector for music requests; it runs)

Confidence: High. This routine has no direct call and no table entry, but the item-obtain announcement builds its address and starts it as a task for the picked-up item's record (guarded by a pointer field of the world record), which is how the full item showcase of SPEC-0021 (Item showcase, Full-showcase task) and SPEC-0036 starts. An earlier reading took it for a music-track selector that never runs; that was wrong. The numbers 163 to 166 (0xA3 to 0xA6) are the showcase pose animation codes, not music tracks, the "volume call" and "start helpers" below are the pose and stinger requests, the pair 0.9425 and 10.0 is the scene camera yaw offset and reach, and the cue name is the dialogue speaker name. It does not change which music bank plays; the per-tick music controller is separate. A clean side implements the showcase as SPEC-0021 describes it; the rules below record how this routine picks the pose.

The routine handles pose codes 163 to 166. Its inputs are a request record. The pose is chosen by the request's state word. The routine is separate from the per-tick music controller, which takes its value from the table; the two paths never meet.

Inputs:

- State word: the integer at +8 of the request record. The item-obtain announcement fills it; the table below maps it to a pose code.
- Cue value: the integer at +0xC of the request record. Zero means no cue.
- Hero index: a runtime value in the hero object at +0x14C. 0 is Tor and 1 is Roberta.

Pose choice. The ranges do not overlap, so the order of the rows does not change the result:

| Hero | State range | Pose code (decimal) |
| --- | --- | --- |
| Tor (0) | 0x62 to 0x69 | 0xA4 (164) |
| Roberta (1) | 0x6F to 0x76 | 0xA4 (164) |
| Tor (0) | 0x6A to 0x6E | 0xA6 (166) |
| Tor (0) | 0x77 to 0x7D | 0xA5 (165) |
| Roberta (1) | 0x7F to 0x86 | 0xA5 (165) |
| Any other | Any other | 0xA3 (163), the default |

Steps:

1. The pair 0.9425 and 10.0 is sent to a helper at the start, before the pose is chosen; it is the scene camera call of the showcase (yaw offset and reach, SPEC-0021). Then both per-pose flags of the selected hero's item manager are set to 0. Resolved (D758): the two flags are the hero's weapon-out state, the same pair that the script call that sets the hero equipped state and the hero's put-away and Square-press rules write (SPEC-0022, SPEC-0033; High). The first one is the state itself, and a change of it plays a cue on the hero's weapon sound slot at the default cue volume: turning it on plays weapon cue 0 (unsheath) and turning it off plays cue 1 (sheath); setting the value it already has plays nothing (SPEC-0031, Weapon slot uses). So step 1 sheathes the weapon with a sound when it was out. The second flag is stored beside it and always receives the same value; no sound rule depends on it. The pickup effect handle (a global that the item pickup keeps) is a separate value; it is cleared at the points named below and at the end.
2. The pose is chosen from the table above.
3. The start depends on the pose:
   - 0xA4, 0xA5 and 0xA6 (the non-default rows): for 0xA4 and 0xA6 both per-pose flags are set to 1 (the weapon is drawn, with the unsheath cue 0 on the weapon slot); 0xA5 leaves them at 0 (weapon away). The pickup effect handle is cleared. Then a stinger request (Effect and stinger index) with factor 1.0 runs: stinger 8 for 0xA4 (clip resource 264) and stinger 6 for 0xA5 and 0xA6 (resource 262); like any stinger it is subject to the shared-handle, music-active and music-ducking rules there. The pose is then started by start helper A with first argument 0.
   - Default (163) with cue value zero: the pose is started by start helper A with first argument 0. No stinger is requested.
   - Default with cue value nonzero (the cue path): a stinger request with factor 1.0 runs with stinger 7 (resource 263). The pose is then started by start helper B with first argument 1.0.
4. Cue name. If the cue value is nonzero, for any track, a request is sent with the cue value, a name and a runtime index, through a helper with a zero second argument. The name is the hero name Tor when the hero index is 0 and Roberta otherwise. The index is a runtime value that is 4 higher for Roberta.
5. Wait. Let T0 be the timer reading taken after step 4. The loop runs while the timer is below T0 + 2.0, or while the cue query returns nonzero. Each pass calls start helper B with first argument 0 for the pose, reads the timer again, and yields one tick. The loop ends when the timer is at least T0 + 2.0 and the cue query returns zero. The wait is the showcase's wait of at least 2.0 seconds and until the text closes (SPEC-0021, Full-showcase task); implement it as that spec describes.
6. End. A stop call runs with arguments minus one and one. Then the pickup effect handle is cleared, the hero is put into its idle state, and the task ends. They restore the camera, turn the showcase off and release the hero (SPEC-0021, Full-showcase task). Resolved (D758): nothing here sets the weapon-out state back, and entering the idle state does not either (only the states for sheathing, 25 and 28, and the Square press do), so after the 0xA4 and 0xA6 poses the weapon stays drawn until one of those happens (High).

### Effect and stinger index

A script effect call takes an index k. The index selects a clip from design table 14 of resource 533 (SPEC-0024): 91 records of two bytes, each a weight and a class. Classes 0 to 18 each have exactly one entry, with weight 100 (High). So index k (0 to 18) plays resource 256 + k with certainty.

Indices 19 and above are rejected: the effect routine checks the index first and plays nothing (High for the bound). Calls with fixed indices of 19 or above therefore play nothing; the game code has many, among them the heroes' light and heavy hit requests (19, 20, 43, 44), their death requests (21, 45), the long-fall requests (25, 49), the requests made by their attack routines (indices from 25 to 56, SPEC-0033 and SPEC-0036) and 33, 37, 42, 57, 61 and 66 (High). Wherever a spec names such a request for a hero action, only the sound-bank cues beside it are heard.

Classes 19 to 65 of table 14 hold multiple records, but the stinger caller rejects indices 19 and above before calling the chooser. For reachable classes 0 to 18, each class has one record with weight 100, so class k always plays resource 256 + k. The chooser's multi-record behavior is defective: it repeatedly reads the first record's weight and never advances to later records. The table's class-start values are also offset after class 18. These defects affect no reachable stinger index (High).

Stinger and emote-clip playback (High):

- Stingers and emote clips share one playback handle, so only one of them plays at a time: an emote clip cannot start while a stinger or another emote clip is still playing, and the other way round.
- Stinger 4 does not start again within 40 s of its last start. The last-start time is stamped as soon as the call passes the handle-free and music-active gates, before the volume test: a stinger 4 whose volume then comes out 0 or below (Sound effects at 0) plays nothing but still uses up the 40 s (High, D758). The last-start time begins at clock 0, so no class-4 stinger plays in the first 40 s of the game clock. The music-state reset of the world-load audio reset (Transitions) sets the last-start time back to 0, so after a synchronous world load or a movie the limit forgets earlier stingers and stinger 4 can play again at once (High). A group-alarm wake of an enemy whose cue word is 0 is also a caller of stinger 4 (SPEC-0038, Behavior 3), rate-limited to once per 40 s.
- The stinger volume is trunc(trunc(f x 1024) x Sound-effects gain). The factor f is 1.0 at every call made by the game itself. Level scripts pass their own factor: it is 1.0 at the script sites on the disc except a stinger-4 call in the module of pack 678, which passes 1.2 (1,228 at an exact gain of 1.0) (High). Stingers and emote clips sound in the centre, on the same squared volume curve as every other sound (half the volume gives about a quarter of the level, and 96 or below is silent); anything above 1,024 sounds as loud as 1,024 (SPEC-0031, Driver volume, pan and pitch, Disc-stream voices) (High).
- The emote-clip player (Emote clip lookup) plays a clip at trunc(trunc(f x 1024) x Voice gain), with f = 1.0 at both known call sites (1,024 at gain 1.0, 768 at 0.75, 409 at 0.4). It plays only while the bank music is active.
- Hero voice cues (blocks 348 and 349) are not emote clips. They are sound-block cues at the default cue volume, so they follow the Sound-effects gain and not the Voice gain (SPEC-0031, Hero voice slot uses).
- A stinger or emote clip whose computed volume is 0 or below is not started, and the music is not ducked for it. Quirk (High for the rule; no need to reproduce): when no playback handle exists yet, such a request still keeps a free voice record as its handle without marking it as used. Another cue can take the same record, and the next stinger or clip that is loud enough then starts in it, so that cue is no longer tracked: its volume and pan stop following and a stop or a refresh no longer finds it.
- Start gates (High): a stinger starts only when the music channel has a playing music voice, or a loaded and idle music bank, or a bank whose load has failed for good; an emote clip needs a playing music voice (so "bank music is active" above means the voice test, not the stinger's wider one). Consequently, in a stop row reached by a synchronous world load (Per-tick controller, Settled-bank gate) no stinger and no emote clip plays; and at Music option 0 after an audio reset the stingers play (the bank is loaded and idle) but no emote clip does (Per-tick controller, Music option 0). A stinger of kind 19 or above, or -1, does nothing.
- A cue start with a negative volume first takes the default cue volume (0x400); only a volume that is 0 or below after that is not started (SPEC-0031, Cue playback).
- While a stinger or emote-clip voice is still playing, the bank music's target volume is 70% of normal (see Volume and ramps).

## Player audio slots (not part of the sound system)

Moved: no per-player audio slot exists; the routines once listed here are described in SPEC-0008 (Movie audio internals, Not player audio slots), and the game's own sound playback is the sound slots, cue calls and 48-voice pool of SPEC-0031 (High).

## World-item records (not sound instances) (High)

The list of 0x170-byte records that this spec once described as a sound instance list is the world-item pool of SPEC-0021 (World items, Pool and record): 50 slots of 0x170 bytes per loaded world. It plays no sound and stops no sound. SPEC-0021 owns its rules; this section only maps the old wording so that no clean-side audio code is built for it (High).

| Offset | Old wording here | Meaning (SPEC-0021) |
| --- | --- | --- |
| 0x50 | scale word, 1.0 at construction and at reset | life: the draw alpha, 1.0 at spawn; it falls by 2.12 per second once the item has outlived its lifetime |
| 0x54 | attached sub-record holding a 16-bit sound id at +0x0C | the item's config record; +0x0C is the item id |
| 0x60 to 0x8F | embedded volume block, active byte at 0x80, 16-bit volume at 0x8A | copy of the placement's data; the 16-bit value at 0x8A is the buyable price |
| 0x94 | stop timer, positive infinity at construction | lifetime L in seconds |
| 0x98 | cleared at reset | age in seconds |
| 0xB0 | owner id | the item's serial number, handed back by the find-by-id lookup (the lookup itself matches the item id of the config record, or any live item when the requested id is negative) |
| 0xC0 onward (0xFC, 0x100, 0x101, 0x108, 0x140) | priority start block | an embedded object that the spawn sets up with the item id (SPEC-0021 owns it); not part of the sound system (High) |

Corrected rules (High):

- Lifetime writers. Construction sets L to positive infinity. The spawn sets L: L = Larg when Larg is 0 or more; otherwise L is infinite for a placed item, 15.2 s for a charm (config type 17) and 11.2 s for any other item (SPEC-0021, World items, Spawning, step 5). No other routine writes L. Drops by enemies, breakables and clover patches pass Larg = -1, so their L is finite; every placed item and every script AddItemToWorld call on the disc gives an infinite L.
- The "stop" on reset is the important-item give: when L is finite and a config record is attached, an item whose text row (0x34-byte rows indexed by item id) has a nonzero flag byte at +0x1F is added to the party inventory with count 1 (SPEC-0021, Important-item give). The call goes to the party inventory, not to the sound manager. With an infinite L nothing is given and nothing is left playing.
- The "volume scaling" is the script price multiplier ItemSetPriceMultiplier: every shop slot (flag byte 1) gets price p' = trunc(k x p), capped at 32767 (SPEC-0021, Shop purchase rule).

Test vectors (from SPEC-0021 rules):
- An enemy drop of item 153 (Larg -1, not placed): L = 11.2 s. A drop of Mote 164 (charm): L = 15.2 s. Item 153 placed at region load: L infinite, so a reset gives nothing.
- A dropped Black Feather (item 78, important) that expires: the party inventory gains 1 Black Feather; no sound call is made.
- Price multiplier 0.5 on a slot with price 1000 gives 500; 2.0 on 20000 gives 32767.

### Timed queue of 7-word entries (High)

A separate queue holds entries of seven 32-bit words each (28 bytes). Its header holds the entry count at offset 0 and a serial counter at offset 8. Entries start at byte offset 12. Entry fields, from the start of an entry: +0 value; +4 type byte; +8 duration; +12 and +16 two parameters; +20 valid flag; +24 serial number.

- **Append** at index e: the fields are stored and the valid flag is set to 1. The serial number is the counter, which then increases by 1. The count increases by 1. If e is above 0, the duration of entry e − 1 is reduced by the new entry's duration. No bound check is made on e.
- **Remove** entry k when k is below the count: if k is above 0, the duration of entry k − 1 is increased by the duration of entry k. Entries after k move down one place. The count drops by one, and the slot just past the new last entry is cleared (valid flag 0, parameter at +12 set to -1). Removing the last entry follows the same rule with no move. An index at or above the count does nothing.

The queue is the enemy group alert board of SPEC-0029 (High). It holds at most 40 entries. A duration is a delta in ticks: the last entry of the array is the soonest to expire and counts down; each earlier entry's duration is its life minus the lives of all later entries. Posting an entry with life p walks from the end of the array toward the front: while p is not below the duration of the entry just before the slot, p is reduced by that duration and that entry moves one place toward the end; the new entry is stored where the walk stops, and its predecessor's duration is reduced by p by the append rule above. The post refuses (returns 0) when 40 entries are already held. Each post also steps the board's change counter (header word at offset 4) by 1 modulo 100, before the capacity check, so a refused post steps it too. Each tick the last entry's duration drops by 1; an entry whose duration is below 2 is removed instead, and its duration (1) is added to the entry before it, so the entry before it lives one tick longer than a plain countdown.

Test vectors: a board holding A (life 100) receives B with life 30: B is stored after A, B has duration 30 and A has duration 70. After 29 ticks B has duration 1; on the next tick B is removed and A has duration 71. Posting C with life 130 to a board holding only A (100): C is not below A's duration, so p becomes 30, A moves to the end of the array and C is stored first with duration 30; A (100) expires first, then C 30 ticks later.

### Owner of the timed queue

The timed queue is the group alert board (SPEC-0029, Behavior on the shared alert board); it is not part of the world-item pool and plays no sound. Its entries are posted when an enemy enters the alert mode and its spawn record has a group byte.

## Behavior

- The original streams the KPV streams from the disc while playing, rather than loading them whole. The clean side may load them whole; the largest resource is 3,893,248 bytes, and the largest decoded streams (44,100 Hz, for example resource 181) are about 13.5 MB of 16-bit stereo samples.
- Volume: the sound code uses 1,024 for 1.0 when it stores volumes.
- A music row's bank offset is a bank choice (offset plus 10 as a resource number, plus 67 with the run-time flag). Music played in normal play is set by the per-tick controller from table 4, and by level-script overrides (see Music selection).
- The pending word of a bank start is zero in this build; the channel's start argument is the excite maximum M (100), which clamps the global excite G.

### Emote clip lookup

Confidence: directory and roll rule High; hero shift High; character stride and voice sets High; playback rules High. The random source is not described here. Emote requests come only from dialogue control records in line text (SPEC-0022, Dialogue control records); no other game event requests an emote clip (High).

The emote tables are in resource 533: table 7 (character emotes, 148 rows) and table 8 (hero emotes, 193 rows), SPEC-0024. The row number is the emote id, and the emote id is also an animation id of the actor: table 7 has one row per entry of the 148-entry main and face animation tables of a townsfolk character, and table 8 one row per entry of the 193-entry hero action tables. A row gives that animation an optional voice clip. Each row is 3 bytes:

| Offset | Size | Meaning |
| --- | --- | --- |
| +0 | 1 | Clip index. 255 means no clip |
| +1 | 1 | Chance in percent. Values 0 and 100 only |
| +2 | 1 | Variance byte. Zero means no step; nonzero means a random step. Only zero or nonzero is tested |

When: the lookup, with its roll and step, runs when the request runs, that is when the text reveal reaches the control record (SPEC-0022), not when the clip later plays. Its result (directory, position, emote id) is queued for the actor (SPEC-0040, Behavior 22).

Steps for one lookup:

1. Row check: if the emote id is negative or at or past the row count (148 for table 7, 193 for table 8), no row is read, no draw is made and the entry carries no clip.
2. Roll: draw r from 0 to 99, one draw for each valid row. The roll passes only if r is below the row's chance. The chance is 0 or 100 in every row, so a chance of 100 always passes and a chance of 0 never does.
3. If the roll fails, the entry carries no clip and no further draw is made. A row that fails the roll or has no clip still queues its entry, so the gesture plays, silently.
4. If the roll passes and the variance byte is nonzero, draw s from 0 to 2 and set the index to the clip index plus s minus 1 (so -1, 0 or +1). If the variance byte is zero, the index is the row's clip index and no draw is made.
5. The value 255 marks a row with no clip, but the lookup does not test for it: every such row has chance 0, so the roll never passes and 255 is never used (High). A computed index of -1 means no clip.
6. Playback position: the index is a position in the bank's directory (SPEC-0024 path record). Every position counts, including those of zero length. A zero-length position is read and plays nothing. The directory bound is tested as an unsigned comparison, so a negative position counts as past the end and plays nothing. The test rejects a position only when it is greater than the entry count, so a position equal to the count passes the bound and reads one entry beyond the last (High). No request on disc can produce it: the largest character position is 1,184 for a count of 1,185, and the largest hero position is 353 for a count of 367.
7. Character emote (request kind 0x10, on the selected hero's talk partner): position = index + 74 x c. The voice set c is the signed 16-bit value at +0x14 of the partner's villager row (resource 531, SPEC-0024). The row is chosen at spawn: the first-row index of the placement's species t (placement data +0xB4) plus its variant (placement data +0xB2), at a row stride of 0x60. On disc c is -1 (no voice set) for 2,396 of the 3,036 placements and 0 to 15 for the other 640. 16 voice sets x 74 + 1 = 1,185 directory positions. Set 7 has no clips (positions 518 to 591), and its only user is one record in a pack that no route loads. Table 7 has zero variance in every row, so no step is drawn.
8. Hero body emote (request kind 0x17, SPEC-0022, on the selected hero): position = index + step + hero shift. The hero shift is 183 when the selected hero is Roberta and 0 for Tor. The shift is the hero directory's entry count shifted right by one: 367 >> 1 = 183. Hero face emote (request kind 0x18): position = index + step, with no hero shift for either hero.
9. Hero position ranges reached by the disc's dialogue records (High): body requests name only the always-on rows 184 to 189 and 191 (clip indices 4 to 169), so with the step they reach positions 3 to 170 for Tor and 186 to 353 for Roberta, and the two ranges do not overlap. Face requests name the always-on rows 122 to 132 (clip indices 10 to 178) and reach positions 9 to 179 for both heroes. No record asks for a body emote with a face row, so position 362 (row 128 with step +1 and the Roberta shift) is never asked for.

Dispatch of the emote request kinds (High). The dialogue-record dispatcher keeps one handler for each record type below 0x30 and ignores any other type. One start-up routine registers six of them (kinds 0x10, 0x16, 0x17, 0x18, 0x20 and 0x22); the four that touch emotes are:

| Kind | Acts on | Table | What it queues |
| --- | --- | --- | --- |
| 0x10 | the selected hero's talk partner; nothing happens, and no draw is made, when there is none | table 7 | body queue of the partner, with the character directory, the position of step 7 and the emote id |
| 0x16 | the talk partner, same rule | none | face queue of the partner with no directory, position -1 and the emote id: a face gesture with never a clip, and no draw |
| 0x17 | the selected hero; nothing when there is none | table 8 | body queue of the hero, with the hero directory and the position of step 8 |
| 0x18 | the selected hero | table 8 | face queue of the hero, with the hero directory and the position index + step, never shifted |

The row lookup runs first, and the entry is queued whether or not the lookup produced an index (an index of -1 is queued as position -1, which plays no clip). The offset (74 x c for kind 0x10, the hero shift for kind 0x17) is added only when the index is 0 or more. Kind 0x17 adds the shift when the selected hero's identity word is exactly 1 (Roberta); the identity word 0 is Tor, the same word that picks the speaker name. Each queue holds four entries of three words (directory, position, emote id); a fifth entry drops the oldest. Kinds 0x20 (speaker name) and 0x22 (box reset) do not touch emotes.

Table values (counts from the disc):

- Table 7: 148 rows. 59 always play (chance 100, clip index 8 to 74, variance zero, so no step). 89 never play (chance 0): 77 with no clip and 12 with a clip index. Character lookups never apply a step.
- Table 8: 193 rows. 175 rows have no clip and never play. 18 rows always play (chance 100, clip index 4 to 178, nonzero variance byte, so each takes the random step). The always-on row with clip index 10 is row 124 (variance 13); row 10 has no clip. The variance byte equals the clip index plus 3 in all 18 always-on rows, but the lookup tests only zero or nonzero.
- Disc check of the animation link: the hero body emote ids 182 to 191 have a main animation for both heroes and no face animation; the hero face emote ids 122 to 132 have a face animation for both heroes and no main animation; townsfolk face tables have animations at the face ids 126 and 127.

### Emote clip playback

Confidence: High.

- The emote consumer starts the animation itself: a body emote becomes the actor's main animation id, and a face emote becomes its face override id (SPEC-0040, Behavior 22). It then starts the entry's clip, if the entry has one. An entry with no clip (row index 255, chance 0, or a failed roll) still plays its gesture, silently.
- The clip starts only at that moment: when the consumer starts the body animation, or when it sets a new face emote. A clip refused at that moment is not retried.
- A clip is refused when the entry has no directory, when its position is negative or past the directory (the unsigned bound of step 6), when the position's length is zero, when the shared stinger and emote-clip handle is busy, when the bank music is not active, or when its volume (Stinger and emote-clip playback) is 0 or below. The first three tests (directory, bound, length) are made in the consumer for each queued entry, and a negative emote id also means no clip; the other three are made when the clip is started.
- With the unsigned bound, a talk partner with c = -1 is silent for every clip index below 74: the position index - 74 is negative. Clip index 74 (table 7 row 98) with c = -1 gives position 0, which has data (4 sectors) and plays. Clip index 74 with c = 15 gives position 1,184, which has length 0 (silent).
- Body and face on the same tick: if a new body emote and a new face emote both have clips on the same tick, only the face clip plays. More exactly, on a tick that starts a body animation the clip played is that of the head entry of the face queue whenever that entry has a usable clip, even if its face emote was already applied on an earlier tick; only otherwise is the body entry's clip used (High).
- Lines carry no spoken dialogue. The only audio a dialogue line can start is these emote clips, short gesture vocalisations: about 1.1 to 1.2 s at the median, 10.7 s at most in the character bank and 6.6 s at most in the hero bank (SPEC-0022).

### Emote clip survey

Confidence: High for the bank counts. The reach in play is a survey for orientation; playback follows the lookup rule for any clip.

- Hero bank (resource 145): 69 of the 358 positions with data can be reached. Tor body positions 3 to 5, 44 to 46, 88 to 90, 142 to 144, 156 to 158, 162 to 164 and 168 to 170 (21); Roberta body the same plus 183 (21); face rows 122 to 132, 30 positions with data, the same for both heroes, 3 of them shared with Tor's body set. The other 289 are never reached (126 in Tor's half, 163 in Roberta's).
- Character bank (resource 144): 873 of the 996 positions with data can be reached for some voice set; 123 never are. They are offsets 1 to 7, 44, 51 and 69 to 73 of the 74-position blocks: no always-on row of table 7 has these clip indices.
- In play: counting only lines named by a live call in reached packs (SPEC-0022, Line use) and the voice sets placed in each pack gives at most 788 character positions; matching line speaker names to placements gives 523 (Open questions).

Test vectors for this section are under Test vectors.

## Edge cases and error handling

- World-item records: their edge cases (infinite lifetime, double give, price cap) are in SPEC-0021; none of them affects sound (High).
- Timed queue: append does not check the index against the capacity. Removing an index at or above the count does nothing (High).
- Resources 144 and 145 hold VAG-headed mono clips in the layout under Emote voice banks. They decode with the PS-ADPCM frame rules above. Resolved: the original plays them through the shared stream path with the entry length as a sector count (SPEC-0024, Open questions 14 and 23); the rewrite decodes the VAG-headed clip with the PS-ADPCM rules above and plays it as a one-shot (High). The game code hands each clip's directory start and length to the sound library's stream-start call, with the clip's gain and pan, and a zero-length entry ends the request at once without sound. For a stream with the VAG tag the library skips the 0x30-byte header and plays from the first frame after it (High); the stingers use the same path.
- Hero body request for Roberta with a row clip index of 178 and a +1 step: position 362 by the rule, which exists and has data. No dialogue record on the disc makes that request (the row is a face row); the largest hero position the disc reaches is 353.
- Zero-length positions 9 to 11 of the hero directory are reached by the face request of row 124 (SPEC-0022, kind 0x18), and play nothing. Positions 41 to 43 and 103 to 105 are not reached by any row of table 8.
- The hero directory lookup accepts a position equal to its entry count (367), one past the last entry, and then reads bytes outside the directory. No reachable input gives that position.
- Character emote with no voice set (c = -1): the position is the clip index minus 74. Below 74 it is negative and the unsigned bound rejects it, so the clip is silent and the gesture still plays. Clip index 74 gives position 0 and plays the first clip of the bank (High).
- Body and face clips due on the same tick: only the face clip plays; the body clip is not retried later (High).
- A VAG with a filter index above 4 in any frame: stop decoding at that frame.
- Table 4 bank value of -1: keep the current bank. Values of -3600 and -6000: fade the bank to silence (Per-tick controller). No record on the disc holds any other value (SPEC-0024, Table 4), so the behavior for values outside 0 to 66 and these three never arises; a clean build may treat any other value as keep.
- The bank override is not reset by the per-tick controller, but it is cleared on every area activation, on every pass of the pause page and the Resume Game focus, and on the front-end returns listed under Overrides. A dialogue choice that does not call the override with -1 leaves the bank choice in force only until the next of those (High). The level, reverb type and reverb volume overrides are one-shot and are cleared at the end of each tick.
- Reverb type values above 4 (table value 5) are clamped to 4, so such a row selects the same effect as value 4. There is no lower clamp. An effect return volume of 0x8000 or more is sent as 0 (High).
- Adventure zone, hero past the outer radius while the listener is still inside the gate: the factor is 1, not 0, so C jumps to 100 (High). Reproduce.
- Missed combat: a fight whose first 43 ticks contain no child-1 beat never enters the combat segment until every agro enemy has left state 19 and a new window opens (Interactive segments, Missed combat) (High). It can happen only in the 22 packs on slow banks listed there, at 4.4 % to 10.4 % of fight starts.
- Fights in 25 world packs never reach the combat segment at all: plain-loop, two-layer and stop rows, and pack 703 with the flag on (Interactive segments, Fights that never reach the combat segment) (High for the rows).
- A bank change or a synchronous world load during a fight that is past its first 43 ticks leaves the new bank in exploration until the fight ends (Transitions) (High).
- Agro count with no distance test: an agro enemy far away in an active region still holds the combat music, and an enemy fighting from a state other than 19 does not count (Intensity inputs) (High for the rule).
- A boss drives the excite level only if a shared hit reaches him (the Ixi Chieftain; the Werelupe King in a pack whose music cannot react). A struck Target Dummy does the same (Intensity inputs, Who can count). Mortogs, Miamice and Whinnies cannot be struck (SPEC-0036, Hittable predicate) (High).
- Every synchronous world load restarts the whole audio system, so the music restarts from child 0 even when the new area uses the same bank (Transitions) (High).
- The adventure level is not a divisor: register 2 is trunc(E / 50) + 1 with the fixed excite maximum 100, so no input divides by zero (High).
- SetMidiExciteLevel with a value outside 0 to 99 is ignored, so E never reaches 100; while the hero's excite float is at 100 or above, E keeps its last value below 100, which is 98 on a rise from 0 (High).
- The run-time flag's offsets are added to negative row values too: with the flag a stop row's bank offset is -3533 or -5933 (a slightly shorter fade), and a stream offset of -1 would become 54 (stream 200). The default row is the only row with stream -1, and its pack never sets the flag, so this route is never taken on disc (High). Stream 200 itself is played normally by the packs whose row has stream offset 54 (for example 683, 880 and 1370).
- Stop-row fade: the per-tick fall is truncated, so the fade is longer than the nominal time (281 ticks instead of 216 for -3600 at V 562), and a fall that truncates to 0 is raised to 1 per tick (High).
- Pack 532 has no type-1001 record, so it keeps the default record (key -1, selector 0) that every world load sets first, and the run-time flag is never set for it. Resolved (D758): its area-key step looks up the pack's own number (532), which is not in the area key table, so the step gives the not-found key and row 193 (High); no id from an earlier load is used.
- An effect index of 19 or more: plays nothing, and is not an error (High for the bound).
- Hero index other than 0 or 1: it matches no hero range, so the default pose is used. The cue name is Tor only for index 0; any other index gets Roberta (High; both tests compare the hero's identity word with 0 and 1 directly. The identity word is 0 or 1 for the two heroes on disc, so this case never arises).
- A state word in the range of the other hero (for example 0x6F with Tor) does not match: Tor's ranges apply only to Tor, and Roberta's only to Roberta (High).
- A cue value on track 164, 165 or 166: the track is chosen as in the table and the cue name is still sent, but stinger 7 is not requested; only the default pose with a cue value requests it (High).
- No cap on the wait: while the cue query returns nonzero, the loop keeps yielding ticks (High: the loop has no counter or limit; the wait is only the 2.0 s minimum and the dialogue-open query, and the hero pose is re-requested on every pass of it).

## Test vectors

Synthetic:

- A VAG frame `00 00 11 11 …` (filter 0, shift 0): every sample nibble is 1, so every output sample is (1 << 12) >> 0 = 4,096 (16-bit PCM). With shift 12 the same nibbles give 1. Use any public PS-ADPCM reference decoder to cross-check.
- Header: VAG size 0x13540 (79,168 bytes) at 22,050 Hz gives 4,948 frames, 138,544 samples and 6.28 s.
- Stream: S = 1,114,144 at 22,050 Hz gives about 1,114,144 / 16 × 28 / 22,050 = 88.4 s per channel. The left channel's first block is file bytes 0x800–0xFFF and the right channel's first block is 0x1000–0x17FF.
- Table 4 value 3 with the run-time flag clear starts the bank in resource 13. With the flag set it starts resource 80 (3 + 67 + 10).
- Table 4 bank value -1 keeps the current bank. Value -3600 fades it to silence; the row's stream and block fields apply on their own (a stop row with stream 5 and block 6 still selects stream 151 and block 401 when the gate is open).
- Override value 64 starts resource 74 whether or not the run-time flag is set (the override is not offset by the flag).
- World pack 678 (type-1001 key 11, which is row 5; row bank offset 18, stream offset 14, block offset 16). Flag clear: bank resource 28, stream resource 160, block 411. Flag set by selector 1 (progress bit 216 set, bit 83 set, bit 5 clear): bank resource 95, stream resource 215, block 411 (the block is unchanged by the flag).
- Default row (id 193, used by pack 532): bank offset 1, which gives bank 11 (the flag cannot be set for this pack, so bank 78 is not reached), stream kept, block 396.
- Intensity: E = 22 gives register 2 = 1 and G = 100. E = 49 gives 1; E = 50 gives 2; E = 99 gives 2. E = 0 gives register 2 = 0 and G = C. SetMidiExciteLevel(100) is ignored.
- Adventure: f = 1.0 gives C = 100; f = 0.5 gives C = 74; f = 0 gives C = 49.
- Adventure zone (synthetic): outer radius 150, inner radius 50, hero 100 units from the centre: f = 0.5 and C = 74, so with no enemies G = 74 and child 3's window (70 to 100) is open. The same zone with the hero 160 units from the centre and the listener inside the gate: f = 1 and C = 100 (quirk).
- Same-tick order (synthetic): combat entry starts child 4, which starts child 5 in the same tick; child 5's first events (first delta 0) run in that tick, after child 4's.
- Missed combat (synthetic): tempo 833,333 (beat 0.8333 s) gives a miss share of 1 - 0.7167 / 0.8333 = 0.14; tempo 759,493 gives 0.056; tempo 600,000 gives 0.
- Hero excite ramp (synthetic): from X = 0 with 2 agro enemies, X after n ticks is 1.15 n until it reaches 100 (tick 87). E = 1 at tick 1, and register 2 changes to 2 at tick 44 (E = 50). When the last agro enemy leaves state 19, X and E are 0 on that tick.
- After combat (synthetic): E falls to 0; G stays 100 on that tick and then counts down 99, 98, ... by 1 per tick.
- Agro count (synthetic): three class-17 enemies in the list, in states 19, 19 and 18: k = 2, target 100. The same with the second one in base action state 16 (dead): k = 1, target 100. One enemy in state 19 and in base action state 42: k = 0, target 0, so X and E are 0.
- Target floor (synthetic): k = 45 gives 101 - 11.25 = 89.75, so E stays at 89 or more and register 2 at 2 for the whole fight.
- Miss share (from the disc): bank 16 (tempo 759,493, beat 0.7595 s) gives 1 - 0.7167 / 0.7595 = 0.056; bank 58 (tempo 800,000) gives 0.104; bank 41 (tempo 779,220) gives 0.080; bank 26 (tempo 750,000) gives 0.044.
- Bank change mid-fight (synthetic): E = 80 when the hero crosses into a pack with a new interactive bank: the new bank starts at child 0, register 2 is sent as 2 once the voice has its handle, and child 1 never jumps to child 4. When the last enemy dies, register 2 becomes 0; the next fight starts a new 43-tick window with register 2 = 1. The same crossing at E = 20 (tick 18 of the fight) sends 1 and enters combat on the first child-1 beat before tick 44.
- No combat segment (from the disc): pack 1096 uses row bank offset 13 (bank 23, plain loop), so a Slorg fight there changes no music; pack 1253 uses bank 70 (two layers), so a Spyder fight there opens child 2's layer (G = 100) and no combat segment.
- Ramp (synthetic): an outgoing volume of 100 falls to 80, 60, 40, 20 and 0 on successive ticks, and the new bank is requested on the last of them. From 90: 70, 50, 30, 10, then the next step requests the new bank and sends nothing. The new bank starts from child 0 once loaded.
- Target volume (synthetic): row Level 700 and Music gain 0.75 give V = 525; the game sends 525 and the driver's master volume is trunc(525 x 127 / 1024) = 65 (61 in a bank whose own volume is 120).
- Stop row: offset -3600 and V = 562 give a fall of trunc(562 / 216) = 2 per tick.
- Stream: Cap 700 and Sound-effects gain 0.75 give a ceiling of 525; from 51 the fade-in takes 474 ticks.
- Reverb: row pair 1 of (5, 15185) sends type 4, volume 15185 to core mask 2; (3, 40000) sends type 3, volume 0.
- Stinger ducking (synthetic): V = 600 with a stinger playing gives a target of 419 (single-precision product truncated toward zero), and V = 562 gives 393.
- Gains (synthetic): all gains 0.75: default cue volume 768, emote clip 768, stinger 768. Sound effects 0: default cue volume 0, so no default-volume cue, stinger or stream rise (a stream already playing goes on at its last volume, Streams); front-end menu sounds still play at 1,024. Voice 40: emote clip volume trunc(1024 x 0.4) = 409. Fresh boot (gains 1.0): default cue volume 1,024; row Level 700 gives V = 700, a master volume of 86 in the driver for a bank whose own volume is 127 (58 after the squared curve).
- Pause level (synthetic): an exact Music gain of 0.75 gives a level override of trunc(400 x 0.75) = 300; with a stinger or emote clip playing, 209. With the gain made by option 75 the override is 299.
- Timed queue, synthetic: append entry A (duration 5), then entry B (duration 3). A now has duration 2. Remove B (the last entry) and A has duration 5 again.
- Effect index 0: plays resource 256. Effect index 5: plays resource 261 (High). Effect index 19: plays nothing.
- Pickup showcase task, pose choice (synthetic; "track" below means pose code): state 0x65 with Tor and cue 0 gives track 164. The same state with Roberta gives track 163 with no volume call.
- Track selector (synthetic): state 0x6F gives 164 with Roberta and 163 with Tor. State 0x6A with Tor gives 166, and 0x6F with Tor gives 163 (0x6F is outside 0x6A to 0x6E).
- Track selector (synthetic): state 0x7D with Tor gives 165, and 0x7E with Tor gives 163. State 0x86 with Roberta gives 165, and 0x87 with Roberta gives 163.
- Track selector (synthetic): Tor, state 0x81, cue 5 gives track 163. The volume call with sub-id 7 runs, the track starts with first argument 1.0, and a cue request with value 5 and the name Tor is sent.
- Track selector (synthetic): hero index 2 with state 0x65 gives track 163.
- Wait (synthetic, timer values arbitrary): T0 is 10.0. A timer of 11.0 with the cue query at zero continues the loop. A timer of 12.0 with the query at zero ends it. A timer of 12.2 with the query nonzero continues it. A timer of 12.5 with the query at zero ends it.
- Emote lookup (synthetic): character emote, row clip index 5, character index 2 gives position 153 (5 + 74 x 2). Hero body emote, row clip index 10, step -1, Roberta gives position 192 (10 - 1 + 183). The same row for Tor with no step gives position 10. Hero face emote, the same row with step -1 and Roberta, gives position 9 (no shift).
- Roll (synthetic): a row with chance 100 and a nonzero variance byte always passes the roll (0 to 99), and then the second draw (0 to 2) sets the step. A row with chance 0 never passes, and no second draw is made.
- Zero-length positions (synthetic): face request of row 124 (clip index 10, variance 13) with a step of -1, 0 or +1 gives positions 9, 10 or 11. Those positions have zero length, so nothing plays.
- Hero range (synthetic): Tor with index 4 and step -1 gives position 3. Roberta with index 178 and step +1 gives position 362.
- Emote chance (synthetic): a row with chance 0 gives no clip for any roll, including 0. A row with chance 100 plays for roll 99. A row with clip index 255 gives no clip on the disc data because its chance is 0.
- Hero emote (synthetic arithmetic, not a disc request): a body request on row clip index 178 with step +1 for Roberta gives position 362 (see Edge cases). From the disc: a body request for row 191 (clip index 169) with step +1 for Roberta gives 353.
- Character emote (from the disc): a talk partner of species 33 (Hubert, voice set 9), kind 0x10 with emote id 51 (clip index 36): position 702, 8 sectors, plays.
- The same request with an enemy as the partner (c = -1): position -38, rejected by the bound, silent; the gesture (main animation id 51) still plays.
- Emote id 98 (clip index 74) with c = -1: position 0, plays. The same id with c = 15: position 1,184, length 0, silent.

### Test vectors: a real clip decoded, and real clip extents (disc)

- Resource 258 (the "Buy Item" stinger): the header is the text VAGp, version 32, ADPCM data size 43,552 (big-endian at 0x0C), sample rate 22,050. That is 43,552 / 16 = 2,722 frames, 76,216 samples and 3.4565 s.
- Frame 0 (filter 0, shift 0, flags 0): all 28 nibbles are 0, so 28 zero samples.
- Frame 1 (filter 1, shift 11, flags 0). Nibbles in order: 0, 0, 0, 0, 0, 15, 13, 14, 0, 1, 3, 1, 0, 4, 4, 5, 6, 5, 4, 0, 2, 1, 3, 1, 0, 3, 11, 14. With the sample = ((signed nibble x 4096) >> 11) + ((60 x previous + 32) >> 6), the 28 output samples are 0, 0, 0, 0, 0, -2, -8, -11, -10, -7, -1, 1, 1, 9, 16, 25, 35, 43, 48, 45, 46, 45, 48, 47, 44, 47, 34, 28. (Sample 5: nibble 15 = -1, (-4096 >> 11) = -2. Sample 6: nibble 13 = -3 gives -6, plus (60 x -2 + 32) >> 6 = -2, so -8.)
- Frame 2 (filter 2, shift 9) carries the last two samples of frame 1 (28 and then 34 before it) into its predictor. Its first eight samples are 23, 11, 9, 15, 4, 19, 23, 50 (sample 0: nibble 0, (115 x 28 - 52 x 34 + 32) >> 6 = 1484 >> 6 = 23).
- The same frames decoded with no +32 rounding term differ: frame 1 ends 31, 25 instead of 34, 28, and frame 2 starts 19, 5, 1, 5. The sound chip uses the rounded form (see the hardware rule under the PS-ADPCM frame), so the rounded figures above are the reference values.
- Emote bank, resource 144 (clip headers as in the VAG table; every clip's own data size is at 0x0C, big-endian): clip 0 starts at 0 with data size 7,232, so it ends at 48 + 7,232 = 7,280 and clip 1 starts at 8,192 (sector 4). Clip 1 has size 21,984, ends at 30,224 and clip 2 starts at 30,720 (sector 15). Clip 2 has size 11,728, ends at 42,496 and clip 3 starts at 43,008 (sector 21). Clip 3 has size 13,168, ends at 56,224 and clip 4 starts at 57,344 (sector 28). The first four clips have empty names.

- Rounding form, in one line: the hardware rule above is the +32 form. The rounded figures in the lines above are the reference values for resource 258; the unrounded figures are given only to show the size of the difference.
- A second real clip with a heavy filter: resource 256 (the first stinger). Its header has the text VAGp, ADPCM data size 79,264 (big-endian at 0x0C) and sample rate 22,050: 4,954 frames, 138,712 samples, 6.29 s.
- Frame 22 of resource 256 (counting from 0; it starts 48 + 16 x 22 = 400 bytes into the resource): filter 4 (pair 122, -60), shift 5, flags 0. Decoding from frame 0 with zero history and the +32 form, the two samples that enter the frame are h1 = -621 and h2 = -526. The 28 nibbles in order are 1, 4, 13, 12, 15, 15, 1, 5, 0, 3, 12, 2, 12, 12, 13, 0, 4, 15, 4, 7, 14, 12, 14, 14, 12, 2, 4, 4.
- Sample 0: nibble 1, (1 x 4096) >> 5 = 128. Prediction (122 x -621 - 60 x -526 + 32) >> 6 = (-75,762 + 31,560 + 32) >> 6 = -44,170 >> 6 = -691 (the shift rounds toward minus infinity: -690.16 becomes -691). Output 128 - 691 = -563.
- Sample 1: nibble 4, (4 x 4096) >> 5 = 512. Prediction (122 x -563 - 60 x -621 + 32) >> 6 = (-68,686 + 37,260 + 32) >> 6 = -31,394 >> 6 = -491 (-490.5 becomes -491). Output 512 - 491 = 21.
- All 28 outputs with the +32 form: -563, 21, 184, -181, -646, -1190, -1535, -1170, -791, -27, 178, 621, 505, -132, -1109, -1990, -2242, -2536, -2220, -958, -1, 384, 477, 293, -401, -783, -605, 93. The next frame starts from h1 = 93 and h2 = -605.
- The same frame and the same entering history with no rounding term: -563, 20, 181, -186, -653, -1199, -1546, -1183, -806, -44, 159, 600, 482, -156, -1134, -2016, -2268, -2562, -2246, -984, -27, 359, 453, 270, -422, -802, -622, 78. Sample 0 agrees; sample 1 is 20 instead of 21. The gap grows by about two units per sample to 26 at samples 15 to 20 and falls to 15 at the last sample (78 instead of 93).

## Open questions

- Answered: sound banks and sound blocks are specified in SPEC-0031.
- Resolved: the sound chip decodes the frames, so no game routine resets history; a silent frame outputs zeros and the rewrite sets the history to zero (SPEC-0031, KPV silence; rewrite choice). Header word 0x0C (0xA000) is compared by the sound library with its own stream buffer size, and a stream whose word differs is refused; it is not otherwise used (High; the rewrite accepts the word without testing it).
- Sound instance list, classification. Resolved: the 0x170-byte records are the world-item pool of SPEC-0021, not sounds; the sub-record id is an item id and the "stop" call is the important-item give to the party inventory (World-item records) (High).
- Sound instance list, timer. Resolved: the word at 0x94 is the world item's lifetime. The only writers are the construction (positive infinity) and the spawn, which stores the caller's lifetime or the default (infinite when placed, 15.2 s for a charm, 11.2 s otherwise). A reset never stops a sound (World-item records) (High).
- Sound instance list, fields. Resolved: 0x50 is the item's life (draw alpha), 0x8A its buyable price, 0x98 its age; the block from 0xC0 is an embedded object set up with the item id, not a sound start (World-item records) (High). The word at 0x04 is not used by any audio rule.
- Timed queue: Resolved. It is the enemy group alert board of SPEC-0029; a duration is a delta in ticks against the entries after it (Timed queue of 7-word entries; High).
- Resolved: Music, children 1 and up. Child 0 is a setup segment that starts companion children and jumps to child 1; the command messages in the music data switch the others (Interactive segments; SPEC-0031, section 8) (High).
- Resolved: Music, channel numbers. The row "layer pairs" are reverb settings for the two SPU cores, not MIDI channels (Reverb; Intensity inputs) (High).
- Resolved: Music, stream gate. The further controller input is the stream gate (controller +0x68); while closed the stereo-stream step is skipped (Overrides; SPEC-0035, Behavior 3b) (High).
- Resolved: Music, banks 18 and 35. The title (bank 35) and credits (bank 18) bank overrides select them, and both are heard (Overrides; Per-tick controller, Pass gate) (High).
- Resolved: Music, target level units. V = row Level x Music gain, with 1,024 as 1.0, and is sent as it is; the driver's master volume is min(127, trunc(V x D0 / 1024)) with D0 the bank record's volume, 127 or 120 (Volume and ramps) (High).
- Resolved: Music, cap. Row Cap is the stream fade-in ceiling, multiplied by the Sound-effects gain (Streams) (High).
- Resolved: Music, row Scale (+0x14). It sets the default cue volume each tick to trunc(Scale x Sound-effects gain) (Default cue volume and the area slot) (High).
- Resolved: Default cue volume in the front end. Front-end cues get trunc(Scale x Sound-effects gain) once the title has been shown, and 1,024 before (Default cue volume and the area slot; Per-tick controller, Pass gate) (High). This also answers SPEC-0035 Open question 5b.
- Resolved: Movie audio. The movie player applies no option gain: its tracks start at unity level and the start-up path has no caller that changes them (SPEC-0008, Movie audio internals). The sound processor adds no attenuation either: the movie's audio module sets the movie stream's input volume to full scale and the master volume of the output stage to full scale at the start of every movie (a master value of 0x3FFF is full scale for a master or voice volume register, and an input value of 0x7FFF is full scale for an input volume register), and no option reaches it (High that no option reaches it; the module's full-scale writes are a console detail that a rewrite does not need). Rewrite choice that follows: play movie audio at full level regardless of the Music, Sound-effects and Voice sliders.
- Resolved: Music, order of children in one sequencer tick. One active list in start order is walked each 1/240 s tick; child 4 always runs before child 5 (Interactive segments, Same-tick order of children) (High).
- Resolved: Music, missed combat. A fight whose 43-tick window holds no child-1 beat never enters combat (Interactive segments, Missed combat) (High). Reproduce.
- Resolved: Music, register 2 at a bank change. Either order gives the same result: a fight past its first 43 ticks sends 2, which child 1 ignores, and a value that arrives before the setup is cleared and not sent again. So the new bank stays in exploration until the fight ends (Transitions) (High).
- Music, hold while a page is open. Resolved: the game-globals word +0x20 (run-time data 0x35C9A0) is on while a dialogue box or a book page is open; the main loop clears it once per pass and the open page sets it again. While it is on, class-17 enemies wait in state 20 and do not count, so their share of the combat music ends; they return to their former state on the first tick it is off (Intensity inputs) (High).
- Resolved: Music, listener of the adventure-zone walk. The gate uses the sound listener and the cell at the camera; the factor uses the controlled hero's position (Intensity inputs) (High).
- Music, reset flag on world load. Resolved: the flag is the sound system's on flag, so every synchronous world load restarts the whole audio system. Streamed overworld travel and the interior jobs are not synchronous loads and keep the music; exterior replacement loads (script or door), movie ends, save loads and front-end entry restart it (Transitions) (High). Resolved (R-0190): the movie end restarts the music from child 0 even when the current world is unchanged, because the hand-off stops the sound system and resets the music object itself and the next loader step restarts the system (High). Default if unresolved (rewrite choice): after a movie always restart the music, streams and area sound block, restart the placed ambient emitters, and leave LoopSound voices, a mid-play looping animated-object cue and creature keep-alive cues silent until their owners start them again.
- Resolved: Music, boss combat. A boss enters state 19 only through the shared take-hit, which reaches the Ixi Chieftain and the Werelupe King (and the Gelert Assassin by a returned dagger); the Chieftain's fights therefore have combat music from the first hit (Intensity inputs, Who can count) (High).
- Resolved: Music, start-up value 70. The value is kept in the configuration object's word after the adventure base, and nothing reads it: the hero's excite step reads only the maximum and the hold value, the adventure-level setter reads only the base and the range, and the configuration getter has no caller. No code reaches the object by a fixed address either (High). Test vector: replacing 70 with any other value changes no excite or adventure value on any tick.
- Resolved: Music, selector location. The selector at record +8 is the word at type-1001 payload +0x18; both descriptions name the same word (see Area to music row).
- Music, flag for packs without a selector. Resolved: selector 0 never passes the selector test, whatever the progress bits are, and the flag is computed only from progress bit 216 and the selector of the active pack record. That record is either the default record (selector 0) or the pack's own record, and nothing stores into it while the world runs. So no route sets the flag on the default row: a pack that uses the default record always plays the flag-off bank of that row (High). The same holds for the 57 other packs whose record has selector 0.
- Resolved: music, record count: table 4 has 194 records but ids 0 to 192 are looked up. The controller reads a row only for ids 0 to 192; id 193 and above take the built-in default values, and the area lookup gives 193 as its "no match" row, so record 193 of the table is never read (High). Test vector: a pack whose key matches no slot gets row 193 and plays with bank offset 1, stream kept and block offset 1, whatever record 193 holds.
- Resolved: Music, table addresses. Value table 0x31F2B0, area key table 0x31EFA8 (193 slots each), default record 0x2DA3D0 (see Area to music row).
- Resolved: music, story meaning of the selector bits (orientation only; the bit rule decides). Each selector names a story span, from the event that sets its first bit to the event that sets its second (Run-time flag, Story span of each selector).
- Music, second-hero path. Resolved: there is no hero-specific route. The area-key step is run by every world start (with the pack's area id) and twice by the save-load restore for the two world slots, and each run is followed by that world's pack load, which resets the record and then applies the pack's own row from its type-1001 chunk. The area-key row is therefore replaced for every pack that has a chunk (all but pack 532), so the step cannot select one of the 21 unreached banks (High).
- Resolved: Music, excite counter. It is the adventure counter C, reloaded to 100 on every tick with E >= 1 and counting down by 1 otherwise (Intensity inputs) (High).
- Resolved: Music, adventure level 0. The level is not a divisor; SetMidiAdventureLevel(0) gives C = 49 (Intensity inputs) (High).
- Music, track selector and SetMusic. Resolved: SetMusic is never called (SetMusic host call). No level module imports SetMusic, and the boot code has no call to it. The routine once read as a track selector is the pickup showcase task, which starts pose animations and stingers and selects no music (Pickup showcase task). The 21 banks in Banks not selected by known code are therefore never played by these paths (High).
- Resolved: Event-to-clip mappings for effects. The index of each event is held in the callers' own data: the progress-flag cue table (SPEC-0024, Table 2), the item showcase (SPEC-0021) and the script effect calls (SPEC-0030); only indices 0 to 18 ever play (Effect and stinger index; High).
- Resolved: Stinger chooser, reachable classes. Classes 0–18 each have one record with weight 100, so class k always maps to resource 256 + k. The stinger caller rejects indices 19 and above. Multi-record chooser defects and the offset class starts affect only rejected classes (Effect and stinger index) (High).
- Table 14 classes 19 to 65: any reader of these classes outside the stinger chooser (none is known). Answered: callers do compute indices of 19 or more (SPEC-0021 treasure-map add and item showcase, hero gameplay voice events), and the bound drops every one, so none plays (Edge cases; High; the showcase player is SPEC-0021 Open question 132).
- Resolved: Pickup showcase task internals (the pair 0.9425 and 10.0, the 2.0 wait, the cue query, the per-pose flags and handle values). The pair is the showcase scene camera (yaw offset 0.9425, reach 10.0), the wait is the showcase wait of at least 2.0 seconds and until the text closes, and the cue value is the showcase text request (SPEC-0021, Full-showcase task) (High).
- Pickup showcase task reach. Resolved: the routine runs when the item pickup popup starts a full showcase, so codes 163 to 166 are reached in play as pose animations, never as music (Pickup showcase task; SPEC-0021, Item showcase) (High).
- Pickup showcase task and per-tick controller. Resolved: they are separate paths; the task chooses no music bank (Pickup showcase task) (High).
- Resolved: Emote triggers. The emote control records sit only in dialogue line text and run when the line reveal reaches them (SPEC-0022); idle, hit, pickup, bark and greeting voices do not exist (SPEC-0031). Per line record there are 8,998 / 923 / 293 / 10 requests of kinds 0x10 / 0x17 / 0x18 / 0x16, of which 2,861 / 358 / 131 / 7 are in lines named by a live call in reached packs (High).
- Resolved: Hero record for body requests. Kinds 0x17 and 0x18 and the Roberta shift use the selected (controlled) hero (High).
- Resolved: Random source. The roll and step draws use the gameplay generator, one Mersenne Twister shared with all gameplay draws (SPEC-0007; SPEC-0008, Two random sources); they do not use the sound driver's own generator (SPEC-0031).
- Resolved: Emote character stride. The stride is 74 over voice sets 0 to 15 (16 x 74 + 1 = 1,185 directory positions); offset 45 is empty in all 16 blocks, offsets 44 and 73 in 15 and offsets 70 to 72 in 14, set 7 (positions 518 to 591) holds no clip, and clip index 74 of set c is clip index 0 of set c + 1 (High).
- Resolved: Emote playback format. The stream path is given the clip's sector range and plays the VAG-headed clip as stored; the rewrite decodes it with the PS-ADPCM rules (Edge cases; High).
- Resolved: Emote character index. It is the voice set c of the talk partner's villager row, -1 or 0 to 15 (Emote clip lookup, step 7) (High).
- Resolved (High for the rule; the counts are orientation): emote partner per line. The partner of a kind-0x10 line is decided at play time, not by the line's speaker name: during a proximity talk it is the talked entity, so the voice set is the one of that entity's placement; a few cutscene lines run from a proximity callback have a fixed partner id; prompt lines (the arena and map-seller prompts and one race-start line) have no partner and queue nothing. SPEC-0022 (Proximity talk frame and line rotation, item 6, and its entity-to-placement-and-voice-set table) gives the line-to-entity crosswalk for the 14 main-path modules. Speaker names often differ from placement names (for example "Papa Hubert" against the placement "Hubert"), which is why name matching undercounts. The count of reachable character positions in play stays between 523 (names matched) and 788 (every voice set placed in a reached pack); it changes no behavior, because the rewrite follows the play-time rule (the talk partner's voice set).


