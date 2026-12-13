//! The front-end screens in the window (SPEC-0035): the menu flow of `menus` as a resource, its
//! input word from the keyboard and pads, and the current page drawn from the disc tree with
//! its sprites, full-screen pictures (resources 577 to 677) and labels on the 512 x 448 canvas,
//! then the slot picker's rows on the load and save screens.

use crate::hud_view::HudArt;
use crate::menus::{self, Draw, Flow, Hit};
use crate::PlayState;
use bevy::prelude::*;
use neopets_data::frontend::Asset;
use std::collections::HashMap;

#[derive(Resource)]
pub struct Menu {
    pub flow: Flow,
    /// Rising edges seen on frames that ran no tick, kept for the next tick (edge word,
    /// button word), and last frame's stick direction bits.
    pub latched: (u16, u16),
    pub stick: u16,
    /// Menu buttons from the keyboard's Esc and the mouse (this build; `menu_mouse`): buttons
    /// to add to this frame's words and buttons to take out of them.
    pub extra: (u16, u16),
    /// The mouse clicked something on a menu page this frame: the click is not also the hero's
    /// attack (the left button is Circle in play) when the page closes into play.
    pub ate_click: bool,
}

impl Menu {
    pub fn new(flow: Flow) -> Self {
        Self { flow, latched: (0, 0), stick: 0, extra: (0, 0), ate_click: false }
    }
}

/// The mouse's targets on the current menu page (this build): window rects (logical pixels) with
/// what each stands for, the later over the earlier. Rebuilt by `sync_menu` each frame.
#[derive(Resource, Default)]
pub struct MenuHits(pub Vec<(Rect, Hit)>);

/// A card box's prompts on the 512 x 448 canvas (x, y, w, h) with their menu buttons, from
/// hud_view.rs `sync_textbox` (this build's mouse support).
#[derive(Resource, Default)]
pub struct BoxHits(pub Vec<([f32; 4], u16)>);

