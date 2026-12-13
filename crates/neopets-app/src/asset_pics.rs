//! Small pictures of the level editor's Project tiles (user's report 372; docs/LEVEL-EDITOR.md, part 3; a tool of this
//! build and not part of the game): each disc model, character and item drawn from a little above and to its front
//! right, framed on what it draws, from the disc, a few at a time as their tiles come into view. Nothing is written to
//! a file: the pictures are kept in memory (the oldest let go past `KEEP`) and made again the next run.
//!
//! They are drawn on the CPU (`render`), on two worker threads with their own disc handles, not by a second Bevy
//! camera: the game's systems take "the" 3D camera as the first one they find and set every camera's target, effects
//! and anti-aliasing (graphics.rs, display.rs and others), so an extra camera would be moved or reset by them; and the
//! disc reading a picture needs (a whole world or region) would stall the frame on the main thread anyway.
//!
//! A part is drawn as the GS draws it, in its gamma space: its texture times its vertex colour (128 leaves it as it
//! is; an untextured part shows its colour on the 0 to 255 scale), cut where its alpha is under half, blended if it
//! scrolls, added if its blend adds. A character stands as its first action starts, lit by the scene's default lights
//! and in its own colours.
//!
//! The same workers make the hover preview's bigger pictures (docs/EDITOR-ROADMAP.md part 44: a thing turning once
//! round, `BIG` pixels square) and the drawings of the ghosts dragged into the scene (`Drawing`: the parts' points and
//! colours as a picture draws them, which `level_add` makes see-through meshes of).

use bevy::prelude::*;
use neopets_data::archive::ArchiveIndex;
use neopets_data::model::ModelData;
use neopets_data::Disc;
use neopets_sim::level_edit::Thing;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

/// A picture's side in pixels, as the tile shows it.
pub(crate) const PIC: u32 = 56;
/// Samples per pixel along each side (the edges smoothed).
const SS: u32 = 3;
/// The pictures kept; past this the oldest not on screen are let go.
const KEEP: usize = 600;
/// The pictures being made at once (the ones the tiles show come first; scrolled past, they aren't wanted).
const AT_ONCE: usize = 4;
/// The worker threads (each with its own disc handle).
const WORKERS: usize = 2;
/// The hover preview's picture side in pixels (part 44), the frames of its turn, and how many turns and ghosts are
/// kept (the oldest let go).
pub(crate) const BIG: u32 = 176;
pub(crate) const TURN_FRAMES: usize = 20;
const BIG_KEEP: usize = 8;

/// What a picture is of: a world's placed object, a region's character record, or an item as the world (the pack
/// after its id) would show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum PicKey {
    Model(u32, u32),
    Character(u32, u32),
    Item(u32, u32),
    /// A world's foliage model (part 36): the world and the model's registry id (283 to 320: resource 9's).
    Plant(u32, u16),
    /// One of the game's effects (part 38), by its definition id.
    Effect(i32),
    /// A world's ground texture (part 40): the world and its material group.
    Ground(u32, u32),
    /// A piece of a world's scenery (part 56's kit pieces): the world, and the piece's tree, leaf and number.
    Scenery(u32, u32, u32, u32),
}

/// The effect table and its sprite images, as the game has them (the effects' pictures are made from them).
pub(crate) type FxSource = (Arc<neopets_sim::effect::EffectTable>, Arc<Vec<neopets_data::effect::GroupImage>>);

impl PicKey {
    /// A Project entry's picture, in the world `here` (an item's model can come with the world).
    pub(crate) fn of(t: &Thing, here: u32) -> Option<PicKey> {
        match *t {
            Thing::Model { pack, object } => Some(PicKey::Model(pack, object)),
            Thing::Character { region, ordinal } => Some(PicKey::Character(region, ordinal)),
            Thing::Item { id } => Some(PicKey::Item(id, here)),
            Thing::Scenery { pack, tree, leaf, piece } => Some(PicKey::Scenery(pack, tree, leaf, piece)),
            Thing::SceneryNear { .. } => None,
        }
    }
}

/// What a worker is asked for: a tile's picture, the hover preview's turn (part 44) or a ghost's drawing.
#[derive(Clone, Copy, Debug)]
enum Job {
    Pic(PicKey),
    Turn(PicKey),
    Ghost(PicKey),
}

/// What a worker made: a picture (None: nothing to draw), a turn's frames (none: nothing to draw), a drawing.
enum Done {
    Pic(PicKey, Option<Vec<u8>>),
    Turn(PicKey, Vec<Vec<u8>>),
    Ghost(PicKey, Option<Drawing>),
}

/// What a picture of a model draws (part 44 keeps it for a ghost): the model, each part's points (a character's
/// posed) and colours (gamma, as `render` takes them), whether its textured parts are laid over what is behind
/// (grass), and a placed object's size in its own level (its rest matrix's scale; a new copy starts at it).
pub(crate) struct Drawing {
    pub(crate) model: ModelData,
    pub(crate) positions: Vec<Vec<[f32; 3]>>,
    pub(crate) colours: Vec<Vec<[f32; 4]>>,
    blend: bool,
    pub(crate) size: [f32; 3],
}

impl Drawing {
    fn paints(&self) -> Vec<Paint<'_>> {
        let mut ps = paints(&self.model, &self.positions, &self.colours);
        if self.blend {
            for p in ps.iter_mut().filter(|p| p.texture.is_some()) {
                p.mode = Mode::Blend;
            }
        }
        ps
    }

    /// The box of its points, low and high corners (as `added_view` boxes a placed object).
    pub(crate) fn bounds(&self) -> (Vec3, Vec3) {
        self.positions.iter().flatten().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p))))
    }
}

#[derive(Resource, Default)]
pub struct Pics {
    jobs: Option<Mutex<Sender<Job>>>,
    results: Option<Mutex<Receiver<Done>>>,
    started: bool,
    /// The pictures made (None: nothing could be drawn), the ones asked for, and the order they came in.
    done: HashMap<PicKey, Option<Handle<Image>>>,
    asked: HashSet<PicKey>,
    order: VecDeque<PicKey>,
    /// The star the tiles and the Favourites folder show.
    star: Option<Handle<Image>>,
    /// The effects' table and images (part 38), given to the workers when they start.
    effects: Option<FxSource>,
    /// The hover preview's turns made (part 44; no frames: nothing to draw), the one being made, and the order they
    /// came in; likewise the ghosts' drawings (None: nothing to draw).
    turns: HashMap<PicKey, Vec<Handle<Image>>>,
    turn_asked: Option<PicKey>,
    turn_order: VecDeque<PicKey>,
    ghosts: HashMap<PicKey, Option<Arc<Drawing>>>,
    ghost_asked: Option<PicKey>,
    ghost_order: VecDeque<PicKey>,
}

