//! The level editor's signs (docs/EDITOR-ROADMAP.md part 50; this build's own piece, `le::Sign`): the user's own words
//! on a board. A sign on its own is this build's plain board on a post, its words drawn on both faces in the game's
//! dialogue font (font 0) as the Readable signs option draws a board's words (sign_text.rs); a sign `on` an added model
//! or scenery copy (a signpost of the disc) puts its words on that model's board, found and replaced as Readable signs
//! finds the boards of the disc's Examine signs, and is drawn in the model's place (sync_added_models leaves the model
//! itself out). Nothing is stored: the font and the models come from the disc at run time.

use crate::added_view::{AddedModels, Look};
use bevy::prelude::*;
use neopets_sim::level_edit::{Place, SIGN_BOARD, SIGN_POST};
use std::collections::HashMap;

/// A sign's root entity: the world it is in and its id.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct SignRoot(pub u32, pub u32);

/// What a sign was built from: its words, its size (a plain board's, as bits) and the model it is on.
#[derive(Clone, PartialEq, Debug)]
pub struct Built {
    text: Vec<u8>,
    size: [u32; 3],
    on: Option<Look>,
}

/// The plain board's look (this build's own): its wood, its post's, the words' colour, the board's thickness and the
/// post's width.
const WOOD: [f32; 3] = [0.45, 0.31, 0.17];
const POST_WOOD: [f32; 3] = [0.32, 0.22, 0.12];
const INK: [u8; 3] = [238, 228, 204];
const THICK: f32 = 0.08;
const POST_WIDTH: f32 = 0.14;
/// How far in front of the board's face its words sit.
const LIFT: f32 = 0.004;

/// The words as the font draws them: plain letters, `\n` a new line, anything else a question mark (as the text box).
fn sign_bytes(t: &str) -> Vec<u8> {
    t.chars().map(|c| if c == '\n' || (' '..='~').contains(&c) { c as u8 } else { b'?' }).collect()
}

/// Each frame: the drawn worlds' signs built when first wanted (once the font is there), placed, and despawned when
/// their world, their words, their size or the model they are on goes or changes.
#[allow(clippy::too_many_arguments)]
pub fn sync_user_signs(
    mut commands: Commands,
    play: Option<Res<crate::PlayState>>,
    mut archive: Option<ResMut<crate::Archive>>,
    art: Option<Res<crate::hud_view::HudArt>>,
    mut store: ResMut<AddedModels>,
    mut roots: Query<(Entity, &SignRoot, &mut Transform, &mut Visibility)>,
    mut built: Local<HashMap<(u32, u32), Built>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut want: HashMap<(u32, u32), (Built, Transform, bool)> = HashMap::new();
    if let Some(p) = play.as_deref().map(|s| &s.play) {
        for w in [Some(&p.world), p.other.as_ref().filter(|_| p.other_drawn())].into_iter().flatten() {
            for (&id, s) in &w.user_signs {
                let text = sign_bytes(&s.text);
                match s.on {
                    Some(m) => {
                        let Some(a) = w.added.get(&m) else { continue };
                        let Some(look) = Look::of(&a.thing) else { continue };
                        let t = Transform::from_matrix(Mat4::from_cols_array(&w.added_posed.get(&m).copied().unwrap_or_else(|| a.place.matrix())));
                        want.insert((w.pack, id), (Built { text, size: [0; 3], on: Some(look) }, t, a.hidden));
                    }
                    None => {
                        let place = Place { size: [1.0; 3], ..s.place };
                        let t = Transform::from_matrix(Mat4::from_cols_array(&place.matrix()));
                        want.insert((w.pack, id), (Built { text, size: s.place.size.map(f32::to_bits), on: None }, t, false));
                    }
                }
            }
        }
    }
    for (e, root, mut t, mut vis) in &mut roots {
        let key = (root.0, root.1);
        match want.get(&key) {
            Some((b, tr, hidden)) if built.get(&key) == Some(b) => {
                if *t != *tr {
                    *t = *tr;
                }
                let v = if *hidden { Visibility::Hidden } else { Visibility::Visible };
                if *vis != v {
                    *vis = v;
                }
            }
            _ => {
                commands.entity(e).despawn();
                built.remove(&key);
            }
        }
    }
    let Some(art) = art else { return };
    let parts = art.parts();
    let font = crate::sign_text::Font { f: parts.f, mem: parts.mem };
    for (key, (b, t, hidden)) in want {
        if built.contains_key(&key) {
            continue;
        }
        let vis = if hidden { Visibility::Hidden } else { Visibility::Visible };
        match b.on {
            None => {
                let size = b.size.map(f32::from_bits);
                spawn_board(&mut commands, (t, vis, SignRoot(key.0, key.1)), size, &b.text, &font, &mut meshes, &mut materials, &mut images);
            }
            Some(look) => {
                let Some(archive) = archive.as_deref_mut() else { continue };
                let source = match look {
                    Look::Model(pack, object) => store.load(archive, pack, object),
                    _ => store.load_scenery(archive, look),
                };
                // Marked built even when there's nothing to draw, so the disc is read once.
                if let Some(source) = source {
                    let mut m = (*source.model).clone();
                    let middle = ((source.lo + source.hi) / 2.0).to_array();
                    let sign = crate::sign_text::Sign { pack: key.0, trigger: key.1 as u16, middle, text: b.text.clone() };
                    let report = crate::sign_text::apply(&mut m, &[sign], &font);
                    if report.is_empty() {
                        warn!("level editor: sign {} of world {} found no board with made-up script on its model", key.1, key.0);
                    }
                    // NEOPETS_TRACE_SIGNS (diagnostic): the boards given a user's sign's words.
                    if crate::envs::var_os("NEOPETS_TRACE_SIGNS").is_some() {
                        println!("USER SIGN {} of world {} on {look:?}: {report:?}", key.1, key.0);
                    }
                    crate::added_view::spawn_model(&mut commands, (t, vis, SignRoot(key.0, key.1)), &m, &mut meshes, &mut materials, &mut pass1_materials, &mut images);
                }
            }
        }
        built.insert(key, b);
    }
}

