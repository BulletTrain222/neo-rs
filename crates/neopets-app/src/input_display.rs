//! The input display, a built-in mod (the Mods page; this build's own feature, the user's request
//! of 2026-11-29; not in the original game): player 1's buttons and sticks drawn in a corner of
//! the screen as an Xbox-style controller, lit while held, for videos and speedruns. It shows the
//! virtual pad as the game reads it (bindings.rs `Pad`: the bound keys and player 1's
//! controllers) and the controllers' sticks with the movement and camera keys. Its pictures are
//! this build's own drawing: the controller body, the Xbox letters, or the PlayStation shapes.
use crate::bindings::{self as b, Pad, PadExclude, PadMute};
use crate::mod_manager::{Mods, SIZES};
use bevy::prelude::*;

/// The display's root, with the settings it was made for (corner, size, buttons).
#[derive(Component)]
pub struct InputRoot((usize, usize, usize));

/// A part lit while its input is held: its background.
#[derive(Component)]
pub struct Lamp {
    action: usize,
    lit: Color,
    off: Color,
}

/// A face button's picture or letter, tinted while held.
#[derive(Component)]
pub struct GlyphLamp {
    action: usize,
    lit: Color,
    off: Color,
}

/// A stick's cap edge (lit while the stick is pressed in, L3 or R3).
#[derive(Component)]
pub struct StickRing(usize);

/// A stick's cap, which follows the stick: right stick or left, the well's centre and travel,
/// and the cap's size.
#[derive(Component)]
pub struct StickDot {
    right: bool,
    centre: Vec2,
    travel: f32,
    size: f32,
}

/// The controller's size at Medium.
const W: f32 = 300.0;
const H: f32 = 200.0;
/// Its parts' colours: a button at rest, a well, a stick cap and its edge, lit (gold), a label.
/// The body and the parts at rest are see-through (the user's request); a held input is solid.
const OFF: Color = Color::srgba(0.2, 0.21, 0.24, 0.55);
const WELL: Color = Color::srgba(0.06, 0.065, 0.075, 0.45);
const CAP: Color = Color::srgba(0.27, 0.28, 0.31, 0.6);
const CAP_EDGE: Color = Color::srgba(0.45, 0.46, 0.5, 0.75);
const GOLD: Color = Color::srgb(0.96, 0.78, 0.3);
const LABEL: Color = Color::srgba(0.9, 0.9, 0.93, 0.85);
/// The face buttons' colours: A, B, X, Y (Xbox), then Cross, Circle, Square, Triangle.
const XBOX: [(char, Color); 4] = [('A', Color::srgb(0.43, 0.78, 0.27)), ('B', Color::srgb(0.92, 0.27, 0.24)), ('X', Color::srgb(0.27, 0.57, 0.94)), ('Y', Color::srgb(0.98, 0.78, 0.2))];
const PS_COLOURS: [Color; 4] = [Color::srgb(0.49, 0.70, 0.91), Color::srgb(1.0, 0.42, 0.42), Color::srgb(1.0, 0.45, 0.93), Color::srgb(0.27, 0.88, 0.64)];

/// The pictures made once: the four PlayStation shapes and the controller body.
type Pictures = ([Handle<Image>; 4], Handle<Image>);

