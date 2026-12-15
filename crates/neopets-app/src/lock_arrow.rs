//! The Strafe lock-on mod's arrow (this build's own, not in the original game; the user's request
//! of 2026-12-15): a flat arrow pointing down over the enemy a player has locked onto with L2
//! (neopets-sim lock_on.rs, play.rs `lock_on_step`), in that player's colour (coop.rs
//! `TAG_COLOURS`), bobbing a little. Each part of a split screen shows its own player's arrow;
//! online, each window shows its own player's (the joiner's lock comes from the host). The arrow
//! picture is drawn here in code, from no game data.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::coop::{on_screen, view_rect, PlayerCam, TAG_COLOURS};
use crate::PlayState;

/// The arrow's size on the screen, in pixels.
pub const WIDTH: f32 = 40.0;
pub const HEIGHT: f32 = 34.0;
/// How far above the top of the enemy's body the arrow's point sits (world units).
const ABOVE: f32 = 0.6;
/// The bob: its height in pixels and its period in seconds.
const BOB: f32 = 4.0;
const BOB_SECONDS: f32 = 0.9;

/// One arrow of the pool.
#[derive(Component)]
pub struct LockArrow;

/// The arrow picture, made once.
#[derive(Resource)]
pub struct ArrowPicture(pub Handle<Image>);

/// The arrow's pixels (RGBA, `w` by `h`): a white triangle pointing down with a dark outline,
/// so that its tint is the player's colour and it shows on light ground too.
pub fn arrow_pixels(w: u32, h: u32) -> Vec<u8> {
    let mut px = vec![0u8; (w * h * 4) as usize];
    let (wf, hf) = (w as f32, h as f32);
    // The triangle's corners (pixel units): the top edge and the point at the bottom.
    let (a, b, c) = ([1.0, 1.0], [wf - 1.0, 1.0], [wf / 2.0, hf - 1.0]);
    // Signed distance (in pixels, inside negative) to the triangle's edges.
    let edge = |p: [f32; 2], s: [f32; 2], e: [f32; 2]| {
        let (dx, dy) = (e[0] - s[0], e[1] - s[1]);
        let l = dx.hypot(dy);
        ((p[0] - s[0]) * dy - (p[1] - s[1]) * dx) / l
    };
    for y in 0..h {
        for x in 0..w {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            // Corners are listed clockwise on the screen (y down): inside, every edge is negative.
            let d = edge(p, a, b).max(edge(p, b, c)).max(edge(p, c, a));
            let (shade, alpha) = if d <= -2.5 {
                (255.0, 1.0)
            } else if d <= -1.5 {
                // The edge of the white into the outline.
                let t = -1.5 - d;
                (40.0 + 215.0 * t, 1.0)
            } else if d <= 0.0 {
                (40.0, 1.0)
            } else if d < 1.0 {
                (40.0, 1.0 - d)
            } else {
                continue;
            };
            let k = ((y * w + x) * 4) as usize;
            let s = shade.clamp(0.0, 255.0) as u8;
            px[k..k + 4].copy_from_slice(&[s, s, s, (alpha * 255.0) as u8]);
        }
    }
    px
}

/// Startup: the arrow picture.
pub fn make_picture(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let (w, h) = (WIDTH as u32, HEIGHT as u32);
    let mut image = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, arrow_pixels(w, h), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    image.sampler = bevy::image::ImageSampler::linear();
    commands.insert_resource(ArrowPicture(images.add(image)));
}

/// Where a locked enemy's arrow points: over the top of its body in its pose now (its hurt
/// shapes), else its place plus its body's height.
fn head_of(p: &crate::play::Play, id: u64) -> Option<Vec3> {
    let c = p.characters.iter().find(|c| c.id == id && c.dying.is_none())?;
    let top = c.hurt_top().unwrap_or(c.position[1] + c.row.map_or(3.5, |r| r.height));
    Some(Vec3::new(c.position[0], top + ABOVE, c.position[2]))
}

