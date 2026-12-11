//! Pictures for AIs (docs/EDITOR-ROADMAP.md part 69; docs/LEVEL-AI.md "Pictures for AIs"; this build's own, not the
//! game's): pictures a vision model can read places from and choose things by.
//!
//! - The top view with a grid (`--level-shot WORLD grid`, the script's `gridshot`): the scene from straight above,
//!   with lines every N units (10, 25, 50 or 100, by the size shown) labelled with their x and z, a north arrow, a
//!   scale bar and each piece's id and name at its place, the labels kept off each other where they can be. The game
//!   draws the scene with the editor's panels hidden; the rest is drawn here, so the picture's pixels map to the
//!   world's x and z exactly (`Mapping`).
//! - A piece close up (`--level-shot WORLD piece ID`, `pieceshot`): four views of it, front, right, back and left,
//!   each from a little above and framed by its size.
//! - Before and after (`--before FILE` on a shot, the script's `pair`): two pictures side by side, labelled.
//! - Contact sheets (`--level-sheet KIND [PACK|all] FILE [--page N]`): a catalogue kind's pictures (the Project
//!   panel's, asset_pics.rs) in tiles, 48 a page, each tile with the numbers the level file uses.
//!
//! The words are drawn in the editor's own font (Bevy's built-in Fira Mono subset), its outlines filled here.

use bevy::prelude::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

// ------------------------------------------------------------------------------------------------------------ the font

/// The editor's font (a TrueType file of simple glyphs), read once.
struct Font {
    data: &'static [u8],
    loca: usize,
    glyf: usize,
    hmtx: usize,
    /// The Unicode map's format-4 table.
    cmap: usize,
    long_loca: bool,
    metrics: usize,
    upem: f32,
    ascent: f32,
    descent: f32,
}

fn be16(d: &[u8], o: usize) -> u16 {
    d.get(o..o + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]))
}

fn be32(d: &[u8], o: usize) -> u32 {
    d.get(o..o + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// Points along a curve between two points on a glyph's outline.
const CURVE_STEPS: usize = 6;

impl Font {
    fn parse(data: &'static [u8]) -> Option<Font> {
        let mut tables: HashMap<&[u8], usize> = HashMap::new();
        for i in 0..be16(data, 4) as usize {
            let r = 12 + 16 * i;
            tables.insert(data.get(r..r + 4)?, be32(data, r + 8) as usize);
        }
        let t = |tag: &[u8]| tables.get(tag).copied();
        let (head, hhea, cmap) = (t(b"head")?, t(b"hhea")?, t(b"cmap")?);
        let mut sub = None;
        for i in 0..be16(data, cmap + 2) as usize {
            let r = cmap + 4 + 8 * i;
            let (platform, encoding, at) = (be16(data, r), be16(data, r + 2), cmap + be32(data, r + 4) as usize);
            if be16(data, at) == 4 && (platform == 0 || (platform == 3 && encoding == 1)) {
                sub = Some(at);
            }
        }
        Some(Font {
            data,
            loca: t(b"loca")?,
            glyf: t(b"glyf")?,
            hmtx: t(b"hmtx")?,
            cmap: sub?,
            long_loca: be16(data, head + 50) == 1,
            metrics: (be16(data, hhea + 34) as usize).max(1),
            upem: be16(data, head + 18).max(1) as f32,
            ascent: be16(data, hhea + 4) as i16 as f32,
            descent: be16(data, hhea + 6) as i16 as f32,
        })
    }

    /// A character's glyph (0, the missing glyph, when it has none).
    fn index(&self, c: char) -> u16 {
        let c = c as u32;
        if c > 0xFFFF {
            return 0;
        }
        let (d, m) = (self.data, self.cmap);
        let segs = be16(d, m + 6) as usize / 2;
        for i in 0..segs {
            if (be16(d, m + 14 + 2 * i) as u32) < c {
                continue;
            }
            let start = be16(d, m + 16 + 2 * segs + 2 * i) as u32;
            if start > c {
                return 0;
            }
            let delta = be16(d, m + 16 + 4 * segs + 2 * i);
            let range_at = m + 16 + 6 * segs + 2 * i;
            let range = be16(d, range_at) as usize;
            if range == 0 {
                return (c as u16).wrapping_add(delta);
            }
            let g = be16(d, range_at + range + 2 * (c - start) as usize);
            return if g == 0 { 0 } else { g.wrapping_add(delta) };
        }
        0
    }

    fn advance(&self, g: u16) -> f32 {
        be16(self.data, self.hmtx + 4 * (g as usize).min(self.metrics - 1)) as f32
    }

    /// A glyph's outline in font units (y up), its curves cut into straight pieces: one closed list of points a
    /// contour. Composite glyphs (none in the editor's font) have none.
    fn outline(&self, g: u16) -> Option<Vec<Vec<[f32; 2]>>> {
        let d = self.data;
        let at = |k: usize| if self.long_loca { be32(d, self.loca + 4 * k) as usize } else { 2 * be16(d, self.loca + 2 * k) as usize };
        let (a, b) = (at(g as usize), at(g as usize + 1));
        if b <= a {
            return Some(Vec::new());
        }
        let p = self.glyf + a;
        let contours = be16(d, p) as i16;
        if contours <= 0 {
            return Some(Vec::new());
        }
        let ends: Vec<usize> = (0..contours as usize).map(|i| be16(d, p + 10 + 2 * i) as usize).collect();
        let count = ends.iter().max().map_or(0, |e| e + 1);
        let mut q = p + 10 + 2 * contours as usize;
        q += 2 + be16(d, q) as usize;
        let mut flags = Vec::with_capacity(count);
        while flags.len() < count {
            let f = *d.get(q)?;
            q += 1;
            flags.push(f);
            if f & 8 != 0 {
                let r = *d.get(q)?;
                q += 1;
                flags.extend(std::iter::repeat_n(f, r as usize));
            }
        }
        flags.truncate(count);
        let coords = |short: u8, same: u8, q: &mut usize| -> Option<Vec<f32>> {
            let mut v = 0i32;
            let mut out = Vec::with_capacity(count);
            for &f in &flags {
                if f & short != 0 {
                    let b = *d.get(*q)? as i32;
                    *q += 1;
                    v += if f & same != 0 { b } else { -b };
                } else if f & same == 0 {
                    v += be16(d, *q) as i16 as i32;
                    *q += 2;
                }
                out.push(v as f32);
            }
            Some(out)
        };
        let xs = coords(2, 16, &mut q)?;
        let ys = coords(4, 32, &mut q)?;
        let mid = |a: [f32; 2], b: [f32; 2]| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let curve = |line: &mut Vec<[f32; 2]>, a: [f32; 2], c: [f32; 2], b: [f32; 2]| {
            for k in 1..=CURVE_STEPS {
                let t = k as f32 / CURVE_STEPS as f32;
                let u = 1.0 - t;
                line.push([u * u * a[0] + 2.0 * u * t * c[0] + t * t * b[0], u * u * a[1] + 2.0 * u * t * c[1] + t * t * b[1]]);
            }
        };
        let mut out = Vec::new();
        let mut first = 0;
        for &end in &ends {
            if end < first || end >= count {
                break;
            }
            let pts: Vec<([f32; 2], bool)> = (first..=end).map(|k| ([xs[k], ys[k]], flags[k] & 1 != 0)).collect();
            first = end + 1;
            let n = pts.len();
            if n < 2 {
                continue;
            }
            // From a point on the curve, or from between the first two when every point is off it.
            let (start, from) = match pts.iter().position(|p| p.1) {
                Some(s) => (pts[s].0, s),
                None => (mid(pts[0].0, pts[1].0), 0),
            };
            let mut line = vec![start];
            let (mut prev, mut ctrl) = (start, None);
            for k in 1..=n {
                let (p, on) = pts[(from + k) % n];
                match (on, ctrl) {
                    (true, None) => {
                        line.push(p);
                        prev = p;
                    }
                    (true, Some(c)) => {
                        curve(&mut line, prev, c, p);
                        prev = p;
                        ctrl = None;
                    }
                    (false, None) => ctrl = Some(p),
                    (false, Some(c)) => {
                        let m = mid(c, p);
                        curve(&mut line, prev, c, m);
                        prev = m;
                        ctrl = Some(p);
                    }
                }
            }
            if let Some(c) = ctrl {
                curve(&mut line, prev, c, start);
            }
            out.push(line);
        }
        Some(out)
    }
}

fn font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::parse(bevy::text::DEFAULT_FONT_DATA)).as_ref()
}

/// Closed polygons filled by the non-zero rule into a coverage map `w` by `h` (0 to 1), smoothed: four rows of
/// samples a pixel, each span cut exactly across.
fn fill(polys: &[Vec<[f32; 2]>], w: usize, h: usize) -> Vec<f32> {
    const ROWS: usize = 4;
    let mut cov = vec![0f32; w * h];
    let mut cross: Vec<(f32, i32)> = Vec::new();
    for row in 0..h * ROWS {
        let y = (row as f32 + 0.5) / ROWS as f32;
        cross.clear();
        for poly in polys {
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if (a[1] <= y) != (b[1] <= y) {
                    cross.push((a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]), if b[1] > a[1] { 1 } else { -1 }));
                }
            }
        }
        cross.sort_by(|a, b| a.0.total_cmp(&b.0));
        let line = &mut cov[(row / ROWS) * w..(row / ROWS + 1) * w];
        let mut wind = 0;
        for k in 0..cross.len().saturating_sub(1) {
            wind += cross[k].1;
            if wind == 0 {
                continue;
            }
            let (x0, x1) = (cross[k].0.max(0.0), cross[k + 1].0.min(w as f32));
            if x1 <= x0 {
                continue;
            }
            for (i, c) in line.iter_mut().enumerate().take((x1.ceil() as usize).min(w)).skip(x0 as usize) {
                let part = x1.min(i as f32 + 1.0) - x0.max(i as f32);
                if part > 0.0 {
                    *c += part / ROWS as f32;
                }
            }
        }
    }
    for c in &mut cov {
        *c = c.min(1.0);
    }
    cov
}

/// A glyph drawn at a size: its coverage, where its top left falls from the pen on the baseline, and how far the pen
/// moves on.
struct Glyph {
    w: usize,
    h: usize,
    left: i32,
    top: i32,
    cov: Vec<f32>,
    advance: f32,
}

fn glyph(c: char, px: f32) -> Arc<Glyph> {
    static GLYPHS: OnceLock<Mutex<HashMap<(char, u32), Arc<Glyph>>>> = OnceLock::new();
    let cache = GLYPHS.get_or_init(Default::default);
    if let Some(g) = cache.lock().ok().and_then(|m| m.get(&(c, px.to_bits())).cloned()) {
        return g;
    }
    let made = Arc::new(match font() {
        Some(f) => {
            let g = f.index(c);
            let s = px / f.upem;
            let outline: Vec<Vec<[f32; 2]>> = f.outline(g).unwrap_or_default().into_iter().map(|l| l.into_iter().map(|p| [p[0] * s, -p[1] * s]).collect()).collect();
            let (lo, hi) = outline.iter().flatten().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
            if lo[0] > hi[0] {
                Glyph { w: 0, h: 0, left: 0, top: 0, cov: Vec::new(), advance: f.advance(g) * s }
            } else {
                let (left, top) = (lo[0].floor() as i32, lo[1].floor() as i32);
                let (w, h) = ((hi[0].ceil() as i32 - left).max(1) as usize, (hi[1].ceil() as i32 - top).max(1) as usize);
                let polys: Vec<Vec<[f32; 2]>> = outline.into_iter().map(|l| l.into_iter().map(|p| [p[0] - left as f32, p[1] - top as f32]).collect()).collect();
                Glyph { w, h, left, top, cov: fill(&polys, w, h), advance: f.advance(g) * s }
            }
        }
        None => Glyph { w: 0, h: 0, left: 0, top: 0, cov: Vec::new(), advance: px * 0.6 },
    });
    if let Ok(mut m) = cache.lock() {
        m.insert((c, px.to_bits()), made.clone());
    }
    made
}

/// The sizes the words are drawn at (pixels a font's em; the font is 0.6 em wide a letter, so these are 8, 9, 12 and
/// 15 pixels a letter).
pub(crate) const SMALL: f32 = 40.0 / 3.0;
pub(crate) const LABEL: f32 = 15.0;
pub(crate) const TITLE: f32 = 20.0;
pub(crate) const BIG: f32 = 25.0;

/// How wide words are drawn at size `px`.
pub(crate) fn text_width(s: &str, px: f32) -> f32 {
    match font() {
        Some(f) => s.chars().map(|c| f.advance(f.index(c))).sum::<f32>() * px / f.upem,
        None => s.chars().count() as f32 * px * 0.6,
    }
}

