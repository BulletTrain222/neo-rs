//! Text chat for online play (docs/MULTIPLAYER.md, Text chat; this build's feature, the user's
//! request of 2026-12-15; not in the original game). In play while online (hosting, with or
//! without a joiner in yet, or a joiner in the host's game; a talk or text box on screen too), the Chat key (Y by default; the Controls page) opens a box
//! at the bottom left. The keyboard types there and the game takes none of it, until Enter sends
//! the line or Esc closes the box; a controller still plays. Each line shows for SHOWN seconds
//! after the player's number in the player's tag colour (coop.rs), and the last KEPT all show
//! while the box is open. The lines travel as net/mod.rs's chat messages.

use crate::bindings::{self, Bindings};
use crate::net::Net;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

/// How long a line shows (seconds), and how many lines are kept.
const SHOWN: f64 = 12.0;
const KEPT: usize = 8;

/// The chat box and the lines on screen.
#[derive(Resource, Default)]
pub struct Chat {
    /// The line being typed, while the box is open.
    pub typing: Option<String>,
    /// The keys held as the box closed: the game takes each again once it is let go.
    pub muted: Vec<KeyCode>,
    /// The lines (player, words, when it came in seconds of the run), oldest first.
    lines: std::collections::VecDeque<(u8, String, f64)>,
    /// Lines taken so far (a new one redraws the box), and those from the other players.
    count: usize,
    heard: usize,
}

impl Chat {
    /// Whether key `k` is the chat box's now, not the game's (bindings.rs `read_pad`).
    pub fn takes(&self, k: KeyCode) -> bool {
        self.typing.is_some() || self.muted.contains(&k)
    }
}

/// The box opened by the Chat key, the typing, and Enter or Esc. Runs before `read_pad`, so the
/// keys of the frame the box opens or closes are not also the game's.
#[allow(clippy::too_many_arguments)]
pub fn chat_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    bindings: Res<Bindings>,
    menu: Option<Res<crate::menu_view::Menu>>,
    mut net: ResMut<Net>,
    mut chat: ResMut<Chat>,
    mut reader: MessageReader<KeyboardInput>,
    time: Res<Time<bevy::time::Real>>,
    mut said: Local<(usize, bool)>,
) {
    chat.muted.retain(|k| keys.pressed(*k));
    let typed: Vec<Key> = reader.read().filter(|k| k.state.is_pressed()).map(|k| k.logical_key.clone()).collect();
    // (In play, talks and text boxes included: the box host page is play with a box up.)
    let open = menu.as_ref().is_some_and(|m| matches!(m.flow.current, crate::menus::PLAY | crate::menus::BOX_HOST)) && net.can_chat();
    // NEOPETS_CHAT_SAY="s:words;..." (diagnostic, for the online check): each line said at the
    // first frame at or past s seconds of the run while chat is open, and once
    // NEOPETS_CHAT_AFTER (if set) lines from the other players have come. NEOPETS_CHAT_TYPE=words:
    // the box opens with them typed (never sent) as chat opens, for pictures.
    if open {
        let after = crate::envs::var("NEOPETS_CHAT_AFTER").ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
        if let Some(v) = crate::envs::var("NEOPETS_CHAT_SAY").ok().filter(|_| chat.heard >= after) {
            if let Some((at, words)) = v.split(';').nth(said.0).and_then(|e| e.split_once(':')) {
                if at.trim().parse::<f64>().is_ok_and(|s| time.elapsed_secs_f64() >= s) {
                    said.0 += 1;
                    net.say(words);
                }
            }
        }
        if let Some(words) = crate::envs::var("NEOPETS_CHAT_TYPE").ok().filter(|_| !said.1 && chat.typing.is_none()) {
            said.1 = true;
            chat.typing = Some(words);
            return;
        }
    }
    let Some(mut line) = chat.typing.take() else {
        let pressed = bindings.keys[bindings::CHAT].iter().flatten().any(|i| match *i {
            bindings::Input::Key(k) => keys.just_pressed(k),
            bindings::Input::Mouse(m) => mouse.just_pressed(m),
        });
        // (The key's own letter this frame is not typed.)
        if open && pressed {
            chat.typing = Some(String::new());
        }
        return;
    };
    // Out of play, or the session ended: the box closes and its line is dropped.
    if !open {
        chat.muted = keys.get_pressed().copied().collect();
        return;
    }
    let mut done = None;
    for k in &typed {
        match k {
            Key::Enter => {
                done = Some(true);
                break;
            }
            Key::Escape => {
                done = Some(false);
                break;
            }
            Key::Backspace => {
                line.pop();
            }
            Key::Space => line.push(' '),
            Key::Character(c) => line.extend(c.chars().filter(|c| !c.is_control())),
            _ => {}
        }
    }
    let line: String = line.chars().take(crate::net::CHAT_LONGEST).collect();
    match done {
        Some(send) => {
            if send {
                net.say(&line);
            }
            chat.muted = keys.get_pressed().copied().collect();
        }
        None => chat.typing = Some(line),
    }
}

