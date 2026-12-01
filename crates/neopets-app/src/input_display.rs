//! The input display, a built-in mod (the Mods page; this build's own feature, the user's request
//! of 2026-11-29; not in the original game): player 1's buttons and sticks drawn in a corner of
//! the screen as a controller, lit while held, for videos and speedruns. It shows the virtual pad
//! as the game reads it (bindings.rs `Pad`: the bound keys and player 1's controllers) and the
//! controllers' sticks with the movement and camera keys. Its pictures are this build's own
//! drawing: the controller body, the D-pad, the Xbox letters, or the PlayStation shapes.
//!
//! The look (the user's request of 2026-12-01, from a reference line drawing): a see-through
//! controller of the current Xbox shape drawn in light outlines: the body with its faceplate
//! line, outlined bumpers and triggers, sticks as rings, the round D-pad dish with its cross,
//! outlined face buttons with their coloured letters, and the guide, View, Menu and Share
//! buttons in the middle. A held input fills with its face colour, or orange.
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

/// A stick's cap ring (lit while the stick is pressed in, L3 or R3).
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
/// The colours: the outlines, the fainter inner lines, a part's see-through fill at rest (a
/// faint shade so the lines read on bright ground), and a held part's fill.
const LINE: Color = Color::srgba(0.93, 0.94, 0.97, 0.9);
const FAINT: Color = Color::srgba(0.93, 0.94, 0.97, 0.45);
const SHADE: Color = Color::srgba(0.02, 0.02, 0.03, 0.18);
const LIT: Color = Color::srgba(1.0, 0.6, 0.12, 0.9);
/// The face buttons' colours: A, B, X, Y (Xbox), then Cross, Circle, Square, Triangle.
const XBOX: [(char, Color); 4] = [('A', Color::srgb(0.43, 0.78, 0.27)), ('B', Color::srgb(0.92, 0.27, 0.24)), ('X', Color::srgb(0.27, 0.57, 0.94)), ('Y', Color::srgb(0.98, 0.78, 0.2))];
const PS_COLOURS: [Color; 4] = [Color::srgb(0.49, 0.70, 0.91), Color::srgb(1.0, 0.42, 0.42), Color::srgb(1.0, 0.45, 0.93), Color::srgb(0.27, 0.88, 0.64)];

