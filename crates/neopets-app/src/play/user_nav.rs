//! A user's own flat world's navigation meshes (docs/EDITOR-ROADMAP.md part 42). They are this build's own, made from
//! the user's pieces (its floor, hills and sculpted ground, rocks, solids and steps, deep water) by
//! `neopets_sim::navbuild`, not read from the disc; they are put in the world's `navmeshes`, where the townsfolk and
//! the enemies find and walk them by the game's own rules (SPEC-0056, SPEC-0038 Navmesh pick).
//!
//! They are made again when the pieces they are made from change (the editor's changes are applied, the file saved
//! or read): in the background, so a drag isn't held up, and put in when done, unless the pieces have changed again.
//! Entering a world waits a little for its meshes, so that walkers start with them.

use super::{Play, World};
use neopets_sim::navbuild::{Built, Source};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long entering a world waits for its meshes before going on without them (they come when done).
pub const ENTER_WAIT: Duration = Duration::from_secs(3);

/// The last meshes made, with their world and what they were made from: a world entered again, or played from the
/// editor, finds its meshes made.
static MADE: Mutex<Option<(u32, Source, Arc<Built>, u64)>> = Mutex::new(None);

/// A build: what it is of, and where its meshes come back (behind a lock, as the world is shared between the app's
/// systems).
struct Job {
    want: u64,
    back: Mutex<Receiver<(Arc<Built>, u64)>>,
}

/// A user's flat world's meshes: what they are to be made from, what they were made from, and the build under way.
#[derive(Default)]
pub struct UserNav {
    /// What the world's pieces make its meshes from now (set by `apply_edits`); None but in a user's flat world.
    wanted: Option<Source>,
    /// Counts the changes of `wanted`.
    want: u64,
    /// The `want` the world's meshes were made for.
    made: u64,
    /// Counts the meshes put in (a walker's mesh number means nothing after a change).
    pub generation: u64,
    /// The meshes' line (`Built::summary`) and how many milliseconds they took to make.
    pub summary: String,
    pub millis: u64,
    job: Option<Job>,
}

impl UserNav {
    /// Whether this world's meshes are its own (a user's flat world's).
    pub fn active(&self) -> bool {
        self.wanted.is_some()
    }

    /// Whether the meshes are made from the pieces as they are now.
    pub fn ready(&self) -> bool {
        self.wanted.is_none() || self.made == self.want
    }

    /// What the meshes are made from now.
    pub fn set(&mut self, s: Option<Source>) {
        if s != self.wanted {
            self.wanted = s;
            self.want += 1;
        }
    }
}

impl World {
    /// The ground under a walker, its motion tick's probe (`Walker::motion_tick`): the level's ground grid; in a user's
    /// flat world what the hero walks on there (its hills and sculpted ground, rocks, the solids' tops and the added
    /// models' floors), so that walkers go up and down them; else the floor at 0.
    pub fn walker_ground(&self, x: f32, z: f32, c: f32) -> (f32, [f32; 3]) {
        if let Some(g) = &self.ground {
            return g.probe_normal(x, z, c);
        }
        if self.user_nav.active() {
            let h = self.probe(x, z, c);
            if h.found {
                return (h.height, h.normal);
            }
        }
        (0.0, super::UP)
    }

    /// The meshes made again where the pieces changed: a finished build put in (true), or a build started. With `wait`,
    /// up to that long for it.
    pub fn nav_update(&mut self, wait: Option<Duration>) -> bool {
        let pack = self.pack;
        let nav = &mut self.user_nav;
        let Some(src) = nav.wanted.clone() else { return false };
        if nav.made == nav.want {
            return false;
        }
        if nav.job.is_none() {
            // Made already (this world entered again).
            let cached = MADE.lock().ok().and_then(|m| m.as_ref().filter(|(p, s, ..)| *p == pack && *s == src).map(|(_, _, b, ms)| (b.clone(), *ms)));
            if let Some((b, ms)) = cached {
                let want = nav.want;
                self.install(want, &b, ms);
                return true;
            }
            let (tx, back) = mpsc::channel();
            let want = nav.want;
            std::thread::spawn(move || {
                let t = Instant::now();
                let b = Arc::new(src.build());
                let ms = t.elapsed().as_millis() as u64;
                if let Ok(mut m) = MADE.lock() {
                    *m = Some((pack, src, b.clone(), ms));
                }
                let _ = tx.send((b, ms));
            });
            nav.job = Some(Job { want, back: Mutex::new(back) });
        }
        let Some(job) = &nav.job else { return false };
        let got = match (wait, job.back.lock()) {
            (_, Err(_)) => Err(true),
            (Some(d), Ok(back)) => back.recv_timeout(d).map_err(|e| e == RecvTimeoutError::Disconnected),
            (None, Ok(back)) => back.try_recv().map_err(|e| e == TryRecvError::Disconnected),
        };
        let want = job.want;
        match got {
            Ok((b, ms)) => {
                nav.job = None;
                if want == nav.want {
                    self.install(want, &b, ms);
                    return true;
                }
                // The pieces changed while it was made: the next look starts again.
                false
            }
            Err(gone) => {
                if gone {
                    // The build failed: not tried again until the pieces change.
                    nav.job = None;
                    nav.made = want;
                    nav.summary = "the build failed".into();
                }
                false
            }
        }
    }

    fn install(&mut self, want: u64, b: &Built, ms: u64) {
        self.navmeshes = b.meshes.clone();
        let nav = &mut self.user_nav;
        nav.made = want;
        nav.generation += 1;
        nav.summary = b.summary();
        nav.millis = ms;
    }
}

impl Play {
    /// The worlds' own meshes made again where their pieces changed (`World::nav_update`); the walkers in a world whose
    /// meshes were put in find theirs again (the townsfolk's first pick, SPEC-0056; the enemies', SPEC-0038).
    pub fn user_nav_step(&mut self, wait: Option<Duration>) {
        let mut changed = Vec::new();
        if self.world.nav_update(wait) {
            changed.push(self.world.pack);
        }
        if let Some(o) = self.other.as_mut() {
            if o.nav_update(None) {
                changed.push(o.pack);
            }
        }
        for c in self.characters.iter_mut().filter(|c| changed.contains(&c.pack)) {
            c.meshed = false;
            if let Some(wk) = c.walker.as_mut() {
                wk.assign_mesh(None, &[]);
            }
        }
    }

    /// A script's `nav walkers`: each character of the current world that walks by a mesh, where it is, and its mesh
    /// and triangle there (or none).
    pub fn nav_walkers(&self) -> Vec<String> {
        let pack = self.world.pack;
        self.characters
            .iter()
            .filter(|c| c.pack == pack && !c.inactive)
            .filter_map(|c| {
                let wk = c.walker.as_ref()?;
                let p = c.position;
                let on = match (wk.mesh, wk.triangle()) {
                    (Some(m), Some(t)) => format!("mesh {m} triangle {t}"),
                    (Some(m), None) => format!("mesh {m} off it"),
                    _ => "no mesh".into(),
                };
                Some(format!("walker \"{}\" at {:.2} {:.2} {:.2} {on}", c.name, p[0], p[1], p[2]))
            })
            .collect()
    }
}
