//! The map picture of one of the user's worlds (docs/EDITOR-ROADMAP.md part 51, this build's own): a picture of the
//! world taken by the app in play, straight down from above it with the HUD and the hero hidden, cut to the part of
//! the world it shows at the map page's 512 x 448 (SPEC-0051 section 1's picture size) and kept in the user's levels
//! folder as `<pack>.map.png`, with `<pack>.map.txt` saying which part that is (`neopets_sim::campaign::map_rect_text`).
//! The world's map page draws it as the game's pages draw an area's picture (menus.rs `user_map_draws`). Nothing of it
//! is committed: it is made from the user's ISO and levels on the user's machine.

use crate::dev_menu::DevMenu;
use crate::orbit::Orbit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// The editor's Map picture (level_editor.rs `map_picture`): a picture of the world the hero is in, asked for once the
/// editor has closed and the game plays.
pub static WANTED: AtomicBool = AtomicBool::new(false);

/// Frames the view is held straight down before the picture is taken (the world drawn for the new view).
const HOLD: u32 = 20;
/// The most frames a picture is waited for after it is asked for.
const LONGEST: u32 = 300;
/// The picture's size (the map page's).
const SIZE: [usize; 2] = [512, 448];

#[derive(Resource, Default)]
pub struct MapShot {
    run: Option<Run>,
    /// The last picture's outcome, for the level script and the editor (taken when read).
    pub said: Option<String>,
    /// The editor asked for it (its outcome is shown as a toast).
    toast: bool,
}

struct Run {
    pack: u32,
    rect: [f32; 4],
    ground: f32,
    frames: u32,
    asked: bool,
    done: Arc<Mutex<Option<String>>>,
    hud_was: bool,
    panel_was: bool,
    heroes_were: Vec<(Entity, Visibility)>,
}

impl MapShot {
    /// A map picture of the user's world the hero is in: of `rect` (x0 z0 x1 z1), or of its pieces and start
    /// (`Play::map_shot_rect`). Returns what was asked for.
    pub fn ask(&mut self, play: &crate::play::Play, rect: Option<[f32; 4]>) -> String {
        let pack = play.edit_pack();
        if !crate::play::quests::is_user_world(pack) {
            return format!("World {pack} isn't one of the user's: only their worlds get map pictures");
        }
        if self.run.is_some() {
            return "A map picture is being taken".into();
        }
        let (auto, ground) = play.map_shot_rect(pack);
        let rect = rect.map(|r| neopets_sim::campaign::page_rect([r[0], r[1]], [r[2], r[3]])).unwrap_or(auto);
        self.run = Some(Run { pack, rect, ground, frames: 0, asked: false, done: Arc::default(), hud_was: false, panel_was: false, heroes_were: Vec::new() });
        format!("map picture of world {pack} asked for: x {:.1} to {:.1}, z {:.1} to {:.1}", rect[0], rect[2], rect[1], rect[3])
    }

    pub fn busy(&self) -> bool {
        self.run.is_some()
    }
}

/// The picture being taken: the HUD, the play-test panel, the editor's play note, the toasts and the hero hidden, the play camera straight down over the rect's middle, high
/// enough to see all of it (+x to the right, +z down the picture), then the window's picture, cut and saved.
#[allow(clippy::type_complexity)]
pub fn map_shot(
    mut commands: Commands,
    mut shot: ResMut<MapShot>,
    mut dev: ResMut<DevMenu>,
    mut cameras: Query<(&mut Transform, &Camera, &Projection), With<Orbit>>,
    mut heroes: Query<(Entity, &mut Visibility), With<crate::HeroRoot>>,
    mut hints: Query<&mut Visibility, (With<crate::level_editor::ui::PlayHint>, Without<crate::HeroRoot>)>,
    mut panel: ResMut<crate::level_editor::test_panel::TestPanel>,
    mut state: Option<ResMut<crate::PlayState>>,
) {
    if shot.run.is_none() && !dev.editor_open && WANTED.load(Ordering::Relaxed) {
        if let Some(s) = state.as_ref() {
            WANTED.store(false, Ordering::Relaxed);
            let said = shot.ask(&s.play, None);
            shot.toast = true;
            info!("{said}");
        }
    }
    let Some(run) = shot.run.as_mut() else { return };
    let finished = run.done.lock().ok().and_then(|mut d| d.take()).or_else(|| (run.frames > LONGEST).then(|| "The map picture wasn't taken (the window gave no picture)".to_string()));
    if let Some(said) = finished {
        dev.debug.hide_hud = run.hud_was;
        panel.hidden = run.panel_was;
        for (e, mut v) in &mut heroes {
            if let Some((_, was)) = run.heroes_were.iter().find(|(k, _)| *k == e) {
                *v = *was;
            }
        }
        if let Some(s) = state.as_mut() {
            s.play.world.read_map_picture();
        }
        info!("{said}");
        if std::mem::take(&mut shot.toast) {
            dev.toast = Some((said.clone(), 300));
        }
        shot.said = Some(said);
        shot.run = None;
        return;
    }
    if run.frames == 0 {
        run.hud_was = dev.debug.hide_hud;
        run.panel_was = panel.hidden;
        run.heroes_were = heroes.iter().map(|(e, v)| (e, *v)).collect();
        dev.toast = None;
    }
    run.frames += 1;
    dev.debug.hide_hud = true;
    panel.hidden = true;
    for mut v in &mut hints {
        *v = Visibility::Hidden;
    }
    for (_, mut v) in &mut heroes {
        *v = Visibility::Hidden;
    }
    let Some((mut t, camera, projection)) = cameras.iter_mut().find(|(_, c, _)| c.is_active) else { return };
    let fov = match projection {
        Projection::Perspective(p) => p.fov,
        _ => std::f32::consts::FRAC_PI_4,
    };
    let aspect = camera.logical_viewport_size().map_or(16.0 / 9.0, |s| s.x / s.y.max(1.0));
    let (w, h) = (run.rect[2] - run.rect[0], run.rect[3] - run.rect[1]);
    let tan = (fov * 0.5).tan().max(1e-3);
    let height = ((h * 0.5) / tan).max((w * 0.5) / (tan * aspect)) * 1.04;
    let middle = Vec3::new((run.rect[0] + run.rect[2]) * 0.5, run.ground + height, (run.rect[1] + run.rect[3]) * 0.5);
    *t = Transform::from_translation(middle).looking_to(Vec3::NEG_Y, Vec3::NEG_Z);
    if run.frames < HOLD || run.asked {
        return;
    }
    run.asked = true;
    // The rect's corners on the ground, as fractions of the window.
    let gt = GlobalTransform::from(*t);
    let size = camera.logical_target_size().unwrap_or(Vec2::ONE).max(Vec2::ONE);
    let corner = |x: f32, z: f32| camera.world_to_viewport(&gt, Vec3::new(x, run.ground, z)).ok().map(|p| p / size);
    let (Some(a), Some(b)) = (corner(run.rect[0], run.rect[1]), corner(run.rect[2], run.rect[3])) else {
        if let Ok(mut d) = run.done.lock() {
            *d = Some("The map picture's corners are out of the view".into());
        }
        return;
    };
    let cut = [a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y)];
    let (done, pack, rect) = (run.done.clone(), run.pack, run.rect);
    commands.spawn(Screenshot::primary_window()).observe(move |e: On<ScreenshotCaptured>| {
        let said = save(pack, rect, cut, &e.image);
        if let Ok(mut d) = done.lock() {
            *d = Some(said);
        }
    });
}