impl Pics {
    fn start(&mut self, archive: &crate::Archive) {
        self.started = true;
        let (send, jobs) = std::sync::mpsc::channel::<Job>();
        let (done, results) = std::sync::mpsc::channel::<Done>();
        let jobs = Arc::new(Mutex::new(jobs));
        for _ in 0..WORKERS {
            let Ok(disc) = archive.disc.reopen() else { continue };
            let (index, jobs, done, fx) = (archive.index.clone(), jobs.clone(), done.clone(), self.effects.clone());
            std::thread::spawn(move || work(disc, index, jobs, done, fx));
        }
        self.jobs = Some(Mutex::new(send));
        self.results = Some(Mutex::new(results));
    }

    /// The game's effect table and images, for the effects' pictures (taken once, before the workers start).
    pub(crate) fn effects_from(&mut self, play: &crate::play::Play) {
        if self.effects.is_none() {
            self.effects = Some((play.effect_table.clone(), play.effect_images.clone()));
        }
    }

    /// The star image (white, its shape in its alpha; tinted where it is shown).
    pub(crate) fn star(&mut self, images: &mut Assets<Image>) -> Handle<Image> {
        self.star.get_or_insert_with(|| images.add(star_image(32))).clone()
    }

    /// The pictures that arrived, kept as images; then the ones wanted (in order: the tiles shown) asked for, a few at
    /// a time. Returns nothing: `get` has them.
    pub(crate) fn step(&mut self, archive: Option<&crate::Archive>, images: &mut Assets<Image>, wanted: &[PicKey]) {
        if !self.started {
            let Some(a) = archive else { return };
            self.start(a);
        }
        let arrived: Vec<Done> = match self.results.as_ref().and_then(|r| r.lock().ok()) {
            Some(r) => r.try_iter().collect(),
            None => Vec::new(),
        };
        for done in arrived {
            let (key, rgba) = match done {
                Done::Pic(key, rgba) => (key, rgba),
                // The hover preview's turn and a ghost's drawing (part 44): kept, the oldest let go.
                Done::Turn(key, frames) => {
                    self.turn_asked = None;
                    let frames = frames
                        .into_iter()
                        .filter(|f| f.len() == (BIG * BIG * 4) as usize)
                        .map(|b| {
                            let mut image = crate::rgba_image(BIG, BIG, b);
                            image.sampler = bevy::image::ImageSampler::linear();
                            images.add(image)
                        })
                        .collect();
                    self.turns.insert(key, frames);
                    self.turn_order.push_back(key);
                    while self.turn_order.len() > BIG_KEEP {
                        if let Some(k) = self.turn_order.pop_front() {
                            self.turns.remove(&k);
                        }
                    }
                    continue;
                }
                Done::Ghost(key, drawing) => {
                    self.ghost_asked = None;
                    self.ghosts.insert(key, drawing.map(Arc::new));
                    self.ghost_order.push_back(key);
                    while self.ghost_order.len() > BIG_KEEP {
                        if let Some(k) = self.ghost_order.pop_front() {
                            self.ghosts.remove(&k);
                        }
                    }
                    continue;
                }
            };
            self.asked.remove(&key);
            let handle = rgba.map(|b| {
                let mut image = crate::rgba_image(PIC, PIC, b);
                image.sampler = bevy::image::ImageSampler::linear();
                images.add(image)
            });
            self.done.insert(key, handle);
            self.order.push_back(key);
        }
        // The oldest let go (their images go with their last handle), not the ones on screen.
        let mut keep_turns = self.order.len();
        while self.done.len() > KEEP && keep_turns > 0 {
            keep_turns -= 1;
            let Some(k) = self.order.pop_front() else { break };
            if wanted.contains(&k) {
                self.order.push_back(k);
            } else {
                self.done.remove(&k);
            }
        }
        let Some(jobs) = self.jobs.as_ref().and_then(|j| j.lock().ok()) else { return };
        for k in wanted {
            if self.asked.len() >= AT_ONCE {
                break;
            }
            if self.done.contains_key(k) || self.asked.contains(k) {
                continue;
            }
            if jobs.send(Job::Pic(*k)).is_err() {
                break;
            }
            self.asked.insert(*k);
        }
    }

    /// A picture made: Some(None) when there is nothing to draw, None while it isn't made yet.
    pub(crate) fn get(&self, k: &PicKey) -> Option<Option<&Handle<Image>>> {
        self.done.get(k).map(Option::as_ref)
    }

    /// The hover preview's turn of `k` (part 44): its frames (none: nothing to draw), or None while it is being made;
    /// asked for when it isn't (one at a time: the next waits for the one being made).
    pub(crate) fn turn(&mut self, k: PicKey) -> Option<&[Handle<Image>]> {
        if !self.turns.contains_key(&k) && self.turn_asked.is_none() {
            if let Some(jobs) = self.jobs.as_ref().and_then(|j| j.lock().ok()) {
                if jobs.send(Job::Turn(k)).is_ok() {
                    self.turn_asked = Some(k);
                }
            }
        }
        self.turns.get(&k).map(Vec::as_slice)
    }

    /// A ghost's drawing of `k` (part 44): Some(None) when there is nothing to draw, None while it is being made;
    /// asked for when it isn't, as `turn`.
    pub(crate) fn ghost(&mut self, k: PicKey) -> Option<Option<Arc<Drawing>>> {
        if !self.ghosts.contains_key(&k) && self.ghost_asked.is_none() {
            if let Some(jobs) = self.jobs.as_ref().and_then(|j| j.lock().ok()) {
                if jobs.send(Job::Ghost(k)).is_ok() {
                    self.ghost_asked = Some(k);
                }
            }
        }
        self.ghosts.get(&k).cloned()
    }
}

