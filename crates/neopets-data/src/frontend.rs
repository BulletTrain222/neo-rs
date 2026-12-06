//! The front-end UI database (SPEC-0035 Layout): resource 532's type-38 payload (header,
//! section table, key-to-node map C, screen records D, sprite records E, label bindings G, the
//! UI node tree J, value-text records K and asset paths O) and its type-4 texture sheet, whose
//! sub-textures the sheet assets name by their TEX0 words (SPEC-0023 HUD screen and art).
//! The fonts of the tail (SPEC-0022 Fonts) are read, with a measure and a text renderer, and
//! the strings (A and T), label bindings (G), pages (H) and item targets (I), and the UI
//! animation tracks (M) and slots (N).

use crate::resource::{self, Chunk};
use crate::gsmem::GsMemory;
use crate::texture::{Image, Tex0, TextureChunk};
use std::collections::HashMap;

pub const RESOURCE: u32 = 532;
const DATABASE: u16 = 38;
const TEXTURES: u16 = 4;
const NODE: usize = 52;

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn i16_at(b: &[u8], at: usize) -> Option<i16> {
    u16_at(b, at).map(|v| v as i16)
}

/// A section J node (52 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Node {
    /// The node's data as a payload offset (a sprite's E record, a text's G, a value's K).
    pub data: u32,
    pub child: Option<usize>,
    pub sibling: Option<usize>,
    pub parent: Option<usize>,
    pub x: i16,
    pub y: i16,
    /// Scale, 4.12 fixed point.
    pub scale_x: i16,
    pub scale_y: i16,
    /// The authoring pivot (+0x1C, +0x1E): not used for placement, except by the hero-switch
    /// portrait swing (SPEC-0023 section 12).
    pub pivot_x: i16,
    pub pivot_y: i16,
    pub height: i16,
    pub width: i16,
    /// Predicate handler index (-1 none), search key (0xFFFF none), row spacing.
    pub handler: i16,
    pub key: u16,
    pub spacing: u8,
    pub kind: u8,
    /// Condition mode, absolute flag, alignment, predicate argument.
    pub mode: u8,
    pub absolute: bool,
    pub align: u8,
    pub arg: u8,
    /// The node's first animation slot (+0x10, a section N record).
    pub slot: Option<usize>,
}

/// A section M UI animation track (112 bytes; SPEC-0035 Section M).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Track {
    /// 1 or 2 scale, 3 colour (the byte tween; no slot reaches one on disc).
    pub kind: u32,
    /// The window, t0 and t1 in seconds.
    pub t0: f32,
    pub t1: f32,
    /// The start and end scale (a colour track's bytes are not kept).
    pub from: f32,
    pub to: f32,
    /// The next sibling (+0x58) and the first child (+0x64), which runs after this window.
    pub next: Option<usize>,
    pub child: Option<usize>,
}

/// A section N animation slot (32 bytes; SPEC-0035 Section N).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    /// The key-mask bit that starts it (section 9b; bit 0 at every screen entry).
    pub bit: u32,
    /// The end handler, a table B index; -1 none (every slot on disc).
    pub handler: i32,
    pub track: Option<usize>,
    /// The repeat count, -1 forever.
    pub repeats: i32,
    pub next: Option<usize>,
}

/// A section E sprite record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sprite {
    pub colour: [u8; 4],
    pub asset: u32,
    pub columns: u8,
    pub rows: u8,
    pub frames: u8,
    pub frame: u8,
    /// The auto-animator bytes +0x0E to +0x13 (SPEC-0035 section 11): first loop frame S, loop
    /// length N, tail T, restart flag, loop limit, draws per frame D.
    pub anim: [u8; 6],
}

/// A section K value-text record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ValueText {
    pub colour: [u8; 4],
    pub variable: u16,
    pub font: u16,
    pub spacing: i16,
    pub gate: u8,
    pub format: u8,
}

/// A section G label binding: the string, its start colour, letter spacing and font id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Label {
    pub text: Vec<u8>,
    pub colour: [u8; 4],
    pub spacing: i16,
    pub font: i16,
}

/// A section H page: its default focus index and mode (1 list, 0 spatial).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Page {
    pub focus: u16,
    pub list: bool,
}

/// A section I item target: the Cross target (stack code or record) and the focus state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Target {
    pub target: i16,
    pub state: i16,
}

/// A section D screen record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    pub node: Option<usize>,
    pub back: i16,
    pub state: u16,
}

/// A section O asset: a sheet asset's TEX0 (kind word 2), or a full-screen picture number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asset {
    Sheet(Tex0),
    Picture(u32),
    Other,
}

/// A glyph record (18 bytes): texel bounds in 1/16 texel, quad size, advance, x bearing and
/// descent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Glyph {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub width: i16,
    pub height: i16,
    pub advance: i16,
    pub bearing: i8,
    pub descent: i8,
}

/// A font descriptor (0x110 bytes) with its glyph records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    /// The section O asset whose TEX0 names the glyph sheet.
    pub asset: u32,
    pub mode: u8,
    pub first: u8,
    pub last: u8,
    pub map: Vec<u8>,
    pub glyphs: Vec<Glyph>,
}