/// How tall a line of words is at size `px`.
pub(crate) fn text_height(px: f32) -> f32 {
    font().map_or(px * 1.2, |f| (f.ascent - f.descent) * px / f.upem)
}

/// Words in two lines of `width` pixels at size `px`, broken between words where they can be, the second cut short
/// (with "...") if it is still too long.
pub(crate) fn wrap2(s: &str, px: f32, width: f32) -> (String, String) {
    if text_width(s, px) <= width {
        return (s.to_string(), String::new());
    }
    let mut first = String::new();
    let mut rest = s;
    for (i, _) in s.match_indices(' ') {
        if text_width(&s[..i], px) > width {
            break;
        }
        first = s[..i].to_string();
        rest = s[i + 1..].trim_start();
    }
    if first.is_empty() {
        // One long word: cut where the line ends.
        let n = s.chars().take_while({
            let mut w = 0.0;
            move |c| {
                w += text_width(&c.to_string(), px);
                w <= width
            }
        });
        first = n.collect();
        rest = &s[first.len()..];
    }
    (first, fit(rest, px, width))
}

/// Words cut short (with "...") to fit `width` pixels at size `px`.
pub(crate) fn fit(s: &str, px: f32, width: f32) -> String {
    if text_width(s, px) <= width {
        return s.to_string();
    }
    let mut cut: String = s.to_string();
    while !cut.is_empty() && text_width(&format!("{cut}..."), px) > width {
        cut.pop();
    }
    format!("{}...", cut.trim_end())
}

// ---------------------------------------------------------------------------------------------------------- the canvas

/// A picture being drawn: RGBA bytes, sRGB, row by row from the top.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Canvas {
    pub(crate) w: u32,
    pub(crate) h: u32,
    pub(crate) px: Vec<u8>,
}

impl Canvas {
    pub(crate) fn new(w: u32, h: u32, bg: [u8; 3]) -> Canvas {
        Canvas { w, h, px: [bg[0], bg[1], bg[2], 255].repeat((w * h) as usize) }
    }

    pub(crate) fn get(&self, x: u32, y: u32) -> [u8; 4] {
        let k = ((y * self.w + x) * 4) as usize;
        [self.px[k], self.px[k + 1], self.px[k + 2], self.px[k + 3]]
    }

    /// A pixel laid over by colour `c` at `a` (0 to 1); off the picture, nothing.
    fn blend(&mut self, x: i32, y: i32, c: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || a <= 0.0 {
            return;
        }
        let k = ((y as u32 * self.w + x as u32) * 4) as usize;
        let a = a.min(1.0);
        for i in 0..3 {
            self.px[k + i] = (self.px[k + i] as f32 * (1.0 - a) + c[i] as f32 * a).round() as u8;
        }
        self.px[k + 3] = (self.px[k + 3] as f32 + (255.0 - self.px[k + 3] as f32) * a).round() as u8;
    }

    /// A box filled (its edges on whole pixels).
    pub(crate) fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: [u8; 3], a: f32) {
        for y in y0.round() as i32..y1.round() as i32 {
            for x in x0.round() as i32..x1.round() as i32 {
                self.blend(x, y, c, a);
            }
        }
    }

    /// A box's outline, one pixel wide, inside it.
    pub(crate) fn frame(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: [u8; 3], a: f32) {
        let (x0, y0, x1, y1) = (x0.round() as i32, y0.round() as i32, x1.round() as i32 - 1, y1.round() as i32 - 1);
        for x in x0..=x1 {
            self.blend(x, y0, c, a);
            self.blend(x, y1, c, a);
        }
        for y in y0 + 1..y1 {
            self.blend(x0, y, c, a);
            self.blend(x1, y, c, a);
        }
    }

    /// A line `width` pixels wide with smooth edges and round ends.
    pub(crate) fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, c: [u8; 3], alpha: f32) {
        let r = width * 0.5 + 1.0;
        let (x0, x1) = ((a[0].min(b[0]) - r).floor() as i32, (a[0].max(b[0]) + r).ceil() as i32);
        let (y0, y1) = ((a[1].min(b[1]) - r).floor() as i32, (a[1].max(b[1]) + r).ceil() as i32);
        let (x0, x1, y0, y1) = (x0.max(0), x1.min(self.w as i32), y0.max(0), y1.min(self.h as i32));
        let d = [b[0] - a[0], b[1] - a[1]];
        let len2 = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
                let t = ((p[0] * d[0] + p[1] * d[1]) / len2).clamp(0.0, 1.0);
                let dist = (p[0] - t * d[0]).hypot(p[1] - t * d[1]);
                let cover = (width * 0.5 + 0.5 - dist).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(x, y, c, alpha * cover);
                }
            }
        }
    }

    /// A filled circle with a smooth edge.
    pub(crate) fn disc(&mut self, at: [f32; 2], r: f32, c: [u8; 3], alpha: f32) {
        for y in (at[1] - r - 1.0).floor() as i32..=(at[1] + r + 1.0).ceil() as i32 {
            for x in (at[0] - r - 1.0).floor() as i32..=(at[0] + r + 1.0).ceil() as i32 {
                let dist = (x as f32 + 0.5 - at[0]).hypot(y as f32 + 0.5 - at[1]);
                self.blend(x, y, c, alpha * (r + 0.5 - dist).clamp(0.0, 1.0));
            }
        }
    }

    /// A filled polygon with smooth edges.
    pub(crate) fn poly(&mut self, pts: &[[f32; 2]], c: [u8; 3], alpha: f32) {
        let (lo, hi) = pts.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        if lo[0] > hi[0] {
            return;
        }
        let (ox, oy) = (lo[0].floor() as i32, lo[1].floor() as i32);
        let (w, h) = ((hi[0].ceil() as i32 - ox + 1) as usize, (hi[1].ceil() as i32 - oy + 1) as usize);
        let shifted = vec![pts.iter().map(|p| [p[0] - ox as f32, p[1] - oy as f32]).collect::<Vec<_>>()];
        let cov = fill(&shifted, w, h);
        for j in 0..h {
            for i in 0..w {
                self.blend(ox + i as i32, oy + j as i32, c, alpha * cov[j * w + i]);
            }
        }
    }

    /// Words with the top of their line at `y`; returns how wide they are.
    pub(crate) fn text(&mut self, x: f32, y: f32, s: &str, px: f32, c: [u8; 3]) -> f32 {
        let base = (y + font().map_or(px * 0.9, |f| f.ascent * px / f.upem)).round() as i32;
        let mut pen = x;
        for ch in s.chars() {
            let g = glyph(ch, px);
            let (ox, oy) = (pen.round() as i32 + g.left, base + g.top);
            for j in 0..g.h {
                for i in 0..g.w {
                    let a = g.cov[j * g.w + i];
                    if a > 0.0 {
                        self.blend(ox + i as i32, oy + j as i32, c, a);
                    }
                }
            }
            pen += g.advance;
        }
        pen - x
    }

    /// Words drawn twice, a pixel apart (bold).
    pub(crate) fn bold(&mut self, x: f32, y: f32, s: &str, px: f32, c: [u8; 3]) -> f32 {
        self.text(x + 1.0, y, s, px, c);
        self.text(x, y, s, px, c) + 1.0
    }

    /// Another picture laid on this one with its top left at x, y (by its alpha).
    pub(crate) fn blit(&mut self, src: &Canvas, x: i32, y: i32) {
        for j in 0..src.h {
            for i in 0..src.w {
                let p = src.get(i, j);
                self.blend(x + i as i32, y + j as i32, [p[0], p[1], p[2]], p[3] as f32 / 255.0);
            }
        }
    }

    /// The part of the picture from x, y, w by h pixels.
    pub(crate) fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Canvas {
        let (w, h) = (w.min(self.w.saturating_sub(x)), h.min(self.h.saturating_sub(y)));
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for j in y..y + h {
            let k = ((j * self.w + x) * 4) as usize;
            px.extend_from_slice(&self.px[k..k + (w * 4) as usize]);
        }
        Canvas { w, h, px }
    }

    /// The picture made `w` by `h` pixels, each pixel the mean of the ones it covers (alpha too).
    pub(crate) fn scaled(&self, w: u32, h: u32) -> Canvas {
        let (sw, sh) = (self.w as usize, self.h as usize);
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        if sw == 0 || sh == 0 {
            return Canvas { w, h, px: vec![0; (w * h * 4) as usize] };
        }
        for y in 0..h as usize {
            let (fy0, fy1) = (sh as f32 * y as f32 / h as f32, sh as f32 * (y + 1) as f32 / h as f32);
            let (ry0, ry1) = ((fy0.floor() as usize).min(sh - 1), (fy1.ceil() as usize).clamp(fy0.floor() as usize + 1, sh));
            for x in 0..w as usize {
                let (fx0, fx1) = (sw as f32 * x as f32 / w as f32, sw as f32 * (x + 1) as f32 / w as f32);
                let (rx0, rx1) = ((fx0.floor() as usize).min(sw - 1), (fx1.ceil() as usize).clamp(fx0.floor() as usize + 1, sw));
                let mut sum = [0u32; 4];
                for sy in ry0..ry1 {
                    for sx in rx0..rx1 {
                        let k = (sy * sw + sx) * 4;
                        for (i, s) in sum.iter_mut().enumerate() {
                            *s += self.px[k + i] as u32;
                        }
                    }
                }
                let n = ((ry1 - ry0) * (rx1 - rx0)).max(1) as u32;
                px.extend(sum.map(|s| (s / n) as u8));
            }
        }
        Canvas { w, h, px }
    }

    /// Saved as a PNG (its alpha left out), the folder made if it isn't there.
    pub(crate) fn save(&self, file: &Path) -> Result<(), String> {
        if let Some(d) = file.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        crate::rgba_image(self.w, self.h, self.px.clone()).try_into_dynamic().map_err(|e| e.to_string())?.to_rgb8().save(file).map_err(|e| e.to_string())
    }

    /// A PNG read.
    pub(crate) fn load(file: &Path) -> Result<Canvas, String> {
        use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
        let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
        let image = Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, bevy::asset::RenderAssetUsages::default()).map_err(|e| e.to_string())?;
        let rgba = image.try_into_dynamic().map_err(|e| e.to_string())?.to_rgba8();
        Ok(Canvas { w: rgba.width(), h: rgba.height(), px: rgba.into_raw() })
    }

    /// A window's picture as the game took it.
    fn of_image(image: &Image) -> Option<Canvas> {
        let rgba = image.clone().try_into_dynamic().ok()?.to_rgba8();
        Some(Canvas { w: rgba.width(), h: rgba.height(), px: rgba.into_raw() })
    }
}

// ---------------------------------------------------------------------------------------------------- the grid's sums

/// Where the world's x and z fall in a picture taken from straight above: pixel = origin + (x, z) / upp, +x to the
/// right and +z down, for points at height `y` (higher ones stand a little out from the middle, as seen from above).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mapping {
    pub(crate) origin: [f32; 2],
    pub(crate) upp: f32,
    pub(crate) y: f32,
}

impl Mapping {
    pub(crate) fn to_px(&self, x: f32, z: f32) -> [f32; 2] {
        [self.origin[0] + x / self.upp, self.origin[1] + z / self.upp]
    }

    pub(crate) fn to_world(&self, px: f32, py: f32) -> [f32; 2] {
        [(px - self.origin[0]) * self.upp, (py - self.origin[1]) * self.upp]
    }

    /// The same picture scaled by `s` and put at dx, dy in a bigger one.
    pub(crate) fn placed(&self, dx: f32, dy: f32, s: f32) -> Mapping {
        Mapping { origin: [dx + self.origin[0] * s, dy + self.origin[1] * s], upp: self.upp / s, y: self.y }
    }
}

/// The camera straight above the box of x and z `rect` (x0 z0 x1 z1) at height `y`, high enough that all of it shows
/// in a picture `size` pixels with a vertical field of view `fov` (radians, as the game's camera has it): its eye,
/// and the picture's mapping at that height.
pub(crate) fn top_plan(rect: [f32; 4], y: f32, fov: f32, size: [f32; 2]) -> ([f32; 3], Mapping) {
    let aspect = size[0] / size[1].max(1.0);
    let (w, h) = ((rect[2] - rect[0]).abs().max(1.0), (rect[3] - rect[1]).abs().max(1.0));
    let tan = (fov * 0.5).tan().max(1e-3);
    let height = ((h * 0.5) / tan).max((w * 0.5) / (tan * aspect)) * 1.04;
    let c = [(rect[0] + rect[2]) * 0.5, (rect[1] + rect[3]) * 0.5];
    // Half the picture's height covers height x tan of the ground.
    let upp = height * tan / (size[1] * 0.5).max(1.0);
    ([c[0], y + height, c[1]], Mapping { origin: [size[0] * 0.5 - c[0] / upp, size[1] * 0.5 - c[1] / upp], upp, y })
}