/// An effect's picture (docs/EDITOR-ROADMAP.md part 38): the effect run on its own for two seconds, started again
/// whenever its emitters run out (as a placed one is), and the moment with the most sprites drawn from the front on a
/// dark ground, framed on them: each sprite as the effect view draws it (its texture times its colour, its half
/// extents and spin), added or blended as its group draws. Model particles aren't drawn: an effect of models alone has
/// no picture. `side` pixels square (the tile's, or the hover preview's).
fn effect_picture(table: &neopets_sim::effect::EffectTable, images: &[neopets_data::effect::GroupImage], id: i32, side: u32) -> Option<Vec<u8>> {
    use neopets_sim::effect::{EffectObject, Effects};
    let mut fx = Effects::new();
    let o = EffectObject::new(table, id, [0.0; 3], [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    o.def?;
    let h = fx.add_object(o);
    let mut rng = neopets_sim::rng::Rng::seeded(id as u32);
    // Centre, half extents, colour bytes, spin and material group.
    type Sprite = ([f32; 3], [f32; 3], [u8; 4], f32, usize);
    let mut best: Vec<Sprite> = Vec::new();
    for tick in 0..120 {
        fx.update(table, h, None, &mut rng);
        fx.tick(table, &mut rng);
        if tick < 15 {
            continue;
        }
        let now: Vec<Sprite> = fx
            .sprites(table)
            .filter(|(p, g)| images.get(*g).is_some_and(|i| i.image.is_some()) && p.half[2] > 0.0 && p.half[0] + p.half[1] > 0.0)
            .map(|(p, g)| (p.position, p.half, p.bytes(), p.spin, g))
            .collect();
        if now.len() > best.len() {
            best = now;
        }
    }
    if best.is_empty() {
        return None;
    }
    // The effect view's sprite shape (effect_view.rs; SPEC-0034 16.4), seen from the front: x right, y up.
    const WIDE: f32 = 512.0 / 409.6;
    const TALL: f32 = 512.0 / 477.87;
    let corners = |s: &Sprite| {
        let (sn, cs) = (neopets_sim::effect::series_sin(s.3), neopets_sim::effect::series_cos(s.3));
        [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| {
            let (x, y) = (u * s.1[2] * WIDE, if v > 0.0 { s.1[0] } else { -s.1[1] } * TALL);
            [s.0[0] + x * cs - y * sn, s.0[1] + x * sn + y * cs]
        })
    };
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for s in &best {
        for c in corners(s) {
            lo = [lo[0].min(c[0]), lo[1].min(c[1])];
            hi = [hi[0].max(c[0]), hi[1].max(c[1])];
        }
    }
    let n = (side * 2) as usize;
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-3);
    let per = n as f32 * 0.9 / span;
    let mid = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
    let mut px = vec![[0.06f32, 0.06, 0.08]; n * n];
    for s in &best {
        let Some(img) = images.get(s.4).and_then(|g| g.image.as_ref().map(|i| (i, g.additive))) else { continue };
        let ((tex, additive), (w, h)) = (img, (img.0.width as usize, img.0.height as usize));
        if w == 0 || h == 0 || tex.rgba.len() < w * h * 4 {
            continue;
        }
        let k = |b: u8| (b as f32 / 128.0).min(1.0);
        let tint = [k(s.2[0]), k(s.2[1]), k(s.2[2]), k(s.2[3])];
        let (sn, cs) = (neopets_sim::effect::series_sin(s.3), neopets_sim::effect::series_cos(s.3));
        let c = corners(s);
        let to_px = |p: [f32; 2]| [(p[0] - mid[0]) * per + n as f32 * 0.5, (mid[1] - p[1]) * per + n as f32 * 0.5];
        let pc = c.map(to_px);
        let (x0, x1) = (pc.iter().map(|p| p[0]).fold(f32::MAX, f32::min).floor().max(0.0) as usize, pc.iter().map(|p| p[0]).fold(f32::MIN, f32::max).ceil().min(n as f32) as usize);
        let (y0, y1) = (pc.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor().max(0.0) as usize, pc.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil().min(n as f32) as usize);
        for y in y0..y1 {
            for x in x0..x1 {
                // The pixel back in the world, then in the sprite's own turned frame.
                let wx = (x as f32 + 0.5 - n as f32 * 0.5) / per + mid[0] - s.0[0];
                let wy = mid[1] - (y as f32 + 0.5 - n as f32 * 0.5) / per - s.0[1];
                let (lx, ly) = (wx * cs + wy * sn, -wx * sn + wy * cs);
                let u = lx / (s.1[2] * WIDE);
                let v = if ly > 0.0 { ly / (s.1[0] * TALL).max(1e-6) } else { ly / (s.1[1] * TALL).max(1e-6) };
                if !(-1.0..=1.0).contains(&u) || !(-1.0..=1.0).contains(&v) {
                    continue;
                }
                let (tx, ty) = ((((u + 1.0) * 0.5 * w as f32) as usize).min(w - 1), ((((1.0 - v) * 0.5) * h as f32) as usize).min(h - 1));
                let t = &tex.rgba[(ty * w + tx) * 4..(ty * w + tx) * 4 + 4];
                let a = t[3] as f32 / 255.0 * tint[3];
                let src = [0, 1, 2].map(|i| t[i] as f32 / 255.0 * tint[i]);
                let d = &mut px[y * n + x];
                for i in 0..3 {
                    d[i] = if additive { (d[i] + src[i] * a).min(1.0) } else { d[i] * (1.0 - a) + src[i] * a };
                }
            }
        }
    }
    // Down to the tile's size, each pixel the mean of four.
    let m = side as usize;
    let mut out = Vec::with_capacity(m * m * 4);
    for y in 0..m {
        for x in 0..m {
            let at = |dx: usize, dy: usize| px[(2 * y + dy) * n + 2 * x + dx];
            let q = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
            for i in 0..3 {
                out.push(((q.iter().map(|c| c[i]).sum::<f32>() * 0.25).clamp(0.0, 1.0) * 255.0) as u8);
            }
            out.push(255);
        }
    }
    Some(out)
}

/// The tiles' pictures made on the caller's own thread at any size (part 69's contact sheets, ai_pics.rs): the same
/// drawing as a tile's (`render`'s view and framing), `side` pixels square, with its own disc handle and kept reads.
pub(crate) struct Painter {
    disc: Disc,
    index: ArchiveIndex,
    cache: Cache,
    fx: Option<FxSource>,
}

impl Painter {
    pub(crate) fn new(disc: Disc, index: ArchiveIndex, fx: Option<FxSource>) -> Painter {
        Painter { disc, index, cache: Cache::default(), fx }
    }

    /// The picture of `key` (RGBA, see-through round it; a ground texture's and an effect's opaque), None when
    /// nothing can be drawn.
    pub(crate) fn picture(&mut self, key: PicKey, side: u32) -> Option<Vec<u8>> {
        let (disc, index, cache, fx) = (&mut self.disc, &self.index, &mut self.cache, self.fx.as_ref());
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match key {
            PicKey::Ground(pack, group) => ground_of(disc, index, cache, pack, group, side),
            PicKey::Effect(id) => fx.and_then(|(table, images)| effect_picture(table, images, id, side)),
            _ => {
                let d = drawing(disc, index, cache, key)?;
                let s = side as usize;
                let (out, shown) = draw(&d.paints(), View { side: s, ss: SS as usize, yaw: YAW.to_radians(), pitch: PITCH.to_radians(), frame: None })?;
                (shown >= s * s / 100).then_some(out)
            }
        }))
        .ok()
        .flatten()
    }
}

/// A worker: pictures made for the keys asked, each world's and region's bytes kept for the next (the tiles come world
/// by world).
fn work(mut disc: Disc, index: ArchiveIndex, jobs: Arc<Mutex<Receiver<Job>>>, done: Sender<Done>, fx: Option<FxSource>) {
    let mut cache = Cache::default();
    loop {
        let job = match jobs.lock() {
            Ok(j) => match j.recv() {
                Ok(k) => k,
                Err(_) => return,
            },
            Err(_) => return,
        };
        // A model that can't be read is a picture not made, not a worker lost.
        let made = match job {
            Job::Pic(key) | Job::Turn(key) => {
                let big = matches!(job, Job::Turn(_));
                let frames = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make(&mut disc, &index, &mut cache, fx.as_ref(), key, big))).unwrap_or_default();
                if big { Done::Turn(key, frames) } else { Done::Pic(key, frames.into_iter().next()) }
            }
            Job::Ghost(key) => Done::Ghost(key, std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drawing(&mut disc, &index, &mut cache, key))).ok().flatten()),
        };
        if done.send(made).is_err() {
            return;
        }
    }
}

