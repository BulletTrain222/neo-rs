//! The level editor's quests on the screen, and the user's worlds' floors (docs/LEVEL-EDITOR.md, parts 5 and 6;
//! this build's own feature and art, from no spec). The quest list sits at the top right while the game is played:
//! each quest's name and its step's text (play/quests.rs `quest_lines`), a done quest ticked and greyed for a while
//! and then left off. A "New quest" or "Quest complete" note shows at the top middle for a few seconds.
use bevy::prelude::*;

use crate::PlayState;

/// The quest list's box, its text, and the note's row and text.
#[derive(Component)]
pub struct QuestList;
#[derive(Component)]
pub struct QuestListText;
#[derive(Component)]
pub struct QuestNote;
#[derive(Component)]
pub struct QuestNoteText;

/// How many quests the list shows at most (the newest), and how long a done quest stays on it (seconds of play).
const SHOWN: usize = 5;
const DONE_STAYS: f32 = 8.0;

/// What the list showed last, to rebuild its text only when it changes; and when each done quest was first seen
/// done.
#[derive(Default)]
pub struct Shown {
    text: String,
    note: String,
    done_at: std::collections::HashMap<String, f32>,
}

/// Each frame: the quest list and the note, while a game is played (not over a menu page, in the level editor or
/// with the HUD hidden).
#[allow(clippy::too_many_arguments)]
pub fn show_quests(
    mut commands: Commands,
    time: Res<Time<Real>>,
    play: Option<Res<PlayState>>,
    dev: Res<crate::dev_menu::DevMenu>,
    menu: Option<Res<crate::menu_view::Menu>>,
    mut lists: Query<(Entity, &mut Visibility), (With<QuestList>, Without<QuestNote>)>,
    mut list_text: Query<&mut Text, (With<QuestListText>, Without<QuestNoteText>)>,
    mut notes: Query<(Entity, &mut Visibility), (With<QuestNote>, Without<QuestList>)>,
    mut note_text: Query<&mut Text, (With<QuestNoteText>, Without<QuestListText>)>,
    mut shown: Local<Shown>,
) {
    let now = time.elapsed_secs();
    let playing = play.as_ref().is_some_and(|_| menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY)) && !dev.editor_open && !dev.debug.hide_hud;
    // The list's text: the newest quests, a done one for DONE_STAYS seconds after it was first seen done.
    let mut text = String::new();
    let mut note = String::new();
    if let Some(p) = play.as_ref().filter(|_| playing) {
        let lines = p.play.quest_lines();
        let mut keep = Vec::new();
        for (name, step, done) in lines.iter().rev() {
            if *done {
                let at = *shown.done_at.entry(name.clone()).or_insert(now);
                if now - at > DONE_STAYS {
                    continue;
                }
            } else {
                shown.done_at.remove(name);
            }
            keep.push((name, step, *done));
            if keep.len() == SHOWN {
                break;
            }
        }
        for (k, (name, step, done)) in keep.iter().rev().enumerate() {
            if k > 0 {
                text.push_str("\n\n");
            }
            if *done {
                text.push_str(&format!("[done] {name}"));
            } else {
                text.push_str(name);
                if !step.is_empty() {
                    text.push('\n');
                    text.push_str(step);
                }
            }
        }
        note = p.play.quest_banner_text().unwrap_or("").to_string();
    }
    // The list.
    match lists.iter_mut().next() {
        Some((e, mut v)) => {
            if text.is_empty() {
                if *v != Visibility::Hidden {
                    *v = Visibility::Hidden;
                }
            } else {
                *v = Visibility::Inherited;
                if shown.text != text {
                    if let Some(mut t) = list_text.iter_mut().next() {
                        t.0 = text.clone();
                    }
                }
            }
            let _ = e;
        }
        None if !text.is_empty() => {
            commands
                .spawn((
                    Node { position_type: PositionType::Absolute, top: px(96), right: px(24), max_width: px(360), padding: UiRect::all(px(10)), border_radius: BorderRadius::all(px(6)), ..default() },
                    BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.55)),
                    GlobalZIndex(900),
                    QuestList,
                ))
                .with_children(|b| {
                    b.spawn((Text::new(text.clone()), TextFont { font_size: bevy::text::FontSize::Px(19.0), ..default() }, TextColor(Color::srgb(1.0, 0.95, 0.75)), QuestListText));
                });
        }
        None => {}
    }
    shown.text = text;
    // The note.
    match notes.iter_mut().next() {
        Some((_, mut v)) => {
            if note.is_empty() {
                if *v != Visibility::Hidden {
                    *v = Visibility::Hidden;
                }
            } else {
                *v = Visibility::Inherited;
                if shown.note != note {
                    if let Some(mut t) = note_text.iter_mut().next() {
                        t.0 = note.clone();
                    }
                }
            }
        }
        None if !note.is_empty() => {
            commands
                .spawn((
                    Node { position_type: PositionType::Absolute, top: px(150), left: px(0), width: percent(100), justify_content: JustifyContent::Center, ..default() },
                    GlobalZIndex(901),
                    QuestNote,
                ))
                .with_children(|row| {
                    row.spawn((
                        Text::new(note.clone()),
                        TextFont { font_size: bevy::text::FontSize::Px(34.0), ..default() },
                        TextColor(Color::srgb(1.0, 0.85, 0.3)),
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                        Node { padding: UiRect::axes(px(18), px(8)), ..default() },
                        QuestNoteText,
                    ));
                });
        }
        None => {}
    }
    shown.note = note;
}