/// The grid's step for a picture showing `span` units along its longer side: 10, 25, 50 or 100, the smallest that
/// draws at most 14 lines across it.
pub(crate) fn grid_step(span: f32) -> f32 {
    [10.0, 25.0, 50.0, 100.0].into_iter().find(|s| span / s <= 14.0).unwrap_or(100.0)
}

/// A number for the JSON, rounded.
fn r(v: f32, places: i32) -> f64 {
    let k = 10f64.powi(places);
    (v as f64 * k).round() / k
}

fn r3(v: [f32; 3]) -> [f64; 3] {
    v.map(|x| r(x, 2))
}

/// A number as the labels write it (no ".0").
fn num(v: f32) -> String {
    if (v - v.round()).abs() < 0.005 { format!("{}", v.round() as i64) } else { format!("{v:.1}") }
}

// ------------------------------------------------------------------------------------------------- the grid picture

/// A thing to mark on the top view: its id (None for the start), its words, where it is, its colour, the corners of
/// its area on the ground (x z), a path's points, and the way it faces (yaw degrees, for the start).
#[derive(Clone, Debug)]
pub(crate) struct Mark {
    pub(crate) id: Option<u32>,
    pub(crate) text: String,
    pub(crate) at: [f32; 3],
    pub(crate) colour: [u8; 3],
    pub(crate) foot: Option<[[f32; 2]; 4]>,
    pub(crate) line: Vec<[f32; 2]>,
    pub(crate) facing: Option<f32>,
}

/// The margins round the scene: room for the title, the grid's labels, the scale bar and the way round.
const LEFT: u32 = 76;
const TOP: u32 = 60;
const RIGHT: u32 = 14;
const BOTTOM: u32 = 48;
const BG: [u8; 3] = [24, 26, 30];
const WHITE: [u8; 3] = [255, 255, 255];
const GREY: [u8; 3] = [170, 174, 182];
const DARK: [u8; 3] = [12, 12, 16];
/// The x axis (z = 0) red and the z axis (x = 0) blue, as the editor's gizmo draws them.
const X_AXIS: [u8; 3] = [255, 96, 96];
const Z_AXIS: [u8; 3] = [110, 160, 255];

/// The top view drawn: the picture, its mapping, the grid's step, the x and z it shows (x0 z0 x1 z1), the scene's
/// box in it (x y w h), and each mark's pixel (None: outside the scene).
pub(crate) struct GridPicture {
    pub(crate) canvas: Canvas,
    pub(crate) mapping: Mapping,
    pub(crate) step: f32,
    pub(crate) shows: [f32; 4],
    pub(crate) scene: [u32; 4],
    pub(crate) placed: Vec<Option<[f32; 2]>>,
}

/// Boxes (x0 y0 x1 y1) that meet, with `gap` pixels kept between them.
fn meet(a: [f32; 4], b: [f32; 4], gap: f32) -> bool {
    a[0] < b[2] + gap && b[0] < a[2] + gap && a[1] < b[3] + gap && b[1] < a[3] + gap
}

/// The scene from straight above (`m` its mapping) with the grid, its labels, the north arrow, the scale bar and the
/// marks drawn on it, in margins of its own.
pub(crate) fn grid_picture(scene: &Canvas, m: Mapping, title: &str, marks: &[Mark]) -> GridPicture {
    let (w, h) = (scene.w + LEFT + RIGHT, scene.h + TOP + BOTTOM);
    let mut c = Canvas::new(w, h, BG);
    c.blit(scene, LEFT as i32, TOP as i32);
    let om = m.placed(LEFT as f32, TOP as f32, 1.0);
    let (sx0, sy0, sx1, sy1) = (LEFT as f32, TOP as f32, (LEFT + scene.w) as f32, (TOP + scene.h) as f32);
    let (a, b) = (om.to_world(sx0, sy0), om.to_world(sx1, sy1));
    let shows = [a[0], a[1], b[0], b[1]];
    let step = grid_step((b[0] - a[0]).max(b[1] - a[1]));
    let ks = |lo: f32, hi: f32| (lo / step).ceil() as i32..=(hi / step).floor() as i32;
    // The lines: a dark edge under a light one; the axes coloured.
    // Each on a pixel's middle (half a pixel at most from its place), so it is drawn sharp.
    let sharp = |v: f32| v.floor() + 0.5;
    for k in ks(a[0], b[0]) {
        let x = sharp(om.to_px(k as f32 * step, 0.0)[0]);
        c.line([x, sy0], [x, sy1], 3.0, DARK, 0.35);
        c.line([x, sy0], [x, sy1], if k == 0 { 2.0 } else { 1.0 }, if k == 0 { Z_AXIS } else { WHITE }, 0.7);
    }
    for k in ks(a[1], b[1]) {
        let y = sharp(om.to_px(0.0, k as f32 * step)[1]);
        c.line([sx0, y], [sx1, y], 3.0, DARK, 0.35);
        c.line([sx0, y], [sx1, y], if k == 0 { 2.0 } else { 1.0 }, if k == 0 { X_AXIS } else { WHITE }, 0.7);
    }
    // Their labels and ticks in the margins, one left out where two would meet.
    let mut last = f32::MIN;
    for k in ks(a[0], b[0]) {
        let x = sharp(om.to_px(k as f32 * step, 0.0)[0]);
        c.rect(x - 0.5, sy0 - 7.0, x + 0.5, sy0, WHITE, 1.0);
        let s = format!("x={}", num(k as f32 * step));
        let tw = text_width(&s, LABEL);
        if x - tw * 0.5 > last + 8.0 && x + tw * 0.5 < w as f32 {
            c.text(x - tw * 0.5, sy0 - 9.0 - text_height(LABEL), &s, LABEL, if k == 0 { Z_AXIS } else { WHITE });
            last = x + tw * 0.5;
        }
    }
    let mut last = f32::MIN;
    for k in ks(a[1], b[1]) {
        let y = sharp(om.to_px(0.0, k as f32 * step)[1]);
        c.rect(sx0 - 7.0, y - 0.5, sx0, y + 0.5, WHITE, 1.0);
        let s = format!("z={}", num(k as f32 * step));
        let th = text_height(LABEL);
        if y - th * 0.5 > last + 4.0 {
            c.text(sx0 - 10.0 - text_width(&s, LABEL), y - th * 0.5, &s, LABEL, if k == 0 { X_AXIS } else { WHITE });
            last = y + th * 0.5;
        }
    }
    c.text(sx0, 8.0, &fit(title, LABEL, w as f32 - sx0 - 8.0), LABEL, WHITE);
    // Areas, paths and the marks.
    let px_of = |p: [f32; 2]| om.to_px(p[0], p[1]);
    for mk in marks {
        if let Some(f) = mk.foot {
            let q = f.map(px_of);
            for k in 0..4 {
                c.line(q[k], q[(k + 1) % 4], 3.0, DARK, 0.3);
                c.line(q[k], q[(k + 1) % 4], 1.5, mk.colour, 0.9);
            }
        }
        for s in mk.line.windows(2) {
            c.line(px_of(s[0]), px_of(s[1]), 2.0, mk.colour, 0.9);
        }
    }
    let inside = |p: [f32; 2]| p[0] >= sx0 && p[0] < sx1 && p[1] >= sy0 && p[1] < sy1;
    let placed: Vec<Option<[f32; 2]>> = marks.iter().map(|mk| Some(om.to_px(mk.at[0], mk.at[2])).filter(|p| inside(*p))).collect();
    for (mk, p) in marks.iter().zip(&placed) {
        let Some(p) = *p else { continue };
        if let Some(yaw) = mk.facing {
            let (s, k) = (yaw.to_radians().sin(), yaw.to_radians().cos());
            let tip = [p[0] + s * 22.0, p[1] + k * 22.0];
            c.line(p, tip, 4.0, DARK, 0.6);
            c.line(p, tip, 2.0, mk.colour, 1.0);
            c.poly(&[[tip[0] + s * 6.0, tip[1] + k * 6.0], [tip[0] - k * 5.0, tip[1] + s * 5.0], [tip[0] + k * 5.0, tip[1] - s * 5.0]], mk.colour, 1.0);
        }
        c.disc(p, 5.5, DARK, 0.85);
        c.disc(p, 3.8, mk.colour, 1.0);
    }
    // The north arrow, in the scene's top right corner.
    let (cx, cy) = (sx1 - 48.0, sy0 + 50.0);
    c.disc([cx, cy], 38.0, DARK, 0.6);
    c.poly(&[[cx, cy - 12.0], [cx - 10.0, cy + 18.0], [cx, cy + 11.0], [cx + 10.0, cy + 18.0]], WHITE, 1.0);
    c.bold(cx - text_width("N", TITLE) * 0.5, cy - 36.0, "N", TITLE, WHITE);
    c.text(cx + 14.0, cy - 30.0, "-z", SMALL, GREY);
    c.text(cx + 14.0, cy + 6.0, "+x>", SMALL, GREY);
    let compass = [cx - 40.0, cy - 40.0, cx + 40.0, cy + 40.0];
    // The labels: by each mark, out of the way of the others' labels and marks where they can be.
    let th = text_height(LABEL);
    let mut taken: Vec<[f32; 4]> = vec![compass];
    let dots: Vec<[f32; 4]> = placed.iter().map(|p| p.map_or([0.0; 4], |p| [p[0] - 6.0, p[1] - 6.0, p[0] + 6.0, p[1] + 6.0])).collect();
    for (k, (mk, p)) in marks.iter().zip(&placed).enumerate() {
        let Some(p) = *p else { continue };
        let id = mk.id.map_or(String::new(), |i| i.to_string());
        let full = if id.is_empty() { fit(&mk.text, LABEL, 220.0) } else { format!("{id} {}", fit(&mk.text, LABEL, 200.0)) };
        let short = if id.is_empty() { full.clone() } else { id.clone() };
        let mut best: Option<([f32; 4], String, bool)> = None;
        'find: for words in [&full, &short] {
            let (bw, bh) = (text_width(words, LABEL) + 8.0, th + 2.0);
            for ring in [1.0f32, 2.4, 4.0, 6.0] {
                let o = 8.0 * ring;
                let d = o * 0.7;
                for (x, y) in [
                    (p[0] + o, p[1] - bh * 0.5),
                    (p[0] - o - bw, p[1] - bh * 0.5),
                    (p[0] - bw * 0.5, p[1] - o - bh),
                    (p[0] - bw * 0.5, p[1] + o),
                    (p[0] + d, p[1] - d - bh),
                    (p[0] + d, p[1] + d),
                    (p[0] - d - bw, p[1] - d - bh),
                    (p[0] - d - bw, p[1] + d),
                ] {
                    let bx = [x, y, x + bw, y + bh];
                    let clear = bx[0] >= sx0 && bx[1] >= sy0 && bx[2] <= sx1 && bx[3] <= sy1;
                    if clear && !taken.iter().any(|t| meet(*t, bx, 1.0)) && !dots.iter().enumerate().any(|(j, t)| j != k && t[2] > 0.0 && meet(*t, bx, 0.0)) {
                        best = Some((bx, words.clone(), ring > 1.0));
                        break 'find;
                    }
                }
            }
        }
        // Nowhere free: beside it anyway.
        let (bx, words, far) = best.unwrap_or_else(|| {
            let bw = text_width(&short, LABEL) + 8.0;
            ([p[0] + 8.0, p[1] - (th + 2.0) * 0.5, p[0] + 8.0 + bw, p[1] + (th + 2.0) * 0.5], short.clone(), false)
        });
        if far {
            let q = [p[0].clamp(bx[0], bx[2]), p[1].clamp(bx[1], bx[3])];
            c.line(p, q, 1.5, mk.colour, 0.9);
        }
        c.rect(bx[0], bx[1], bx[2], bx[3], DARK, 0.78);
        c.frame(bx[0], bx[1], bx[2], bx[3], mk.colour, 0.9);
        let x = bx[0] + 4.0;
        match words.split_once(' ').filter(|_| !id.is_empty()) {
            Some((i, rest)) => {
                let iw = c.bold(x, bx[1] + 1.0, i, LABEL, mk.colour);
                c.text(x + iw + text_width(" ", LABEL), bx[1] + 1.0, rest, LABEL, WHITE);
            }
            None if !id.is_empty() => {
                c.bold(x, bx[1] + 1.0, &words, LABEL, mk.colour);
            }
            None => {
                c.text(x, bx[1] + 1.0, &words, LABEL, WHITE);
            }
        }
        taken.push(bx);
    }
    // The scale bar and the way round, under the scene.
    let mut len = step;
    while len / om.upp < 60.0 {
        len *= 2.0;
    }
    let (bx, by, bl) = (sx0, sy1 + 16.0, len / om.upp);
    c.rect(bx - 1.0, by - 1.0, bx + bl + 1.0, by + 9.0, DARK, 1.0);
    for q in 0..4 {
        let x = bx + bl * q as f32 / 4.0;
        c.rect(x, by, x + bl / 4.0, by + 8.0, if q % 2 == 0 { WHITE } else { [60, 60, 66] }, 1.0);
    }
    let x = bx + bl + 10.0 + c.text(bx + bl + 10.0, by - 5.0, &format!("{} units", num(len)), LABEL, WHITE);
    let note = format!(
        "Up is north (-z), right is east (+x). Turn 180 faces north, 90 east, 0 south, -90 west. The grid lies at y {}; the hero is 3.5 tall.",
        num(m.y)
    );
    c.text(x + 24.0, by - 5.0, &fit(&note, LABEL, w as f32 - x - 32.0), LABEL, GREY);
    GridPicture { canvas: c, mapping: om, step, shows, scene: [LEFT, TOP, scene.w, scene.h], placed }
}