/// The mouse and Esc in the menus (this build, not in the original game, whose menus take only
/// the pad):
///
/// - Esc goes back a page (the page's back button: Triangle, or Select on the pause page, which
///   closes it). Esc is bound to Select, so on other pages Select is taken out of that press.
/// - With the pointer free (any menu page), moving onto an item, a cell, a Mote, a picker or
///   journal row moves the page's cursor there; a left click does that and presses Cross. A
///   click on a button prompt (an icon and its label: "Use", "Back") presses that button; on
///   the item screen's tabs it changes tab. The right button goes back as Esc does.
/// - A card box's prompts (a question's two answers, or Next) take a click as their buttons.
#[allow(clippy::too_many_arguments)]
pub fn menu_mouse(
    windows: Query<(&Window, &bevy::window::CursorOptions), With<bevy::window::PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    hits: Res<MenuHits>,
    menu: Option<ResMut<Menu>>,
    dev: Res<crate::dev_menu::DevMenu>,
    page: Res<crate::controls_page::ControlsPage>,
    prompts: Res<BoxHits>,
    mut last: Local<Option<(Vec2, usize)>>,
    mut over: Local<Option<Hit>>,
    (time, mut fired): (Res<Time<Real>>, Local<usize>),
) {
    let _span = crate::perf::span("menu_mouse");
    let Some(mut m) = menu else { return };
    // NEOPETS_TRACE_MOUSE="x,y@s;x,y,click@s;right@s;esc@s" (diagnostic): the pointer moved to
    // canvas point (x, y) of the 512 x 448 frame, there with a left click, a right click or Esc,
    // each once at s seconds.
    let mut fake: Option<(Option<Vec2>, bool, bool, bool)> = None;
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_MOUSE") {
        let steps: Vec<&str> = v.split(';').collect();
        if let Some((what, at)) = steps.get(*fired).and_then(|t| t.rsplit_once('@')) {
            if at.trim().parse::<f32>().is_ok_and(|t| time.elapsed_secs() >= t) {
                *fired += 1;
                let parts: Vec<&str> = what.split(',').map(str::trim).collect();
                let point = match (parts.first().and_then(|x| x.parse::<f32>().ok()), parts.get(1).and_then(|y| y.parse::<f32>().ok())) {
                    (Some(x), Some(y)) => windows.single().ok().map(|(w, _)| {
                        let s = (w.width() / 512.0).min(w.height() / 448.0);
                        Vec2::new((w.width() - 512.0 * s) / 2.0 + x * s, (w.height() - 448.0 * s) / 2.0 + y * s)
                    }),
                    _ => None,
                };
                fake = Some((point, parts.contains(&"click"), what.trim() == "right", what.trim() == "esc"));
                info!("NEOPETS_TRACE_MOUSE: {what} on page {}", m.flow.current);
            }
        }
    }
    let esc = keys.just_pressed(KeyCode::Escape) || fake.is_some_and(|f| f.3);
    let right = mouse.just_pressed(MouseButton::Right) || fake.is_some_and(|f| f.2);
    let left = mouse.just_pressed(MouseButton::Left) || fake.is_some_and(|f| f.1);
    let current = m.flow.current;
    let in_play = matches!(current, menus::PLAY | menus::BOX_HOST);
    if dev.blocks_input() || page.open || in_play || current == menus::DISPLAY {
        *over = None;
        *last = None;
        return;
    }
    if esc {
        let b = m.flow.back_button();
        m.extra.0 |= b;
        m.extra.1 |= menus::SELECT & !b;
    }
    let Ok((window, cursor)) = windows.single() else { return };
    if cursor.grab_mode != bevy::window::CursorGrabMode::None {
        return;
    }
    if right {
        let b = m.flow.back_button();
        m.extra.0 |= b;
        m.ate_click = true;
        return;
    }
    let Some(pos) = fake.and_then(|f| f.0).or_else(|| window.cursor_position()) else {
        *over = None;
        return;
    };
    // A card box's prompts (Next, or a question's two answers): a click is that button.
    if left && m.flow.card.as_ref().is_some_and(|c| c.text.open && !c.busy) {
        let s = (window.width() / 512.0).min(window.height() / 448.0);
        let (ox, oy) = ((window.width() - 512.0 * s) / 2.0, (window.height() - 448.0 * s) / 2.0);
        let on = |r: &[f32; 4]| Rect::new(ox + r[0] * s, oy + r[1] * s, ox + (r[0] + r[2]) * s, oy + (r[1] + r[3]) * s).contains(pos);
        if let Some(&(_, b)) = prompts.0.iter().find(|(r, _)| on(r)) {
            m.extra.0 |= b;
            m.ate_click = true;
            return;
        }
    }
    let hit = hits.0.iter().rev().find(|(r, _)| r.contains(pos)).map(|&(_, h)| h);
    // A hover counts when the pointer moves (a still pointer does not take the cursor from the
    // keys); a new page starts with nothing under it.
    let moved = last.is_some_and(|(at, page)| page == current && at.distance(pos) > 0.5) || fake.is_some_and(|f| f.0.is_some());
    if last.is_none_or(|(_, page)| page != current) {
        *over = None;
    }
    *last = Some((pos, current));
    if moved && hit != *over {
        *over = hit;
        if let Some(h) = hit.filter(|h| !matches!(h, Hit::Button(_) | Hit::Tab(_))) {
            m.flow.pointer = Some(h);
        }
    }
    if left {
        if let Some(h) = hit {
            m.flow.pointer = Some(h);
            m.flow.pointer_press = true;
            m.ate_click = true;
        }
    }
}

/// The left stick's direction bits (SPEC-0035 section 4, analog-to-digital): a byte below 0x20
/// sets Up (vertical) or Left (horizontal), above 0xE0 Down or Right. Bytes as the pad gives
/// them: X right 255, Y up 0.
pub fn stick_bits<'a>(gamepads: impl Iterator<Item = &'a Gamepad>) -> u16 {
    let byte = |v: f32| (127.5 + 127.5 * v.clamp(-1.0, 1.0)).round() as i32;
    let mut w = 0;
    for g in gamepads {
        let s = g.left_stick();
        let (x, y) = (byte(s.x), byte(-s.y));
        if y < 0x20 {
            w |= menus::UP;
        }
        if y > 0xE0 {
            w |= menus::DOWN;
        }
        if x < 0x20 {
            w |= menus::LEFT;
        }
        if x > 0xE0 {
            w |= menus::RIGHT;
        }
    }
    w
}