/// The pictures made once: the four PlayStation shapes, the controller body and the D-pad.
type Pictures = ([Handle<Image>; 4], Handle<Image>, Handle<Image>);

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
            (shapes, add(BODY_W, BODY_H, body()), add(DPAD_PX, DPAD_PX, dpad()))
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
        let c = BorderColor::all(if held(r.0) { LIT } else { LINE });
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
        // An outlined part with a label (the triggers and bumpers), filled orange while held.
        let part = |ui: &mut ChildSpawnerCommands, action: usize, node: Node, text: &str, size: f32| {
            ui.spawn((Node { border: line(1.5), ..node }, BackgroundColor(SHADE), BorderColor::all(LINE), Lamp { action, lit: LIT, off: SHADE })).with_children(|c| {
                if !text.is_empty() {
                    c.spawn((Text::new(text), font(size), TextColor(LINE), TextLayout::no_wrap()));
                }
            });
        };
        // The body (its outline and faceplate line), then the triggers above the bumpers, and
        // the bumpers on the body's top edge.
        ui.spawn((Node { position_type: PositionType::Absolute, left: p(0.0), top: p(BODY_TOP), width: p(W), height: p(H - BODY_TOP), ..default() }, ImageNode::new(pictures.1.clone())));
        let (lt, lb, rb, rt) = if xbox { ("LT", "LB", "RB", "RT") } else { ("L2", "L1", "R1", "R2") };
        let trigger = |x: f32| Node { border_radius: BorderRadius { top_left: p(10.0), top_right: p(10.0), bottom_left: p(3.0), bottom_right: p(3.0) }, ..at(x, 0.0, 44.0, 19.0, 0.0) };
        part(ui, b::L2, trigger(48.0), lt, 10.0);
        part(ui, b::R2, trigger(W - 92.0), rt, 10.0);
        // The bumpers follow the body's top corners: rounder on the outside.
        let bumper = |x: f32, left: bool| {
            let (outer, inner) = (p(14.0), p(4.0));
            let r = if left { BorderRadius { top_left: outer, top_right: inner, bottom_left: p(3.0), bottom_right: p(3.0) } } else { BorderRadius { top_left: inner, top_right: outer, bottom_left: p(3.0), bottom_right: p(3.0) } };
            Node { border_radius: r, ..at(x, 21.0, 76.0, 13.0, 0.0) }
        };
        part(ui, b::L1, bumper(30.0, true), lb, 9.0);
        part(ui, b::R1, bumper(W - 106.0, false), rb, 9.0);
        // The guide button (not an input of the game: drawn, never lit), a plain ring in a ring.
        ui.spawn((Node { border: line(1.5), ..round(150.0, 58.0, 24.0) }, BackgroundColor(SHADE), BorderColor::all(LINE))).with_children(|c| {
            c.spawn((Node { border: line(1.5), border_radius: BorderRadius::all(p(6.0)), width: p(12.0), height: p(12.0), ..default() }, BorderColor::all(FAINT)));
        });
        // View (Select) and Menu (Start), and the Share button between them below (not an
        // input of the game: drawn, never lit).
        for (action, cx) in [(b::SELECT, 126.0), (b::START, 174.0)] {
            ui.spawn((Node { border: line(1.2), ..round(cx, 80.0, 15.0) }, BackgroundColor(SHADE), BorderColor::all(LINE), Lamp { action, lit: LIT, off: SHADE })).with_children(|c| {
                if action == b::START {
                    // Menu: three short lines.
                    c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: p(1.5), ..default() }).with_children(|m| {
                        for _ in 0..3 {
                            m.spawn((Node { width: p(6.5), height: p(1.2), ..default() }, BackgroundColor(LINE)));
                        }
                    });
                } else {
                    // View: two overlapping windows.
                    c.spawn((Node { position_type: PositionType::Absolute, left: p(2.5), top: p(3.0), width: p(5.5), height: p(4.5), border: line(1.0), ..default() }, BorderColor::all(LINE)));
                    c.spawn((Node { position_type: PositionType::Absolute, left: p(5.0), top: p(5.5), width: p(5.5), height: p(4.5), border: line(1.0), ..default() }, BorderColor::all(LINE)));
                }
            });
        }
        ui.spawn((Node { border: line(1.2), ..at(144.0, 92.0, 12.0, 8.0, 3.0) }, BackgroundColor(SHADE), BorderColor::all(LINE)));
        // The sticks: an outer ring for the well and a cap of two rings that follows the stick
        // (its outer ring lit while the stick is pressed in). The left stick high, the right
        // stick low and in.
        for (right, press, cx, cy) in [(false, b::L3, 76.0, 84.0), (true, b::R3, 190.0, 128.0)] {
            ui.spawn((Node { border: line(1.5), ..round(cx, cy, 48.0) }, BackgroundColor(SHADE), BorderColor::all(LINE)));
            ui.spawn((Node { border: line(2.0), ..round(cx, cy, 32.0) }, BackgroundColor(SHADE), BorderColor::all(LINE), StickRing(press), StickDot { right, centre: Vec2::new(cx, cy), travel: 8.0, size: 32.0 }))
                .with_children(|c| {
                    c.spawn((Node { border: line(1.0), border_radius: BorderRadius::all(p(10.0)), width: p(20.0), height: p(20.0), ..default() }, BorderColor::all(FAINT)));
                });
        }
        // The D-pad, low and in on the left: the round dish with the cross drawn in outline
        // (one picture); each arm fills while its direction is held.
        let (cx, cy) = (110.0, 128.0);
        ui.spawn((Node { border: line(1.5), ..round(cx, cy, 48.0) }, BackgroundColor(SHADE), BorderColor::all(LINE)));
        for (action, x, y, w, h) in [(b::UP, -6.0, -18.0, 12.0, 12.5), (b::DOWN, -6.0, 5.5, 12.0, 12.5), (b::LEFT, -18.0, -6.0, 12.5, 12.0), (b::RIGHT, 5.5, -6.0, 12.5, 12.0)] {
            ui.spawn((at(cx + x, cy + y, w, h, 2.5), BackgroundColor(Color::NONE), Lamp { action, lit: LIT, off: Color::NONE }));
        }
        ui.spawn((at(cx - DPAD / 2.0, cy - DPAD / 2.0, DPAD, DPAD, 0.0), ImageNode::new(pictures.2.clone())));
        // The face buttons, high on the right: A (Cross) at the bottom, B (Circle) right, X
        // (Square) left, Y (Triangle) top. Outlined, with the letter (Xbox) or the shape
        // (PlayStation) in its colour; a held one fills with its colour and its sign turns white.
        let (fx, fy) = (224.0, 84.0);
        for (k, (action, dx, dy)) in [(b::CROSS, 0.0, 19.0), (b::CIRCLE, 19.0, 0.0), (b::SQUARE, -19.0, 0.0), (b::TRIANGLE, 0.0, -19.0)].into_iter().enumerate() {
            let colour = if xbox { XBOX[k].1 } else { PS_COLOURS[k] };
            ui.spawn((Node { border: line(1.5), ..round(fx + dx, fy + dy, 23.0) }, BackgroundColor(SHADE), BorderColor::all(LINE), Lamp { action, lit: colour, off: SHADE })).with_children(|c| {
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

/// The pixel colour of an outline (light) and of the see-through shade inside the body.
const LINE_RGB: [u8; 3] = [238, 240, 247];
const SHADE_RGB: [u8; 3] = [6, 6, 9];

/// The controller body (this build's own drawing): the current Xbox shape, a wide top with a
/// gently curved edge joined smoothly to two short grips that splay down and out, drawn as a
/// light outline with a fainter faceplate line inside it over a faint see-through shade.
fn body() -> Vec<u8> {
    // In Medium units, with the body picture's top at 0.
    let w = W;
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
            let top = round_rect(p, Vec2::new(w / 2.0, 62.0), Vec2::new(128.0, 60.0), 46.0);
            let left = capsule(p, Vec2::new(80.0, 86.0), Vec2::new(50.0, 130.0), 33.0);
            let right = capsule(p, Vec2::new(w - 80.0, 86.0), Vec2::new(w - 50.0, 130.0), 33.0);
            // In picture pixels: negative inside.
            let d = smin(smin(top, left, 24.0), right, 24.0) * sx;
            // The outline (3 pixels at the edge) and the faceplate line 16 pixels inside it,
            // fainter; the shade fills the inside.
            let edge = (1.6 - (d + 1.5).abs()).clamp(0.0, 1.0);
            let plate = 0.5 * (1.0 - (d + 16.0).abs()).clamp(0.0, 1.0);
            let inside = (0.5 - d).clamp(0.0, 1.0);
            let a_line = edge.max(plate);
            let a_shade = inside * 0.2;
            let a = a_line + a_shade * (1.0 - a_line);
            if a <= 0.0 {
                continue;
            }
            let mix = |l: u8, s: u8| ((l as f32 * a_line + s as f32 * a_shade * (1.0 - a_line)) / a).round() as u8;
            let i = (y * BODY_W + x) * 4;
            px[i..i + 4].copy_from_slice(&[mix(LINE_RGB[0], SHADE_RGB[0]), mix(LINE_RGB[1], SHADE_RGB[1]), mix(LINE_RGB[2], SHADE_RGB[2]), (a * 255.0).round() as u8]);
        }
    }
    px
}

/// The D-pad picture: its size at Medium and in pixels.
const DPAD: f32 = 40.0;
const DPAD_PX: usize = 80;

/// The D-pad's cross in outline (this build's own drawing): a plus with rounded arm ends, its
/// edge a light line, clear inside (the held arms' fills show through).
fn dpad() -> Vec<u8> {
    let scale = DPAD_PX as f32 / DPAD;
    let round_rect = |p: Vec2, half: Vec2, r: f32| {
        let q = p.abs() - half + Vec2::splat(r);
        q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
    };
    let mut px = vec![0u8; DPAD_PX * DPAD_PX * 4];
    for y in 0..DPAD_PX {
        for x in 0..DPAD_PX {
            // In Medium units about the centre.
            let p = Vec2::new((x as f32 + 0.5) / scale - DPAD / 2.0, (y as f32 + 0.5) / scale - DPAD / 2.0);
            let d = round_rect(p, Vec2::new(18.0, 6.0), 2.5).min(round_rect(p, Vec2::new(6.0, 18.0), 2.5)) * scale;
            let a = (1.6 - (d + 1.5).abs()).clamp(0.0, 1.0);
            let i = (y * DPAD_PX + x) * 4;
            px[i..i + 4].copy_from_slice(&[LINE_RGB[0], LINE_RGB[1], LINE_RGB[2], (a * 235.0).round() as u8]);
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
    fn the_body_is_an_outline_over_a_faint_shade() {
        let px = body();
        let at = |x: f32, y: f32| {
            let i = ((y * BODY_H as f32) as usize * BODY_W + (x * BODY_W as f32) as usize) * 4;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };
        // The middle of the top: a faint dark shade, mostly see-through.
        let mid = at(0.5, 0.3);
        assert!(mid[3] > 30 && mid[3] < 80 && mid[0] < 40, "{mid:?}");
        // The grips reach down; clear between them and at the top corners.
        assert!(at(0.15, 0.85)[3] > 30 && at(0.85, 0.85)[3] > 30, "the grips reach down");
        assert_eq!(at(0.5, 0.97)[3], 0, "clear between the grips");
        assert_eq!((at(0.01, 0.01)[3], at(0.99, 0.01)[3]), (0, 0), "the top corners are rounded off");
        // The outline: down the middle column from the top, the first drawn pixels are light.
        let column = (0..BODY_H).map(|y| { let i = (y * BODY_W + BODY_W / 2) * 4; (px[i], px[i + 3]) });
        let first = column.clone().find(|&(_, a)| a > 128).expect("an edge");
        assert!(first.0 > 200, "the outline is light: {first:?}");
    }

    #[test]
    fn the_dpad_is_an_outlined_cross() {
        let px = dpad();
        let alpha = |x: f32, y: f32| px[((y * DPAD_PX as f32) as usize * DPAD_PX + (x * DPAD_PX as f32) as usize) * 4 + 3];
        // Clear in the middle and in the corners; drawn on the arms' edges.
        assert_eq!(alpha(0.5, 0.5), 0);
        assert_eq!(alpha(0.05, 0.05), 0);
        let drawn = px.chunks(4).filter(|p| p[3] > 128).count();
        assert!(drawn > 200 && drawn < DPAD_PX * DPAD_PX / 4, "{drawn} pixels drawn");
    }
}