/// Make, remake (when its settings change) or remove the display, and light it from the pad.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync(
    mut commands: Commands,
    mods: Res<Mods>,
    pad: Res<Pad>,
    mute: Res<PadMute>,
    exclude: Res<PadExclude>,
    gamepads: Query<(Entity, &Gamepad)>,
    roots: Query<(Entity, &InputRoot)>,
    mut lamps: Query<(&Lamp, &mut BackgroundColor)>,
    mut glyphs: Query<(&GlyphLamp, Option<&mut ImageNode>, Option<&mut TextColor>)>,
    mut rings: Query<(&StickRing, &mut BorderColor)>,
    mut dots: Query<(&StickDot, &mut Node)>,
    mut images: ResMut<Assets<Image>>,
    mut pictures: Local<Option<Pictures>>,
) {
    let want = mods.input_display_on().then_some((mods.input_corner, mods.input_size, mods.input_style));
    let mut made = false;
    for (e, r) in &roots {
        if Some(r.0) == want && !made {
            made = true;
        } else {
            commands.entity(e).despawn();
        }
    }
    let Some(key) = want else { return };
    if !made {
        let pictures = pictures.get_or_insert_with(|| {
            let mut add = |w: usize, h: usize, rgba: Vec<u8>| {
                let mut image = crate::rgba_image(w as u32, h as u32, rgba);
                image.sampler = bevy::image::ImageSampler::linear();
                images.add(image)
            };
            let shapes = std::array::from_fn(|k| add(SHAPE, SHAPE, shape(k)));
            (shapes, add(BODY_W, BODY_H, body()))
        });
        spawn(&mut commands, key, pictures);
        return;
    }
    let held = |a: usize| !mute.0 && pad.held(a);
    for (l, mut bg) in &mut lamps {
        let c = if held(l.action) { l.lit } else { l.off };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (g, image, text) in &mut glyphs {
        let c = if held(g.action) { g.lit } else { g.off };
        if let Some(mut i) = image.filter(|i| i.color != c) {
            i.color = c;
        }
        if let Some(mut t) = text.filter(|t| t.0 != c) {
            t.0 = c;
        }
    }
    for (r, mut edge) in &mut rings {
        let c = BorderColor::all(if held(r.0) { GOLD } else { CAP_EDGE });
        if *edge != c {
            *edge = c;
        }
    }
    // The sticks: player 1's controllers' sticks with the movement and camera keys, at most a
    // full push.
    let dead = |v: Vec2| if v.length() < 0.12 { Vec2::ZERO } else { v };
    let (mut left, mut right) = if mute.0 { (Vec2::ZERO, Vec2::ZERO) } else { (pad.movement, pad.look) };
    if !mute.0 {
        for (_, g) in gamepads.iter().filter(|(e, _)| exclude.p1(*e)) {
            left += dead(g.left_stick());
            right += dead(g.right_stick());
        }
    }
    let s = SIZES[key.1].1;
    for (d, mut node) in &mut dots {
        let v = if d.right { right } else { left }.clamp_length_max(1.0);
        let (x, y) = ((d.centre.x + v.x * d.travel - d.size / 2.0) * s, (d.centre.y - v.y * d.travel - d.size / 2.0) * s);
        let (l, t) = (Val::Px(x.round()), Val::Px(y.round()));
        if node.left != l {
            node.left = l;
        }
        if node.top != t {
            node.top = t;
        }
    }
}

/// The display at its corner, size and buttons: the controller body, then its parts in the
/// Xbox layout (the left stick high, the D-pad low; the face buttons high, the right stick low).
fn spawn(commands: &mut Commands, key: (usize, usize, usize), pictures: &Pictures) {
    let (corner, size, style) = key;
    let s = SIZES[size].1;
    let p = move |v: f32| Val::Px((v * s).round());
    let font = move |v: f32| TextFont { font_size: bevy::text::FontSize::Px((v * s).round().max(6.0)), ..default() };
    let xbox = style == 0;
    let mut root = Node { position_type: PositionType::Absolute, width: p(W), height: p(H), ..default() };
    let edge = Val::Px(12.0);
    match corner {
        0 => (root.left, root.bottom) = (edge, edge),
        1 => (root.right, root.bottom) = (edge, edge),
        2 => (root.left, root.top) = (edge, edge),
        _ => (root.right, root.top) = (edge, edge),
    }
    // A part's box, by its top-left corner, size and corner rounding (all at Medium).
    let at = move |x: f32, y: f32, w: f32, h: f32, round: f32| Node {
        position_type: PositionType::Absolute,
        left: p(x),
        top: p(y),
        width: p(w),
        height: p(h),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(p(round)),
        ..default()
    };
    // A round part by its centre and diameter.
    let round = move |cx: f32, cy: f32, d: f32| at(cx - d / 2.0, cy - d / 2.0, d, d, d / 2.0);
    let line = move |w: f32| UiRect::all(Val::Px((w * s).max(1.0)));
    commands.spawn((root, GlobalZIndex(5002), InputRoot(key))).with_children(|ui| {
        // A labelled part lit gold while held.
        let part = |ui: &mut ChildSpawnerCommands, action: usize, node: Node, text: &str, size: f32| {
            ui.spawn((node, BackgroundColor(OFF), Lamp { action, lit: GOLD, off: OFF })).with_children(|c| {
                if !text.is_empty() {
                    c.spawn((Text::new(text), font(size), TextColor(LABEL), TextLayout::no_wrap()));
                }
            });
        };
        // The body, then the triggers above the bumpers, and the bumpers on the body's top edge.
        ui.spawn((Node { position_type: PositionType::Absolute, left: p(0.0), top: p(BODY_TOP), width: p(W), height: p(H - BODY_TOP), ..default() }, ImageNode::new(pictures.1.clone())));
        let (lt, lb, rb, rt) = if xbox { ("LT", "LB", "RB", "RT") } else { ("L2", "L1", "R1", "R2") };
        let trigger = |x: f32| Node { border_radius: BorderRadius { top_left: p(9.0), top_right: p(9.0), bottom_left: p(3.0), bottom_right: p(3.0) }, ..at(x, 0.0, 46.0, 20.0, 0.0) };
        part(ui, b::L2, trigger(46.0), lt, 11.0);
        part(ui, b::R2, trigger(W - 92.0), rt, 11.0);
        let bumper = |x: f32| Node { border_radius: BorderRadius { top_left: p(10.0), top_right: p(10.0), bottom_left: p(3.0), bottom_right: p(3.0) }, ..at(x, 21.0, 70.0, 15.0, 0.0) };
        part(ui, b::L1, bumper(34.0), lb, 10.0);
        part(ui, b::R1, bumper(W - 104.0), rb, 10.0);
        // The guide button (not an input of the game: drawn, never lit).
        ui.spawn((Node { border: line(2.0), ..round(150.0, 60.0, 22.0) }, BackgroundColor(WELL), BorderColor::all(CAP_EDGE)));
        // View (Select) and Menu (Start).
        for (action, cx) in [(b::SELECT, 124.0), (b::START, 176.0)] {
            ui.spawn((round(cx, 90.0, 16.0), BackgroundColor(OFF), Lamp { action, lit: GOLD, off: OFF })).with_children(|c| {
                if action == b::START {
                    // Menu: three short lines.
                    c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: p(1.5), ..default() }).with_children(|m| {
                        for _ in 0..3 {
                            m.spawn((Node { width: p(7.0), height: p(1.4), ..default() }, BackgroundColor(LABEL)));
                        }
                    });
                } else {
                    // View: two overlapping windows.
                    c.spawn((Node { position_type: PositionType::Absolute, left: p(3.5), top: p(4.0), width: p(6.0), height: p(5.0), border: line(1.0), ..default() }, BorderColor::all(LABEL)));
                    c.spawn((Node { position_type: PositionType::Absolute, left: p(6.0), top: p(6.5), width: p(6.0), height: p(5.0), border: line(1.0), ..default() }, BorderColor::all(LABEL)));
                }
            });
        }
        // The sticks: a dark well, and a cap that follows the stick (its edge lit while the
        // stick is pressed in). The left stick high, the right stick low and in.
        for (right, press, cx, cy) in [(false, b::L3, 76.0, 86.0), (true, b::R3, 192.0, 128.0)] {
            ui.spawn((round(cx, cy, 46.0), BackgroundColor(WELL)));
            ui.spawn((Node { border: line(2.5), ..round(cx, cy, 30.0) }, BackgroundColor(CAP), BorderColor::all(CAP_EDGE), StickRing(press), StickDot { right, centre: Vec2::new(cx, cy), travel: 9.0, size: 30.0 }));
        }
        // The D-pad, low and in on the left, round a centre that is never lit.
        let (cx, cy) = (108.0, 128.0);
        ui.spawn((round(cx, cy, 46.0), BackgroundColor(WELL)));
        ui.spawn((at(cx - 7.0, cy - 7.0, 14.0, 14.0, 1.0), BackgroundColor(OFF)));
        for (action, dx, dy) in [(b::UP, 0.0, -13.0), (b::DOWN, 0.0, 13.0), (b::LEFT, -13.0, 0.0), (b::RIGHT, 13.0, 0.0)] {
            part(ui, action, at(cx - 7.0 + dx, cy - 7.0 + dy, 14.0, 14.0, 3.0), "", 0.0);
        }
        // The face buttons, high on the right: A (Cross) at the bottom, B (Circle) right, X
        // (Square) left, Y (Triangle) top.
        let (fx, fy) = (224.0, 86.0);
        for (k, (action, dx, dy)) in [(b::CROSS, 0.0, 18.0), (b::CIRCLE, 18.0, 0.0), (b::SQUARE, -18.0, 0.0), (b::TRIANGLE, 0.0, -18.0)].into_iter().enumerate() {
            let colour = if xbox { XBOX[k].1 } else { PS_COLOURS[k] };
            ui.spawn((round(fx + dx, fy + dy, 22.0), BackgroundColor(WELL), Lamp { action, lit: colour, off: WELL })).with_children(|c| {
                if xbox {
                    c.spawn((Text::new(XBOX[k].0.to_string()), font(13.0), TextColor(colour), TextLayout::no_wrap(), GlyphLamp { action, lit: Color::WHITE, off: colour }));
                } else {
                    c.spawn((Node { width: p(15.0), height: p(15.0), ..default() }, ImageNode { image: pictures.0[k].clone(), color: colour, ..default() }, GlyphLamp { action, lit: Color::WHITE, off: colour }));
                }
            });
        }
    });
}