/// A small value-noise picture for a ground: `GROUNDS[ground]`'s colours, with speckles, repeating.
fn ground_image(ground: u32) -> Image {
    const N: u32 = 128;
    // (dark, light, speck) colours and how tiled the floor looks (stone and dark have joints).
    let (a, b, speck, tiled): ([f32; 3], [f32; 3], [f32; 3], bool) = match ground {
        1 => ([0.24, 0.42, 0.16], [0.36, 0.58, 0.22], [0.48, 0.66, 0.26], false),
        2 => ([0.74, 0.64, 0.44], [0.86, 0.77, 0.55], [0.66, 0.56, 0.38], false),
        3 => ([0.82, 0.86, 0.92], [0.95, 0.97, 1.0], [0.75, 0.80, 0.90], false),
        4 => ([0.33, 0.24, 0.16], [0.45, 0.34, 0.23], [0.28, 0.20, 0.13], false),
        5 => ([0.13, 0.13, 0.15], [0.20, 0.20, 0.23], [0.26, 0.26, 0.30], true),
        _ => ([0.41, 0.44, 0.39], [0.50, 0.53, 0.47], [0.36, 0.38, 0.34], true),
    };
    let hash = |x: u32, y: u32, s: u32| {
        let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
        h ^= h >> 13;
        h = h.wrapping_mul(0x5bd1_e995);
        h ^= h >> 15;
        (h & 0xFFFF) as f32 / 65535.0
    };
    // Smooth noise on a grid of `cell` pixels, wrapping at N.
    let noise = |x: u32, y: u32, cell: u32, s: u32| {
        let (gx, gy) = (x / cell, y / cell);
        let (fx, fy) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
        let g = N / cell;
        let v = |i: u32, j: u32| hash(i % g, j % g, s);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let top = v(gx, gy) * (1.0 - sx) + v(gx + 1, gy) * sx;
        let bottom = v(gx, gy + 1) * (1.0 - sx) + v(gx + 1, gy + 1) * sx;
        top * (1.0 - sy) + bottom * sy
    };
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let t = 0.55 * noise(x, y, 32, 1) + 0.3 * noise(x, y, 8, 2) + 0.15 * noise(x, y, 4, 3);
            let mut c = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
            if hash(x, y, 7) > 0.93 {
                c = speck;
            }
            if tiled && (x % 32 == 0 || y % 32 == 0) {
                c = c.map(|v| v * 0.8);
            }
            rgba.extend(c.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            rgba.push(255);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N, N, rgba));
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    image.sampler = crate::graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// A user's world's floor: a plane 1200 units across at height 0 (the flat world's floor), in its ground's look.
pub fn spawn_floor(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, part: impl Component + Copy, ground: u32) {
    const HALF: f32 = 600.0;
    let floor = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(ground_image(ground))),
        perceptual_roughness: 1.0,
        reflectance: if ground == 3 { 0.3 } else { 0.08 },
        // One picture covers 16 units.
        uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(2.0 * HALF / 16.0)),
        ..default()
    });
    commands.spawn((Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(HALF)).mesh())), MeshMaterial3d(floor), Transform::IDENTITY, bevy::light::NotShadowCaster, part));
}
