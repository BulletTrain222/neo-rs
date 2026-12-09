//! The Whinny races mod's betting screen (play/race.rs; the user's request of 2026-12-09; this
//! build's own art, from no spec): a box in the middle of the screen while it is open, with the
//! Whinny picked in its colour, the three bets and what each pays back, the purse, and the
//! buttons. Play's own input moves the picks (`race_input`); this only draws them.
use bevy::prelude::*;

use crate::PlayState;
use neopets_sim::race::{Bet, STAKE};

#[derive(Component)]
pub struct BetScreen;

/// The racetrack's cliffs and pines round its edge (play/race.rs `EDGE_LOOKS`).
#[derive(Component)]
pub struct RaceEdge;

/// Each frame: while the hero is in the racetrack, its edge: each strip of the disc's scenery in `EDGE_LOOKS` read
/// once and bent round the oval in `EDGE_STRETCHES` stretches (play/race.rs `bend_points`); gone when the hero
/// leaves.
#[allow(clippy::too_many_arguments)]
pub fn sync_race_edge(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    archive: Option<ResMut<crate::Archive>>,
    mut store: ResMut<crate::added_view::AddedModels>,
    edges: Query<Entity, With<RaceEdge>>,
    mut built: Local<bool>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
) {
    use crate::play::race;
    let here = play.as_ref().is_some_and(|p| p.play.world.pack == race::RACE_WORLD);
    if here == *built {
        return;
    }
    if !here {
        for e in &edges {
            commands.entity(e).despawn();
        }
        *built = false;
        return;
    }
    let Some(mut archive) = archive else { return };
    *built = true;
    for (pack, [tree, leaf, piece], bend) in race::EDGE_LOOKS {
        let look = crate::added_view::Look::Scenery(pack, neopets_sim::level_edit::SceneryKey { tree, leaf, piece });
        let Some(source) = store.load_scenery(&mut archive, look) else {
            warn!("Whinny races: world {pack} has no scenery piece {tree} {leaf} {piece} for the racetrack's edge");
            continue;
        };
        let points: Vec<[f32; 3]> = source.model.parts.iter().flat_map(|p| p.positions.iter().copied()).collect();
        for k in 0..race::EDGE_STRETCHES {
            let Some(bent) = race::bend_points(&points, k, bend) else { continue };
            let mut m = (*source.model).clone();
            let mut it = bent.into_iter();
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for p in &mut m.parts {
                let n = p.positions.len();
                for (i, (q, normal)) in it.by_ref().take(n).enumerate() {
                    p.positions[i] = q;
                    if let Some(v) = p.normals.get_mut(i) {
                        *v = normal;
                    }
                    lo = lo.min(Vec3::from(q));
                    hi = hi.max(Vec3::from(q));
                }
            }
            (m.min, m.max) = (lo.to_array(), hi.to_array());
            crate::added_view::spawn_model(&mut commands, (Transform::IDENTITY, Visibility::Visible, RaceEdge), &m, &mut meshes, &mut materials, &mut pass1_materials, &mut images);
        }
    }
}

/// The colours' swatches on the screen (the racers' coats are recoloured from the disc's).
const SWATCH: [[f32; 3]; 6] = [[0.9, 0.2, 0.2], [0.25, 0.45, 0.95], [0.25, 0.8, 0.3], [0.6, 0.3, 0.9], [1.0, 0.45, 0.75], [0.95, 0.95, 0.95]];

/// The betting screen's canvas: its root entity, and where the game's 512 by 448 canvas lies in the window (its
/// corner and scale).
struct Canvas {
    root: Entity,
    at: (f32, f32),
    scale: f32,
}

impl Canvas {
    /// A picture of the disc's art with its top-left at canvas (x, y), scaled as the canvas.
    fn put(&self, commands: &mut Commands, images: &mut Assets<Image>, img: Option<neopets_data::texture::Image>, x: i32, y: i32) {
        let Some(img) = img else { return };
        let (iw, ih) = (img.width, img.height);
        let handle = images.add(crate::rgba_image(iw, ih, img.rgba));
        let e = commands.spawn((self.node(x, y, iw as f32, ih as f32), ImageNode::new(handle))).id();
        commands.entity(self.root).add_child(e);
    }

    /// An absolute node at canvas (x, y), `w` by `h` canvas units.
    fn node(&self, x: i32, y: i32, w: f32, h: f32) -> Node {
        let s = self.scale;
        Node { position_type: PositionType::Absolute, left: px(self.at.0 + x as f32 * s), top: px(self.at.1 + y as f32 * s), width: px(w * s), height: px(h * s), ..default() }
    }
}