/// A font descriptor (SPEC-0022 Fonts, 0x110 bytes) at offset d of payload p, with the glyph
/// records its +0x10C word names (payload-relative), 18 bytes each.
pub fn parse_font(p: &[u8], d: usize) -> Option<Font> {
    let n = *p.get(d + 4)? as usize;
    let at = u32_at(p, d + 0x10C)? as usize;
    let glyphs = (0..n)
        .map(|g| {
            let r = at + 18 * g;
            Some(Glyph {
                left: i16_at(p, r)?,
                top: i16_at(p, r + 2)?,
                right: i16_at(p, r + 4)?,
                bottom: i16_at(p, r + 6)?,
                width: i16_at(p, r + 8)?,
                height: i16_at(p, r + 0x0A)?,
                advance: i16_at(p, r + 0x0C)?,
                bearing: *p.get(r + 0x0E)? as i8,
                descent: *p.get(r + 0x0F)? as i8,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Font { asset: u32_at(p, d)?, mode: *p.get(d + 5)?, first: *p.get(d + 6)?, last: *p.get(d + 7)?, map: p.get(d + 0x0C..d + 0x10C)?.to_vec(), glyphs })
}

/// Draw glyphs from a decoded sheet at their pen positions (pixels from the line start), each
/// texel times colour / 128. Returns the image and the baseline's distance from its top.
pub fn render_glyphs(sheet: &Image, line_height: i32, glyphs: &[(f32, &Glyph)], colour: [u8; 4]) -> (Image, i32) {
    let up = glyphs.iter().map(|(_, g)| g.height as i32 - g.descent as i32).max().unwrap_or(0).max(line_height);
    let down = glyphs.iter().map(|(_, g)| g.descent as i32).max().unwrap_or(0).max(0);
    let width = glyphs.iter().map(|(x, g)| x.round() as i32 + g.bearing as i32 + g.width as i32).max().unwrap_or(1).max(1) as u32;
    let height = (up + down).max(1) as u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    let m = |v: u8, c: u8| ((v as u32 * c as u32) / 128).min(255) as u8;
    for &(x, g) in glyphs {
        let (tx, ty) = ((g.left / 16) as i32, (g.top / 16) as i32);
        let left = x.round() as i32 + g.bearing as i32;
        let top = up + g.descent as i32 - g.height as i32;
        for gy in 0..g.height as i32 {
            for gx in 0..g.width as i32 {
                let (dx, dy) = (left + gx, top + gy);
                if dx < 0 || dy < 0 || dx >= width as i32 || dy >= height as i32 {
                    continue;
                }
                let (sx, sy) = ((tx + gx).clamp(0, sheet.width as i32 - 1), (ty + gy).clamp(0, sheet.height as i32 - 1));
                let si = ((sy as u32 * sheet.width + sx as u32) * 4) as usize;
                let di = ((dy as u32 * width + dx as u32) * 4) as usize;
                let px = &sheet.rgba[si..si + 4];
                if px[3] == 0 {
                    continue;
                }
                rgba[di..di + 4].copy_from_slice(&[m(px[0], colour[0]), m(px[1], colour[1]), m(px[2], colour[2]), m(px[3], colour[3])]);
            }
        }
    }
    (Image { width, height, rgba }, up)
}

impl Font {
    /// The lookup rule: mode 4 through the code map (composites beyond N are not drawn here);
    /// modes 0 and 2 by code minus the first code; mode 1 folds a to z first.
    pub fn glyph(&self, code: u8) -> Option<&Glyph> {
        let n = self.glyphs.len();
        match self.mode {
            4 => {
                let v = *self.map.get(code as usize)? as usize;
                (v >= 1 && v - 1 < n).then(|| &self.glyphs[v - 1])
            }
            _ => {
                let c = if self.mode == 1 { code.to_ascii_uppercase() } else { code };
                let i = c.checked_sub(self.first)? as usize;
                (i < n && (self.mode == 2 || c <= self.last)).then(|| &self.glyphs[i])
            }
        }
    }

    /// The line height (glyph record 1's height).
    pub fn line_height(&self) -> i32 {
        self.glyphs.get(1).map_or(0, |g| g.height as i32)
    }

    /// The width of one line at scale 1: each drawable glyph's advance plus the letter spacing
    /// (SPEC-0022 Text layout, rules 2, 3 and 7).
    pub fn measure(&self, text: &[u8], spacing: i32) -> i32 {
        text.iter().filter_map(|&c| self.glyph(c)).map(|g| g.advance as i32 + spacing).sum()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Frontend {
    pub nodes: Vec<Node>,
    /// Section C: key to node (the last record wins).
    pub keys: HashMap<u32, usize>,
    pub screens: Vec<Screen>,
    /// Sprite and value-text records by the payload offset a node's data names.
    pub sprites: HashMap<u32, Sprite>,
    pub values: HashMap<u32, ValueText>,
    pub assets: Vec<Asset>,
    pub fonts: Vec<Font>,
    /// Label bindings by their payload offset (a text node's data), pages and item targets by
    /// node index.
    pub labels: HashMap<u32, Label>,
    pub pages: HashMap<usize, Page>,
    pub targets: HashMap<usize, Target>,
    pub texture: Option<TextureChunk>,
    /// Art the caller puts in place of a sheet asset (by asset index), drawn instead of the
    /// disc's sprite at any requested size (the player's button-picture choice).
    pub sprite_overrides: HashMap<u32, Image>,
    /// Sections M and N: the UI animation tracks and slots.
    pub tracks: Vec<Track>,
    pub slots: Vec<Slot>,
}

impl Frontend {
    /// The tracks a slot plays, in order (SPEC-0035 Section M, High): its own track, then its
    /// children one after another (the first child at +0x64 and that child's +0x58 siblings),
    /// each followed by its own children, since a child runs after its parent's window (on disc
    /// the steps are chained as nested children: 0, 1, 2, 3). The own track's sibling link is
    /// not followed.
    pub fn slot_tracks(&self, slot: usize) -> Vec<usize> {
        fn walk(f: &Frontend, t: usize, out: &mut Vec<usize>) {
            if out.contains(&t) || t >= f.tracks.len() {
                return;
            }
            out.push(t);
            let mut c = f.tracks[t].child;
            while let Some(k) = c.filter(|k| !out.contains(k)) {
                walk(f, k, out);
                c = f.tracks.get(k).and_then(|x| x.next);
            }
        }
        let mut out = Vec::new();
        if let Some(own) = self.slots.get(slot).and_then(|s| s.track) {
            walk(self, own, &mut out);
        }
        out
    }

    /// One run of a slot, `t` seconds after it began: the scale factor of the scale track whose
    /// window is open (a + (t / (t1 - t0)) x (b - a), t from that window's start), and None once
    /// the run is over (every window passed). Colour tracks give 1.0 here.
    pub fn slot_scale(&self, slot: usize, t: f32) -> Option<f32> {
        let mut start = 0.0;
        for k in self.slot_tracks(slot) {
            let tr = self.tracks[k];
            let len = tr.t1 - tr.t0;
            if len > 0.0 && t >= start && t < start + len {
                let u = (t - start) / len;
                return Some(if matches!(tr.kind, 1 | 2) { tr.from + u * (tr.to - tr.from) } else { 1.0 });
            }
            start += len.max(0.0);
        }
        None
    }

    /// The length in seconds of one run of a slot (the sum of its tracks' windows).
    pub fn slot_length(&self, slot: usize) -> f32 {
        self.slot_tracks(slot).iter().map(|&k| (self.tracks[k].t1 - self.tracks[k].t0).max(0.0)).sum()
    }

    /// Parse resource 532's chunk chain.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let chain = resource::walk_chunks(bytes, None)?;
        let db = chain.chunks.iter().find(|c| c.kind == DATABASE).ok_or("No front-end database chunk")?;
        let mut f = Self::parse_database(&bytes[db.payload.clone()])?;
        f.texture = chain.chunks.iter().find(|c: &&Chunk| c.kind == TEXTURES).and_then(|c| TextureChunk::parse(&bytes[c.payload.clone()]).ok());
        Ok(f)
    }

    /// The type-38 payload: the version check (1.05), then the sections.
    pub fn parse_database(p: &[u8]) -> Result<Self, String> {
        let bad = || "Truncated front-end database".to_string();
        if (u16_at(p, 0x10), u16_at(p, 0x12)) != (Some(1), Some(5)) {
            return Err("Front-end database version is not 1.05".into());
        }
        let count = |at: usize| u32_at(p, at).map(|v| v as usize).ok_or_else(bad);
        // Section starts in file order A, T, C, D, E, F, G, H, I, J, K, L, M, N, O, tail.
        let start = |i: usize| u32_at(p, 0x54 + 4 * i).map(|v| v as usize).ok_or_else(bad);
        let (n_d, n_e, n_j, n_k, n_o, n_c) = (count(0x14)?, count(0x18)?, count(0x2C)?, count(0x30)?, count(0x40)?, count(0x50)?);
        let (c0, d0, e0, j0, k0, o0) = (start(2)?, start(3)?, start(4)?, start(9)?, start(10)?, start(14)?);
        let node_of = |off: u32| -> Option<usize> {
            let off = off as usize;
            (off >= j0 && (off - j0) % NODE == 0 && (off - j0) / NODE < n_j).then(|| (off - j0) / NODE)
        };
        // Sections M (112-byte tracks, count +0x48) and N (32-byte slots, count +0x4C); their
        // links are payload offsets (zero for none).
        let (n_m, n_n) = (count(0x48).unwrap_or(0), count(0x4C).unwrap_or(0));
        let (m0, n0) = (start(12).unwrap_or(0), start(13).unwrap_or(0));
        let record_of = |off: u32, base: usize, size: usize, n: usize| -> Option<usize> {
            let off = off as usize;
            (off != 0 && off >= base && (off - base) % size == 0 && (off - base) / size < n).then(|| (off - base) / size)
        };
        let track_of = |off: u32| record_of(off, m0, 112, n_m);
        let slot_of = |off: u32| record_of(off, n0, 32, n_n);
        let f32_at = |at: usize| u32_at(p, at).map(f32::from_bits).unwrap_or(0.0);
        let tracks: Vec<Track> = (0..n_m)
            .map(|i| {
                let r = m0 + 112 * i;
                Track {
                    kind: u32_at(p, r).unwrap_or(0),
                    t0: f32_at(r + 0x0C),
                    t1: f32_at(r + 0x10),
                    from: f32_at(r + 0x14),
                    to: f32_at(r + 0x18),
                    next: u32_at(p, r + 0x58).and_then(track_of),
                    child: u32_at(p, r + 0x64).and_then(track_of),
                }
            })
            .collect();
        let slots: Vec<Slot> = (0..n_n)
            .map(|i| {
                let r = n0 + 32 * i;
                let int = |o: usize| u32_at(p, r + o).unwrap_or(0) as i32;
                Slot { bit: int(0) as u32, handler: int(4), track: u32_at(p, r + 8).and_then(track_of), repeats: int(0x0C), next: u32_at(p, r + 0x14).and_then(slot_of) }
            })
            .collect();
        let mut nodes = Vec::with_capacity(n_j);
        for i in 0..n_j {
            let r = j0 + NODE * i;
            let w = |o: usize| u32_at(p, r + o).ok_or_else(bad);
            let s = |o: usize| i16_at(p, r + o).ok_or_else(bad);
            let b = |o: usize| p.get(r + o).copied().ok_or_else(bad);
            nodes.push(Node {
                data: w(0x00)?,
                child: node_of(w(0x04)?),
                sibling: node_of(w(0x08)?),
                parent: node_of(w(0x0C)?),
                x: s(0x14)?,
                y: s(0x16)?,
                scale_x: s(0x18)?,
                scale_y: s(0x1A)?,
                pivot_x: s(0x1C)?,
                pivot_y: s(0x1E)?,
                height: s(0x20)?,
                width: s(0x22)?,
                handler: s(0x24)?,
                key: s(0x28)? as u16,
                spacing: b(0x2A)?,
                kind: b(0x2B)?,
                mode: b(0x2C)?,
                absolute: b(0x2D)? != 0,
                align: b(0x2E)?,
                arg: b(0x2F)?,
                slot: slot_of(w(0x10)?),
            });
        }
        let mut keys = HashMap::new();
        for i in 0..n_c {
            let (k, n) = (u32_at(p, c0 + 8 * i).ok_or_else(bad)?, u32_at(p, c0 + 8 * i + 4).ok_or_else(bad)?);
            if (n as usize) < n_j {
                keys.insert(k, n as usize);
            }
        }
        let screens = (0..n_d)
            .map(|i| {
                let r = d0 + 20 * i;
                Some(Screen { node: node_of(u32_at(p, r)?), back: i16_at(p, r + 4)?, state: u16_at(p, r + 0x0A)? })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(bad)?;
        let mut sprites = HashMap::new();
        for i in 0..n_e {
            let r = e0 + 28 * i;
            let g = p.get(r + 0x0E..r + 0x11).ok_or_else(bad)?;
            sprites.insert(
                r as u32,
                Sprite {
                    colour: p.get(r + 4..r + 8).ok_or_else(bad)?.try_into().unwrap(),
                    asset: u32_at(p, r + 8).ok_or_else(bad)?,
                    columns: p[r + 0x0C],
                    rows: p[r + 0x0D],
                    frames: g.iter().map(|&v| v as u32).sum::<u32>().min(255) as u8,
                    frame: p.get(r + 0x14).copied().ok_or_else(bad)?,
                    anim: p.get(r + 0x0E..r + 0x14).ok_or_else(bad)?.try_into().unwrap(),
                },
            );
        }
        let mut values = HashMap::new();
        for i in 0..n_k {
            let r = k0 + 20 * i;
            values.insert(
                r as u32,
                ValueText {
                    colour: p.get(r + 4..r + 8).ok_or_else(bad)?.try_into().unwrap(),
                    variable: u16_at(p, r + 8).ok_or_else(bad)?,
                    font: u16_at(p, r + 0x0A).ok_or_else(bad)?,
                    spacing: i16_at(p, r + 0x0C).ok_or_else(bad)?,
                    gate: p.get(r + 0x0E).copied().ok_or_else(bad)?,
                    format: p.get(r + 0x0F).copied().ok_or_else(bad)?,
                },
            );
        }
        let assets = (0..n_o)
            .map(|i| {
                let r = o0 + 136 * i;
                let kind = u32_at(p, r + 8)?;
                Some(match kind {
                    2 => Asset::Sheet(Tex0::decode(u64::from_le_bytes(p.get(r..r + 8)?.try_into().ok()?))),
                    0xFFFF_FFFF => Asset::Picture(u32_at(p, r + 0x0C)?),
                    _ => Asset::Other,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(bad)?;
        // The tail: the font descriptors, each naming its glyph records by payload offset.
        let tail = start(15)?;
        let fonts = (0..count(0x44)?.min(8)).map(|i| parse_font(p, tail + 0x110 * i)).collect::<Option<Vec<_>>>().unwrap_or_default();
        // Strings: A holds offsets from the start of T.
        let (a0, t0) = (start(0)?, start(1)?);
        let string = |i: usize| -> Vec<u8> {
            let Some(off) = u32_at(p, a0 + 4 * i) else { return Vec::new() };
            let s = p.get(t0 + off as usize..).unwrap_or(&[]);
            s[..s.iter().position(|&b| b == 0).unwrap_or(s.len())].to_vec()
        };
        let n_strings = count(0x38)?;
        let g0 = start(6)?;
        let mut labels = HashMap::new();
        for i in 0..count(0x20)? {
            let r = g0 + 16 * i;
            let si = u32_at(p, r + 4).ok_or_else(bad)? as usize;
            labels.insert(
                r as u32,
                Label {
                    text: if si < n_strings { string(si) } else { Vec::new() },
                    colour: p.get(r + 8..r + 12).ok_or_else(bad)?.try_into().unwrap(),
                    spacing: i16_at(p, r + 0x0C).ok_or_else(bad)?,
                    font: i16_at(p, r + 0x0E).ok_or_else(bad)?,
                },
            );
        }
        let h0 = start(7)?;
        let mut pages = HashMap::new();
        for i in 0..count(0x24)? {
            let r = h0 + 12 * i;
            if let Some(n) = node_of(u32_at(p, r).ok_or_else(bad)?) {
                pages.insert(n, Page { focus: u16_at(p, r + 6).ok_or_else(bad)?, list: p.get(r + 0x0A) == Some(&1) });
            }
        }
        let i0 = start(8)?;
        let mut targets = HashMap::new();
        for i in 0..count(0x28)? {
            let r = i0 + 8 * i;
            if let Some(n) = node_of(u32_at(p, r).ok_or_else(bad)?) {
                targets.insert(n, Target { target: i16_at(p, r + 4).ok_or_else(bad)?, state: i16_at(p, r + 6).ok_or_else(bad)? });
            }
        }
        Ok(Self { nodes, keys, screens, sprites, values, assets, fonts, labels, pages, targets, texture: None, sprite_overrides: HashMap::new(), tracks, slots })
    }

    /// The node a section C key names.
    pub fn key(&self, k: u32) -> Option<usize> {
        self.keys.get(&k).copied()
    }

    /// A text node's label binding.
    pub fn label(&self, node: usize) -> Option<&Label> {
        let n = self.nodes.get(node)?;
        if n.kind != 2 {
            return None;
        }
        self.labels.get(&n.data)
    }

    /// A sprite node's record.
    pub fn sprite(&self, node: usize) -> Option<&Sprite> {
        let n = self.nodes.get(node)?;
        if n.kind != 1 {
            return None;
        }
        self.sprites.get(&n.data)
    }

    /// The texture and palette entries of a sheet asset: the sub-texture whose base block and
    /// format equal the TEX0's, and the 32-bit entry at its palette base.
    pub fn sheet_entries(&self, asset: u32) -> Option<(usize, usize)> {
        let Some(Asset::Sheet(t)) = self.assets.get(asset as usize).copied() else { return None };
        let tex = self.texture.as_ref()?;
        let texture = tex.entries.iter().position(|e| !e.is_palette() && e.tbp == t.tbp && e.psm == t.psm)?;
        let palette = tex.entries.iter().position(|e| e.is_palette() && e.tbp == t.cbp)?;
        Some((texture, palette))
    }

    /// The art of a sprite node: `width` x `height` texels from its frame cell's top-left,
    /// clamped at the sub-texture's edges (SPEC-0023: clamp on both axes).
    pub fn sprite_image(&self, mem: &GsMemory, node: usize, width: u32, height: u32) -> Option<Image> {
        let frame = self.sprite(node)?.frame;
        self.sprite_image_at(mem, node, width, height, frame)
    }

    /// The same at frame `frame` of the sprite's grid (the auto-animator's frame).
    pub fn sprite_image_at(&self, mem: &GsMemory, node: usize, width: u32, height: u32, frame: u8) -> Option<Image> {
        self.sprite_image_at_with(mem, node, width, height, frame, &self.sprite_overrides)
    }

    /// The same with another set of art in place of sheet assets (`sprite_overrides` is the
    /// default set).
    pub fn sprite_image_at_with(&self, mem: &GsMemory, node: usize, width: u32, height: u32, frame: u8, overrides: &HashMap<u32, Image>) -> Option<Image> {
        let n = self.nodes.get(node)?;
        let s = self.sprite(node)?;
        if let Some(o) = overrides.get(&s.asset) {
            // Nearest texel from the override, scaled to the requested size.
            let (width, height) = (width.clamp(1, 1024), height.clamp(1, 1024));
            let mut rgba = Vec::with_capacity((width * height * 4) as usize);
            for y in 0..height {
                for x in 0..width {
                    let (sx, sy) = ((x * o.width / width).min(o.width - 1), (y * o.height / height).min(o.height - 1));
                    let i = ((sy * o.width + sx) * 4) as usize;
                    rgba.extend_from_slice(o.rgba.get(i..i + 4)?);
                }
            }
            return Some(Image { width, height, rgba });
        }
        let (texture, palette) = self.sheet_entries(s.asset)?;
        let tex = self.texture.as_ref()?;
        let sub = tex.entries.get(texture)?;
        let full = tex.decode(mem, texture, palette).ok()?;
        let cols = s.columns.max(1) as u32;
        let f = frame as u32;
        let (cx, cy) = ((f % cols).min(cols - 1), (f / cols).min(s.rows.max(1) as u32 - 1));
        let (w0, h0) = (n.width.max(0) as u32, n.height.max(0) as u32);
        let (ox, oy) = (cx * w0, cy * h0);
        let (width, height) = (width.clamp(1, 1024), height.clamp(1, 1024));
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                let sx = (ox + x).min(sub.width.max(1) - 1);
                let sy = (oy + y).min(sub.height.max(1) - 1);
                let i = ((sy * full.width + sx) * 4) as usize;
                rgba.extend_from_slice(full.rgba.get(i..i + 4)?);
            }
        }
        Some(Image { width, height, rgba })
    }

    /// The break search of SPEC-0022 Text layout rules 3 and 4 at scale 1: line ranges of
    /// `text` (each including its consumed break byte or newline) for a wrap width. Control
    /// codes have width 0; a type-4 stop or a truncated code ends the text.
    pub fn wrap(&self, font: usize, text: &[u8], width: i32, spacing: i32) -> Vec<(usize, usize)> {
        let Some(f) = self.fonts.get(font) else { return Vec::new() };
        let mut lines = Vec::new();
        let (mut start, mut i, mut w) = (0usize, 0usize, 0i32);
        let mut candidate: Option<usize> = None;
        while i < text.len() {
            let c = text[i];
            if c == 0x01 {
                let len = text.get(i + 2).copied().unwrap_or(0) as usize;
                if len < 5 || i + len > text.len() || text.get(i + 3) == Some(&4) {
                    break;
                }
                i += len;
                continue;
            }
            if c == b'\n' {
                lines.push((start, i + 1));
                (start, w, candidate) = (i + 1, 0, None);
                i += 1;
                continue;
            }
            if c == b' ' || c == b'_' {
                candidate = Some(i);
            }
            if let Some(g) = f.glyph(c) {
                w += g.advance as i32 + spacing;
            }
            if w > width {
                let end = match candidate {
                    Some(k) => k + 1,
                    None => i + 1,
                };
                lines.push((start, end));
                (start, w, candidate) = (end, 0, None);
                i = end;
                continue;
            }
            i += 1;
        }
        if start < i || lines.is_empty() {
            lines.push((start, i.max(start)));
        }
        lines
    }

    /// Lines of text with control codes, drawn into one image: line k's baseline at
    /// `first + k x line_height` (the first baseline is returned), glyphs from byte 0 up to
    /// (not including) byte `visible` of `text`, a type-2 code changing the colour from its
    /// point on (SPEC-0022 Text layout rules 7, 8, 11 and 12).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_lines(&self, mem: &GsMemory, font: usize, text: &[u8], lines: &[(usize, usize)], line_height: i32, visible: usize, spacing: i32, colour: [u8; 4]) -> Option<(Image, i32)> {
        let f = self.fonts.get(font)?;
        let (texture, palette) = self.sheet_entries(f.asset)?;
        let tex = self.texture.as_ref()?;
        let sheet = tex.decode(mem, texture, palette).ok()?;
        let up = f.glyphs.iter().map(|g| g.height as i32 - g.descent as i32).max().unwrap_or(0).max(f.line_height());
        let down = f.glyphs.iter().map(|g| g.descent as i32).max().unwrap_or(0).max(0);
        let width = lines.iter().map(|&(a, b)| f.measure(&text[a..b.min(text.len())], spacing)).max().unwrap_or(1).max(1) as u32 + 8;
        let height = (up + down + line_height * (lines.len() as i32 - 1).max(0)).max(1) as u32;
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        let mut colour = colour;
        let m = |v: u8, c: u8| ((v as u32 * c as u32) / 128).min(255) as u8;
        for (k, &(a, b)) in lines.iter().enumerate() {
            let base = up + line_height * k as i32;
            let mut pen = 0;
            let mut i = a;
            while i < b.min(text.len()) {
                let c = text[i];
                if c == 0x01 {
                    let len = text.get(i + 2).copied().unwrap_or(0) as usize;
                    if len < 5 || i + len > text.len() {
                        break;
                    }
                    if i < visible && text.get(i + 3) == Some(&2) {
                        let args = decode_args(&text[i + 5..i + len]);
                        if args.len() >= 4 {
                            colour = [args[0], args[1], args[2], args[3]];
                        }
                    }
                    i += len;
                    continue;
                }
                if i >= visible {
                    break;
                }
                if let Some(g) = f.glyph(c) {
                    let (tx, ty) = ((g.left / 16) as i32, (g.top / 16) as i32);
                    let left = pen + g.bearing as i32;
                    let top = base + g.descent as i32 - g.height as i32;
                    for gy in 0..g.height as i32 {
                        for gx in 0..g.width as i32 {
                            let (dx, dy) = (left + gx, top + gy);
                            if dx < 0 || dy < 0 || dx >= width as i32 || dy >= height as i32 {
                                continue;
                            }
                            let (sx, sy) = ((tx + gx).clamp(0, sheet.width as i32 - 1), (ty + gy).clamp(0, sheet.height as i32 - 1));
                            let si = ((sy as u32 * sheet.width + sx as u32) * 4) as usize;
                            let px = &sheet.rgba[si..si + 4];
                            if px[3] == 0 {
                                continue;
                            }
                            let di = ((dy as u32 * width + dx as u32) * 4) as usize;
                            rgba[di..di + 4].copy_from_slice(&[m(px[0], colour[0]), m(px[1], colour[1]), m(px[2], colour[2]), m(px[3], colour[3])]);
                        }
                    }
                    pen += g.advance as i32 + spacing;
                }
                i += 1;
            }
        }
        Some((Image { width, height, rgba }, up))
    }

    /// A nine-slice of a sprite's art at `width` x `height`: the borders keep their size, the
    /// edges and centre stretch (nearest texel).
    pub fn nine_slice(&self, mem: &GsMemory, node: usize, width: u32, height: u32, borders: [u32; 4]) -> Option<Image> {
        let n = self.nodes.get(node)?;
        let (sw, sh) = (n.width.max(1) as u32, n.height.max(1) as u32);
        let src = self.sprite_image(mem, node, sw, sh)?;
        let [l, r, t, b] = borders;
        let map = |d: u32, size: u32, lo: u32, hi: u32, src_size: u32| -> u32 {
            if d < lo {
                d
            } else if d >= size.saturating_sub(hi) {
                src_size - (size - d)
            } else {
                let inner = size.saturating_sub(lo + hi).max(1);
                let src_inner = src_size.saturating_sub(lo + hi).max(1);
                lo + (d - lo) * src_inner / inner
            }
        };
        let (width, height) = (width.max(l + r), height.max(t + b));
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            let sy = map(y, height, t, b, sh).min(sh - 1);
            for x in 0..width {
                let sx = map(x, width, l, r, sw).min(sw - 1);
                let i = ((sy * src.width + sx) * 4) as usize;
                rgba.extend_from_slice(&src.rgba[i..i + 4]);
            }
        }
        Some(Image { width, height, rgba })
    }

    /// A line of text in a font, drawn into an image: each glyph's quad (quad width and height,
    /// from the top-left of its texel bounds) at the pen plus its x bearing, its bottom at the
    /// baseline plus its descent, colour-modulated (128 = 1.0). Returns the image and the
    /// baseline's y in it.
    pub fn text_image(&self, mem: &GsMemory, font: usize, text: &[u8], spacing: i32, colour: [u8; 4]) -> Option<(Image, i32)> {
        let f = self.fonts.get(font)?;
        let (texture, palette) = self.sheet_entries(f.asset)?;
        let tex = self.texture.as_ref()?;
        let sheet = tex.decode(mem, texture, palette).ok()?;
        let mut glyphs: Vec<(f32, &Glyph)> = Vec::new();
        let mut pen = 0;
        for &c in text {
            if let Some(g) = f.glyph(c) {
                glyphs.push((pen as f32, g));
                pen += g.advance as i32 + spacing;
            }
        }
        Some(render_glyphs(&sheet, f.line_height(), &glyphs, colour))
    }

    /// The texture sheet's emulated GS memory (build once, pass to `sprite_image`).
    pub fn memory(&self) -> Option<GsMemory> {
        self.texture.as_ref().map(|t| t.gs_memory())
    }

    /// The children of a node in sibling order.
    pub fn children(&self, node: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut c = self.nodes.get(node).and_then(|n| n.child);
        while let Some(i) = c {
            if out.contains(&i) {
                break;
            }
            out.push(i);
            c = self.nodes[i].sibling;
        }
        out
    }
}

/// The argument bytes of a control code with the escape rule (0xFD then 0x40..0x60 gives the
/// value minus 0x40; 0xFD 0x02 gives 0xFD).
pub fn decode_args(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == 0xFD {
            out.push(match raw.get(i + 1) {
                Some(&b) if (0x40..=0x60).contains(&b) => b - 0x40,
                Some(&0x02) => 0xFD,
                _ => 0,
            });
            i += 2;
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_rule() {
        assert_eq!(decode_args(&[0x80, 0xFD, 0x40, 0xFD, 0x60, 0xFD, 0x02]), vec![0x80, 0, 0x20, 0xFD]);
    }

    #[test]
    fn database_header_and_tree() {
        // A synthetic payload: header with version 1.05, one D record naming node 0, a C key
        // 0x31 for node 1, and two J nodes (0 the parent of 1).
        let mut p = vec![0u8; 0x400];
        p[0x10..0x12].copy_from_slice(&1u16.to_le_bytes());
        p[0x12..0x14].copy_from_slice(&5u16.to_le_bytes());
        let put32 = |p: &mut Vec<u8>, at: usize, v: u32| p[at..at + 4].copy_from_slice(&v.to_le_bytes());
        let (c0, d0, e0, j0, k0, o0) = (0xA0usize, 0xB0, 0xD0, 0x100, 0x200, 0x220);
        put32(&mut p, 0x14, 1);
        put32(&mut p, 0x2C, 2);
        put32(&mut p, 0x50, 1);
        for (i, s) in [(2, c0), (3, d0), (4, e0), (9, j0), (10, k0), (14, o0)] {
            put32(&mut p, 0x54 + 4 * i, s as u32);
        }
        put32(&mut p, c0, 0x31);
        put32(&mut p, c0 + 4, 1);
        put32(&mut p, d0, j0 as u32);
        put32(&mut p, j0 + 0x04, (j0 + NODE) as u32);
        put32(&mut p, j0 + NODE + 0x0C, j0 as u32);
        p[j0 + NODE + 0x14..j0 + NODE + 0x16].copy_from_slice(&71i16.to_le_bytes());
        p[j0 + NODE + 0x2B] = 1;
        let f = Frontend::parse_database(&p).unwrap();
        assert_eq!(f.nodes.len(), 2);
        assert_eq!(f.screens[0].node, Some(0));
        assert_eq!(f.key(0x31), Some(1));
        assert_eq!((f.nodes[1].parent, f.nodes[1].x, f.nodes[1].kind), (Some(0), 71, 1));
        assert_eq!(f.children(0), vec![1]);
        p[0x12] = 6;
        assert!(Frontend::parse_database(&p).is_err(), "version 1.06 is refused");
    }

    #[test]
    fn animation_tracks_and_slots() {
        // Synthetic sections M (scale tracks 0 with child 1, 1 with child 2 as on disc, and 3 the
        // own track's sibling, not played) and N (one slot on track 0, forever), and a node naming
        // the slot.
        let mut p = vec![0u8; 0x800];
        p[0x10..0x12].copy_from_slice(&1u16.to_le_bytes());
        p[0x12..0x14].copy_from_slice(&5u16.to_le_bytes());
        let put32 = |p: &mut Vec<u8>, at: usize, v: u32| p[at..at + 4].copy_from_slice(&v.to_le_bytes());
        let (j0, m0, n0) = (0x100usize, 0x200, 0x500);
        put32(&mut p, 0x2C, 1);
        put32(&mut p, 0x48, 4);
        put32(&mut p, 0x4C, 1);
        for (i, s) in [(9, j0), (12, m0), (13, n0)] {
            put32(&mut p, 0x54 + 4 * i, s as u32);
        }
        put32(&mut p, j0 + 0x10, n0 as u32);
        let track = |p: &mut Vec<u8>, k: usize, t1: f32, a: f32, b: f32, next: u32, child: u32| {
            let r = m0 + 112 * k;
            put32(p, r, 2);
            put32(p, r + 0x10, t1.to_bits());
            put32(p, r + 0x14, a.to_bits());
            put32(p, r + 0x18, b.to_bits());
            put32(p, r + 0x58, next);
            put32(p, r + 0x64, child);
        };
        track(&mut p, 0, 1.0, 1.0, 0.85, (m0 + 336) as u32, (m0 + 112) as u32);
        track(&mut p, 1, 1.0, 0.85, 0.95, 0, (m0 + 224) as u32);
        track(&mut p, 2, 0.5, 0.95, 1.0, 0, 0);
        track(&mut p, 3, 9.0, 1.0, 2.0, 0, 0);
        put32(&mut p, n0 + 8, m0 as u32);
        put32(&mut p, n0 + 0x0C, u32::MAX);
        put32(&mut p, n0 + 4, u32::MAX);
        let f = Frontend::parse_database(&p).unwrap();
        assert_eq!(f.nodes[0].slot, Some(0));
        assert_eq!((f.slots[0].track, f.slots[0].repeats, f.slots[0].handler), (Some(0), -1, -1));
        assert_eq!(f.slot_tracks(0), vec![0, 1, 2]);
        assert_eq!(f.slot_length(0), 2.5);
        assert!((f.slot_scale(0, 0.5).unwrap() - 0.925).abs() < 1e-6);
        assert!((f.slot_scale(0, 1.5).unwrap() - 0.9).abs() < 1e-6);
        assert!((f.slot_scale(0, 2.25).unwrap() - 0.975).abs() < 1e-6);
        assert_eq!(f.slot_scale(0, 2.5), None, "the run is over");
    }
}