type Pack = (u32, Vec<u8>, Vec<neopets_data::resource::Chunk>, Vec<Option<neopets_data::world::Object>>);
type RegionBytes = (u32, Vec<u8>, neopets_data::region::Region);

#[derive(Default)]
struct Cache {
    packs: VecDeque<Pack>,
    regions: VecDeque<RegionBytes>,
    boot: Option<(Vec<u8>, Vec<neopets_data::resource::Chunk>)>,
    /// The worlds' scenes cut into pieces (part 56's kit pieces), the last few.
    scenes: VecDeque<(u32, Arc<crate::level_editor::SceneModel>)>,
}

/// Kept: the last few read.
const CACHED: usize = 3;

/// A ground texture's picture (part 40): the texture once over the whole tile, each pixel the mean of the texels under
/// it, opaque; `side` pixels square (the tile's, or the hover preview's).
fn ground_picture(rgba: &[u8], w: usize, h: usize, side: u32) -> Option<Vec<u8>> {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return None;
    }
    let m = side as usize;
    let mut out = Vec::with_capacity(m * m * 4);
    for y in 0..m {
        let (y0, y1) = (y * h / m, ((y + 1) * h / m).max(y * h / m + 1).min(h));
        for x in 0..m {
            let (x0, x1) = (x * w / m, ((x + 1) * w / m).max(x * w / m + 1).min(w));
            let mut sum = [0u32; 3];
            for ty in y0..y1 {
                for tx in x0..x1 {
                    let k = (ty * w + tx) * 4;
                    for i in 0..3 {
                        sum[i] += rgba[k + i] as u32;
                    }
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            out.extend(sum.map(|s| (s / n) as u8));
            out.push(255);
        }
    }
    Some(out)
}

/// A world pack's bytes, chunks and placed objects, read once and kept with the last few read.
fn pack_of<'a>(disc: &mut Disc, index: &ArchiveIndex, cache: &'a mut Cache, pack: u32) -> Option<&'a Pack> {
    if !cache.packs.iter().any(|p| p.0 == pack) {
        let bytes = index.read(disc, pack).ok()?;
        let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?.chunks;
        let objects = neopets_data::world::objects(&bytes, &chain);
        cache.packs.push_back((pack, bytes, chain, objects));
        if cache.packs.len() > CACHED {
            cache.packs.pop_front();
        }
    }
    cache.packs.iter().find(|p| p.0 == pack)
}

/// The pictures of `key`: a tile's one, or (`big`) the hover preview's (part 44): a model, plant, item or character
/// turning once round, a ground texture's or an effect's one bigger picture. None when nothing can be drawn.
fn make(disc: &mut Disc, index: &ArchiveIndex, cache: &mut Cache, fx: Option<&FxSource>, key: PicKey, big: bool) -> Vec<Vec<u8>> {
    let side = if big { BIG } else { PIC };
    match key {
        PicKey::Ground(pack, group) => ground_of(disc, index, cache, pack, group, side).into_iter().collect(),
        PicKey::Effect(id) => fx.and_then(|(table, images)| effect_picture(table, images, id, side)).into_iter().collect(),
        _ => match drawing(disc, index, cache, key) {
            Some(d) if big => turn(&d.paints(), BIG as usize, TURN_FRAMES),
            Some(d) => render(&d.paints()).into_iter().collect(),
            None => Vec::new(),
        },
    }
}

/// A world's ground texture's picture (part 40), `side` pixels square.
fn ground_of(disc: &mut Disc, index: &ArchiveIndex, cache: &mut Cache, pack: u32, group: u32, side: u32) -> Option<Vec<u8>> {
    let (_, bytes, chain, _) = pack_of(disc, index, cache, pack)?;
    let t = neopets_data::model::group_texture(bytes, chain, u16::try_from(group).ok()?).ok()??;
    ground_picture(&t.image.rgba, t.image.width as usize, t.image.height as usize, side)
}