/// Part 74's colours: where the hero gets to, ground he can't get to, and where he can't get back out of.
const GREEN: [u8; 3] = [70, 220, 90];
const RED: [u8; 3] = [240, 60, 50];
const ORANGE: [u8; 3] = [255, 160, 30];

/// The scene (mapping `m`) tinted lattice cell by lattice cell (`reach::STEP` across) by what `shade` says of each.
pub(crate) fn reach_tint(scene: &mut Canvas, m: Mapping, shade: impl Fn(f32, f32) -> Option<crate::play::reach::Shade>) {
    use crate::play::reach::{Shade, STEP};
    let (a, b) = (m.to_world(0.0, 0.0), m.to_world(scene.w as f32, scene.h as f32));
    let (i0, i1) = ((a[0] / STEP).floor() as i32, (b[0] / STEP).ceil() as i32);
    let (j0, j1) = ((a[1] / STEP).floor() as i32, (b[1] / STEP).ceil() as i32);
    if (i1 - i0) as i64 * (j1 - j0) as i64 > 1_000_000 {
        return;
    }
    for i in i0..=i1 {
        for j in j0..=j1 {
            let (x, z) = (i as f32 * STEP, j as f32 * STEP);
            let colour = match shade(x, z) {
                Some(Shade::Reached) => GREEN,
                Some(Shade::Trapped) => ORANGE,
                Some(Shade::Unreached) => RED,
                None => continue,
            };
            let p = m.to_px(x - 0.5 * STEP, z - 0.5 * STEP);
            let q = m.to_px(x + 0.5 * STEP, z + 0.5 * STEP);
            scene.rect(p[0], p[1], q[0], q[1], colour, 0.38);
        }
    }
}

/// A ring round a point.
fn ring(c: &mut Canvas, at: [f32; 2], r: f32, colour: [u8; 3]) {
    let n = 28;
    let pt = |k: usize| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        [at[0] + r * a.cos(), at[1] + r * a.sin()]
    };
    for k in 0..n {
        c.line(pt(k), pt(k + 1), 4.5, DARK, 0.5);
    }
    for k in 0..n {
        c.line(pt(k), pt(k + 1), 2.5, colour, 1.0);
    }
}

// ------------------------------------------------------------------------------------------- the other compositions

/// Four views of a piece (the window's pictures) in two rows, each cut to 4:3 about its middle and labelled, under a
/// title; and each view's box (x y w h).
pub(crate) fn views_picture(views: &[Canvas], labels: &[(String, String)], title: &str) -> (Canvas, Vec<[u32; 4]>) {
    const CW: u32 = 640;
    const CH: u32 = 480;
    const PAD: u32 = 10;
    const STRIP: u32 = 30;
    const HEAD: u32 = 34;
    let (w, h) = (PAD + 2 * (CW + PAD), HEAD + 2 * (STRIP + CH + PAD));
    let mut c = Canvas::new(w, h, BG);
    c.text(PAD as f32, 8.0, &fit(title, LABEL, (w - 2 * PAD) as f32), LABEL, WHITE);
    let mut boxes = Vec::new();
    for (k, v) in views.iter().enumerate().take(4) {
        let (x, y) = (PAD + (k as u32 % 2) * (CW + PAD), HEAD + (k as u32 / 2) * (STRIP + CH + PAD));
        let cw = (v.h * 4 / 3).min(v.w);
        let ch = (cw * 3 / 4).min(v.h);
        let cell = v.crop((v.w - cw) / 2, (v.h - ch) / 2, cw, ch).scaled(CW, CH);
        c.blit(&cell, x as i32, (y + STRIP) as i32);
        if let Some((side, more)) = labels.get(k) {
            let sw = c.bold(x as f32, (y + 4) as f32, side, TITLE, WHITE);
            c.text(x as f32 + sw + 12.0, (y + 8) as f32, &fit(more, LABEL, CW as f32 - sw - 12.0), LABEL, GREY);
        }
        boxes.push([x, y + STRIP, CW, CH]);
    }
    (c, boxes)
}

/// Two pictures side by side, "before" on the left and "after" on the right, each made at most 1280 by 960 and the
/// two the same height; their boxes (x y w h) and how much each was scaled.
pub(crate) fn pair_picture(before: &Canvas, after: &Canvas) -> (Canvas, [[u32; 4]; 2], [f32; 2]) {
    const PAD: u32 = 12;
    const STRIP: u32 = 40;
    let fit_scale = |p: &Canvas| (1280.0 / p.w.max(1) as f32).min(960.0 / p.h.max(1) as f32).min(1.0);
    let hh = (before.h as f32 * fit_scale(before)).min(after.h as f32 * fit_scale(after)).max(1.0);
    let s = [hh / before.h.max(1) as f32, hh / after.h.max(1) as f32];
    let ws = [((before.w as f32 * s[0]).round() as u32).max(1), ((after.w as f32 * s[1]).round() as u32).max(1)];
    let hh = hh.round() as u32;
    let (w, h) = (3 * PAD + ws[0] + ws[1], STRIP + hh + PAD);
    let mut c = Canvas::new(w, h, BG);
    let boxes = [[PAD, STRIP, ws[0], hh], [2 * PAD + ws[0], STRIP, ws[1], hh]];
    for (k, (pic, word)) in [(before, "before"), (after, "after")].into_iter().enumerate() {
        let [x, y, bw, bh] = boxes[k];
        c.blit(&pic.scaled(bw, bh), x as i32, y as i32);
        let colour = if k == 0 { [240, 200, 120] } else { [140, 225, 150] };
        c.bold(x as f32, 6.0, word, BIG, colour);
        c.rect(x as f32, (y - 4) as f32, (x + bw) as f32, (y - 1) as f32, colour, 1.0);
    }
    (c, boxes, s)
}

/// A tile of a contact sheet: its picture (None: "no picture"), its number on the page, its numbers (as the level file
/// has them), the user's name for it (part 71, gold) and its words.
pub(crate) struct Tile {
    pub(crate) picture: Option<Canvas>,
    pub(crate) n: usize,
    pub(crate) numbers: String,
    pub(crate) named: Option<String>,
    pub(crate) words: String,
}

/// A contact sheet: a title and a line under it, then the tiles in rows of `cols`, each a picture (or "no picture")
/// with its tile number in its corner and its numbers and words under it; each tile's box (x y w h).
pub(crate) fn sheet_picture(title: &str, under: &str, tiles: &[Tile], cols: usize, side: u32) -> (Canvas, Vec<[u32; 4]>) {
    const PAD: u32 = 8;
    const HEAD: u32 = 56;
    const WORDS: u32 = 54;
    const GOLD: [u8; 3] = [240, 196, 90];
    let cols = cols.clamp(1, tiles.len().max(1)) as u32;
    let rows = (tiles.len() as u32).div_ceil(cols).max(1);
    // At least wide enough for the words above the tiles.
    let words = (text_width(title, LABEL) + 2.0).max(text_width(under, SMALL)).ceil() as u32 + 2 * PAD;
    let (w, h) = ((PAD + cols * (side + PAD)).max(words.min(PAD + 8 * (side + PAD))), HEAD + rows * (side + WORDS + PAD));
    let mut c = Canvas::new(w, h, BG);
    c.bold(PAD as f32, 6.0, &fit(title, LABEL, (w - 2 * PAD) as f32), LABEL, WHITE);
    c.text(PAD as f32, 30.0, &fit(under, SMALL, (w - 2 * PAD) as f32), SMALL, GREY);
    let mut boxes = Vec::new();
    for (k, t) in tiles.iter().enumerate() {
        let (x, y) = (PAD + (k as u32 % cols) * (side + PAD), HEAD + (k as u32 / cols) * (side + WORDS + PAD));
        c.rect(x as f32, y as f32, (x + side) as f32, (y + side + WORDS) as f32, [50, 54, 62], 1.0);
        match &t.picture {
            Some(p) => c.blit(p, (x + (side - p.w.min(side)) / 2) as i32, (y + (side - p.h.min(side)) / 2) as i32),
            None => {
                let s = "no picture";
                c.text(x as f32 + (side as f32 - text_width(s, SMALL)) * 0.5, (y + side / 2) as f32 - 8.0, s, SMALL, GREY);
            }
        }
        // The tile's number on its page, in the top left corner.
        let n = t.n.to_string();
        let nw = text_width(&n, SMALL) + 6.0;
        c.rect(x as f32, y as f32, x as f32 + nw, y as f32 + 16.0, DARK, 0.8);
        c.text(x as f32 + 3.0, y as f32 + 1.0, &n, SMALL, WHITE);
        c.frame(x as f32, y as f32, (x + side) as f32, (y + side + WORDS) as f32, [86, 90, 100], 1.0);
        let px = if text_width(&t.numbers, LABEL) + 1.0 <= (side - 6) as f32 { LABEL } else { SMALL };
        c.bold((x + 4) as f32, (y + side + 2) as f32, &fit(&t.numbers, px, (side - 6) as f32), px, [255, 226, 120]);
        let (wx, wy, ww) = ((x + 4) as f32, (y + side + 21) as f32, (side - 6) as f32);
        match &t.named {
            // A name the user gave it, then as much of its words as fits.
            Some(name) => {
                c.text(wx, wy, &fit(name, SMALL, ww), SMALL, GOLD);
                c.text(wx, wy + 15.0, &fit(&t.words, SMALL, ww), SMALL, GREY);
            }
            None => {
                let (l1, l2) = wrap2(&t.words, SMALL, ww);
                c.text(wx, wy, &l1, SMALL, GREY);
                c.text(wx, wy + 15.0, &l2, SMALL, GREY);
            }
        }
        boxes.push([x, y, side, side + WORDS]);
    }
    (c, boxes)
}

/// A failure as the tools answer it: what went wrong and how to put it right.
pub(crate) fn failure(error: impl Into<String>, fix: impl Into<String>) -> Value {
    json!({"error": error.into(), "fix": fix.into()})
}

/// `pair` (and `--level-shot ... --before`): pictures BEFORE and AFTER side by side in OUT, labelled. `after_info` is
/// the after picture's own answer, when it was just taken: a grid picture's mapping is given again for its place in
/// the pair.
pub fn pair_files(before: &str, after: &str, out: &str, after_info: Option<&Value>) -> Result<Value, Value> {
    let b = Canvas::load(Path::new(before)).map_err(|e| failure(format!("{before} couldn't be read: {e}"), "take the before picture first, as a PNG"))?;
    let a = Canvas::load(Path::new(after)).map_err(|e| failure(format!("{after} couldn't be read: {e}"), "take the after picture first, as a PNG"))?;
    let (c, boxes, s) = pair_picture(&b, &a);
    c.save(Path::new(out)).map_err(|e| failure(format!("{out} couldn't be written: {e}"), "write it to a folder you can write to, such as private/shots"))?;
    let mut v = json!({
        "file": out, "width": c.w, "height": c.h, "kind": "pair",
        "panels": [
            {"label": "before", "from": before, "box": boxes[0], "scale": r(s[0], 4)},
            {"label": "after", "box": boxes[1], "scale": r(s[1], 4)},
        ],
    });
    // The after picture's own file, unless the pair was written over it.
    if after != out {
        v["panels"][1]["from"] = json!(after);
    }
    if let Some(g) = after_info.and_then(|i| i.get("grid")) {
        let num = |k: &str, i: usize| g.get(k).and_then(|o| o.get(i)).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let upp = g.get("units_per_pixel").and_then(Value::as_f64).unwrap_or(1.0) as f32;
        let m = Mapping { origin: [num("origin_px", 0), num("origin_px", 1)], upp, y: g.get("at_y").and_then(Value::as_f64).unwrap_or(0.0) as f32 };
        let p = m.placed(boxes[1][0] as f32, boxes[1][1] as f32, s[1]);
        let mut after_grid = g.clone();
        after_grid["origin_px"] = json!([r(p.origin[0], 2), r(p.origin[1], 2)]);
        after_grid["units_per_pixel"] = json!(r(p.upp, 7));
        let sb: Vec<f32> = (0..4).map(|i| num("scene_box", i)).collect();
        after_grid["scene_box"] = json!([
            r(boxes[1][0] as f32 + sb[0] * s[1], 1),
            r(boxes[1][1] as f32 + sb[1] * s[1], 1),
            r(sb[2] * s[1], 1),
            r(sb[3] * s[1], 1)
        ]);
        v["after_grid"] = after_grid;
    }
    Ok(v)
}