/// The window's picture cut to `cut` (fractions of it: left, top, right, bottom), shrunk to the page's size by
/// averaging, and saved with its side file.
fn save(pack: u32, rect: [f32; 4], cut: [f32; 4], image: &Image) -> String {
    let Ok(picture) = image.clone().try_into_dynamic() else { return "The window's picture couldn't be read".into() };
    let src = picture.to_rgba8();
    let (sw, sh) = (src.width() as usize, src.height() as usize);
    let raw = src.as_raw();
    let (x0, y0, x1, y1) = (cut[0].clamp(0.0, 1.0) * sw as f32, cut[1].clamp(0.0, 1.0) * sh as f32, cut[2].clamp(0.0, 1.0) * sw as f32, cut[3].clamp(0.0, 1.0) * sh as f32);
    if x1 - x0 < 8.0 || y1 - y0 < 8.0 {
        return "The map picture's part of the window is too small".into();
    }
    let [w, h] = SIZE;
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        let (fy0, fy1) = (y0 + (y1 - y0) * y as f32 / h as f32, y0 + (y1 - y0) * (y + 1) as f32 / h as f32);
        let (ry0, ry1) = ((fy0.floor() as usize).min(sh - 1), (fy1.ceil() as usize).clamp(fy0.floor() as usize + 1, sh));
        for x in 0..w {
            let (fx0, fx1) = (x0 + (x1 - x0) * x as f32 / w as f32, x0 + (x1 - x0) * (x + 1) as f32 / w as f32);
            let (rx0, rx1) = ((fx0.floor() as usize).min(sw - 1), (fx1.ceil() as usize).clamp(fx0.floor() as usize + 1, sw));
            let mut sum = [0u32; 3];
            let mut n = 0u32;
            for sy in ry0..ry1 {
                for sx in rx0..rx1 {
                    let i = (sy * sw + sx) * 4;
                    for k in 0..3 {
                        sum[k] += raw[i + k] as u32;
                    }
                    n += 1;
                }
            }
            let o = (y * w + x) * 4;
            for k in 0..3 {
                rgba[o + k] = (sum[k] / n.max(1)) as u8;
            }
            rgba[o + 3] = 255;
        }
    }
    let png = crate::play::campaign::map_png(pack);
    let saved = crate::rgba_image(w as u32, h as u32, rgba).try_into_dynamic().map_err(|e| e.to_string()).and_then(|d| d.to_rgb8().save(&png).map_err(|e| e.to_string()));
    if let Err(e) = saved {
        return format!("The map picture couldn't be saved to {}: {e}", png.display());
    }
    let txt = crate::play::campaign::map_txt(pack);
    if let Err(e) = std::fs::write(&txt, neopets_sim::campaign::map_rect_text(rect)) {
        return format!("The map picture's side file couldn't be saved to {}: {e}", txt.display());
    }
    format!("map picture of world {pack} saved to {} ({w} x {h}, from {:.0} x {:.0} of the window's {sw} x {sh}; x {:.1} to {:.1}, z {:.1} to {:.1})", png.display(), x1 - x0, y1 - y0, rect[0], rect[2], rect[1], rect[3])
}