/// Each frame (in play, no cutscene): over the enemy each player on this screen has locked, an
/// arrow in its colour, in that player's part of the screen.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn lock_arrows(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    menu: Option<Res<crate::menu_view::Menu>>,
    settings: Res<crate::display::DisplaySettings>,
    picture: Option<Res<ArrowPicture>>,
    time: Res<Time>,
    mains: Query<(&Camera, &GlobalTransform), (With<Camera3d>, With<crate::orbit::Orbit>, Without<PlayerCam>)>,
    seconds: Query<(&Camera, &GlobalTransform, &PlayerCam)>,
    scene_views: Query<&Node, (With<crate::display::SceneView>, Without<LockArrow>)>,
    mut arrows: Query<(&mut Node, &mut ImageNode, &mut Visibility), (With<LockArrow>, Without<crate::display::SceneView>)>,
) {
    let Some(picture) = picture else { return };
    let mut want: Vec<(f32, f32, usize)> = Vec::new();
    let in_play = menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY);
    let scene = scene_views.iter().next().and_then(|n| match (n.left, n.top, n.width, n.height) {
        (Val::Px(l), Val::Px(t), Val::Px(w), Val::Px(h)) => Some((l, t, w, h)),
        _ => None,
    });
    if let (Some(play), Some((left, top, width, height)), true) = (play.as_ref(), scene, in_play) {
        let p = &play.play;
        let scene_on = p.cut.is_some_and(|c| c.state != 0) || (p.net_follow && p.net_cut.is_some());
        let paused = p.menu_open && !p.net_follow && !p.coop_remote;
        if !scene_on && !paused {
            // Every player's lock and number: player 1 (this window's own, or the host's
            // online), then the others.
            let mut locks = vec![(p.player.lock_on.target, 1)];
            locks.extend(p.others.iter().enumerate().map(|(i, o)| (o.lock_on.target, p.player_number(i))));
            let n = on_screen(p);
            let side = settings.coop_split == 1;
            for v in 0..n {
                let own = if n == 1 { if p.net_follow { 1 } else { 0 } } else { v };
                let Some(&(Some(id), number)) = locks.get(own) else { continue };
                let Some(head) = head_of(p, id) else { continue };
                let cam = if v == 0 { mains.iter().next() } else { seconds.iter().find(|(_, _, c)| c.0 == v - 1).map(|(c, g, _)| (c, g)) };
                let (Some((cam, at)), Some(r)) = (cam, view_rect(n, side, v)) else { continue };
                let (rx, ry, rw, rh) = (left + width * r[0] as f32 / 2.0, top + height * r[1] as f32 / 2.0, width * r[2] as f32 / 2.0, height * r[3] as f32 / 2.0);
                let Some(ndc) = cam.world_to_ndc(at, head) else { continue };
                if ndc.z <= 0.0 || ndc.z > 1.0 || ndc.x.abs() > 1.0 || ndc.y.abs() > 1.0 {
                    continue;
                }
                want.push((rx + (ndc.x + 1.0) * 0.5 * rw, ry + (1.0 - ndc.y) * 0.5 * rh, number));
            }
        }
    }
    let have = arrows.iter().count();
    for _ in have..want.len() {
        commands.spawn((
            ImageNode::new(picture.0.clone()),
            Node { position_type: PositionType::Absolute, width: Val::Px(WIDTH), height: Val::Px(HEIGHT), ..default() },
            GlobalZIndex(5),
            Visibility::Hidden,
            LockArrow,
        ));
    }
    let bob = BOB * (0.5 - 0.5 * (time.elapsed_secs() * std::f32::consts::TAU / BOB_SECONDS).cos());
    for (k, (mut node, mut image, mut vis)) in arrows.iter_mut().enumerate() {
        match want.get(k) {
            Some(&(x, y, number)) => {
                let colour = TAG_COLOURS[(number - 1).min(3)];
                if image.color != colour {
                    image.color = colour;
                }
                // The point at (x, y), raised by the bob.
                let (l, t) = (Val::Px(x - WIDTH / 2.0), Val::Px(y - HEIGHT - bob));
                if node.left != l || node.top != t {
                    (node.left, node.top) = (l, t);
                }
                if *vis != Visibility::Visible {
                    *vis = Visibility::Visible;
                }
            }
            None => {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture: the middle of the top row's inside is white and solid, the corners outside the
    /// triangle are clear, the point is near the bottom middle, and the edges are dark.
    #[test]
    fn the_arrow_points_down_with_an_outline() {
        let (w, h) = (28, 24);
        let px = arrow_pixels(w, h);
        let at = |x: u32, y: u32| {
            let k = ((y * w + x) * 4) as usize;
            [px[k], px[k + 1], px[k + 2], px[k + 3]]
        };
        assert_eq!(at(14, 6), [255, 255, 255, 255]);
        assert_eq!(at(0, h - 1)[3], 0);
        assert_eq!(at(w - 1, h - 1)[3], 0);
        assert!(at(14, h - 3)[3] > 200);
        assert!(at(14, 1)[0] < 120 && at(14, 1)[3] > 200, "{:?}", at(14, 1));
    }
}