/// The body picture: where it starts down the display (the triggers and bumpers sit above), and
/// its size in pixels (twice the Medium size, so it stays smooth when Large).
const BODY_TOP: f32 = 30.0;
const BODY_W: usize = 600;
const BODY_H: usize = 340;

/// The controller body (this build's own drawing): a wide rounded top joined smoothly to two
/// grips that splay down and out, dark with a lighter rim, a little lighter at the top.
fn body() -> Vec<u8> {
    // In Medium units, with the body picture's top at 0.
    let (w, h) = (W, H - BODY_TOP);
    let round_rect = |p: Vec2, c: Vec2, half: Vec2, r: f32| {
        let q = (p - c).abs() - half + Vec2::splat(r);
        q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
    };
    let capsule = |p: Vec2, a: Vec2, b: Vec2, r: f32| {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        (p - (a + ab * t)).length() - r
    };
    // The polynomial smooth union.
    let smin = |a: f32, b: f32, k: f32| {
        let t = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
        b + (a - b) * t - k * t * (1.0 - t)
    };
    let sx = BODY_W as f32 / w;
    let mut px = vec![0u8; BODY_W * BODY_H * 4];
    for y in 0..BODY_H {
        for x in 0..BODY_W {
            let p = Vec2::new((x as f32 + 0.5) / sx, (y as f32 + 0.5) / sx);
            let top = round_rect(p, Vec2::new(w / 2.0, 64.0), Vec2::new(126.0, 62.0), 44.0);
            let left = capsule(p, Vec2::new(78.0, 84.0), Vec2::new(46.0, 132.0), 34.0);
            let right = capsule(p, Vec2::new(w - 78.0, 84.0), Vec2::new(w - 46.0, 132.0), 34.0);
            let d = smin(smin(top, left, 22.0), right, 22.0) * sx;
            let fill = (0.5 - d).clamp(0.0, 1.0);
            if fill <= 0.0 {
                continue;
            }
            // A lighter, less see-through rim inside the edge, and a soft light from the top.
            let rim = (1.0 - (-d - 2.5).abs() / 2.0).clamp(0.0, 1.0);
            let light = 1.0 - (p.y / h).clamp(0.0, 1.0);
            let base = 30.0 + 16.0 * light;
            let c = base + (96.0 - base) * rim;
            let i = (y * BODY_W + x) * 4;
            px[i..i + 4].copy_from_slice(&[c as u8, (c + 1.0) as u8, (c + 5.0) as u8, (fill * (105.0 + 95.0 * rim)).round() as u8]);
        }
    }
    px
}