/// What a picture of a model, a plant, an item or a character draws; None for a ground texture or an effect (they
/// aren't models), or when it can't be read.
fn drawing(disc: &mut Disc, index: &ArchiveIndex, cache: &mut Cache, key: PicKey) -> Option<Drawing> {
    match key {
        PicKey::Ground(..) | PicKey::Effect(_) => None,
        PicKey::Scenery(pack, tree, leaf, piece) => {
            // The world's scene as an added copy is cut from (`added_view::read_scene`: its layers 0), its pieces cut.
            if !cache.scenes.iter().any(|s| s.0 == pack) {
                let m = {
                    let (_, bytes, chain, _) = pack_of(disc, index, cache, pack)?;
                    neopets_data::model::build_world_parts(bytes, chain, 0, false).ok()?
                };
                cache.scenes.push_back((pack, Arc::new(crate::level_editor::SceneModel::new(m))));
                if cache.scenes.len() > 2 {
                    cache.scenes.pop_front();
                }
            }
            let scene = cache.scenes.iter().find(|s| s.0 == pack)?.1.clone();
            let s = crate::added_view::scenery_source(&scene, &[neopets_sim::level_edit::SceneryKey { tree, leaf, piece }], None)?;
            let m = (*s.model).clone();
            let positions: Vec<Vec<[f32; 3]>> = m.parts.iter().map(|p| p.positions.clone()).collect();
            let colours = m.parts.iter().map(|p| stored_colours(p, [1.0; 3])).collect::<Vec<_>>();
            Some(Drawing { model: m, positions, colours, blend: false, size: [1.0; 3] })
        }
        PicKey::Model(pack, object) => {
            let (_, bytes, chain, objects) = pack_of(disc, index, cache, pack)?;
            let o = objects.get(object as usize)?.as_ref()?;
            let size = neopets_sim::level_edit::Place::from_matrix(&o.rest).size;
            let m = neopets_data::model::build_tree(bytes, chain, o.tree.clone()?, 0).ok()?;
            let positions: Vec<Vec<[f32; 3]>> = m.parts.iter().map(|p| p.positions.clone()).collect();
            let colours = m.parts.iter().map(|p| stored_colours(p, [1.0; 3])).collect::<Vec<_>>();
            Some(Drawing { model: m, positions, colours, blend: false, size })
        }
        PicKey::Plant(pack, id) => {
            let m = if (283..=320).contains(&id) {
                let b = index.read(disc, neopets_data::effect::RESOURCE).ok()?;
                let c = neopets_data::resource::walk_chunks(&b, None).ok()?.chunks;
                neopets_data::model::build_roles(&b, &c, None, Some(&[id - 283])).ok()?
            } else {
                let (_, bytes, chain, _) = pack_of(disc, index, cache, pack)?;
                neopets_data::model::build_roles(bytes, chain, None, Some(&[id])).ok()?
            };
            let positions: Vec<Vec<[f32; 3]>> = m.parts.iter().map(|p| p.positions.clone()).collect();
            // Grass takes its colour from its record's shade in the game (SPEC-0060), not from its stored colours, and
            // is drawn blended (a far sprite): its picture is its texture blended, its alpha doubled (the GS's 0x80 is
            // opaque), as the soft blades are cut away below half.
            let grass = (283..=320).contains(&id);
            let colours = if grass {
                m.parts.iter().map(|p| vec![[1.0, 1.0, 1.0, 2.0]; p.positions.len()]).collect::<Vec<_>>()
            } else {
                m.parts.iter().map(|p| stored_colours(p, [1.0; 3])).collect::<Vec<_>>()
            };
            let d = Drawing { model: m, positions, colours, blend: grass, size: [1.0; 3] };
            if crate::envs::var_os("NEOPETS_TRACE_PICS").is_some() {
                let ps = d.paints();
                let alpha = ps.iter().filter_map(|p| p.texture).map(|(t, _, _)| t.rgba.chunks_exact(4).map(|c| c[3]).max().unwrap_or(0)).collect::<Vec<_>>();
                eprintln!("PIC plant {pack} {id}: {} parts, points {:?}, texture alpha max {alpha:?}, box {:?} to {:?}", ps.len(), ps.iter().map(|p| p.positions.len()).collect::<Vec<_>>(), d.model.min, d.model.max);
            }
            Some(d)
        }
        PicKey::Item(id, pack) => {
            // An item this world has no model of: its home's (part 48), once the homes are read.
            let m = match crate::item_model(disc, index, &mut cache.boot, id, pack).ok().flatten() {
                Some(m) => m,
                None => {
                    let home = crate::item_home_wait(id, std::time::Duration::from_secs(120)).filter(|&h| h != pack)?;
                    crate::item_model(disc, index, &mut cache.boot, id, home).ok()??
                }
            };
            let positions: Vec<Vec<[f32; 3]>> = m.parts.iter().map(|p| p.positions.clone()).collect();
            let colours = m.parts.iter().map(|p| stored_colours(p, [1.0; 3])).collect::<Vec<_>>();
            Some(Drawing { model: m, positions, colours, blend: false, size: [1.0; 3] })
        }
        PicKey::Character(region, ordinal) => {
            if !cache.regions.iter().any(|r| r.0 == region) {
                let (bytes, chunks) = region_bytes(disc, index, region)?;
                let r = neopets_data::region::Region::of(&bytes, &chunks);
                cache.regions.push_back((region, bytes, r));
                if cache.regions.len() > CACHED {
                    cache.regions.pop_front();
                }
            }
            let (_, bytes, r) = cache.regions.iter().find(|r| r.0 == region)?;
            let pl = r.records.placements.iter().find(|p| p.ordinal == ordinal as usize)?;
            let (m, mut anim) = crate::archive_view::region_character(disc, index, bytes, r, pl, false).ok()?;
            // Its first action's first frame (most stand at rest in it), not the bones' bind pose.
            anim.play(0);
            anim.tick();
            let slots = crate::play::slot_colours(&pl.colours);
            let matrices = anim.skin_matrices();
            let lights = neopets_data::light::Lights::scene_default();
            let mut positions = Vec::with_capacity(m.parts.len());
            let mut colours = Vec::with_capacity(m.parts.len());
            for p in &m.parts {
                let skinned = !p.weights.is_empty() && p.weights.len() == p.positions.len() && p.bones.len() == p.positions.len();
                let (pos, nrm) = if skinned { crate::character::skin_part(&matrices, &p.positions, &p.normals, &p.weights, &p.bones) } else { (p.positions.clone(), p.normals.clone()) };
                let slot = slots[p.colour_slot.min(14) as usize];
                let c = if p.lit && nrm.len() == p.raw_colors.len() {
                    let g = gs_unit(p);
                    neopets_data::model::lit_colours(&p.raw_colors, &nrm, &lights).into_iter().map(|c| [c[0] * slot[0] * g, c[1] * slot[1] * g, c[2] * slot[2] * g, c[3].min(1.0)]).collect()
                } else {
                    stored_colours(p, slot)
                };
                positions.push(pos);
                colours.push(c);
            }
            Some(Drawing { model: m, positions, colours, blend: false, size: [1.0; 3] })
        }
    }
}

/// A region's bytes and chunks; a world pack's own characters are its embedded region (as main.rs `load_region`).
fn region_bytes(disc: &mut Disc, index: &ArchiveIndex, region: u32) -> Option<(Vec<u8>, Vec<neopets_data::resource::Chunk>)> {
    let file = index.read(disc, region).ok()?;
    let chain = neopets_data::resource::walk_chunks(&file, None).ok()?;
    let world = chain.chunks.first().is_some_and(|f| f.kind == 31);
    match chain.chunks.iter().find(|c| c.kind == neopets_data::region::EMBEDDED) {
        Some(c) if world => {
            let payload = file.get(c.payload.clone())?.to_vec();
            let nested = neopets_data::resource::walk_chunks(&payload, None).ok()?.chunks;
            Some((payload, nested))
        }
        _ if world => None,
        _ => Some((file, chain.chunks)),
    }
}

/// The GS unit of a part's colours (main.rs `gs_unit`): 128 is 1 on a texture; an untextured part shows its colour
/// on the 0 to 255 scale.
fn gs_unit(p: &neopets_data::model::MeshPart) -> f32 {
    if p.texture.is_some() { 1.0 } else { 128.0 / 255.0 }
}

/// A part's stored vertex colours in gamma space, times a slot colour.
fn stored_colours(p: &neopets_data::model::MeshPart, slot: [f32; 3]) -> Vec<[f32; 4]> {
    let g = gs_unit(p);
    // A program-6 part's vertex alpha is a highlight, not its opacity (main.rs `part_assets`).
    let solid = p.program == Some(6);
    p.colors.iter().map(|c| [c[0] * g * slot[0], c[1] * g * slot[1], c[2] * g * slot[2], if solid { 1.0 } else { c[3].min(1.0) }]).collect()
}

/// How a part's pixels go into the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mode {
    /// Untextured: every pixel.
    Solid,
    /// Textured: where its alpha is at least half.
    Cut,
    /// Laid over what is behind by its alpha (a scrolling part).
    Blend,
    /// Added to what is behind (an additive blend).
    Add,
}

/// One part to draw: its points where they are, texture coordinates, colours (gamma; 1 leaves the texture as it is),
/// triangles, texture (with its repeat in u and v) and mode.
pub(crate) struct Paint<'a> {
    pub positions: &'a [[f32; 3]],
    pub uvs: &'a [[f32; 2]],
    pub colours: &'a [[f32; 4]],
    pub indices: &'a [u32],
    pub texture: Option<(&'a neopets_data::texture::Image, bool, bool)>,
    pub mode: Mode,
}