/// The chat's root node (redrawn when its lines change).
#[derive(Component)]
pub struct ChatRoot;

/// A line's player: "P2", or "Player" for a joiner without a seat yet.
fn name(from: u8) -> String {
    if from == 0 {
        "Player:".into()
    } else {
        format!("P{from}:")
    }
}

/// The lines that came in, shown at the bottom left with the box while it is open.
pub fn show_chat(mut commands: Commands, time: Res<Time<bevy::time::Real>>, mut net: ResMut<Net>, mut chat: ResMut<Chat>, roots: Query<Entity, With<ChatRoot>>, mut last: Local<Option<(usize, usize, Option<String>, bool)>>) {
    let now = time.elapsed_secs_f64();
    for (from, words) in std::mem::take(&mut net.chat_new) {
        // NEOPETS_TRACE_CHAT (diagnostic): each line as it shows.
        if crate::envs::var_os("NEOPETS_TRACE_CHAT").is_some() {
            println!("CHAT {} {words}", name(from));
        }
        chat.heard += (from != net.my_number()) as usize;
        chat.lines.push_back((from, words, now));
        chat.count += 1;
        while chat.lines.len() > KEPT {
            chat.lines.pop_front();
        }
    }
    let typing = chat.typing.clone();
    let shown: Vec<(u8, String)> = chat.lines.iter().filter(|l| typing.is_some() || now - l.2 < SHOWN).map(|l| (l.0, l.1.clone())).collect();
    // Hosting with no one in: the box says so.
    let alone = net.role == crate::net::Role::Host && !net.any_peer();
    let key = (shown.len(), chat.count, typing.clone(), alone);
    if last.as_ref() == Some(&key) {
        return;
    }
    *last = Some(key);
    for e in &roots {
        commands.entity(e).despawn();
    }
    if shown.is_empty() && typing.is_none() {
        return;
    }
    let font = |size: f32| TextFont { font_size: bevy::text::FontSize::Px(size), ..default() };
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: px(16), bottom: Val::Percent(30.0), max_width: Val::Vw(46.0), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexStart, row_gap: px(3), ..default() },
            GlobalZIndex(900),
            ChatRoot,
        ))
        .with_children(|root| {
            for (from, words) in shown {
                let colour = crate::coop::TAG_COLOURS[(from.max(1) as usize - 1).min(3)];
                root.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(6), padding: UiRect::axes(px(8), px(3)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)))).with_children(|row| {
                    row.spawn((Text::new(name(from)), font(22.0), TextColor(colour)));
                    row.spawn((Text::new(words), font(22.0), TextColor(Color::WHITE)));
                });
            }
            if let Some(t) = typing {
                root.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(px(8), px(4)), ..default() }, BackgroundColor(Color::srgba(0.04, 0.07, 0.14, 0.88)))).with_children(|b| {
                    b.spawn((Text::new(format!("Say: {t}_")), font(22.0), TextColor(Color::srgb(1.0, 0.95, 0.7))));
                    // (On a line of its own, so the box stays narrow beside a talk box.)
                    if alone {
                        b.spawn((Text::new("No one has joined yet"), font(15.0), TextColor(Color::srgb(0.65, 0.68, 0.75))));
                    }
                    b.spawn((Text::new("Enter sends, Esc closes"), font(15.0), TextColor(Color::srgb(0.65, 0.68, 0.75))));
                });
            }
        });
}

/// The letter keys A to Z, for `test_keys`.
const LETTERS: [KeyCode; 26] = [
    KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyH, KeyCode::KeyI,
    KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL, KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR,
    KeyCode::KeyS, KeyCode::KeyT, KeyCode::KeyU, KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX, KeyCode::KeyY, KeyCode::KeyZ,
];