/// The shape pictures' size in pixels.
const SHAPE: usize = 64;

/// A PlayStation face-button shape (0 Cross, 1 Circle, 2 Square, 3 Triangle) as a white outline
/// on clear, `SHAPE` pixels square (tinted when drawn).
fn shape(k: usize) -> Vec<u8> {
    let c = SHAPE as f32 / 2.0;
    let r = SHAPE as f32 * 0.34;
    let half = SHAPE as f32 * 0.055;
    let seg = |p: Vec2, a: Vec2, b: Vec2| {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        (p - (a + ab * t)).length()
    };
    let mut px = vec![0u8; SHAPE * SHAPE * 4];
    for y in 0..SHAPE {
        for x in 0..SHAPE {
            let p = Vec2::new(x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let d = match k {
                0 => {
                    let e = r * 0.8;
                    seg(p, Vec2::new(-e, -e), Vec2::new(e, e)).min(seg(p, Vec2::new(-e, e), Vec2::new(e, -e)))
                }
                1 => (p.length() - r).abs(),
                2 => {
                    let e = r * 0.8;
                    let q = p.abs();
                    // Outside the square: the distance to its edge; inside: to the nearer side.
                    if q.x > e && q.y > e { (q - Vec2::splat(e)).length() } else { (q.x.max(q.y) - e).abs() }
                }
                _ => {
                    let (t, l, rt) = (Vec2::new(0.0, -r), Vec2::new(-r * 0.87, r * 0.55), Vec2::new(r * 0.87, r * 0.55));
                    let p = p - Vec2::new(0.0, r * 0.1);
                    seg(p, t, l).min(seg(p, l, rt)).min(seg(p, rt, t))
                }
            };
            let a = (half + 0.5 - d).clamp(0.0, 1.0);
            let i = (y * SHAPE + x) * 4;
            px[i..i + 4].copy_from_slice(&[255, 255, 255, (a * 255.0).round() as u8]);
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shapes_are_outlines() {
        for k in 0..4 {
            let px = shape(k);
            let alpha = |x: usize, y: usize| px[(y * SHAPE + x) * 4 + 3];
            let drawn = px.chunks(4).filter(|p| p[3] > 128).count();
            assert!(drawn > 150 && drawn < SHAPE * SHAPE / 3, "shape {k}: {drawn} pixels drawn");
            // The corners stay clear; the centre is clear except on the Cross.
            assert_eq!(alpha(0, 0), 0);
            assert_eq!(alpha(SHAPE / 2, SHAPE / 2) > 128, k == 0, "shape {k}'s centre");
        }
    }

    #[test]
    fn the_body_has_two_grips() {
        let px = body();
        let alpha = |x: f32, y: f32| px[((y * BODY_H as f32) as usize * BODY_W + (x * BODY_W as f32) as usize) * 4 + 3];
        assert!((90..140).contains(&alpha(0.5, 0.3)), "the middle of the top is see-through");
        assert!(alpha(0.15, 0.85) > 90 && alpha(0.85, 0.85) > 90, "the grips reach down");
        assert_eq!(alpha(0.5, 0.97), 0, "clear between the grips");
        assert_eq!((alpha(0.01, 0.01), alpha(0.99, 0.01)), (0, 0), "the top corners are rounded off");
    }
}