fn paints<'a>(m: &'a ModelData, positions: &'a [Vec<[f32; 3]>], colours: &'a [Vec<[f32; 4]>]) -> Vec<Paint<'a>> {
    m.parts
        .iter()
        .zip(positions.iter().zip(colours))
        .map(|(p, (pos, col))| {
            let texture = p.texture.and_then(|t| m.textures.get(t)).map(|t| (&t.image, t.repeat_u, t.repeat_v));
            let adds = texture.is_some() && p.alpha.is_some() && crate::pass1::blend_of(p.alpha).0 < 2;
            let mode = match (texture.is_some(), adds, p.scroll.is_some()) {
                (false, _, _) => Mode::Solid,
                (true, true, _) => Mode::Add,
                (true, false, true) => Mode::Blend,
                (true, false, false) => Mode::Cut,
            };
            Paint { positions: pos, uvs: &p.uvs, colours: col, indices: &p.indices, texture, mode }
        })
        .collect()
}

/// A texture's colour at a point (bilinear; repeated or held at its edges), 0 to 1.
fn sample(image: &neopets_data::texture::Image, repeat_u: bool, repeat_v: bool, uv: [f32; 2]) -> [f32; 4] {
    let (w, h) = (image.width.max(1) as i64, image.height.max(1) as i64);
    if image.rgba.len() < (w * h * 4) as usize {
        return [1.0; 4];
    }
    let x = uv[0] * w as f32 - 0.5;
    let y = uv[1] * h as f32 - 0.5;
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let at = |i: i64, j: i64| -> [f32; 4] {
        let i = if repeat_u { i.rem_euclid(w) } else { i.clamp(0, w - 1) };
        let j = if repeat_v { j.rem_euclid(h) } else { j.clamp(0, h - 1) };
        let k = ((j * w + i) * 4) as usize;
        std::array::from_fn(|c| image.rgba[k + c] as f32 / 255.0)
    };
    let (x0, y0) = (x0 as i64, y0 as i64);
    let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
    std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
}

/// The tiles' pictures are seen from a little above (`PITCH`) and to the front right (`YAW` round from the front; +z
/// is a character's front).
const YAW: f32 = 35.0;
const PITCH: f32 = 22.0;

/// A view's axes: right, up and forward (into the picture), turned `yaw` round from the front and looking `pitch`
/// down (radians).
fn axes(yaw: f32, pitch: f32) -> (Vec3, Vec3, Vec3) {
    let back = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
    let forward = -back;
    let right = forward.cross(Vec3::Y).normalize();
    (right, right.cross(forward), forward)
}

/// How a picture is drawn: its side in pixels, the samples per pixel along each side, its view's turn and look down
/// (radians), and what it is framed on: a middle point and half the width shown about it (the hover preview's turn,
/// part 44, framed alike in every frame), or (None) what it draws as seen.
#[derive(Clone, Copy)]
struct View {
    side: usize,
    ss: usize,
    yaw: f32,
    pitch: f32,
    frame: Option<(Vec3, f32)>,
}

/// The parts drawn into a `PIC` square picture (RGBA, sRGB, see-through round them), seen from a little above and to
/// the front right (+z is a character's front), framed on their points; None when next to nothing would show.
pub(crate) fn render(parts: &[Paint]) -> Option<Vec<u8>> {
    let side = PIC as usize;
    let (out, shown) = draw(parts, View { side, ss: SS as usize, yaw: YAW.to_radians(), pitch: PITCH.to_radians(), frame: None })?;
    // A few faint pixels (a sky dome or a fog sheet seen from outside) aren't a picture: the tile keeps its letter.
    (shown >= side * side / 100).then_some(out)
}

/// The parts turning once round about the up axis (the hover preview, part 44): `frames` pictures `side` pixels square,
/// from the tiles' view on, all framed on the middle of their points' box and wide enough for the widest view, so the
/// thing doesn't grow and shrink as it turns. None when next to nothing would show.
pub(crate) fn turn(parts: &[Paint], side: usize, frames: usize) -> Vec<Vec<u8>> {
    let drawn = || parts.iter().flat_map(|p| p.indices.iter().filter_map(|&i| p.positions.get(i as usize)).map(|q| Vec3::from(*q))).filter(|q| q.is_finite());
    let (lo, hi) = drawn().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), q| (lo.min(q), hi.max(q)));
    if !(hi - lo).is_finite() {
        return Vec::new();
    }
    let middle = (lo + hi) / 2.0;
    let pitch = PITCH.to_radians();
    let yaws: Vec<f32> = (0..frames).map(|k| YAW.to_radians() + std::f32::consts::TAU * k as f32 / frames.max(1) as f32).collect();
    let mut half = 0.0f32;
    for &yaw in &yaws {
        let (right, up, _) = axes(yaw, pitch);
        half = drawn().map(|q| q - middle).fold(half, |h, d| h.max(d.dot(right).abs()).max(d.dot(up).abs()));
    }
    if half <= 1e-6 {
        return Vec::new();
    }
    let made: Vec<(Vec<u8>, usize)> = yaws.iter().filter_map(|&yaw| draw(parts, View { side, ss: 2, yaw, pitch, frame: Some((middle, half)) })).collect();
    if made.len() != frames || made.iter().all(|(_, shown)| *shown < side * side / 100) {
        return Vec::new();
    }
    made.into_iter().map(|(out, _)| out).collect()
}

