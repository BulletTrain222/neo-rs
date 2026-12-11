//! A minigame's score and lives on the HUD (docs/EDITOR-ROADMAP.md part 88; this build's own, for minigames: the
//! game's own minigames are fixed code and have no such words). A `counter NAME "LABEL" score` shows value NAME big at
//! the top of the screen, apart from the quest list, with the best the world keeps for it under it; a `counter NAME
//! "LABEL" lives` shows the hero's lives under that. Drawn in the game's own front-end fonts and colours (the dialogue
//! box's name, body and prompt colours) on its 512 by 448 canvas scaled to the window; the layout is this build's own.
use bevy::prelude::*;

use crate::PlayState;

#[derive(Component)]
pub struct ScoreHud;

/// The canvas a screen is drawn on: its root entity, and where the game's 512 by 448 canvas lies in the window (its
/// corner and scale).
pub(crate) struct Canvas {
    pub root: Entity,
    pub at: (f32, f32),
    pub scale: f32,
}

impl Canvas {
    /// A picture of the disc's art with its top-left at canvas (x, y), drawn `times` its size, scaled as the canvas.
    pub fn put(&self, commands: &mut Commands, images: &mut Assets<Image>, img: Option<neopets_data::texture::Image>, x: i32, y: i32, times: f32) {
        let Some(img) = img else { return };
        let (iw, ih) = (img.width, img.height);
        let handle = images.add(crate::rgba_image(iw, ih, img.rgba));
        let e = commands.spawn((self.node(x, y, iw as f32 * times, ih as f32 * times), ImageNode::new(handle))).id();
        commands.entity(self.root).add_child(e);
    }

    /// An absolute node at canvas (x, y), `w` by `h` canvas units.
    pub fn node(&self, x: i32, y: i32, w: f32, h: f32) -> Node {
        let s = self.scale;
        Node { position_type: PositionType::Absolute, left: px(self.at.0 + x as f32 * s), top: px(self.at.1 + y as f32 * s), width: px(w * s), height: px(h * s), ..default() }
    }

    /// The canvas over a window `ww` by `wh`, its root a new full-window node at `z` marked `marker`.
    pub fn new(commands: &mut Commands, ww: f32, wh: f32, z: i32, marker: impl Bundle) -> Canvas {
        let scale = (ww / 512.0).min(wh / 448.0);
        let root = commands.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, GlobalZIndex(z), marker)).id();
        Canvas { root, at: ((ww - 512.0 * scale) / 2.0, (wh - 448.0 * scale) / 2.0), scale }
    }
}

/// The score's number is drawn this many times the font's size.
const SCORE_TIMES: f32 = 2.0;

/// Each frame: the score and lives built again when what they show changes (or the window's size or the button
/// pictures), and gone when nothing shows them, over a menu page, in the level editor or with the HUD hidden.
#[allow(clippy::too_many_arguments)]
pub fn show_score_hud(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    dev: Res<crate::dev_menu::DevMenu>,
    menu: Option<Res<crate::menu_view::Menu>>,
    art: Option<Res<crate::hud_view::HudArt>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
    shown: Query<Entity, With<ScoreHud>>,
    mut last: Local<Option<(Option<(String, String, Option<i32>)>, Option<(String, i32)>, u32, u32, u32)>>,
) {
    let playing = menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY) && !dev.editor_open && !dev.debug.hide_hud;
    let window = windows.iter().next().map(|w| (w.width(), w.height()));
    let now = match (play.as_ref().filter(|_| playing), window, art.as_ref()) {
        (Some(p), Some((ww, wh)), Some(a)) => {
            let (score, lives) = (p.play.hud_score(), p.play.hud_lives());
            (score.is_some() || lives.is_some()).then_some((score, lives, ww as u32, wh as u32, a.style))
        }
        _ => None,
    };
    if now == *last {
        return;
    }
    *last = now.clone();
    for e in &shown {
        commands.entity(e).despawn();
    }
    let (Some((score, lives, _, _, _)), Some((ww, wh)), Some(art), Some(play)) = (now, window, art, play) else { return };
    let crate::hud_view::HudArtParts { f, mem } = art.parts();
    let w = &play.play.box_words;
    let cv = Canvas::new(&mut commands, ww, wh, 890, ScoreHud);
    let images = &mut *images;
    let measure = |font: usize, t: &str| f.fonts.get(font).map_or(0, |ft| ft.measure(t.as_bytes(), -1));
    // A line of font `font`, `times` its size, centred on x 256 with its baseline at canvas y `base`.
    let centred = |commands: &mut Commands, images: &mut Assets<Image>, font: usize, t: &str, base: i32, colour: [u8; 4], times: f32| {
        if let Some((img, b)) = f.text_image(mem, font, t.as_bytes(), -1, colour) {
            let x = 256 - (measure(font, t) as f32 * times / 2.0) as i32;
            cv.put(commands, images, Some(img), x, base - (b as f32 * times) as i32, times);
        }
    };
    let mut y = 30;
    if let Some((label, value, best)) = score {
        centred(&mut commands, images, 1, &label, y, w.name_colour, 1.0);
        y += 34;
        centred(&mut commands, images, 0, &value, y, w.body_colour, SCORE_TIMES);
        y += 18;
        if let Some(b) = best {
            centred(&mut commands, images, 1, &format!("Best: {b}"), y, w.prompt_colour, 1.0);
            y += 18;
        }
        y += 8;
    }
    if let Some((label, n)) = lives {
        centred(&mut commands, images, 0, &format!("{label}: {n}"), y, w.body_colour, 1.0);
    }
}