/// The plain board: a post `SIGN_POST` high and a board `SIGN_BOARD` wide and high on it (each scaled by `size`),
/// facing its +z, with the words on both faces (each read from its own side).
#[allow(clippy::too_many_arguments)]
fn spawn_board(commands: &mut Commands, root: impl Bundle, size: [f32; 3], text: &[u8], font: &crate::sign_text::Font, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    let [sx, sy, sz] = size;
    let (bw, bh, post) = (SIGN_BOARD[0] * sx, SIGN_BOARD[1] * sy, SIGN_POST * sy);
    let thick = THICK * sz;
    let mut wood = |c: [f32; 3]| materials.add(StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), perceptual_roughness: 0.9, reflectance: 0.05, ..default() });
    let (board_wood, post_wood) = (wood(WOOD), wood(POST_WOOD));
    let post_mesh = meshes.add(Cuboid::new(POST_WIDTH * sx, post, POST_WIDTH * sz));
    let board_mesh = meshes.add(Cuboid::new(bw, bh, thick));
    let words = crate::sign_text::draw(font, text, [bw, bh], INK).map(|img| images.add(crate::rgba_image(img.width, img.height, img.rgba)));
    let face = words.map(|img| {
        let quad = meshes.add(Rectangle::new(bw, bh));
        let m = materials.add(StandardMaterial { base_color_texture: Some(img), perceptual_roughness: 0.9, reflectance: 0.05, alpha_mode: AlphaMode::Blend, ..default() });
        (quad, m)
    });
    let middle = post + bh * 0.5;
    commands.spawn(root).with_children(|c| {
        c.spawn((Mesh3d(post_mesh), MeshMaterial3d(post_wood), Transform::from_xyz(0.0, post * 0.5, 0.0)));
        c.spawn((Mesh3d(board_mesh), MeshMaterial3d(board_wood), Transform::from_xyz(0.0, middle, 0.0)));
        if let Some((quad, m)) = face {
            c.spawn((Mesh3d(quad.clone()), MeshMaterial3d(m.clone()), Transform::from_xyz(0.0, middle, thick * 0.5 + LIFT)));
            c.spawn((Mesh3d(quad), MeshMaterial3d(m), Transform::from_xyz(0.0, middle, -(thick * 0.5 + LIFT)).with_rotation(Quat::from_rotation_y(std::f32::consts::PI))));
        }
    });
}