/// The parts drawn as `view` has them (RGBA, sRGB, see-through round them), and how many pixels are mostly covered;
/// None when they span nothing.
fn draw(parts: &[Paint], view: View) -> Option<(Vec<u8>, usize)> {
    let n = view.side * view.ss;
    let (right, up, forward) = axes(view.yaw, view.pitch);
    // Each part's points seen: across, up and depth (nearer is smaller).
    let seen: Vec<Vec<Vec3>> = parts.iter().map(|p| p.positions.iter().map(|q| Vec3::from(*q)).map(|q| Vec3::new(q.dot(right), q.dot(up), q.dot(forward))).collect()).collect();
    let (scale, middle) = match view.frame {
        Some((at, half)) => (n as f32 * 0.45 / half, Vec2::new(at.dot(right), at.dot(up))),
        None => {
            let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
            for (p, s) in parts.iter().zip(&seen) {
                for &i in p.indices {
                    if let Some(q) = s.get(i as usize) {
                        if q.is_finite() {
                            lo = lo.min(q.truncate());
                            hi = hi.max(q.truncate());
                        }
                    }
                }
            }
            let span = (hi - lo).max_element();
            if !span.is_finite() || span <= 1e-6 {
                return None;
            }
            (n as f32 * 0.9 / span, (lo + hi) / 2.0)
        }
    };
    let half = n as f32 / 2.0;
    // Colours multiplied by their alpha, and the depth of what is solid.
    let mut colour = vec![[0.0f32; 4]; n * n];
    let mut depth = vec![f32::INFINITY; n * n];
    for pass in [0, 1, 2] {
        for (p, s) in parts.iter().zip(&seen) {
            let in_pass = match p.mode {
                Mode::Solid | Mode::Cut => 0,
                Mode::Blend => 1,
                Mode::Add => 2,
            };
            if in_pass != pass {
                continue;
            }
            for t in p.indices.chunks_exact(3) {
                let k = [t[0] as usize, t[1] as usize, t[2] as usize];
                if k.iter().any(|&i| i >= s.len() || i >= p.colours.len()) {
                    continue;
                }
                // Screen points (y down).
                let v = k.map(|i| Vec3::new(half + (s[i].x - middle.x) * scale, half - (s[i].y - middle.y) * scale, s[i].z));
                let area = (v[1].x - v[0].x) * (v[2].y - v[0].y) - (v[1].y - v[0].y) * (v[2].x - v[0].x);
                if area.abs() < 1e-9 || !area.is_finite() {
                    continue;
                }
                let x0 = v.iter().map(|q| q.x).fold(f32::MAX, f32::min).floor().max(0.0) as usize;
                let x1 = (v.iter().map(|q| q.x).fold(f32::MIN, f32::max).ceil() as i64).clamp(0, n as i64) as usize;
                let y0 = v.iter().map(|q| q.y).fold(f32::MAX, f32::min).floor().max(0.0) as usize;
                let y1 = (v.iter().map(|q| q.y).fold(f32::MIN, f32::max).ceil() as i64).clamp(0, n as i64) as usize;
                let uv = k.map(|i| p.uvs.get(i).copied().unwrap_or([0.0; 2]));
                let col = k.map(|i| p.colours[i]);
                for y in y0..y1 {
                    for x in x0..x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let edge = |a: Vec3, b: Vec3| (b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x);
                        let w = [edge(v[1], v[2]) / area, edge(v[2], v[0]) / area, edge(v[0], v[1]) / area];
                        if w.iter().any(|&q| q < 0.0) {
                            continue;
                        }
                        let at = y * n + x;
                        let z = w[0] * v[0].z + w[1] * v[1].z + w[2] * v[2].z;
                        if z >= depth[at] {
                            continue;
                        }
                        let c: [f32; 4] = std::array::from_fn(|j| w[0] * col[0][j] + w[1] * col[1][j] + w[2] * col[2][j]);
                        let texel = match p.texture {
                            Some((image, ru, rv)) => sample(image, ru, rv, [w[0] * uv[0][0] + w[1] * uv[1][0] + w[2] * uv[2][0], w[0] * uv[0][1] + w[1] * uv[1][1] + w[2] * uv[2][1]]),
                            None => [1.0; 4],
                        };
                        let rgb = [(texel[0] * c[0]).min(1.0), (texel[1] * c[1]).min(1.0), (texel[2] * c[2]).min(1.0)];
                        let a = (texel[3] * c[3]).clamp(0.0, 1.0);
                        let dst = &mut colour[at];
                        match p.mode {
                            Mode::Solid => {
                                *dst = [rgb[0], rgb[1], rgb[2], 1.0];
                                depth[at] = z;
                            }
                            Mode::Cut => {
                                if a >= 0.5 {
                                    *dst = [rgb[0], rgb[1], rgb[2], 1.0];
                                    depth[at] = z;
                                }
                            }
                            Mode::Blend => {
                                for j in 0..3 {
                                    dst[j] = rgb[j] * a + dst[j] * (1.0 - a);
                                }
                                dst[3] = a + dst[3] * (1.0 - a);
                            }
                            Mode::Add => {
                                for j in 0..3 {
                                    dst[j] = (dst[j] + rgb[j] * a).min(1.0);
                                }
                                dst[3] = dst[3].max((rgb[0].max(rgb[1]).max(rgb[2]) * a).min(1.0));
                            }
                        }
                    }
                }
            }
        }
    }
    // Each pixel the mean of its samples (the colours are kept multiplied by their alpha).
    let side = view.side;
    let ss = view.ss;
    let mut out = vec![0u8; side * side * 4];
    let mut shown = 0;
    for y in 0..side {
        for x in 0..side {
            let (mut sum, mut alpha) = ([0.0f32; 3], 0.0f32);
            for j in 0..ss {
                for i in 0..ss {
                    let c = colour[(y * ss + j) * n + x * ss + i];
                    for k in 0..3 {
                        sum[k] += c[k];
                    }
                    alpha += c[3];
                }
            }
            let o = (y * side + x) * 4;
            if alpha > 0.0 {
                if alpha >= 0.25 * (ss * ss) as f32 {
                    shown += 1;
                }
                for k in 0..3 {
                    out[o + k] = (sum[k] / alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                }
                out[o + 3] = (alpha / (ss * ss) as f32 * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Some((out, shown))
}

/// A five-pointed star, white, `size` pixels square, its edges smoothed in its alpha.
pub(crate) fn star_image(size: u32) -> Image {
    let s = size as f32;
    let (outer, inner) = (0.48 * s, 0.2 * s);
    let middle = Vec2::new(s / 2.0, s / 2.0 + 0.04 * s);
    // Its ten corners, the first point straight up.
    let corners: Vec<Vec2> = (0..10)
        .map(|k| {
            let a = std::f32::consts::PI * (k as f32) / 5.0;
            let r = if k % 2 == 0 { outer } else { inner };
            middle + Vec2::new(a.sin() * r, -a.cos() * r)
        })
        .collect();
    let inside = |p: Vec2| {
        // Even-odd crossings of the outline.
        let mut i = false;
        for k in 0..corners.len() {
            let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                i = !i;
            }
        }
        i
    };
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut hits = 0;
            for j in 0..4 {
                for i in 0..4 {
                    if inside(Vec2::new(x as f32 + (i as f32 + 0.5) / 4.0, y as f32 + (j as f32 + 0.5) / 4.0)) {
                        hits += 1;
                    }
                }
            }
            rgba.extend_from_slice(&[255, 255, 255, (hits * 255 / 16) as u8]);
        }
    }
    let mut image = crate::rgba_image(size, size, rgba);
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(pic: &[u8], x: u32, y: u32) -> [u8; 4] {
        let k = ((y * PIC + x) * 4) as usize;
        [pic[k], pic[k + 1], pic[k + 2], pic[k + 3]]
    }

    #[test]
    fn a_square_fills_the_middle_and_leaves_the_corners_clear() {
        // An upright red square, and a green one in front of it (nearer the viewer, who is at +z and +x) half its size.
        let red = [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0]];
        let green = [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]];
        let quad = [0, 1, 2, 0, 2, 3];
        let (rc, gc) = ([[1.0, 0.0, 0.0, 1.0]; 4], [[0.0, 1.0, 0.0, 1.0]; 4]);
        let uvs = [[0.0; 2]; 4];
        let parts = [
            Paint { positions: &red, uvs: &uvs, colours: &rc, indices: &quad, texture: None, mode: Mode::Solid },
            Paint { positions: &green, uvs: &uvs, colours: &gc, indices: &quad, texture: None, mode: Mode::Solid },
        ];
        let pic = render(&parts).expect("something to draw");
        assert_eq!(pic.len(), (PIC * PIC * 4) as usize);
        let m = PIC / 2;
        // The middle is the nearer green one; the corners are see-through.
        assert_eq!(pixel(&pic, m, m), [0, 255, 0, 255]);
        assert_eq!(pixel(&pic, 0, 0)[3], 0);
        assert_eq!(pixel(&pic, PIC - 1, PIC - 1)[3], 0);
        // Red shows round the green.
        assert!((0..PIC).any(|x| pixel(&pic, x, m) == [255, 0, 0, 255]));
    }

    #[test]
    fn a_cut_texture_leaves_holes_and_nothing_draws_nothing() {
        // A 2 by 1 texture: its left half white and solid, its right half cut away.
        let image = neopets_data::texture::Image { width: 2, height: 1, rgba: vec![255, 255, 255, 255, 255, 255, 255, 0] };
        let positions = [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0]];
        let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let colours = [[0.5, 0.5, 0.5, 1.0]; 4];
        let quad = [0, 1, 2, 0, 2, 3];
        let parts = [Paint { positions: &positions, uvs: &uvs, colours: &colours, indices: &quad, texture: Some((&image, false, false)), mode: Mode::Cut }];
        let pic = render(&parts).expect("the left half");
        let row = PIC / 2;
        let solid: Vec<u32> = (0..PIC).filter(|&x| pixel(&pic, x, row)[3] == 255).collect();
        assert!(!solid.is_empty());
        // Grey (half of white) where it shows, and only on the left.
        assert_eq!(pixel(&pic, solid[0], row)[..3], [128, 128, 128]);
        assert!(solid.iter().all(|&x| x < PIC * 3 / 4), "{solid:?}");
        assert!(render(&[]).is_none());
        let flat = [[0.0; 3]; 3];
        assert!(render(&[Paint { positions: &flat, uvs: &[], colours: &[[1.0; 4]; 3], indices: &[0, 1, 2], texture: None, mode: Mode::Solid }]).is_none());
    }

    #[test]
    fn a_ground_texture_fills_its_tile_once() {
        // A 2 by 2 texture: red over green on the left, blue over white on the right, its alpha clear.
        let rgba = [[255, 0, 0, 0], [0, 0, 255, 0], [0, 255, 0, 0], [255, 255, 255, 0]].concat();
        let pic = ground_picture(&rgba, 2, 2, PIC).expect("a picture");
        assert_eq!(pic.len(), (PIC * PIC * 4) as usize);
        assert_eq!(pixel(&pic, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&pic, PIC - 1, 0), [0, 0, 255, 255]);
        assert_eq!(pixel(&pic, 0, PIC - 1), [0, 255, 0, 255]);
        assert_eq!(pixel(&pic, PIC - 1, PIC - 1), [255, 255, 255, 255]);
        // A big one is averaged down: a 112-wide stripe pattern of black and white comes out grey.
        let stripes: Vec<u8> = (0..112 * 112).flat_map(|k| if k % 2 == 0 { [0, 0, 0, 255] } else { [255, 255, 255, 255] }).collect();
        assert_eq!(pixel(&ground_picture(&stripes, 112, 112, PIC).expect("a picture"), 3, 3), [127, 127, 127, 255]);
        assert!(ground_picture(&[], 0, 0, PIC).is_none());
        // The hover preview's (part 44) is bigger.
        assert_eq!(ground_picture(&rgba, 2, 2, BIG).expect("a picture").len(), (BIG * BIG * 4) as usize);
    }

    #[test]
    fn the_star_is_solid_in_its_middle_and_clear_in_its_corners() {
        let star = star_image(32);
        let data = star.data.expect("pixels");
        let alpha = |x: usize, y: usize| data[(y * 32 + x) * 4 + 3];
        assert_eq!(alpha(16, 17), 255);
        assert_eq!(alpha(0, 0), 0);
        assert_eq!(alpha(31, 31), 0);
    }

    #[test]
    fn a_turn_keeps_its_size_and_goes_round() {
        // A tall red post off to one side of a wide green slab: every frame frames them alike, so the slab's middle
        // stays put; the post is seen on the right in one view and on the left half a turn later.
        let slab = [[-2.0, 0.0, -0.5], [2.0, 0.0, -0.5], [2.0, 0.2, 0.5], [-2.0, 0.2, 0.5]];
        let post = [[1.8, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [1.8, 2.0, 0.0]];
        let quad = [0, 1, 2, 0, 2, 3];
        let (gc, rc) = ([[0.0, 1.0, 0.0, 1.0]; 4], [[1.0, 0.0, 0.0, 1.0]; 4]);
        let uvs = [[0.0; 2]; 4];
        let parts = [
            Paint { positions: &slab, uvs: &uvs, colours: &gc, indices: &quad, texture: None, mode: Mode::Solid },
            Paint { positions: &post, uvs: &uvs, colours: &rc, indices: &quad, texture: None, mode: Mode::Solid },
        ];
        let side = 48usize;
        let frames = turn(&parts, side, 8);
        assert_eq!(frames.len(), 8);
        assert!(frames.iter().all(|f| f.len() == side * side * 4));
        let red_x = |f: &[u8]| {
            let xs: Vec<usize> = (0..side * side).filter(|k| f[k * 4] > 200 && f[k * 4 + 1] < 60 && f[k * 4 + 3] > 200).map(|k| k % side).collect();
            xs.iter().sum::<usize>() as f32 / xs.len().max(1) as f32
        };
        // The post faces the viewer flat on (it lies along x): seen in the first frame and half a turn later, on
        // opposite sides of the middle.
        let (a, b) = (red_x(&frames[0]), red_x(&frames[4]));
        assert!(a > side as f32 / 2.0 && b < side as f32 / 2.0, "{a} {b}");
        // Nothing drawn, nothing made.
        assert!(turn(&[], side, 8).is_empty());
    }

    #[test]
    fn every_project_entry_but_scenery_near_a_point_has_a_picture_key() {
        assert_eq!(PicKey::of(&Thing::Model { pack: 909, object: 4 }, 1), Some(PicKey::Model(909, 4)));
        assert_eq!(PicKey::of(&Thing::Character { region: 910, ordinal: 3 }, 1), Some(PicKey::Character(910, 3)));
        assert_eq!(PicKey::of(&Thing::Item { id: 98 }, 934), Some(PicKey::Item(98, 934)));
        // A kit piece (part 56): one piece of a world's scenery; a copy of the pieces near a point has none.
        assert_eq!(PicKey::of(&Thing::Scenery { pack: 909, tree: 0, leaf: 1, piece: 2 }, 1), Some(PicKey::Scenery(909, 0, 1, 2)));
        assert_eq!(PicKey::of(&Thing::SceneryNear { pack: 909, at: [1.0, 2.0], radius: 3.0, walls: None }, 1), None);
    }
}