/// A menu picture's edge strip: its draw index, and whether it is the right side.
#[derive(Component)]
pub struct MenuEdge(usize, bool);

/// The width from which a picture counts as a page or a panel, whose edges carry on: not a button at the frame's side.
const WIDE: f32 = 256.0;

#[derive(Component)]
pub struct MenuItem(usize);

/// A black backdrop behind front-end pages: the screen beyond the 4:3 canvas is empty, and the
/// world is not drawn under the menus (no world is loaded before New Game in the original).
#[derive(Component)]
pub struct MenuBackdrop;

/// The held menu word: Left and Right (the bound D-pad and movement keys, the gamepad's D-pad)
/// for the sliders; the stick's bits are added by the caller.
pub fn menu_held(pad: &crate::bindings::Pad) -> u16 {
    use crate::bindings as b;
    let held = |a: usize| pad.held_no_mouse & (1 << a) != 0;
    let mut w = 0;
    if held(b::LEFT) || held(b::MOVE_LEFT) {
        w |= menus::LEFT;
    }
    if held(b::RIGHT) || held(b::MOVE_RIGHT) {
        w |= menus::RIGHT;
    }
    w
}

/// The menu words of this frame from the virtual pad (bindings.rs; mouse buttons are left out
/// of the menus): the rising-edge word (D-pad and movement directions included) and the
/// button-only word (SPEC-0035 section 4).
pub fn menu_words(pad: &crate::bindings::Pad) -> (u16, u16) {
    use crate::bindings as b;
    let pressed = |a: usize| pad.pressed_no_mouse & (1 << a) != 0;
    let mut buttons = 0u16;
    for (a, bit) in [
        (b::CROSS, menus::CROSS),
        (b::TRIANGLE, menus::TRIANGLE),
        (b::SELECT, menus::SELECT),
        (b::CIRCLE, menus::CIRCLE),
        (b::SQUARE, menus::SQUARE),
        (b::START, menus::START),
        (b::L1, menus::L1),
        (b::R1, menus::R1),
        (b::L2, menus::L2),
        (b::R2, menus::R2),
    ] {
        if pressed(a) {
            buttons |= bit;
        }
    }
    let mut edge = buttons;
    for (a, c, bit) in [(b::UP, b::MOVE_UP, menus::UP), (b::DOWN, b::MOVE_DOWN, menus::DOWN), (b::LEFT, b::MOVE_LEFT, menus::LEFT), (b::RIGHT, b::MOVE_RIGHT, menus::RIGHT)] {
        if pressed(a) || pressed(c) {
            edge |= bit;
        }
    }
    (edge, buttons)
}

/// Decode a full-screen picture resource: its one texture chunk's indexed texture through its
/// palette.
fn picture(archive: &mut crate::Archive, resource: u32) -> Option<neopets_data::texture::Image> {
    let crate::Archive { disc, index } = archive;
    let bytes = index.read(disc, resource).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, Some(1)).ok()?;
    let c = chain.chunks.iter().find(|c| c.kind == 4)?;
    let tex = neopets_data::texture::TextureChunk::parse(&bytes[c.payload.clone()]).ok()?;
    let mem = tex.gs_memory();
    let t = tex.textures().next()?;
    let pal = tex.first_palette_for(t)?;
    tex.decode(&mem, t, pal).ok()
}

#[derive(Default)]
pub struct MenuCache {
    /// Each picture's edge strips, by its image and side.
    edges: HashMap<(AssetId<Image>, bool), Option<Handle<Image>>>,
    /// The HUD art's button-picture count the sprites were made with.
    style: u32,
    /// The sprites were made with the controller pictures (another local player's page).
    pad: bool,
    sprites: HashMap<(usize, u32, u32, u8), Handle<Image>>,
    labels: HashMap<usize, (Handle<Image>, u32, u32, i32)>,
    texts: HashMap<(usize, Vec<u8>, i32, [u8; 4]), Option<(Handle<Image>, u32, u32, i32)>>,
    pictures: HashMap<u32, Option<neopets_data::texture::Image>>,
    /// The map marker's image, redrawn each frame at the marker's angle.
    marker: Option<Handle<Image>>,
    /// Picture files read (a user's world's map picture, part 51), by file and time.
    files: HashMap<(std::path::PathBuf, u64), Option<Handle<Image>>>,
}