// ---------------------------------------------------------------------------------------------- the contact sheets

/// Tiles a page of a contact sheet, and their side in pixels.
pub(crate) const SHEET_PAGE: usize = crate::thing_names::SHEET_TILES;
const SHEET_COLS: usize = 8;
const TILE: u32 = 136;

/// One tile's entry of a sheet: the numbers the level file uses, its words, and its picture's key (None: nothing to
/// draw).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SheetEntry {
    pub(crate) numbers: Vec<u32>,
    pub(crate) name: String,
    pub(crate) key: Option<crate::asset_pics::PicKey>,
}

/// The kinds with pictures (the Project panel's), as `--level-catalog` names them, and how the level file takes one.
const PICTURED: [(&str, &str); 7] = [
    ("model", "add ID model WORLD OBJECT at ..."),
    ("kit", "add ID scenery WORLD TREE LEAF PIECE at ... (or add ID model WORLD OBJECT)"),
    ("character", "add ID character REGION RECORD at ..."),
    ("item", "add ID item ITEM at ..."),
    ("effect", "effect ID EFFECT at ..."),
    ("texture", "layer N texture WORLD G, or paint ID texture WORLD G ..."),
    ("foliage", "plants ID world WORLD key KEY at ..."),
];

/// The catalogue's kinds whose first number is a disc world (a sheet of one world's is theirs), as part 71's
/// `--unnamed` has them (thing_names.rs).
const BY_WORLD: [&str; 7] = ["model", "kit", "chest", "breakable", "dig", "foliage", "texture"];

/// A sheet's kind as `--level-catalog` names it ("scenery" for the kits, "plant" for the foliage, plurals too), and
/// how the level file takes one (None for the kinds with no pictures: `--level-catalog` says).
pub(crate) fn sheet_kind(word: &str) -> (String, Option<&'static str>) {
    let w = word.to_lowercase();
    let w = match w.as_str() {
        "scenery" | "sceneries" => "kit".to_string(),
        "plant" | "plants" => "foliage".to_string(),
        "music" => w,
        _ => w.trim_end_matches('s').to_string(),
    };
    let form = PICTURED.iter().find(|(k, _)| *k == w).map(|(_, f)| *f);
    (w, form)
}

/// The numbers a catalogue line starts with after its kind.
fn lead(line: &str) -> Vec<u32> {
    line.split_whitespace().skip(1).map_while(|x| x.parse().ok()).collect()
}

/// A catalogue line's tile on a sheet of `kind` (`--level-catalog`'s words), of world (or region) `pack` when given;
/// None for other lines. Every line of the kind has one, a line with nothing to draw too (an item with no model, an
/// effect of no sprites), so the tiles are numbered as part 71's `--unnamed` numbers them.
pub(crate) fn sheet_entry(line: &str, kind: &str, pack: Option<u32>) -> Option<SheetEntry> {
    use crate::asset_pics::PicKey;
    let w: Vec<&str> = line.split_whitespace().collect();
    if w.first() != Some(&kind) {
        return None;
    }
    if let Some(p) = pack {
        if (BY_WORLD.contains(&kind) || kind == "character") && lead(line).first() != Some(&p) {
            return None;
        }
    }
    let n = |k: usize| w.get(k).and_then(|v| v.parse::<u32>().ok());
    // The words after the numbers, the area's name in brackets at the end left out.
    let after = |k: usize| {
        let s = w.get(k..).unwrap_or(&[]).join(" ");
        match s.rfind(" (").filter(|_| s.ends_with(')')) {
            Some(i) => s[..i].to_string(),
            None if s.starts_with('(') => String::new(),
            None => s,
        }
    };
    // A tile with nothing to draw: the numbers its kind's key takes (part 71's), else all the line starts with.
    let numbers = {
        let mut v = lead(line);
        match neopets_sim::names::kind(kind) {
            Some(k) => v.truncate(k.numbers),
            None if kind == "item" => v.truncate(1),
            None => {}
        }
        v
    };
    let plain = |words: String| SheetEntry { numbers: numbers.clone(), name: words, key: None };
    let words = || w.get(1 + numbers.len()..).unwrap_or(&[]).join(" ");
    Some(match kind {
        "model" => match (n(1), n(2)) {
            (Some(p), Some(o)) => SheetEntry { numbers: vec![p, o], name: after(3), key: Some(PicKey::Model(p, o)) },
            _ => plain(words()),
        },
        "kit" => {
            let what = w.get(2).copied().unwrap_or("");
            match (n(1), w.get(3).copied(), n(4), n(5), n(6)) {
                (Some(p), Some("scenery"), Some(t), Some(l), Some(c)) => SheetEntry { numbers: vec![p, t, l, c], name: format!("{what} {}", after(7)), key: Some(PicKey::Scenery(p, t, l, c)) },
                (Some(p), Some("model"), Some(o), ..) => SheetEntry { numbers: vec![p, o], name: format!("{what} (model) {}", after(5)), key: Some(PicKey::Model(p, o)) },
                _ => plain(words()),
            }
        }
        "character" => match (n(1), n(2)) {
            (Some(r0), Some(o)) => SheetEntry { numbers: vec![r0, o], name: w.get(3..).unwrap_or(&[]).join(" "), key: Some(PicKey::Character(r0, o)) },
            _ => plain(words()),
        },
        "item" => {
            let name = w.get(2..).unwrap_or(&[]).join(" ");
            let name = name.rfind(" (").map_or(name.clone(), |i| name[..i].to_string());
            match n(1) {
                // No model: seen nowhere, nothing to draw.
                Some(_) if line.ends_with("(no model)") => plain(name),
                // Its model's world, as the catalogue says ("world H's model", "resource H's model"), else any user
                // world's.
                Some(id) => {
                    let home = line.rsplit_once("'s model").and_then(|(a, _)| a.rsplit(' ').next()?.parse::<u32>().ok()).unwrap_or(crate::play::quests::USER_WORLDS);
                    SheetEntry { numbers: vec![id], name, key: Some(PicKey::Item(id, home)) }
                }
                None => plain(words()),
            }
        }
        "effect" => {
            let what = line.split_once(", ").map_or("", |(_, b)| b);
            let placed = what.split_once("; ").map_or(what, |(_, b)| b).to_string();
            match w.get(1).and_then(|v| v.parse::<i32>().ok()) {
                Some(id) if what.starts_with("sprites") => SheetEntry { numbers: vec![id as u32], name: placed, key: Some(PicKey::Effect(id)) },
                _ => plain(format!("no sprites; {placed}")),
            }
        }
        "texture" => match (n(1), n(2)) {
            (Some(p), Some(g)) => SheetEntry { numbers: vec![p, g], name: w.get(3).map_or(String::new(), |s| s.trim_end_matches(',').to_string()), key: Some(PicKey::Ground(p, g)) },
            _ => plain(words()),
        },
        "foliage" => match (n(1), n(2)) {
            (Some(p), Some(k)) => SheetEntry { numbers: vec![p, k], name: after(3), key: neopets_sim::foliage::kind(k).and_then(|f| f.near.or(f.far)).map(|m| PicKey::Plant(p, m)) },
            _ => plain(words()),
        },
        // A kind with no pictures: its numbers and words.
        _ => plain(words()),
    })
}

/// `--level-sheet KIND [PACK|all] FILE [--page N]` (part 69): one page of a contact sheet of the catalogue's lines of a
/// kind (`lines`, as `--level-catalog` has them), of world (or region) `pack` or all, drawn as the Project panel draws
/// its tiles (asset_pics.rs), 48 a page in the catalogue's order, every line a tile (so the pages and tiles are part
/// 71's), each with the numbers the level file uses and the user's name for it. Writes FILE alone.
pub fn sheet(lines: &[String], kind: &str, pack: Option<u32>, file: &str, page: usize) -> Result<Value, Value> {
    let (kind, form) = sheet_kind(kind);
    let kind = kind.as_str();
    if pack.is_some() && !(BY_WORLD.contains(&kind) || kind == "character") {
        return Err(failure(format!("a sheet of {kind} is of them all, not of one world"), format!("give all (or no PACK); a world's sheet is for {} (and a region's for character)", BY_WORLD.join(", "))));
    }
    let entries: Vec<(&String, SheetEntry)> = lines.iter().filter_map(|l| sheet_entry(l, kind, pack).map(|e| (l, e))).collect();
    if entries.is_empty() {
        let of = pack.map_or(String::new(), |p| format!(" of world {p}"));
        let known: std::collections::BTreeSet<&str> = lines.iter().filter_map(|l| l.split_whitespace().next()).collect();
        let fix = if known.contains(kind) { format!("--level-catalog {kind} lists them; give one of their worlds, or all") } else { format!("a kind --level-catalog lists: {}", known.into_iter().collect::<Vec<_>>().join(", ")) };
        return Err(failure(format!("the catalogue has no {kind}{of}"), fix));
    }
    let pages = entries.len().div_ceil(SHEET_PAGE);
    if page == 0 || page > pages {
        return Err(failure(format!("there is no page {page}: {} {kind} entries make {pages} pages", entries.len()), format!("--page 1 to {pages}")));
    }
    let shown: Vec<(&String, SheetEntry)> = entries[(page - 1) * SHEET_PAGE..(page * SHEET_PAGE).min(entries.len())].to_vec();
    let keys: Vec<Option<crate::asset_pics::PicKey>> = shown.iter().map(|(_, e)| e.key).collect();
    let pictures: Vec<Option<Vec<u8>>> = if keys.iter().any(Option::is_some) { paint(&keys, kind == "effect")? } else { vec![None; keys.len()] };
    // The user's names (part 71).
    let (names, _) = crate::thing_names::load();
    let first = (page - 1) * SHEET_PAGE + 1;
    let tiles: Vec<Tile> = shown
        .iter()
        .zip(pictures.into_iter().chain(std::iter::repeat(None)))
        .enumerate()
        .map(|(k, ((line, e), p))| Tile {
            picture: p.filter(|b| b.len() == (TILE * TILE * 4) as usize).map(|px| Canvas { w: TILE, h: TILE, px }),
            n: k + 1,
            numbers: e.numbers.iter().map(u32::to_string).collect::<Vec<_>>().join(" "),
            named: crate::thing_names::key_of(line).and_then(|key| names.get(&key)).map(|n| n.name.clone()),
            words: e.name.clone(),
        })
        .collect();
    let of = match (kind, pack) {
        ("character", Some(p)) => format!(" of region {p}"),
        (_, Some(p)) => format!(" of world {p}"),
        _ => String::new(),
    };
    let title = format!("{kind}{of}: page {page} of {pages}, entries {first} to {} of {}", first + shown.len() - 1, entries.len());
    let under = match form {
        Some(f) => format!("The yellow numbers are the level file's (and --level-catalog's): {f}"),
        None => format!("{kind} has no pictures here: each tile is its numbers and words, as --level-catalog {kind} lists them"),
    };
    let (c, boxes) = sheet_picture(&title, &under, &tiles, SHEET_COLS, TILE);
    c.save(Path::new(file)).map_err(|e| failure(format!("{file} couldn't be written: {e}"), "write it to a folder you can write to, such as private/shots"))?;
    let listed: Vec<Value> = shown
        .iter()
        .zip(&boxes)
        .zip(&tiles)
        .map(|(((line, e), b), t)| {
            let mut v = json!({"tile": t.n, "numbers": e.numbers, "name": t.named.clone().unwrap_or_else(|| e.name.clone()), "box": b, "picture": t.picture.is_some()});
            if let Some(key) = crate::thing_names::key_of(line) {
                v["key"] = json!(key.to_string());
            }
            v
        })
        .collect();
    Ok(json!({
        "file": file, "width": c.w, "height": c.h, "kind": "sheet",
        "sheet": {"of": kind, "pack": pack, "page": page, "pages": pages, "entries": entries.len(), "level_file": form, "tiles": listed},
    }))
}