/// NEOPETS_CHAT_KEYS="s:keys;s:keys" (diagnostic, for the chat checks): from s seconds of the run, each key of the
/// comma-separated list (a letter, Space, Enter, Escape or Tab) is pressed on one frame and let go on the next, as the
/// window's own keyboard events, before Bevy's input step reads them; so the Chat key and the box's typing are
/// tested as a player's keys reach them. A key written with a + after it ("W+") is pressed and kept down, one with a -
/// ("W-") let go (bug reports 437 to 439: walking with a menu open).
pub fn test_keys(
    mut out: MessageWriter<KeyboardInput>,
    window: Query<Entity, With<bevy::window::PrimaryWindow>>,
    time: Res<Time<bevy::time::Real>>,
    mut plan: Local<Option<Vec<(f64, Vec<String>)>>>,
    mut at: Local<(usize, usize, bool)>,
    play: Option<Res<crate::PlayState>>,
    mut start: Local<Option<f64>>,
) {
    // NEOPETS_KEYS_FROM_PLAY=n (diagnostic, the multiplayer sweep): the times count from the first frame with a game
    // n ticks in (60 if not a number; a window alone and a joiner then press at the same point of their games; a
    // joiner's own moves are its own from tick 150, play.rs PREDICT_SETTLE), and each press prints
    // "KEY tick T name Pressed/Released" with the play tick.
    let from_play = crate::envs::var("NEOPETS_KEYS_FROM_PLAY").ok().map(|v| v.trim().parse::<u64>().unwrap_or(60));
    let tick = play.as_ref().map(|p| p.play.ticks);
    if let Some(n) = from_play.filter(|_| start.is_none()) {
        if tick.is_some_and(|t| t >= n) {
            *start = Some(time.elapsed_secs_f64());
        } else {
            return;
        }
    }
    let now = time.elapsed_secs_f64() - start.unwrap_or(0.0);
    let plan = plan.get_or_insert_with(|| {
        let v = crate::envs::var("NEOPETS_CHAT_KEYS").unwrap_or_default();
        v.split(';')
            .filter_map(|e| {
                let (s, keys) = e.split_once(':')?;
                Some((s.trim().parse().ok()?, keys.split(',').map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect()))
            })
            .collect()
    });
    let (entry, key, down) = &mut *at;
    let Some((s, keys)) = plan.get(*entry) else {
        return;
    };
    if now < *s {
        return;
    }
    let Ok(window) = window.single() else {
        return;
    };
    let Some(name) = keys.get(*key) else {
        (*entry, *key) = (*entry + 1, 0);
        return;
    };
    // "W+" presses and keeps it down, "W-" lets it go: one event, no release frame.
    let (name, only) = match name.strip_suffix('+') {
        Some(n) => (n, Some(bevy::input::ButtonState::Pressed)),
        None => match name.strip_suffix('-').filter(|n| !n.is_empty()) {
            Some(n) => (n, Some(bevy::input::ButtonState::Released)),
            None => (name.as_str(), None),
        },
    };
    let (code, logical) = match name {
        "Space" => (KeyCode::Space, Key::Space),
        "Enter" => (KeyCode::Enter, Key::Enter),
        "Escape" => (KeyCode::Escape, Key::Escape),
        "Tab" => (KeyCode::Tab, Key::Tab),
        "Up" => (KeyCode::ArrowUp, Key::ArrowUp),
        "Down" => (KeyCode::ArrowDown, Key::ArrowDown),
        "Left" => (KeyCode::ArrowLeft, Key::ArrowLeft),
        "Right" => (KeyCode::ArrowRight, Key::ArrowRight),
        "Shift" => (KeyCode::ShiftLeft, Key::Shift),
        n => match n.chars().next().map(|c| c.to_ascii_lowercase()) {
            Some(c @ 'a'..='z') => (LETTERS[(c as u8 - b'a') as usize], Key::Character(c.to_string().into())),
            _ => {
                *key += 1;
                return;
            }
        },
    };
    let say = |state: bevy::input::ButtonState| {
        if from_play.is_some() {
            println!("KEY tick {} {name} {state:?}", tick.unwrap_or(0));
        }
    };
    if let Some(state) = only {
        say(state);
        out.write(KeyboardInput { key_code: code, logical_key: logical, state, text: None, repeat: false, window });
        *key += 1;
        return;
    }
    let state = if *down { bevy::input::ButtonState::Released } else { bevy::input::ButtonState::Pressed };
    say(state);
    out.write(KeyboardInput { key_code: code, logical_key: logical, state, text: None, repeat: false, window });
    if *down {
        *key += 1;
    }
    *down = !*down;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_takes_every_key_while_open_and_held_keys_until_let_go() {
        let mut c = Chat::default();
        assert!(!c.takes(KeyCode::KeyW));
        c.typing = Some(String::new());
        assert!(c.takes(KeyCode::KeyW) && c.takes(KeyCode::Enter));
        c.typing = None;
        c.muted = vec![KeyCode::Enter];
        assert!(c.takes(KeyCode::Enter) && !c.takes(KeyCode::KeyW));
        assert_eq!((name(2), name(0)), ("P2:".to_string(), "Player:".to_string()));
    }
}