/// SPEC-0035 6.1 rules 10 and 11: the book's flat page, 448 x 448: the 128 x 128 paper picture
/// over the whole page, then each laid-out line in the book's glyph sheet, colour (100, 100,
/// 100, 128), every glyph's advance plus the line's extra and each candidate's further extra.
pub(crate) fn book_page(b: &neopets_data::book::Book, words: &neopets_sim::book::PageWords) -> neopets_data::texture::Image {
    const N: u32 = 448;
    let mut rgba = vec![0u8; (N * N * 4) as usize];
    if let Some(p) = &b.paper {
        for y in 0..N {
            for x in 0..N {
                let (sx, sy) = (x * p.width / N, y * p.height / N);
                let si = ((sy * p.width + sx) * 4) as usize;
                let di = ((y * N + x) * 4) as usize;
                rgba[di..di + 4].copy_from_slice(&p.rgba[si..si + 4]);
            }
        }
    }
    if let (Some(font), Some(sheet)) = (&b.font, &b.sheet) {
        let advance = |c: u8| font.glyph(c).map(|g| g.advance as i32);
        for line in neopets_sim::book::layout(&b.body, b.style, words, font.line_height(), &advance) {
            let mut pen = 0.0f32;
            let mut glyphs = Vec::new();
            for &c in &b.body[line.start..line.end] {
                let Some(g) = font.glyph(c) else { continue };
                glyphs.push((pen, g));
                pen += g.advance as f32 + line.glyph_extra + if c == b' ' || c == b'_' { line.space_extra } else { 0.0 };
            }
            let (img, up) = neopets_data::frontend::render_glyphs(sheet, font.line_height(), &glyphs, [100, 100, 100, 128]);
            let (ox, oy) = (line.x, line.y - up);
            for y in 0..img.height as i32 {
                for x in 0..img.width as i32 {
                    let (dx, dy) = (ox + x, oy + y);
                    if dx < 0 || dy < 0 || dx >= N as i32 || dy >= N as i32 {
                        continue;
                    }
                    let si = ((y as u32 * img.width + x as u32) * 4) as usize;
                    let a = img.rgba[si + 3] as u32;
                    if a == 0 {
                        continue;
                    }
                    let di = ((dy as u32 * N + dx as u32) * 4) as usize;
                    for k in 0..3 {
                        rgba[di + k] = ((img.rgba[si + k] as u32 * a + rgba[di + k] as u32 * (255 - a)) / 255) as u8;
                    }
                    rgba[di + 3] = 255;
                }
            }
        }
    }
    neopets_data::texture::Image { width: N, height: N, rgba }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_menu(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    menu: Option<Res<Menu>>,
    art: Option<Res<HudArt>>,
    mut archive: Option<ResMut<crate::Archive>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
    mut items: Query<(&MenuItem, &mut Node, &mut ImageNode, &mut Visibility), (Without<MenuBackdrop>, Without<MenuEdge>)>,
    mut edges: Query<(&MenuEdge, &mut Node, &mut ImageNode, &mut Visibility), (Without<MenuBackdrop>, Without<MenuItem>)>,
    settings: Res<crate::display::DisplaySettings>,
    mut backdrop: Query<&mut Visibility, (With<MenuBackdrop>, Without<MenuItem>, Without<MenuEdge>)>,
    mut cache: Local<MenuCache>,
    mut pool: Local<usize>,
    mut hits_out: ResMut<MenuHits>,
) {
    hits_out.0.clear();
    let in_play = state.as_ref().is_some_and(|s| s.play.spawned);
    let _span = crate::perf::span("sync_menu");
    let (Some(_state), Some(menu), Some(art)) = (state, menu, art) else { return };
    // Another local player's item screen draws its controller's pictures (user report 345).
    let pad_page = _state.play.menu_player >= 1 && !_state.play.net_follow;
    if cache.style != art.style || cache.pad != pad_page {
        cache.style = art.style;
        cache.pad = pad_page;
        cache.sprites.clear();
    }
    let Some(window) = windows.iter().next() else { return };
    let flow = &menu.flow;
    // Play and the box host draw over the running world (the box itself is the HUD's).
    let mut draws = if matches!(flow.current, menus::PLAY | menus::BOX_HOST) { Vec::new() } else { menus::draw_list(&art.f, flow.current, flow.focus, flow.pc()) };
    // This build: the Options page without its Controls item (its options are on the Keyboard
    // & Gamepad page).
    menus::hide_controls_item(&art.f, flow, &mut draws);
    // Part 51: a user's world's map page shows its own picture; the title says which new game starts.
    menus::user_map_picture(&art.f, flow, &mut draws);
    draws.extend(menus::campaign_draws(&art.f, flow));
    // The mouse's rows (this build): the picker's and the journal's bars, the Options page's
    // added rows.
    let mut tagged: Vec<(usize, Hit)> = Vec::new();
    let (picker, bars) = menus::picker_rows(&art.f, flow);
    tagged.extend(bars.into_iter().map(|(i, k)| (draws.len() + i, Hit::Slot(k))));
    draws.extend(picker);
    draws.extend(menus::credits_draws(&art.f, flow));
    let lines = _state.play.item_lines(flow.pc().items.selected);
    draws.extend(menus::item_draws(&art.f, flow, &lines));
    draws.extend(menus::map_draws(&art.f, flow));
    let (journal, bars) = menus::journal_rows(&art.f, flow);
    tagged.extend(bars.into_iter().map(|(i, r)| (draws.len() + i, Hit::Row(r))));
    draws.extend(journal);
    draws.extend(menus::book_draws(&art.f, flow));
    let added = draws.len();
    draws.extend(menus::display_draws(&art.f, flow));
    if flow.current == menus::OPTIONS {
        let n = menus::items(&art.f, menus::OPTIONS).len();
        tagged.extend((added..draws.len()).map(|i| (i, Hit::Focus(n + i - added))));
    }
    tagged.extend(menus::hits(&art.f, flow, &draws));
    // NEOPETS_TRACE_DRAWS: every menu draw with its node's ancestor chain (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_DRAWS").is_some() && flow.pass % 120 == 1 {
        for d in &draws {
            let (kind, node, x, y) = match d {
                menus::Draw::Sprite { node, x, y, .. } => ("sprite", *node, *x, *y),
                menus::Draw::Label { node, x, y, .. } => ("label", *node, *x, *y),
                _ => continue,
            };
            let mut chain = Vec::new();
            let mut n = Some(node);
            while let Some(k) = n {
                chain.push(format!("{k}(h{} a{})", art.f.nodes[k].handler, art.f.nodes[k].arg));
                n = art.f.nodes[k].parent;
            }
            println!("draw {kind} at {x:.0},{y:.0}: {}", chain.join(" < "));
        }
    }
    // Grow the pool of UI entities to the draw count.
    if backdrop.is_empty() {
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            BackgroundColor(Color::BLACK),
            Visibility::Hidden,
            MenuBackdrop,
            GlobalZIndex(29),
        ));
    }
    for mut v in &mut backdrop {
        // In play the pages stand over the frozen world: SPEC-0035 G.3, the pause and options pictures are mostly transparent,
        // and the book reader's page is drawn by book_view. Only the front end before a game has black behind it, though
        // the start world is loaded and built under the title (`Flow::game_on`; it showed beside the 4:3 page).
        *v = if draws.is_empty() || (in_play && flow.game_on) || flow.current == menus::BOOK { Visibility::Hidden } else { Visibility::Inherited };
    }
    if *pool < draws.len() {
        for i in *pool..draws.len() + 8 {
            // Each item is stacked by its draw index, so later draws cover earlier ones.
            commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, MenuItem(i), GlobalZIndex(30 + i as i32)));
            for right in [false, true] {
                commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default().with_mode(bevy::ui::widget::NodeImageMode::Stretch), Visibility::Hidden, MenuEdge(i, right), GlobalZIndex(30 + i as i32)));
            }
        }
        *pool = draws.len() + 8;
        return;
    }
    // In split screen a player's own pages (its item screen and its L2 and R2 neighbours, the
    // quest journal and the map) are drawn in that player's part, fitted as its HUD is (the
    // user's request); the pause page, options, loading and saving keep the whole window.
    let area = {
        let p = &_state.play;
        let players = crate::coop::on_screen(p);
        let own_page = (flow.items()..flow.items() + 3).contains(&flow.current) || matches!(flow.current, menus::JOURNAL | menus::MAPS);
        let view = if p.net_follow { 0 } else { p.menu_player };
        (in_play && players > 1 && own_page).then(|| crate::coop::view_rect(players, settings.coop_split == 1, view)).flatten()
    };
    let (ax, ay, aw, ah) = match area {
        Some(r) => {
            let (hw, hh) = (window.width() / 2.0, window.height() / 2.0);
            (hw * r[0] as f32, hh * r[1] as f32, hw * r[2] as f32, hh * r[3] as f32)
        }
        None => (0.0, 0.0, window.width(), window.height()),
    };
    let s = (aw / 512.0).min(ah / 448.0);
    let (ox, oy) = (ax + (aw - 512.0 * s) / 2.0, ay + (ah - 448.0 * s) / 2.0);
    let crate::hud_view::HudArtParts { f, mem } = art.parts();
    let wide_pictures: Vec<bool> = draws.iter().map(|d| matches!(d, Draw::Sprite { w, .. } | Draw::Picture { w, .. } if *w >= WIDE)).collect();
    // Build what the draws need.
    let mut placed: Vec<Option<(Handle<Image>, f32, f32, f32, f32, Color)>> = Vec::with_capacity(draws.len());
    for d in &draws {
        placed.push(match d.clone() {
            Draw::Sprite { node, x, y, w, h, colour, texels } => {
                let [iw, ih] = texels;
                let frame = flow.sprite_frame(f, node);
                let key = (node, iw, ih, frame);
                if !cache.sprites.contains_key(&key) {
                    let asset = f.sprite(node).map(|sp| sp.asset);
                    let img = match asset.and_then(|a| f.assets.get(a as usize).copied()) {
                        Some(Asset::Picture(v)) => {
                            let r = 575 + v;
                            if !cache.pictures.contains_key(&r) {
                                let p = archive.as_deref_mut().and_then(|a| picture(a, r));
                                cache.pictures.insert(r, p);
                            }
                            cache.pictures[&r].as_ref().map(|pic| {
                                let mut rgba = Vec::with_capacity((iw * ih * 4) as usize);
                                for yy in 0..ih {
                                    for xx in 0..iw {
                                        let (sx, sy) = (xx.min(pic.width - 1), yy.min(pic.height - 1));
                                        let i = ((sy * pic.width + sx) * 4) as usize;
                                        rgba.extend_from_slice(&pic.rgba[i..i + 4]);
                                    }
                                }
                                neopets_data::texture::Image { width: iw, height: ih, rgba }
                            })
                        }
                        _ => f.sprite_image_at_with(mem, node, iw, ih, frame, if pad_page { &art.pad_overrides } else { &f.sprite_overrides }),
                    };
                    if let Some(img) = img {
                        cache.sprites.insert(key, images.add(crate::rgba_image(img.width, img.height, img.rgba)));
                    }
                }
                let c = |v: u8| v as f32 / 128.0;
                cache.sprites.get(&key).map(|h0| (h0.clone(), x, y, w, h, Color::srgba(c(colour[0]), c(colour[1]), c(colour[2]), c(colour[3]).min(1.0))))
            }
            Draw::Label { node, x, y, scale } => {
                if !cache.labels.contains_key(&node) {
                    if let Some(l) = f.label(node).filter(|l| l.font >= 0) {
                        if let Some((img, base)) = f.text_image(mem, l.font as usize, &l.text, l.spacing as i32, l.colour) {
                            let (w, h) = (img.width, img.height);
                            cache.labels.insert(node, (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
                        }
                    }
                }
                cache.labels.get(&node).map(|(h0, w, h, base)| (h0.clone(), x, y - *base as f32 * scale, *w as f32 * scale, *h as f32 * scale, Color::WHITE))
            }
            Draw::Marker { node, x, y, angle, colour } => {
                // SPEC-0051 section 7 (corrected 2026-11-11): each corner offset (x, y) of the
                // 32 x 32 quad goes to the screen offset (k C x - S y, S x + C y), the factor k =
                // 0.857142 on the C x term only; drawn into a 48 x 48 image by the inverse map,
                // nearest texel.
                const N: i32 = 48;
                let src = f.sprite_image(mem, node, 32, 32);
                let (c, s) = (angle.cos(), angle.sin());
                let mut rgba = vec![0u8; (N * N * 4) as usize];
                if let Some(src) = src {
                    for oy in 0..N {
                        for ox in 0..N {
                            let (sx, sy) = (ox as f32 + 0.5 - N as f32 / 2.0, oy as f32 + 0.5 - N as f32 / 2.0);
                            // Inverse of [[k C, -S], [S, C]].
                            const K: f32 = 0.857142;
                            let det = K * c * c + s * s;
                            if det.abs() < 1e-6 {
                                continue;
                            }
                            let (lx, ly) = ((c * sx + s * sy) / det, (-s * sx + K * c * sy) / det);
                            let (tx, ty) = ((lx + 16.0).floor() as i32, (ly + 16.0).floor() as i32);
                            if (0..32).contains(&tx) && (0..32).contains(&ty) {
                                let i = ((ty * 32 + tx) * 4) as usize;
                                let o = ((oy * N + ox) * 4) as usize;
                                rgba[o..o + 4].copy_from_slice(&src.rgba[i..i + 4]);
                            }
                        }
                    }
                }
                let image = crate::rgba_image(N as u32, N as u32, rgba);
                let handle = match cache.marker.as_ref() {
                    Some(h0) => {
                        if let Some(mut img) = images.get_mut(h0) {
                            *img = image;
                        }
                        h0.clone()
                    }
                    None => {
                        let h0 = images.add(image);
                        cache.marker = Some(h0.clone());
                        h0
                    }
                };
                let k = |v: u8| v as f32 / 128.0;
                Some((handle, (x - N as f32 / 2.0).round(), (y - N as f32 / 2.0).round(), N as f32, N as f32, Color::srgba(k(colour[0]), k(colour[1]), k(colour[2]), k(colour[3]).min(1.0))))
            }
            Draw::Picture { path, stamp, x, y, w, h } => {
                let key = (path, stamp);
                if !cache.files.contains_key(&key) {
                    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
                    let img = std::fs::read(&key.0).ok().and_then(|b| Image::from_buffer(&b, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, bevy::asset::RenderAssetUsages::default()).ok());
                    if img.is_none() {
                        warn!("The map picture {} couldn't be read", key.0.display());
                    }
                    cache.files.insert(key.clone(), img.map(|i| images.add(i)));
                }
                cache.files[&key].clone().map(|h0| (h0, x, y, w, h, Color::WHITE))
            }
            Draw::Text { font, text, spacing, x, y, colour } => {
                // The alpha is applied to the drawn image, so a fading row reuses its image.
                let alpha = colour[3];
                let key = (font, text, spacing, [colour[0], colour[1], colour[2], 128]);
                if !cache.texts.contains_key(&key) {
                    let made = f.text_image(mem, font, &key.1, spacing, key.3).map(|(img, base)| {
                        let (w, h) = (img.width, img.height);
                        (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base)
                    });
                    cache.texts.insert(key.clone(), made);
                }
                cache.texts[&key].as_ref().map(|(h0, w, h, base)| (h0.clone(), x, y - *base as f32, *w as f32, *h as f32, Color::srgba(1.0, 1.0, 1.0, (alpha as f32 / 128.0).min(1.0))))
            }
        });
    }
    // The console frame is 512 x 448: a quad wholly outside it is never seen there (the Charms
    // tab's off-page prompt, node 196 at x 570), so it is not drawn into the side bars here.
    for p in placed.iter_mut() {
        if p.as_ref().is_some_and(|&(_, x, y, w, h, _)| x >= 512.0 || y >= 448.0 || x + w <= 0.0 || y + h <= 0.0) {
            *p = None;
        }
    }
    // The mouse's targets in window pixels: the page's fixed places, then its draws (a later
    // draw over an earlier one, as drawn).
    let to_window = |x: f32, y: f32, w: f32, h: f32| Rect::new(ox + x * s, oy + y * s, ox + (x + w) * s, oy + (y + h) * s);
    hits_out.0.extend(menus::zones(&art.f, flow).into_iter().map(|(r, h)| (to_window(r[0], r[1], r[2], r[3]), h)));
    tagged.sort_by_key(|t| t.0);
    for (i, h) in tagged {
        if let Some(Some((_, x, y, w, hh, _))) = placed.get(i) {
            hits_out.0.push((to_window(*x, *y, *w, *hh), h));
        }
    }
    // NEOPETS_TRACE_HITS (diagnostic): the mouse's targets, every 120 passes.
    if crate::envs::var_os("NEOPETS_TRACE_HITS").is_some() && flow.pass % 120 == 1 {
        for (r, h) in &hits_out.0 {
            println!("hit {h:?} at {:.0},{:.0} to {:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y);
        }
    }
    // A wide window: the edge column of a picture reaching the frame's side is stretched out to the window's side, so its
    // colours carry on and a see-through picture stays see-through (this build's option, Menu edges in Display).
    for (edge, mut node, mut image, mut vis) in &mut edges {
        let shown = placed.get(edge.0).cloned().flatten().filter(|p| settings.menu_edges && ox - ax > 0.5 && wide_pictures.get(edge.0).copied().unwrap_or(false) && if edge.1 { p.1 + p.3 >= 512.0 - 0.5 } else { p.1 <= 0.5 });
        let Some((handle, x, y, w, h, colour)) = shown else {
            *vis = Visibility::Hidden;
            continue;
        };
        if !cache.edges.contains_key(&(handle.id(), edge.1)) {
            let strip = images.get(&handle).and_then(|img| {
                let (iw, ih) = (img.width() as usize, img.height() as usize);
                let data = img.data.as_ref()?;
                let column = if edge.1 { iw.checked_sub(1)? } else { 0 };
                let mut edge = Vec::with_capacity(ih);
                for row in 0..ih {
                    let at = (row * iw + column) * 4;
                    let px = data.get(at..at + 4)?;
                    edge.push([px[0] as u32, px[1] as u32, px[2] as u32, px[3] as u32]);
                }
                // Softened along its height: each row alone stretched into a stripe on a textured page (the quest scroll).
                let radius = (ih / 24).max(1);
                let mut rgba = Vec::with_capacity(ih * 4);
                for row in 0..ih {
                    let near = &edge[row.saturating_sub(radius)..(row + radius + 1).min(ih)];
                    let n = near.len() as u32;
                    for k in 0..4 {
                        rgba.push((near.iter().map(|p| p[k]).sum::<u32>() / n) as u8);
                    }
                }
                Some(crate::rgba_image(1, ih as u32, rgba))
            });
            let strip = strip.map(|s| images.add(s));
            cache.edges.insert((handle.id(), edge.1), strip);
        }
        let Some(strip) = cache.edges[&(handle.id(), edge.1)].clone() else {
            *vis = Visibility::Hidden;
            continue;
        };
        // Out to the sides of the page's area (the window, or the player's part).
        node.left = Val::Px(if edge.1 { ox + (x + w) * s - 1.0 } else { ax });
        node.width = Val::Px(if edge.1 { ax + aw - (ox + (x + w) * s) + 1.0 } else { ox + x * s - ax + 1.0 });
        node.top = Val::Px(oy + y * s);
        node.height = Val::Px(h * s);
        image.image = strip;
        image.color = colour;
        *vis = Visibility::Inherited;
    }
    for (item, mut node, mut image, mut vis) in &mut items {
        match placed.get(item.0).cloned().flatten() {
            Some((handle, x, y, w, h, colour)) => {
                node.left = Val::Px(ox + x * s);
                node.top = Val::Px(oy + y * s);
                node.width = Val::Px(w * s);
                node.height = Val::Px(h * s);
                image.image = handle;
                image.color = colour;
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}