/// Each frame: the screen built again when what it shows changes (or the window's size or the button pictures), and
/// gone when it closes. It is drawn as the game draws its own boxes (report 376: "I want the menu to look like it came
/// from the original game"): the dialogue box's frame (front-end sprite 0x19, nine-sliced as SPEC-0022's box), its
/// fonts and colours (the box words: the title and the picked bet in the name's colour, the lines in the body's, the
/// prompts in font 1 in the prompt's), the Neopoints glyph ('$', character 36) and the button pictures of its Yes/No
/// prompt (0x79 for Circle, 0x78 for Triangle), on the game's 512 by 448 canvas scaled to the window. The layout is
/// this build's own.
#[allow(clippy::too_many_arguments)]
pub fn show_bet_screen(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    menu: Option<Res<crate::menu_view::Menu>>,
    art: Option<Res<crate::hud_view::HudArt>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
    screens: Query<Entity, With<BetScreen>>,
    mut last: Local<Option<(usize, usize, i32, u32, u32, u32)>>,
) {
    // Not over a menu page.
    let playing = menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY);
    let window = windows.iter().next().map(|w| (w.width(), w.height()));
    let screen = play.as_ref().filter(|_| playing).and_then(|p| p.play.race_screen());
    let now = match (screen, window, art.as_ref()) {
        (Some((k, b, purse)), Some((ww, wh)), Some(a)) => Some((k, b, purse, ww as u32, wh as u32, a.style)),
        _ => None,
    };
    if now == *last {
        return;
    }
    *last = now;
    for e in &screens {
        commands.entity(e).despawn();
    }
    let (Some((k, b, purse, _, _, _)), Some((ww, wh)), Some(art), Some(play)) = (now, window, art, play) else { return };
    let crate::hud_view::HudArtParts { f, mem } = art.parts();
    let w = &play.play.box_words;
    let scale = (ww / 512.0).min(wh / 448.0);
    let root = commands.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, GlobalZIndex(950), BetScreen)).id();
    let cv = Canvas { root, at: ((ww - 512.0 * scale) / 2.0, (wh - 448.0 * scale) / 2.0), scale };
    let images = &mut *images;
    let h = f.fonts.first().map_or(21, |ft| ft.line_height());
    let measure = |font: usize, t: &str| f.fonts.get(font).map_or(0, |ft| ft.measure(t.as_bytes(), -1));
    // A line of font `font` with its baseline at canvas y `base`.
    let line = |commands: &mut Commands, images: &mut Assets<Image>, font: usize, t: &str, x: i32, base: i32, colour: [u8; 4]| {
        if let Some((img, b)) = f.text_image(mem, font, t.as_bytes(), -1, colour) {
            cv.put(commands, images, Some(img), x, base - b);
        }
    };
    // The box: a title row, the Whinny, the three bets, the purse, and the prompts. (Font 0 has no '<' or '>'.)
    let (bw, bh) = (400, 6 * h + 72);
    let (x0, y0) = (256 - bw / 2, 214 - bh / 2);
    cv.put(&mut commands, images, f.key(0x19).and_then(|n| f.nine_slice(mem, n, bw as u32, bh as u32, [15, 28, 14, 26])), x0, y0);
    let (left, right) = (x0 + 26, x0 + bw - 26);
    let row = |i: i32| y0 + 34 + h * i + if i > 0 { 6 } else { 0 };
    line(&mut commands, images, 0, &format!("Whinny Races: {STAKE}$ a bet"), left, row(0), w.name_colour);
    // The Whinny, its colour and its name.
    let name = crate::play::race::NAMES[k];
    let label = "Whinny:";
    let lw = measure(0, label);
    line(&mut commands, images, 0, label, left, row(1), w.body_colour);
    line(&mut commands, images, 0, name, left + lw + 34, row(1), w.name_colour);
    let c = SWATCH[k];
    let sw = 14.0;
    let mut swatch = cv.node(left + lw + 12, row(1) - h / 2 - 3, sw, sw);
    swatch.border_radius = BorderRadius::all(px(sw * scale / 2.0));
    let e = commands.spawn((swatch, BackgroundColor(Color::srgb(c[0], c[1], c[2])))).id();
    commands.entity(root).add_child(e);
    // The bets: the picked one in the name's colour, the others in the body's; what each pays back at the right.
    for (i, bet) in Bet::ALL.iter().enumerate() {
        let picked = i == b;
        let colour = if picked { w.name_colour } else { w.body_colour };
        let what = match bet {
            Bet::Win => "1st",
            Bet::Place => "1st or 2nd",
            Bet::Show => "1st to 3rd",
        };
        let y = row(2 + i as i32);
        line(&mut commands, images, 0, &format!("{} ({what})", bet.name()), left, y, colour);
        let pays = format!("{}$", bet.pays());
        line(&mut commands, images, 0, &pays, right - measure(0, &pays), y, colour);
    }
    let have = format!("You have {purse}$");
    line(&mut commands, images, 0, &have, right - measure(0, &have), row(5), w.body_colour);
    // The prompts, as the dialogue box's Yes/No row (an icon centred on a point, its label after it): Circle bets,
    // Triangle backs out; the arrows' use at the left.
    let py = row(5) + 28;
    for (key, label, x) in [(0x79, "Bet", right - 50), (0x78, "Back", right - 136)] {
        cv.put(&mut commands, images, f.key(key).and_then(|n| f.sprite_image(mem, n, 32, 32)), x - 16, py - 16);
        line(&mut commands, images, 1, label, x + 18, py + 6, w.prompt_colour);
    }
    line(&mut commands, images, 1, "Arrows: Whinny, bet", left, py + 6, w.body_colour);
}