/// The tiles' pictures (`side` TILE), four painters at once, each with its own handle on the disc and a run of the
/// page (a world's are together); None for a key of None or nothing drawn.
fn paint(keys: &[Option<crate::asset_pics::PicKey>], effects: bool) -> Result<Vec<Option<Vec<u8>>>, Value> {
    let fail_disc = |e: String| failure(format!("the disc couldn't be read: {e}"), "check private/iso-path.txt names the game's ISO (Set-ISO.cmd)");
    let root = std::env::current_dir().map_err(|e| fail_disc(e.to_string()))?;
    let iso = neopets_data::iso_path(&root, None).map_err(fail_disc)?;
    let mut disc = neopets_data::Disc::open(&iso).map_err(fail_disc)?;
    disc.verify_neopets().map_err(fail_disc)?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc).map_err(fail_disc)?;
    // The effects' table and sprites come with the game's own state.
    let fx = if effects {
        let play = crate::play::Play::load(&mut disc, &index, crate::PLAY_PACK, crate::PLAY_OUTFIT).map_err(fail_disc)?;
        Some((play.effect_table.clone(), play.effect_images.clone()))
    } else {
        None
    };
    let chunk = keys.len().div_ceil(4).max(1);
    Ok(std::thread::scope(|s| {
        let jobs: Vec<_> = keys
            .chunks(chunk)
            .map(|part| {
                let (disc, index, fx) = (disc.reopen(), index.clone(), fx.clone());
                s.spawn(move || match disc {
                    Ok(d) => {
                        let mut painter = crate::asset_pics::Painter::new(d, index, fx);
                        part.iter().map(|k| k.and_then(|k| painter.picture(k, TILE))).collect::<Vec<_>>()
                    }
                    Err(_) => vec![None; part.len()],
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
    }))
}

// ----------------------------------------------------------------------------------------------- pictures in the game

/// A picture the level script asked for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Job {
    /// The top view with the grid, of a box of x and z (x0 z0 x1 z1) or of the level's pieces; with `reach` (part 74)
    /// tinted by where the hero can go.
    Grid { file: String, rect: Option<[f32; 4]>, reach: bool },
    /// Piece ID from four sides.
    Piece { file: String, id: u32 },
}

/// The script commands taken here (`level_editor::editor_script`).
pub const COMMANDS: [&str; 4] = ["gridshot", "pieceshot", "pair", "reachshot"];

/// What a script command came to: a picture being taken (the script waits for it, `busy`), or lines to print.
pub enum Answer {
    Started,
    Said(Vec<String>),
}

/// A script's command read: the job it asks for, or what is wrong with it.
pub(crate) fn job_of(line: &str) -> Result<Job, String> {
    let line = line.trim();
    let cmd = line.split_whitespace().next().unwrap_or("");
    let rest = line[cmd.len()..].trim();
    let w: Vec<&str> = rest.split_whitespace().collect();
    match cmd {
        "gridshot" | "reachshot" => {
            let nums: Option<Vec<f32>> = (w.len() >= 5).then(|| w[w.len() - 4..].iter().map(|v| v.parse::<f32>().ok()).collect()).flatten();
            let (file, rect) = match nums {
                Some(n) => (w[..w.len() - 4].join(" "), Some([n[0].min(n[2]), n[1].min(n[3]), n[0].max(n[2]), n[1].max(n[3])])),
                None => (rest.to_string(), None),
            };
            if file.is_empty() || rect.is_some_and(|r| r[2] - r[0] < 1.0 || r[3] - r[1] < 1.0) {
                return Err(format!("{cmd} FILE.png [X0 Z0 X1 Z1] (a box at least 1 across)"));
            }
            Ok(Job::Grid { file, rect, reach: cmd == "reachshot" })
        }
        "pieceshot" => match (w.first().and_then(|v| v.parse::<u32>().ok()), rest.split_once(char::is_whitespace).map(|(_, f)| f.trim())) {
            (Some(id), Some(file)) if !file.is_empty() => Ok(Job::Piece { file: file.to_string(), id }),
            _ => Err("pieceshot ID FILE.png".into()),
        },
        _ => Err(format!("{cmd}: not a picture command")),
    }
}

/// Frames the view is held before each picture (the world drawn for it), and the most frames a picture is waited for
/// (and the editor before it starts).
const HOLD: u32 = 20;
const LONGEST: u32 = 600;

#[derive(Resource, Default)]
pub struct AiShot {
    job: Option<Job>,
    waited: u32,
    run: Option<Run>,
    /// What came of it, for the script to print: a line for people and the JSON line (`aipic {...}`).
    said: Vec<String>,
    /// A `pair` waiting for its pictures (a `shot` is written a moment after it is taken): before, after, out, and
    /// the frames waited.
    pair: Option<([String; 3], u32)>,
}

/// What a piece's four views say: the title, each side's words and where its camera is.
struct PiecePlan {
    id: u32,
    title: String,
    name: String,
    sides: Vec<(String, String, [f32; 3], [f32; 3])>,
}

/// What the top view says: its world's title, the box asked for, the height of the grid, the field of view, and its
/// marks.
struct GridPlan {
    title: String,
    rect: [f32; 4],
    y: f32,
    fov: f32,
    marks: Vec<Mark>,
    /// Part 74: tinted by where the hero can go.
    reach: bool,
}

struct Run {
    file: String,
    pack: u32,
    eyes: Vec<Transform>,
    view: usize,
    frames: u32,
    asked: bool,
    got: Arc<Mutex<Option<Option<Canvas>>>>,
    images: Vec<Canvas>,
    grid: Option<GridPlan>,
    piece: Option<PiecePlan>,
    hud_was: bool,
    panel_was: bool,
    handles_were: bool,
    heroes_were: Vec<(Entity, Visibility)>,
    panels_were: HashMap<Entity, Visibility>,
}

impl AiShot {
    pub fn busy(&self) -> bool {
        self.job.is_some() || self.run.is_some() || self.pair.is_some()
    }

    /// Whether the world's depth haze is left off: while the views are held and taken (haze.rs).
    pub fn clear_air(&self) -> bool {
        self.run.is_some()
    }

    /// What came of the last picture (taken once read).
    pub fn said(&mut self) -> Vec<String> {
        std::mem::take(&mut self.said)
    }

    /// A script's picture command (`COMMANDS`).
    pub fn script(&mut self, line: &str) -> Answer {
        if line.split_whitespace().next() == Some("pair") {
            let f: Vec<&str> = line.split_whitespace().skip(1).collect();
            if f.len() != 3 {
                return Answer::Said(vec!["script: pair BEFORE.png AFTER.png OUT.png (no spaces in the names)".into()]);
            }
            self.pair = Some(([f[0].to_string(), f[1].to_string(), f[2].to_string()], 0));
            return Answer::Started;
        }
        if self.busy() {
            return Answer::Said(vec!["script: a picture is being taken".into()]);
        }
        match job_of(line) {
            Ok(job) => {
                self.job = Some(job);
                self.waited = 0;
                Answer::Started
            }
            Err(e) => Answer::Said(vec![format!("script: {e}")]),
        }
    }

    /// A waiting `pair` made once its pictures are there (or given up on after about five seconds).
    fn pair_now(&mut self) {
        let Some(([b, a, out], waited)) = self.pair.take() else { return };
        if !(Path::new(&b).exists() && Path::new(&a).exists()) && waited < 300 {
            self.pair = Some(([b, a, out], waited + 1));
            return;
        }
        self.said = match pair_files(&b, &a, &out, None) {
            Ok(v) => vec![format!("script: picture {out}"), format!("script: {out} is {} x {}: {b} and {a} side by side", v["width"], v["height"]), format!("aipic {v}")],
            Err(e) => vec![format!("script: pair: {}", e["error"].as_str().unwrap_or("")), format!("aipic {e}")],
        };
    }

    fn fail(&mut self, error: String, fix: &str) {
        self.said = vec![format!("script: {error}"), format!("aipic {}", failure(error, fix))];
    }
}

/// The marks of the level the editor has open: its pieces (not those hidden in the editor) and its start, the box
/// round them, and the height the grid lies at (the start's, else the hero's).
fn marks(ed: &crate::level_editor::Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow) -> (Vec<Mark>, [f32; 4], f32) {
    use neopets_sim::level_edit::Piece;
    let edits = ed.level();
    let mut out = Vec::new();
    let mut spots: Vec<([f32; 3], f32)> = Vec::new();
    for (&id, p) in &edits.pieces {
        if ed.unseen(id) {
            continue;
        }
        let place = p.place();
        let area = matches!(p, Piece::Solid(_) | Piece::Hill(_) | Piece::Water(_) | Piece::Cut(_) | Piece::Event(_) | Piece::Door(_) | Piece::Paint(_) | Piece::Spawner(_));
        if let Piece::Event(e) = p {
            if !e.trigger.has_area() {
                continue;
            }
        }
        let foot = area.then(|| {
            let (hx, hz) = (place.size[0] * 0.5, place.size[2] * 0.5);
            [[-hx, -hz], [hx, -hz], [hx, hz], [-hx, hz]].map(|q| {
                let w = place.point([q[0], 0.0, q[1]]);
                [w[0], w[2]]
            })
        });
        let line: Vec<[f32; 2]> = match p {
            Piece::Path(x) => x.world_points().into_iter().map(|q| [q[0], q[2]]).collect(),
            _ => Vec::new(),
        };
        let reach = if area { place.size[0].max(place.size[2]) * 0.5 } else { 1.0 };
        spots.push((place.at, reach));
        for q in &line {
            spots.push(([q[0], place.at[1], q[1]], 1.0));
        }
        let (name, named, colour) = crate::level_editor::ui::piece_label(ed, play, win, id);
        // The default names carry the id, which the label writes first.
        let text = if named { name } else { name.replacen(&format!(" {id}"), "", 1) };
        out.push(Mark { id: Some(id), text, at: place.at, colour, foot, line, facing: None });
    }
    let start = edits.start;
    if let Some(s) = start {
        spots.push((s.at, 2.0));
        out.push(Mark { id: None, text: "start".into(), at: s.at, colour: WHITE, foot: None, line: Vec::new(), facing: Some(s.turn[0]) });
    }
    let hero = play.player.loco.position();
    if spots.is_empty() {
        spots.push((hero, 20.0));
    }
    let lo = spots.iter().fold([f32::MAX; 2], |a, (p, r)| [a[0].min(p[0] - r), a[1].min(p[2] - r)]);
    let hi = spots.iter().fold([f32::MIN; 2], |a, (p, r)| [a[0].max(p[0] + r), a[1].max(p[2] + r)]);
    // A tenth more each way (and at least 20 across), so the edges' labels fit.
    let (cx, cz) = ((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5);
    let (hx, hz) = (((hi[0] - lo[0]) * 0.55).max(10.0) + 2.0, ((hi[1] - lo[1]) * 0.55).max(10.0) + 2.0);
    (out, [cx - hx, cz - hz, cx + hx, cz + hz], start.map_or(hero[1], |s| s.at[1]))
}

/// The way a view looks from, in the level's words: "+z (south)" along an axis, else its x and z.
fn from_words(d: Vec3) -> String {
    for (v, s) in [(Vec3::X, "+x (east)"), (Vec3::NEG_X, "-x (west)"), (Vec3::Z, "+z (south)"), (Vec3::NEG_Z, "-z (north)")] {
        if d.dot(v) > 0.9995 {
            return s.to_string();
        }
    }
    format!("x {:.2} z {:.2}", d.x, d.z)
}

/// The pictures for AIs taken in the game (`gridshot`, `pieceshot`): once the editor is open, the editor's panels,
/// the HUD, the hero, the handles, the screen effect's bars and fade and the depth haze (haze.rs) left out, the camera put at each view in turn and held there, the window's
/// picture taken; then they are drawn into one and saved, and everything put back.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn ai_shot(
    mut commands: Commands,
    mut shot: ResMut<AiShot>,
    ed: Res<crate::level_editor::Editor>,
    state: Option<Res<crate::PlayState>>,
    win: Res<crate::level_add::AddWindow>,
    mut dev: ResMut<crate::dev_menu::DevMenu>,
    mut panel: ResMut<crate::level_editor::test_panel::TestPanel>,
    mut store: ResMut<bevy::gizmos::config::GizmoConfigStore>,
    mut cameras: Query<(&mut Transform, &Camera, &Projection), With<crate::orbit::Orbit>>,
    mut heroes: Query<(Entity, &mut Visibility), With<crate::HeroRoot>>,
    mut panels: Query<
        (Entity, &mut Visibility),
        (Or<(With<crate::level_editor::EditorPanel>, With<crate::level_editor::ui::PlayHint>, With<crate::LetterBar>, With<crate::FadeOverlay>)>, Without<crate::HeroRoot>),
    >,
) {
    use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
    let shot = &mut *shot;
    shot.pair_now();
    if shot.run.is_none() {
        let Some(job) = shot.job.clone() else { return };
        let ready = ed.open && state.is_some() && cameras.iter().any(|(_, c, _)| c.is_active);
        if !ready {
            shot.waited += 1;
            if shot.waited > LONGEST {
                shot.job = None;
                shot.fail("the picture wasn't taken: the editor didn't open".into(), "open a world first (world open N, or world warp N then editor)");
            }
            return;
        }
        shot.job = None;
        let play = &state.as_ref().expect("ready").play;
        let Some((_, camera, projection)) = cameras.iter().find(|(_, c, _)| c.is_active) else { return };
        let fov = match projection {
            Projection::Perspective(p) => p.fov,
            _ => std::f32::consts::FRAC_PI_4,
        };
        let size = camera.logical_viewport_size().unwrap_or(Vec2::new(1920.0, 1080.0));
        let pack = play.edit_pack();
        let name = ed.level().level.as_ref().map_or(String::new(), |l| format!(" \"{}\"", l.name));
        let (file, eyes, grid, piece) = match job {
            Job::Grid { file, rect, reach } => {
                let (marks, auto, y) = marks(&ed, play, &win);
                let rect = rect.unwrap_or(auto);
                let (eye, _) = top_plan(rect, y, fov, [size.x, size.y]);
                let t = Transform::from_translation(Vec3::from(eye)).looking_to(Vec3::NEG_Y, Vec3::NEG_Z);
                let title = if reach {
                    format!("World {pack}{name}: where the hero can go. Green: he gets there; red: ground he can't get to; orange: no way back out; red rings: pieces he can't get to")
                } else {
                    format!("World {pack}{name} from straight above, the grid's numbers in the level file's units")
                };
                (file, vec![t], Some(GridPlan { title, rect, y, fov, marks, reach }), None)
            }
            Job::Piece { file, id } => {
                use neopets_sim::level_edit::Piece;
                let Some(p) = ed.level().pieces.get(&id) else {
                    shot.fail(format!("there is no piece {id} in world {pack}"), "use an id the level file has (a grid picture writes them)");
                    return;
                };
                if matches!(p, Piece::Event(e) if !e.trigger.has_area()) {
                    shot.fail(format!("piece {id} is an event with no area: it has no place to see"), "take a close-up of a piece that stands somewhere");
                    return;
                }
                let Some((mid, reach)) = ed.piece_reach(play, id) else {
                    shot.fail(format!("piece {id} has no place to see"), "take a close-up of a piece that stands somewhere");
                    return;
                };
                let place = p.place();
                let reach = reach.max(0.75);
                let d = reach / (fov * 0.5).sin().max(0.1) * 1.1;
                let yaw = place.turn[0].to_radians();
                let front = Vec3::new(yaw.sin(), 0.0, yaw.cos());
                let right = front.cross(Vec3::Y);
                let up = 25f32.to_radians();
                let (pname, ..) = crate::level_editor::ui::piece_label(&ed, play, &win, id);
                let [x, y, z] = place.at;
                let title = format!(
                    "World {pack}, piece {id}: {pname} at {} {} {}, turn {}; each view from 25 degrees above, {} units from its middle",
                    num(x),
                    num(y),
                    num(z),
                    num(place.turn[0]),
                    num(d)
                );
                let sides: Vec<(String, String, [f32; 3], [f32; 3])> = [("front", front), ("right", right), ("back", -front), ("left", -right)]
                    .into_iter()
                    .map(|(s, dir)| (s.to_string(), format!("seen from its {s}, from {}", from_words(dir)), (mid + (dir * up.cos() + Vec3::Y * up.sin()) * d).into(), mid.into()))
                    .collect();
                let eyes = sides.iter().map(|(.., eye, at)| Transform::from_translation(Vec3::from(*eye)).looking_at(Vec3::from(*at), Vec3::Y)).collect();
                (file, eyes, None, Some(PiecePlan { id, title, name: pname, sides }))
            }
        };
        let handles_were = store.config_mut::<crate::level_editor::EditorHandles>().0.enabled;
        shot.run = Some(Run {
            file,
            pack,
            eyes,
            view: 0,
            frames: 0,
            asked: false,
            got: Arc::default(),
            images: Vec::new(),
            grid,
            piece,
            hud_was: dev.debug.hide_hud,
            panel_was: panel.hidden,
            handles_were,
            heroes_were: heroes.iter().map(|(e, v)| (e, *v)).collect(),
            panels_were: panels.iter().map(|(e, v)| (e, *v)).collect(),
        });
    }
    let Some(run) = shot.run.as_mut() else { return };
    // Everything but the scene hidden, every frame (the editor's own systems show its parts again).
    dev.debug.hide_hud = true;
    dev.toast = None;
    panel.hidden = true;
    store.config_mut::<crate::level_editor::EditorHandles>().0.enabled = false;
    for (_, mut v) in &mut heroes {
        *v = Visibility::Hidden;
    }
    for (_, mut v) in &mut panels {
        *v = Visibility::Hidden;
    }
    if let Some((mut t, ..)) = cameras.iter_mut().find(|(_, c, _)| c.is_active) {
        *t = run.eyes[run.view.min(run.eyes.len() - 1)];
    }
    run.frames += 1;
    let got = run.got.lock().ok().and_then(|mut g| g.take());
    let failed = match got {
        Some(Some(image)) => {
            run.images.push(image);
            run.view += 1;
            run.frames = 0;
            run.asked = false;
            if run.view < run.eyes.len() {
                return;
            }
            None
        }
        Some(None) => Some("the window's picture couldn't be read"),
        None if run.frames > LONGEST => Some("the window gave no picture"),
        None => {
            if run.frames >= HOLD && !run.asked {
                run.asked = true;
                let got = run.got.clone();
                commands.spawn(Screenshot::primary_window()).observe(move |e: On<ScreenshotCaptured>| {
                    if let Ok(mut g) = got.lock() {
                        *g = Some(Canvas::of_image(&e.image));
                    }
                });
            }
            return;
        }
    };
    // Done (or given up): everything put back, then the picture drawn.
    let Some(run) = shot.run.take() else { return };
    dev.debug.hide_hud = run.hud_was;
    panel.hidden = run.panel_was;
    store.config_mut::<crate::level_editor::EditorHandles>().0.enabled = run.handles_were;
    for (e, mut v) in &mut heroes {
        if let Some((_, was)) = run.heroes_were.iter().find(|(k, _)| *k == e) {
            *v = *was;
        }
    }
    for (e, mut v) in &mut panels {
        *v = run.panels_were.get(&e).copied().unwrap_or(Visibility::Inherited);
    }
    if let Some(why) = failed {
        shot.fail(format!("the picture wasn't taken: {why}"), "try again; with --show, check the window is on the screen");
        return;
    }
    let file = run.file.clone();
    let out = Path::new(&file);
    if let Some(g) = &run.grid {
        let mut scene = run.images[0].clone();
        let (_, m) = top_plan(g.rect, g.y, g.fov, [scene.w as f32, scene.h as f32]);
        // Part 74: the ground tinted by where the hero can go (the map of the world as the game has it now).
        let reach = match (g.reach, state.as_ref()) {
            (true, Some(st)) => {
                let map = crate::play::reach::of_play(&st.play, ed.level());
                reach_tint(&mut scene, m, |x, z| map.shade(&st.play.world, x, z));
                Some(map)
            }
            _ => None,
        };
        let mut pic = grid_picture(&scene, m, &g.title, &g.marks);
        let mut rings = Vec::new();
        if let Some(map) = &reach {
            for l in &map.lost {
                let p = pic.mapping.to_px(l.need.at[0], l.need.at[2]);
                let s = pic.scene;
                let inside = p[0] >= s[0] as f32 && p[1] >= s[1] as f32 && p[0] < (s[0] + s[2]) as f32 && p[1] < (s[1] + s[3]) as f32;
                if inside {
                    ring(&mut pic.canvas, p, 12.0, RED);
                }
                rings.push(json!({"id": l.need.id, "at": r3(l.need.at), "px": inside.then(|| [r(p[0], 1), r(p[1], 1)])}));
            }
        }
        if let Err(e) = pic.canvas.save(out) {
            shot.fail(format!("{file} couldn't be written: {e}"), "write it to a folder you can write to, such as private/shots");
            return;
        }
        let pieces: Vec<Value> = g
            .marks
            .iter()
            .zip(&pic.placed)
            .filter(|(m, _)| m.id.is_some())
            .map(|(m, p)| json!({"id": m.id, "name": m.text, "at": r3(m.at), "px": p.map(|p| [r(p[0], 1), r(p[1], 1)])}))
            .collect();
        let start = g.marks.iter().zip(&pic.placed).find(|(m, _)| m.id.is_none()).map(|(m, p)| json!({"at": r3(m.at), "turn": r(m.facing.unwrap_or(0.0), 1), "px": p.map(|p| [r(p[0], 1), r(p[1], 1)])}));
        let s = pic.shows;
        let mut v = json!({
            "file": file, "width": pic.canvas.w, "height": pic.canvas.h, "kind": if reach.is_some() { "reach" } else { "grid" }, "world": run.pack,
            "grid": {
                "step": pic.step,
                "origin_px": [r(pic.mapping.origin[0], 2), r(pic.mapping.origin[1], 2)],
                "units_per_pixel": r(pic.mapping.upp, 7),
                "at_y": r(pic.mapping.y, 2),
                "x": "right", "z": "down", "north": "up (-z)",
                "shows": [r(s[0], 2), r(s[1], 2), r(s[2], 2), r(s[3], 2)],
                "scene_box": pic.scene,
            },
            "start": start,
            "pieces": pieces,
        });
        if let Some(map) = &reach {
            v["reach"] = map.answers().into_iter().next().unwrap_or(Value::Null);
            v["unreached"] = json!(rings);
            v["colours"] = json!({"reached": "green", "unreached": "red", "trapped": "orange", "pieces out of reach": "red rings"});
        } else if g.reach {
            v["reach"] = json!({"error": "no game to work it out in", "fix": "open a world first"});
        }
        let off = pic.placed.iter().filter(|p| p.is_none()).count();
        let off = if off > 0 { format!(" ({off} outside it)") } else { String::new() };
        shot.said = vec![
            format!("script: picture {file}"),
            format!(
                "script: {file} is {} x {}: world {} from above with a grid every {} units, x {} to {}, z {} to {}, {} pieces marked{off}",
                pic.canvas.w,
                pic.canvas.h,
                run.pack,
                pic.step,
                num(s[0]),
                num(s[2]),
                num(s[1]),
                num(s[3]),
                pieces.len()
            ),
            format!("aipic {v}"),
        ];
    } else if let Some(p) = &run.piece {
        let labels: Vec<(String, String)> = p.sides.iter().map(|(s, more, ..)| (s.clone(), more.clone())).collect();
        let (c, boxes) = views_picture(&run.images, &labels, &p.title);
        if let Err(e) = c.save(out) {
            shot.fail(format!("{file} couldn't be written: {e}"), "write it to a folder you can write to, such as private/shots");
            return;
        }
        let views: Vec<Value> = p.sides.iter().zip(&boxes).map(|((s, more, eye, at), b)| json!({"side": s, "seen": more, "eye": r3(*eye), "looking_at": r3(*at), "box": b})).collect();
        let v = json!({"file": file, "width": c.w, "height": c.h, "kind": "piece", "world": run.pack, "piece": p.id, "name": p.name, "views": views});
        shot.said = vec![format!("script: picture {file}"), format!("script: {file} is {} x {}: piece {} from its front, right, back and left", c.w, c.h, p.id), format!("aipic {v}")];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_step_follows_the_size_shown() {
        assert_eq!(grid_step(20.0), 10.0);
        assert_eq!(grid_step(140.0), 10.0);
        assert_eq!(grid_step(141.0), 25.0);
        assert_eq!(grid_step(350.0), 25.0);
        assert_eq!(grid_step(500.0), 50.0);
        assert_eq!(grid_step(1200.0), 100.0);
        // Past 1400 the lines come closer, but the step stays the largest.
        assert_eq!(grid_step(5000.0), 100.0);
    }

    #[test]
    fn the_mapping_turns_pixels_into_places_and_back() {
        // A 1920 by 1080 picture of a box 100 across and 40 deep, middle at (10, -5), from a camera of 50 degrees.
        let (eye, m) = top_plan([-40.0, -25.0, 60.0, 15.0], 2.0, 50f32.to_radians(), [1920.0, 1080.0]);
        assert!((eye[0] - 10.0).abs() < 1e-4 && (eye[2] + 5.0).abs() < 1e-4 && eye[1] > 2.0, "{eye:?}");
        // The middle in the middle; +x to the right and +z down; the box's corners inside the picture.
        let c = m.to_px(10.0, -5.0);
        assert!((c[0] - 960.0).abs() < 1e-3 && (c[1] - 540.0).abs() < 1e-3, "{c:?}");
        let (a, b) = (m.to_px(-40.0, -25.0), m.to_px(60.0, 15.0));
        assert!(a[0] >= 0.0 && a[1] >= 0.0 && b[0] <= 1920.0 && b[1] <= 1080.0 && b[0] > a[0] && b[1] > a[1], "{a:?} {b:?}");
        // The wider side nearly fills the picture (4 percent kept round it).
        assert!((b[0] - a[0]) > 1920.0 * 0.95, "{a:?} {b:?}");
        // Back again, and the units per pixel as the camera sees the ground: half the picture is height x tan.
        let w = m.to_world(c[0] + 100.0, c[1] - 50.0);
        assert!((w[0] - (10.0 + 100.0 * m.upp)).abs() < 1e-3 && (w[1] - (-5.0 - 50.0 * m.upp)).abs() < 1e-3, "{w:?}");
        assert!(((eye[1] - 2.0) * 25f32.to_radians().tan() - 540.0 * m.upp).abs() < 1e-3);
        // Put into a bigger picture at (76, 60) and halved: the same place, moved and scaled.
        let p = m.placed(76.0, 60.0, 0.5);
        let q = p.to_px(60.0, 15.0);
        assert!((q[0] - (76.0 + b[0] * 0.5)).abs() < 1e-3 && (q[1] - (60.0 + b[1] * 0.5)).abs() < 1e-3);
    }

    #[test]
    fn the_font_draws_words() {
        assert!(font().is_some());
        // Fira Mono: every letter 0.6 em wide.
        assert!((text_width("x=25", LABEL) - 36.0).abs() < 0.01);
        let mut c = Canvas::new(40, 24, [0, 0, 0]);
        c.text(2.0, 2.0, "H", TITLE, [255, 255, 255]);
        let lit = c.px.chunks(4).filter(|p| p[0] > 200).count();
        assert!(lit > 20, "{lit}");
        assert_eq!(fit("a long name for a piece", LABEL, 90.0), "a long...");
        // 8 pixels a letter at SMALL: 16 letters a line of 130.
        assert_eq!(wrap2("Signed Letter of Consent", SMALL, 130.0), ("Signed Letter of".to_string(), "Consent".to_string()));
        assert_eq!(wrap2("Short", SMALL, 130.0), ("Short".to_string(), String::new()));
        assert_eq!(wrap2("Supercalifragilisticexpialidocious", SMALL, 80.0).0, "Supercalif");
    }

    #[test]
    fn the_grid_picture_draws_its_lines_and_labels_apart() {
        // A plain grey scene 400 by 300 showing x -50 to 50 (a quarter of a unit a pixel), z -37.5 to 37.5.
        let scene = Canvas::new(400, 300, [90, 90, 90]);
        let m = Mapping { origin: [200.0, 150.0], upp: 0.25, y: 0.0 };
        let marks: Vec<Mark> = (0..6)
            .map(|k| Mark { id: Some(k + 1), text: "Box".into(), at: [k as f32 * 0.5, 0.0, 0.0], colour: [200, 120, 60], foot: None, line: Vec::new(), facing: None })
            .collect();
        let g = grid_picture(&scene, m, "a test", &marks);
        assert_eq!((g.canvas.w, g.canvas.h), (400 + LEFT + RIGHT, 300 + TOP + BOTTOM));
        assert_eq!(g.step, 10.0);
        // The line at x = 10 is lighter than the scene beside it; its tick in the margin is white.
        let x = g.mapping.to_px(10.0, 0.0)[0].floor() as u32;
        let y = TOP + 40;
        assert!(g.canvas.get(x, y)[0] > g.canvas.get(x + 4, y)[0] + 40, "{:?} {:?}", g.canvas.get(x, y), g.canvas.get(x + 4, y));
        assert_eq!(&g.canvas.get(x, TOP - 3)[..3], &[255, 255, 255]);
        // Six marks within three units: every one is placed, and the labels' marks are where the mapping says.
        assert!(g.placed.iter().all(Option::is_some));
        let p = g.placed[2].unwrap();
        assert!((p[0] - g.mapping.to_px(1.0, 0.0)[0]).abs() < 1e-3);
    }

    #[test]
    fn a_pair_is_two_pictures_the_same_height() {
        let a = Canvas::new(200, 100, [255, 0, 0]);
        let b = Canvas::new(100, 100, [0, 0, 255]);
        let (c, boxes, s) = pair_picture(&a, &b);
        assert_eq!(boxes[0][3], boxes[1][3]);
        assert_eq!(s, [1.0, 1.0]);
        assert_eq!(c.get(boxes[0][0] + 5, boxes[0][1] + 50)[..3], [255, 0, 0]);
        assert_eq!(c.get(boxes[1][0] + 5, boxes[1][1] + 50)[..3], [0, 0, 255]);
        // A big one is made smaller, and the other matched to it.
        let (_, boxes, s) = pair_picture(&Canvas::new(2560, 1440, [0; 3]), &Canvas::new(1920, 1080, [0; 3]));
        assert_eq!((boxes[0][2], boxes[0][3]), (1280, 720));
        assert_eq!(boxes[1][3], 720);
        assert!((s[1] - 720.0 / 1080.0).abs() < 1e-4);
    }

    #[test]
    fn sheet_entries_come_from_catalogue_lines() {
        use crate::asset_pics::PicKey;
        let e = |l: &str, k: &str, p: Option<u32>| sheet_entry(l, k, p);
        let m = e("model 909 4 about 8.0 x 5.0 x 1.0 solid (Farm)", "model", Some(909)).expect("a model");
        assert_eq!((m.numbers.clone(), m.name.as_str(), m.key), (vec![909, 4], "about 8.0 x 5.0 x 1.0 solid", Some(PicKey::Model(909, 4))));
        assert!(e("model 909 4 (Farm)", "model", Some(910)).is_none());
        assert_eq!(e("model 909 4 (Farm)", "model", None).map(|m| m.name), Some(String::new()));
        let k = e("kit 909 wall scenery 0 12 3 about 8.0 x 5.0 x 0.5, 4 there (Farm)", "kit", None).expect("a kit piece");
        assert_eq!((k.numbers, k.key), (vec![909, 0, 12, 3], Some(PicKey::Scenery(909, 0, 12, 3))));
        assert_eq!(e("kit 909 floor model 5 about 8.0 x 0.3 x 8.0, 1 there (Farm)", "kit", None).map(|k| k.key), Some(Some(PicKey::Model(909, 5))));
        let c = e("character 914 0 Lucy (npc)", "character", Some(914)).expect("a character");
        assert_eq!((c.numbers, c.name.as_str()), (vec![914, 0], "Lucy (npc)"));
        let i = e("item 33 Letter (shown in every world; world 880's model)", "item", None).expect("an item");
        assert_eq!((i.numbers, i.name.as_str(), i.key), (vec![33], "Letter", Some(PicKey::Item(33, 880))));
        assert_eq!(e("item 135 Coin (shown in every world)", "item", None).map(|i| i.key), Some(Some(PicKey::Item(135, crate::play::quests::USER_WORLDS))));
        // Lines with nothing to draw still have their tiles.
        let none = e("item 40 Thing (no model)", "item", None).expect("an item with no model");
        assert_eq!((none.numbers, none.name.as_str(), none.key), (vec![40], "Thing", None));
        let f = e("effect 12 3 emitters, sprites and a light; placed in 1 world: Farm", "effect", None).expect("an effect");
        assert_eq!((f.numbers, f.key, f.name.as_str()), (vec![12], Some(PicKey::Effect(12)), "placed in 1 world: Farm"));
        assert_eq!(e("effect 13 1 emitter, a light; placed in no world", "effect", None).map(|f| f.key), Some(None));
        assert_eq!(e("texture 909 4 64x64, about 900 square units of ground (Farm)", "texture", Some(909)).map(|t| t.key), Some(Some(PicKey::Ground(909, 4))));
        // A kind with no pictures: its numbers and words; a world's sheet of it.
        let ch = e("chest 909 3 (Farm)", "chest", Some(909)).expect("a chest");
        assert_eq!((ch.numbers, ch.name.as_str(), ch.key), (vec![909, 3], "(Farm)", None));
        assert!(e("chest 909 3 (Farm)", "chest", Some(910)).is_none());
        assert_eq!(sheet_kind("Characters").0, "character");
        assert_eq!(sheet_kind("scenery").0, "kit");
        assert_eq!(sheet_kind("music"), ("music".to_string(), None));
        assert!(sheet_kind("models").1.is_some());
    }

    #[test]
    fn sheet_tiles_are_numbered_as_part_71_numbers_them() {
        // Part 71's --unnamed: a thing's sheet, page and tile count every catalogue line of its kind (of its world,
        // for the kinds by world), in the catalogue's order, 48 a page.
        let mut lines: Vec<String> = Vec::new();
        for k in 0..60 {
            lines.push(format!("model {} {} about 1.0 x 1.0 x 1.0 (Place)", 900 + k % 2, k));
            lines.push(format!("effect {k} 1 emitter, {}; placed in no world", if k % 3 == 0 { "a light" } else { "sprites" }));
        }
        let unnamed = crate::thing_names::unnamed_in(&lines, &neopets_sim::names::Names::default(), None, &[]);
        assert!(unnamed.len() > 100);
        for u in &unnamed {
            let (sheet, page, tile) = (u["sheet"].as_str().unwrap(), u["page"].as_u64().unwrap() as usize, u["tile"].as_u64().unwrap() as usize);
            let mut w = sheet.split(' ');
            let (kind, of) = (w.next().unwrap(), w.next().unwrap());
            let pack = of.parse::<u32>().ok();
            let on_sheet: Vec<&String> = lines.iter().filter(|l| sheet_entry(l, kind, pack).is_some()).collect();
            assert_eq!(on_sheet[(page - 1) * SHEET_PAGE + tile - 1], u["text"].as_str().unwrap(), "{u}");
        }
    }

    #[test]
    fn a_sheet_numbers_its_tiles() {
        let pic = Canvas::new(TILE, TILE, [0, 200, 0]);
        let tile = |picture, n, numbers: &str| Tile { picture, n, numbers: numbers.into(), named: None, words: "a well".into() };
        let tiles = vec![tile(Some(pic), 1, "909 4"), tile(None, 2, "909 5")];
        let (c, boxes) = sheet_picture("models", "the numbers", &tiles, SHEET_COLS, TILE);
        assert_eq!(boxes.len(), 2);
        assert_eq!(c.get(boxes[0][0] + 60, boxes[0][1] + 60)[..3], [0, 200, 0]);
        assert_ne!(c.get(boxes[1][0] + 60, boxes[1][1] + 60)[..3], [0, 200, 0]);
        // Something is written under each picture, and its number in its corner.
        let lit = |b: [u32; 4], y0: u32, y1: u32| (b[0]..b[0] + 60).flat_map(|x| (b[1] + y0..b[1] + y1).map(move |y| (x, y))).filter(|&(x, y)| c.get(x, y)[0] > 200).count();
        assert!(lit(boxes[0], TILE + 4, TILE + 18) > 10 && lit(boxes[1], TILE + 4, TILE + 18) > 10);
        assert!(lit(boxes[1], 2, 14) > 5);
    }

    #[test]
    fn script_commands_read_their_files_and_boxes() {
        assert_eq!(job_of("gridshot private/shots/a.png"), Ok(Job::Grid { file: "private/shots/a.png".into(), rect: None, reach: false }));
        assert_eq!(job_of("gridshot my shots/a.png 10 -5 -10 5"), Ok(Job::Grid { file: "my shots/a.png".into(), rect: Some([-10.0, -5.0, 10.0, 5.0]), reach: false }));
        assert_eq!(job_of("reachshot r.png 0 0 20 30"), Ok(Job::Grid { file: "r.png".into(), rect: Some([0.0, 0.0, 20.0, 30.0]), reach: true }));
        assert!(job_of("gridshot").is_err());
        assert!(job_of("gridshot a.png 1 1 1 1").is_err());
        assert_eq!(job_of("pieceshot 12 private/shots/p.png"), Ok(Job::Piece { file: "private/shots/p.png".into(), id: 12 }));
        assert!(job_of("pieceshot private/shots/p.png").is_err());
    }
}
