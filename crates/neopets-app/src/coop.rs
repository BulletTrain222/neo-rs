//! Local co-op (docs/MULTIPLAYER.md step 2; this build's feature, not in the original game):
//! the other players' controllers, their heroes on screen, and the split screen.
//!
//! Starting: the Multiplayer page's Local co-op row (Cross) adds players 2 to 4 beside player 1
//! (`Play::add_player`: player 2 is Roberta while she waits parked, else each is another Tor), as
//! many as its Players row asks for, and Cross again takes them out. A controller press never
//! starts it (the user's choice). Each player's controller is chosen on its row (Auto: player 1
//! keeps the keyboard and the first free controller; players 2 to 4 take the next free ones in
//! the order they were connected). NEOPETS_COOP=1 starts it when play starts, for testing.
//!
//! Split screen: two players share the window top and bottom (or side by side), three have
//! player 1 on the top half and players 2 and 3 on the bottom quarters, four have a quarter
//! each. Player 1's camera draws its part of the scene image; each other player has its own
//! camera and image, shown over its part.
use bevy::camera::{RenderTarget, Viewport};
use bevy::prelude::*;
use neopets_sim::camera::CameraPad;
use neopets_sim::hero::HeroInput;

use crate::{bindings, gpu_skin, PlayState};

/// The most players on one computer.
pub const MAX_PLAYERS: usize = 4;

/// One other player's controller and its input, built each frame; the presses are kept until a
/// tick takes them.
#[derive(Default, Clone)]
pub struct Seat {
    pub pad: Option<Entity>,
    pub input: HeroInput,
    pub cam: CameraPad,
    pub jump: bool,
    pub attack: bool,
    /// The Square press (doors), kept for the next tick.
    pub square: bool,
    /// The D-pad and Triangle presses for its quick-item and Mote panels.
    pub panel: neopets_sim::quick::PanelInput,
    /// Online, a joiner's Switch hero press (this build's one-button switch), kept until a tick takes it.
    pub switch: bool,
    /// While its own page is open and the game plays on (`live_page`): its menu presses (the
    /// rising-edge and button-only words of menus.rs, kept until a tick takes them) and its held
    /// directions.
    pub menu: (u16, u16),
    pub menu_held: u16,
    menu_stick: u16,
}

/// Players 2 to 4 (seats 0 to 2).
#[derive(Resource, Default)]
pub struct Coop {
    pub seats: [Seat; MAX_PLAYERS - 1],
    /// A player's Start in play (its seat): the pause page opens for it (step_sim).
    pub pause: Option<usize>,
    /// Online (net.rs): each joiner's input from its controller (by seat), in place of a local
    /// pad.
    pub remote: [Option<(HeroInput, CameraPad)>; MAX_PLAYERS - 1],
    /// Online: the joiners' players held this tick for want of their controls (net/mod.rs
    /// `feed_inputs`; play.rs `coop_hold`).
    pub hold: [bool; MAX_PLAYERS - 1],
    /// The Local co-op row's press: start (true) or stop (false).
    pub request: Option<bool>,
    /// Local co-op is on: the other players are kept in play (added again after a load).
    pub wanted: bool,
    started: bool,
    /// The players in the game when the Difficulty reminder last looked.
    party_seen: usize,
}

impl Coop {
    /// Seat `i`'s input for one tick (the jump, attack and Square presses are taken).
    pub fn take(&mut self, i: usize) -> (HeroInput, CameraPad) {
        // Online: the joiner's latest input, kept for the next tick with its presses taken.
        if let Some(r) = self.remote.get_mut(i).and_then(Option::as_mut) {
            let out = *r;
            (r.0.jump, r.0.attack, r.0.square) = (false, false, false);
            return out;
        }
        let Some(s) = self.seats.get_mut(i) else { return Default::default() };
        let mut input = s.input;
        input.jump = std::mem::take(&mut s.jump);
        input.attack = std::mem::take(&mut s.attack);
        input.square = std::mem::take(&mut s.square);
        (input, s.cam)
    }

    /// Local co-op ends (going online): the seats let go of their controllers.
    pub fn release_local(&mut self) {
        self.wanted = false;
        for s in &mut self.seats {
            s.pad = None;
        }
    }
}

/// Each player's controller from the rows' choices (0 Auto, k controller k in connection order)
/// and the connected controllers in that order: player 1's (with Auto, the first controller no
/// one chose), then players 2 to 4's (with Auto, the next free ones in order).
pub fn assign<T: Copy + PartialEq>(connected: &[T], choice: [u8; MAX_PLAYERS], players: usize) -> [Option<T>; MAX_PLAYERS] {
    let n = players.min(MAX_PLAYERS);
    let mut out = [None; MAX_PLAYERS];
    let mut used: Vec<T> = Vec::new();
    for k in 0..n {
        // (Player 1's keyboard-alone choice, past the controllers, takes none.)
        if let Some(&e) = (choice[k] as usize).checked_sub(1).filter(|&c| c < crate::display::PAD_CHOICES as usize).and_then(|c| connected.get(c)) {
            if !used.contains(&e) {
                out[k] = Some(e);
                used.push(e);
            }
        }
    }
    for k in 0..n {
        if choice[k] == 0 {
            if let Some(&e) = connected.iter().find(|e| !used.contains(e)) {
                out[k] = Some(e);
                used.push(e);
            }
        }
    }
    out
}

/// The Controller when joining choice (0 as player 1, k controller k): the row's, or
/// NEOPETS_JOIN_PAD's (diagnostic).
pub fn join_pad(row: u8) -> u8 {
    crate::envs::var("NEOPETS_JOIN_PAD").ok().and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(row).min(crate::display::PAD_CHOICES)
}

/// This window's controller choices (`coop_pads`, player 1's first) by its part online, and the
/// controller a hosting window on Auto leaves to a joining one: with Controller when joining set
/// (`join_pad` k), a window that joined plays with controller k alone, and a host whose player 1
/// is on Auto takes every controller but k.
pub fn window_pads(role: crate::net::Role, mut pads: [u8; MAX_PLAYERS], join_pad: u8) -> ([u8; MAX_PLAYERS], Option<u8>) {
    if join_pad == 0 {
        return (pads, None);
    }
    match role {
        crate::net::Role::Join => {
            pads[0] = join_pad;
            (pads, None)
        }
        crate::net::Role::Host if pads[0] == 0 => (pads, Some(join_pad)),
        _ => (pads, None),
    }
}

/// Online with Controller when joining set, each window reads its own controller in the
/// background too (the window in front has the keyboard and mouse).
pub fn pads_apart(net: &crate::net::Net, settings: &crate::display::DisplaySettings) -> bool {
    net.role != crate::net::Role::Off && join_pad(settings.coop_join_pad) != 0
}

/// The Players 2 to 4 volume as a share (0 to 1): the row's percent, or NEOPETS_OTHERS_VOLUME's
/// (diagnostic, for traces too).
pub fn others_volume(percent: u8) -> f32 {
    let p = crate::envs::var("NEOPETS_OTHERS_VOLUME").ok().and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(percent);
    p.min(100) as f32 / 100.0
}

/// Player `view`'s part of the window with `players` on screen, in half-window units (x, y,
/// width, height out of 2 by 2); `side` is the two-player side-by-side layout.
pub fn view_rect(players: usize, side: bool, view: usize) -> Option<[u32; 4]> {
    match (players, view) {
        (0 | 1, 0) => Some([0, 0, 2, 2]),
        (2, 0) => Some(if side { [0, 0, 1, 2] } else { [0, 0, 2, 1] }),
        (2, 1) => Some(if side { [1, 0, 1, 2] } else { [0, 1, 2, 1] }),
        (3, 0) => Some([0, 0, 2, 1]),
        (3, 1) => Some([0, 1, 1, 1]),
        (3, 2) => Some([1, 1, 1, 1]),
        (4.., 0..=3) => Some([view as u32 % 2, view as u32 / 2, 1, 1]),
        _ => None,
    }
}

/// A part of the window in half units as pixels of a `w` by `h` picture: (x, y, width, height).
pub fn rect_pixels(r: [u32; 4], w: u32, h: u32) -> (u32, u32, u32, u32) {
    let (x0, y0) = (w * r[0] / 2, h * r[1] / 2);
    let (x1, y1) = (w * (r[0] + r[2]) / 2, h * (r[1] + r[3]) / 2);
    (x0, y0, x1 - x0, y1 - y0)
}

/// How many players share this window's screen (online, each computer shows one).
pub fn on_screen(p: &crate::play::Play) -> usize {
    // (A story scene on the whole screen with the Cutscenes option on Full screen.)
    if p.net_follow || p.coop_remote || p.scene_full_screen() { 1 } else { (1 + p.others.len()).min(MAX_PLAYERS) }
}

/// The Multiplayer page's Menus set to Keep playing (this build's option; the user's
/// request): in split screen on one computer, a player's own page (its item screen's tabs, the
/// quest journal, the map; drawn in its part) leaves the game running. That player's controller
/// alone works the page and its hero stands; the others play on.
///
/// Online (user reports 432 and 433) the player's own window shows the page, so it counts there
/// too, with the pause page, Options and the settings pages (Display, Gameplay, Sound,
/// Multiplayer, Mods, and the Controls page over Options): a host's menu no longer pauses the
/// joiners, and a joiner's page leaves the world going behind it. In split screen those cover the
/// whole window, so they still pause.
pub fn live_page(p: &crate::play::Play, flow: &crate::menus::Flow) -> bool {
    use crate::menus as m;
    let c = flow.current;
    let own = (flow.items()..flow.items() + 3).contains(&c) || matches!(c, m::JOURNAL | m::MAPS);
    if !p.coop_keep_playing {
        return false;
    }
    if p.net_follow || p.coop_remote {
        own || matches!(c, m::PAUSE | m::OPTIONS | m::DISPLAY)
    } else {
        on_screen(p) > 1 && own
    }
}

/// Whether this window's own controls work its open page and its own hero stands under it: player
/// 1's page here, or any page on a joiner, whose own player is player 2 (bug reports 437 to 439:
/// a joiner's page went to a local player 2's controller, which a joiner has not got, so its own
/// keys and controller did nothing there but the mouse, and they walked its hero under the page
/// instead). NEOPETS_NET_OWN_MENU=0 (diagnostic): the old rule.
pub fn own_page(p: &crate::play::Play) -> bool {
    p.menu_player == 0 || (p.net_follow && crate::envs::var("NEOPETS_NET_OWN_MENU").map_or(true, |v| v.trim() != "0"))
}

/// Each frame: starting and stopping, each player's controller, and the other players' input.
#[allow(clippy::too_many_arguments)]
pub fn read_coop(
    gamepads: Query<(Entity, &Gamepad)>,
    keys: Res<bindings::Bindings>,
    mute: Res<bindings::PadMute>,
    mut coop: ResMut<Coop>,
    mut exclude: ResMut<bindings::PadExclude>,
    play: Option<ResMut<PlayState>>,
    settings: Res<crate::display::DisplaySettings>,
    mut dev: ResMut<crate::dev_menu::DevMenu>,
    menu: Option<Res<crate::menu_view::Menu>>,
    net: Res<crate::net::Net>,
) {
    let in_play = menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY);
    let mut connected: Vec<Entity> = gamepads.iter().map(|(e, _)| e).collect();
    connected.sort();
    // NEOPETS_COOP=n (diagnostic, 2 to 4): that many players, whatever the Players row says.
    let players = crate::envs::var("NEOPETS_COOP").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| (2..=MAX_PLAYERS).contains(n)).unwrap_or(settings.coop_players).clamp(2, MAX_PLAYERS);
    // The Multiplayer page's Controller when joining (NEOPETS_JOIN_PAD=k, diagnostic): a window
    // that joined a game plays with that controller alone; a hosting window on Auto leaves it
    // to the joining one (two windows on one computer, each with its own controller).
    let join_pad = join_pad(settings.coop_join_pad);
    let (choices, left) = window_pads(net.role, settings.coop_pads, join_pad);
    let left_to_joiner = left.and_then(|k| connected.get(k as usize - 1).copied());
    let pads = assign(&connected, choices, players);
    let online = net.role != crate::net::Role::Off;
    // Online with Controller when joining set, the windows' controllers stay apart in the menus
    // too (each window's menus are its own player's).
    let apart = online && join_pad != 0;
    if let Some(on) = coop.request.take() {
        if on && online {
            dev.toast = Some(("Local co-op is off while playing online.".into(), 240));
        } else {
            coop.wanted = on;
            dev.toast = Some((if on { format!("Local co-op: {players} players.") } else { "Local co-op stopped.".into() }, 240));
            info!("co-op: local co-op {}", if on { "started" } else { "stopped" });
        }
    }
    // NEOPETS_COOP=1 (diagnostic): local co-op on when play starts.
    if !coop.started && play.as_ref().is_some_and(|p| p.play.ticks > 0) {
        coop.started = true;
        if crate::envs::var_os("NEOPETS_COOP").is_some() {
            coop.wanted = true;
            info!("co-op: local co-op started (NEOPETS_COOP), {players} players, {} controllers", connected.len());
        }
    }
    let Some(mut play) = play else {
        for s in &mut coop.seats {
            s.pad = None;
        }
        *exclude = bindings::PadExclude::default();
        return;
    };
    // The Multiplayer page's options.
    // NEOPETS_NET_ALONE=1 or 0 (diagnostic): Doors take Only you or Both, whatever the settings
    // file says.
    // The Multiplayer page's colours (a joiner takes the host's with its states).
    if !play.play.net_follow {
        play.play.player_colours = settings.coop_colours;
    }
    // The Gameplay page's Attack turn (NEOPETS_ATTACK_TURN=original, diagnostic, for traces too).
    play.play.steady_turn = settings.steady_turn && crate::envs::var("NEOPETS_ATTACK_TURN").as_deref() != Ok("original");
    // The Multiplayer page's Cutscenes (NEOPETS_COOP_CUTSCENES=player1, diagnostic).
    play.play.coop_scene_full = settings.coop_scene_full && crate::envs::var("NEOPETS_COOP_CUTSCENES").as_deref() != Ok("player1");
    // The Multiplayer page's Players bump (NEOPETS_COOP_BUMP=1, diagnostic, for traces too).
    play.play.coop_bump = settings.coop_bump || crate::envs::var("NEOPETS_COOP_BUMP").as_deref() == Ok("1");
    // The Multiplayer page's Split screen sound (NEOPETS_SPLIT_SOUND=player1, diagnostic, for
    // traces too: player 1's view alone).
    play.play.split_sound_all = settings.coop_sound_all && crate::envs::var("NEOPETS_SPLIT_SOUND").as_deref() != Ok("player1");
    // The Multiplayer page's Players 2 to 4 volume (NEOPETS_OTHERS_VOLUME=percent, diagnostic).
    play.play.others_volume = others_volume(settings.coop_others_volume);
    // The Gameplay page's Camera turning (NEOPETS_CAMERA_TURN=original, diagnostic, for traces too).
    play.play.camera_waits = settings.camera_waits && crate::envs::var("NEOPETS_CAMERA_TURN").as_deref() != Ok("original");
    // The Display page's Field of view (NEOPETS_FOV=degrees, diagnostic, in DisplaySettings::load).
    play.play.follow_focal = crate::display::focal_for(settings.fov);
    let alone = crate::envs::var("NEOPETS_NET_ALONE").ok().map_or(settings.coop_doors_alone, |v| v.trim() != "0");
    // NEOPETS_COOP_RANGE (diagnostic): Stay together's distance, whatever the row says.
    play.play.coop_range = crate::envs::var("NEOPETS_COOP_RANGE").ok().and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(settings.coop_range as f32);
    // NEOPETS_COOP_KEEP (diagnostic): Menus set to Keep playing.
    play.play.coop_keep_playing = settings.coop_keep_playing || crate::envs::var_os("NEOPETS_COOP_KEEP").is_some();
    // Character brightness (display.rs `CHAR_LIGHT_ROW`); NEOPETS_CHAR_LIGHT=original|improved for a run (diagnostic).
    play.play.original_char_light = crate::envs::var("NEOPETS_CHAR_LIGHT").map_or(settings.original_char_light, |v| v.trim() == "original");
    // Talk boxes (display.rs `TALK_ROW`, report 448); NEOPETS_COOP_TALK_OWN=1 for a run (diagnostic).
    play.play.coop_talk_own = settings.coop_talk_own || crate::envs::var("NEOPETS_COOP_TALK_OWN").is_ok_and(|v| v.trim() == "1");
    if (play.play.coop_revive, play.play.coop_partner, play.play.coop_together, play.play.coop_doors_alone) != (settings.coop_revive, settings.coop_partner, settings.coop_together, alone) {
        (play.play.coop_revive, play.play.coop_partner, play.play.coop_together, play.play.coop_doors_alone) = (settings.coop_revive, settings.coop_partner, settings.coop_together, alone);
    }
    // Online, the other player is the joiner's: local co-op ends (its players go).
    let remote = play.play.net_follow || play.play.coop_remote;
    if online && coop.wanted {
        coop.release_local();
        if !remote {
            play.play.remove_player();
        }
        info!("co-op: local co-op ended for online play");
    }
    // The players asked for: added beside player 1 once play runs (and again after a new game
    // or load), and taken out when stopped or fewer are asked for.
    if !remote && !online && play.play.ticks > 0 {
        let want = if coop.wanted { players - 1 } else { 0 };
        while play.play.others.len() < want {
            if !play.play.add_player() {
                break;
            }
            info!("co-op: player {} joined", play.play.others.len() + 1);
        }
        if play.play.others.len() > want {
            play.play.keep_players(want);
            info!("co-op: {} players now", want + 1);
        }
    }
    // The Multiplayer page's Difficulty (this build's optional co-op difficulty scaling;
    // NEOPETS_DIFFICULTY, diagnostic, for traces too), and a reminder when the game gains a player
    // and the level scales for fewer players than are in the game (the host's; a joiner uses its
    // host's level).
    use neopets_sim::difficulty as dif;
    play.play.difficulty = crate::envs::var("NEOPETS_DIFFICULTY").ok().and_then(|v| dif::parse(&v)).unwrap_or(settings.difficulty);
    let party = 1 + play.play.others.len();
    if party != coop.party_seen {
        if party > coop.party_seen.max(1) && !play.play.net_follow && dif::below(play.play.difficulty, party) {
            let line = format!("Difficulty: {}. With {party} players in the game, {} is recommended (Options, Multiplayer, Players).", dif::label(play.play.difficulty), dif::label(dif::recommended(party)));
            dev.toast = Some(match dev.toast.take() {
                Some((t, f)) if f > 60 && !t.starts_with("Difficulty:") => (format!("{t} {line}"), f.max(480)),
                _ => (line, 480),
            });
        }
        coop.party_seen = party;
    }
    let local = if remote { 0 } else { play.play.others.len() };
    for (i, s) in coop.seats.iter_mut().enumerate() {
        s.pad = if i < local { pads[i + 1] } else { None };
    }
    // In a menu every controller drives it; in play each other player's controller is its own
    // alone, and player 1 has the keyboard and its chosen controller (on Auto, every one left).
    // A page open while the game plays on (`live_page`) keeps them apart too: its player's
    // controller works it (player 1's through the virtual pad, another's through its seat).
    let live = menu.as_ref().is_some_and(|m| live_page(&play.play, &m.flow));
    let page_seat = if live && !own_page(&play.play) { play.play.menu_player.checked_sub(1) } else { None };
    *exclude = if in_play || live || apart {
        // Player 1 on the keyboard alone (report 344): no controller drives it.
        let mut others: Vec<Entity> = if choices[0] == crate::display::PAD_KEYBOARD { connected.clone() } else { coop.seats.iter().filter_map(|s| s.pad).collect() };
        others.extend(left_to_joiner);
        bindings::PadExclude { only: pads[0].filter(|_| choices[0] != 0), others }
    } else {
        bindings::PadExclude::default()
    };
    let invert = play.play.options.invert;
    let walk = crate::envs::var_os("NEOPETS_COOP_WALK").is_some();
    let ticks = play.play.ticks;
    for i in 0..coop.seats.len() {
        // A muted controller (the bindings page, or the window in the background) moves no one.
        let pad = coop.seats[i].pad.and_then(|e| gamepads.get(e).ok()).map(|(_, g)| g).filter(|_| !mute.0);
        let Some(g) = pad else {
            let s = &mut coop.seats[i];
            s.input = HeroInput::default();
            s.cam = CameraPad::default();
            // NEOPETS_COOP_WALK (diagnostic, with NEOPETS_COOP): a player with no controller
            // walks ahead, turning its camera slowly, and jumps every 1.5 seconds.
            if walk && i < local {
                s.input.forward = 1.0;
                s.cam.right_x = 170;
                s.jump |= ticks % 90 == 45;
                s.attack |= ticks % 90 == 20;
            }
            // NEOPETS_COOP_SWITCHAT=T (diagnostic): a player with no controller presses L1 and
            // R1 (the hero switch) for ticks T to T+5.
            if let Some(t) = crate::envs::var("NEOPETS_COOP_SWITCHAT").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
                if i < local && (t..t + 6).contains(&ticks) {
                    (s.input.guard, s.input.run) = (true, true);
                }
            }
            continue;
        };
        // In play: Start opens the pause page for this player.
        if in_play && !mute.0 && g.just_pressed(GamepadButton::Start) {
            coop.pause = Some(i);
        }
        let s = &mut coop.seats[i];
        let button = |a: usize| a.checked_sub(bindings::FIRST_BUTTON).and_then(|k| keys.pad[k]);
        let held = |a: usize| button(a).is_some_and(|b| g.pressed(b));
        let pressed = |a: usize| button(a).is_some_and(|b| g.just_pressed(b));
        // Its own page while the game plays on: its presses as menu words (menu_view.rs
        // `menu_words` and `stick_bits`, from this controller alone).
        if page_seat == Some(i) && !mute.0 {
            use crate::menus as m;
            let mut buttons = 0u16;
            for (a, bit) in [(bindings::CROSS, m::CROSS), (bindings::TRIANGLE, m::TRIANGLE), (bindings::SELECT, m::SELECT), (bindings::CIRCLE, m::CIRCLE), (bindings::SQUARE, m::SQUARE), (bindings::START, m::START), (bindings::L1, m::L1), (bindings::R1, m::R1), (bindings::L2, m::L2), (bindings::R2, m::R2)] {
                if pressed(a) {
                    buttons |= bit;
                }
            }
            if g.just_pressed(GamepadButton::Start) {
                buttons |= m::START;
            }
            let stick = crate::menu_view::stick_bits(std::iter::once(g));
            let mut edge = buttons | (stick & !s.menu_stick);
            let mut dir_held = stick;
            for (a, bit) in [(bindings::UP, m::UP), (bindings::DOWN, m::DOWN), (bindings::LEFT, m::LEFT), (bindings::RIGHT, m::RIGHT)] {
                if pressed(a) {
                    edge |= bit;
                }
                if held(a) && bit & (m::LEFT | m::RIGHT) != 0 {
                    dir_held |= bit;
                }
            }
            s.menu_stick = stick;
            s.menu.0 |= edge;
            s.menu.1 |= buttons;
            s.menu_held = dir_held;
        } else {
            (s.menu, s.menu_held, s.menu_stick) = ((0, 0), 0, 0);
        }
        let stick = g.left_stick();
        let (x, y) = (crate::controls::ps2_axis(stick.x), crate::controls::ps2_axis(stick.y));
        s.input = HeroInput {
            side: -x,
            forward: y,
            run: held(bindings::R1),
            square_held: held(bindings::SQUARE),
            cross_held: held(bindings::CROSS),
            guard: held(bindings::L1),
            attack_held: held(bindings::CIRCLE) || held(bindings::R2),
            r2_held: held(bindings::R2),
            circle_held: held(bindings::CIRCLE),
            l2: held(bindings::L2),
            ..Default::default()
        };
        s.jump |= pressed(bindings::CROSS);
        s.attack |= pressed(bindings::CIRCLE) || pressed(bindings::R2);
        s.square |= pressed(bindings::SQUARE);
        s.panel.up |= pressed(bindings::UP);
        s.panel.left |= pressed(bindings::LEFT);
        s.panel.right |= pressed(bindings::RIGHT);
        s.panel.down |= pressed(bindings::DOWN);
        s.panel.triangle |= pressed(bindings::TRIANGLE);
        let r = g.right_stick();
        let byte = |v: f32| (127.5 + 127.5 * v.clamp(-1.0, 1.0)).round() as u8;
        s.cam = CameraPad {
            right_x: if invert.0 { 255 - byte(r.x) } else { byte(r.x) },
            right_y: if invert.1 { 255 - byte(-r.y) } else { byte(-r.y) },
            r3_held: false,
            r3_pressed: false,
            mouse: [0.0; 2],
            yaw: None,
        };
    }
    // NEOPETS_COOP_L2="a-b,c-d" (diagnostic, the Strafe lock-on mod): every local player but player 1 holds L2 on those
    // ticks, with a controller or without.
    if let Ok(v) = crate::envs::var("NEOPETS_COOP_L2") {
        if v.split(',').filter_map(|r| r.trim().split_once('-')).any(|(a, b)| a.trim().parse::<u64>().is_ok_and(|a| ticks >= a) && b.trim().parse::<u64>().is_ok_and(|b| ticks <= b)) {
            for s in coop.seats.iter_mut().take(local) {
                s.input.l2 = true;
            }
        }
    }
}

/// An other player's drawn hero: its root, its GPU joints and the model it was built from.
pub struct Drawn {
    root: Entity,
    joints: Vec<Entity>,
    who: usize,
    outfit: u32,
    colour: u8,
}

#[derive(Component)]
pub struct OtherHero;

/// Each frame: the other players' heroes, spawned from their models and skinned on the GPU from
/// their animation (as player 1's hero, `play_frame`), lit and tinted at their own place.
#[allow(clippy::too_many_arguments)]
pub fn draw_others(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    mut drawn: Local<Vec<Drawn>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<crate::pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
    skin_assets: Res<gpu_skin::SkinAssets>,
    mut joint_query: Query<&mut GlobalTransform, With<gpu_skin::SkinJoint>>,
    mut roots: Query<&mut Transform, With<OtherHero>>,
) {
    let others = play.as_ref().map_or(&[][..], |p| &p.play.others[..]);
    let colours: Vec<u8> = play.as_ref().map_or(Vec::new(), |p| (0..p.play.others.len()).map(|i| p.play.drawn_colour(Some(i))).collect());
    // Gone or changed (hero, outfit or colour): despawned.
    while drawn.len() > others.len() || drawn.iter().zip(others).zip(&colours).any(|((d, o), &c)| d.who != o.who || d.outfit != o.outfit || d.colour != c) {
        if let Some(d) = drawn.pop() {
            commands.entity(d.root).despawn();
        }
    }
    let Some(play) = play else { return };
    let p = &play.play;
    for (i, o) in p.others.iter().enumerate() {
        let at = o.loco.position();
        let f = o.loco.facing;
        let rotation = Quat::from_rotation_y(f[0].atan2(f[2]));
        if drawn.len() <= i {
            // The hero's program-6 parts are drawn solid, as player 1's (`play_frame`).
            // Its multiplayer colour (hero_colour.rs).
            let colour = colours.get(i).copied().unwrap_or(0);
            let mut model = if colour != 0 { crate::hero_colour::recoloured(&o.model, colour) } else { o.model.clone() };
            for part in model.parts.iter_mut().filter(|q| q.program == Some(6) || (!q.colors.is_empty() && q.colors.iter().all(|c| c[3] < 0.5))) {
                for c in &mut part.colors {
                    c[3] = 1.0;
                }
            }
            let parts = crate::part_assets(&model, &mut meshes, &mut materials, &mut images);
            let second = crate::pass1_assets(&model, &mut meshes, &mut pass1_materials, &mut images);
            let bones = o.hero.skin_matrices().len();
            for (k, mesh) in second.iter().map(|(k, m, _, _)| (*k, m)).chain(parts.iter().map(|(k, m, _)| (*k, m))) {
                if !model.parts[k].weights.is_empty() {
                    if let Some(mut m) = meshes.get_mut(mesh) {
                        gpu_skin::prepare_mesh(&mut m, &model.parts[k], bones);
                        if gpu_skin::highlighted(&model.parts[k]) && !model.parts[k].env_map {
                            gpu_skin::prepare_highlight(&mut m, &model.parts[k], bones);
                        }
                    }
                }
            }
            let highlights: std::collections::HashMap<usize, Handle<crate::pass1::Pass1Material>> = crate::highlight_materials(&model, &mut images, &mut pass1_materials).into_iter().collect();
            let mut joints = Vec::new();
            let root = commands
                .spawn((Transform::from_translation(Vec3::from(at)).with_rotation(rotation), Visibility::Visible, OtherHero))
                .with_children(|c| {
                    joints = (0..bones + gpu_skin::DATA_JOINTS + 1).map(|_| c.spawn((GlobalTransform::IDENTITY, gpu_skin::SkinJoint)).id()).collect();
                    let skin = |k: usize| {
                        (!model.parts[k].weights.is_empty()).then(|| (bevy::mesh::skinning::SkinnedMesh { inverse_bindposes: skin_assets.bindposes.clone(), joints: joints.clone() }, bevy::camera::visibility::NoFrustumCulling))
                    };
                    for (k, mesh, material, scroll) in second {
                        let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                        if let Some(s) = scroll {
                            e.insert(crate::pass1::Pass1Scroll(s));
                        }
                        if let Some(s) = skin(k) {
                            e.insert(s);
                        }
                    }
                    for (k, mesh, material) in parts {
                        let mut e = match highlights.get(&k) {
                            Some(h) => c.spawn((Mesh3d(mesh), MeshMaterial3d(h.clone()), Transform::IDENTITY)),
                            None => c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY)),
                        };
                        if let Some(s) = skin(k) {
                            e.insert(s);
                        }
                    }
                })
                .id();
            drawn.push(Drawn { root, joints, who: o.who, outfit: o.outfit, colour });
        }
        let d = &drawn[i];
        if let Ok(mut t) = roots.get_mut(d.root) {
            let want = Transform::from_translation(Vec3::from(at)).with_rotation(rotation);
            if *t != want {
                *t = want;
            }
        }
        let lights = p.lights(None, at);
        let tint = p.draw_tint(None, at);
        let look = gpu_skin::Look { light_rotation: rotation, lights: &lights, tint: tint.unwrap_or([1.0; 3]), slots: if o.hero_flash > 0 { &crate::play::FLASH_COLOUR } else { &[[1.0; 3]; 15] }, ghost: 1.0, at: [0.0; 3] };
        let root = Transform::from_translation(Vec3::from(at)).with_rotation(rotation).compute_affine();
        for (e, m) in d.joints.iter().zip(gpu_skin::joint_matrices(&root, &o.hero.skin_matrices(), &look)) {
            if let Ok(mut g) = joint_query.get_mut(*e) {
                if *g != m {
                    *g = m;
                }
            }
        }
    }
}

/// Another player's camera (split screen; its seat) and the screen node that shows its picture.
#[derive(Component)]
pub struct PlayerCam(pub(crate) usize);

/// The render layer only one player's camera draws (`seat` None player 1, Some(i) `others[i]`;
/// 8 to 11, clear of the book's 1 and the water mirror's 6): what is anchored to that player's
/// screen (its item popup, its caption coin and the popup's sparkles), so another player's view,
/// whose camera stands close by, does not show it floating in the world (the user's report).
pub fn view_layer(seat: Option<usize>) -> usize {
    8 + seat.map_or(0, |i| i + 1)
}

/// Each frame: player 1's camera draws its view layer as well as what it drew (the scene's
/// layer 0 and the water mirror's twins); another player's camera gets its own at its spawn.
pub fn main_view_layer(mut commands: Commands, mains: Query<(Entity, Option<&bevy::camera::visibility::RenderLayers>), (With<Camera3d>, With<crate::orbit::Orbit>, Without<PlayerCam>)>) {
    use bevy::camera::visibility::RenderLayers;
    let mine = RenderLayers::layer(view_layer(None));
    for (e, layers) in &mains {
        match layers {
            Some(l) if l.intersects(&mine) => {}
            Some(l) => {
                commands.entity(e).insert(l.clone().with(view_layer(None)));
            }
            None => {
                commands.entity(e).insert(RenderLayers::from_layers(&[0, crate::water_reflect::LAYER, view_layer(None)]));
            }
        }
    }
}
#[derive(Component)]
pub struct PlayerView(usize);

/// Another player's picture: its own image, the size it was made at and its colour-grade
/// material.
#[derive(Default)]
pub struct Picture {
    image: Option<Handle<Image>>,
    size: (u32, u32),
    grade: Option<Handle<crate::graphics::SceneGrade>>,
}

/// Each frame: with other players on this screen, player 1's camera draws its part of the scene
/// image (`view_rect`), and each other player's 3D camera, following that player's follow
/// camera, draws its own image, shown over its part of the game picture with the same colour
/// grade. Their own images (not parts of the scene image): Bevy's ambient occlusion read a camera
/// drawn at an offset in the target wrongly and left that part nearly black. With player 1
/// alone, its camera draws the whole image again.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn split_cameras(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    target: Res<crate::display::SceneTarget>,
    mut mains: Query<&mut Camera, (With<Camera3d>, With<crate::orbit::Orbit>, Without<PlayerCam>)>,
    mut seconds: Query<(Entity, &PlayerCam, &mut Transform, &mut Projection)>,
    scene_views: Query<&Node, (With<crate::display::SceneView>, Without<PlayerView>)>,
    mut views: Query<(Entity, &PlayerView, &mut Node)>,
    mut images: ResMut<Assets<Image>>,
    mut grades: ResMut<Assets<crate::graphics::SceneGrade>>,
    mut pics: Local<[Picture; MAX_PLAYERS - 1]>,
    settings: Res<crate::display::DisplaySettings>,
) {
    let (w, h) = target.size;
    // Online (net.rs) each computer shows one player full screen: no split.
    let players = if w > 1 && h > 1 { play.as_ref().map_or(1, |p| on_screen(&p.play)) } else { 1 };
    let side = settings.coop_split == 1;
    // Cameras and nodes of players no longer on screen go.
    for (e, c, _, _) in &seconds {
        if c.0 + 1 >= players {
            commands.entity(e).despawn();
        }
    }
    for (e, v, _) in &views {
        if v.0 + 1 >= players {
            commands.entity(e).despawn();
        }
    }
    let main = (players > 1).then(|| view_rect(players, side, 0)).flatten().map(|r| rect_pixels(r, w, h));
    for mut c in &mut mains {
        let want = main.map(|(x, y, pw, ph)| (UVec2::new(x, y), UVec2::new(pw, ph)));
        if c.viewport.as_ref().map(|v| (v.physical_position, v.physical_size)) != want {
            c.viewport = want.map(|(p, s)| Viewport { physical_position: p, physical_size: s, ..default() });
        }
    }
    let Some(play) = play.filter(|_| players > 1) else { return };
    let scene = scene_views.iter().next().and_then(|n| match (n.left, n.top, n.width, n.height) {
        (Val::Px(l), Val::Px(t), Val::Px(sw), Val::Px(sh)) => Some((l, t, sw, sh)),
        _ => None,
    });
    for (i, o) in play.play.others.iter().enumerate().take(players - 1) {
        let Some(r) = view_rect(players, side, i + 1) else { continue };
        let (_, _, pw, ph) = rect_pixels(r, w, h);
        let size = (pw.max(1), ph.max(1));
        let pic = &mut pics[i];
        // Its image, remade when its size changes.
        let mut remade = false;
        if pic.image.is_none() || pic.size != size {
            let mut image = Image::new_target_texture(size.0, size.1, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None);
            image.sampler = bevy::image::ImageSampler::linear();
            let handle = images.add(image);
            if let Some(old) = pic.image.replace(handle.clone()) {
                images.remove(&old);
            }
            pic.size = size;
            remade = true;
            let existing = pic.grade.clone().filter(|g| grades.get(g).is_some());
            match existing {
                Some(g) => {
                    if let Some(mut m) = grades.get_mut(&g) {
                        m.image = handle;
                    }
                }
                None => {
                    let grade = grades.iter().next().map(|(_, g)| g.grade).unwrap_or_default();
                    pic.grade = Some(grades.add(crate::graphics::SceneGrade { grade, image: handle }));
                }
            }
        }
        let Some(image) = pic.image.clone() else { continue };
        let eye = Vec3::from(o.camera.eye);
        let focus = Vec3::from(o.camera.focus);
        let want = Transform::from_translation(eye).looking_to(focus - eye, Vec3::Y);
        // The Field of view (the Display page's), live, as player 1's.
        let fov = 2.0 * (neopets_sim::camera::SCREEN.1 / (2.0 * play.play.follow_focal.max(1.0))).atan();
        match seconds.iter_mut().find(|(_, c, _, _)| c.0 == i) {
            Some((e, _, mut t, mut projection)) => {
                if *t != want {
                    *t = want;
                }
                if let Projection::Perspective(pp) = projection.as_mut() {
                    if (pp.fov - fov).abs() > 1e-6 {
                        pp.fov = fov;
                    }
                }
                if remade {
                    commands.entity(e).insert(RenderTarget::from(image));
                }
            }
            None => {
                commands.spawn((
                    Camera3d::default(),
                    Camera { order: -2 - i as isize, ..default() },
                    RenderTarget::from(image),
                    bevy::core_pipeline::tonemapping::Tonemapping::None,
                    Projection::Perspective(PerspectiveProjection { fov, near: neopets_sim::camera::NEAR, far: 10_560.0, ..default() }),
                    want,
                    bevy::light::cluster::ClusterConfig::Single,
                    bevy::light::ShadowFilteringMethod::Gaussian,
                    bevy::camera::visibility::RenderLayers::from_layers(&[0, view_layer(Some(i))]),
                    PlayerCam(i),
                ));
            }
        }
        // The screen node: this player's part of the game picture (the scene view's rectangle).
        let Some((left, top, width, height)) = scene else { continue };
        let at = |k: u32, size: f32| size * k as f32 / 2.0;
        let want = (Val::Px(left + at(r[0], width)), Val::Px(top + at(r[1], height)), Val::Px(at(r[2], width)), Val::Px(at(r[3], height)));
        match views.iter_mut().find(|(_, v, _)| v.0 == i) {
            Some((_, _, mut n)) => {
                if (n.left, n.top, n.width, n.height) != want {
                    (n.left, n.top, n.width, n.height) = want;
                }
            }
            None => {
                if let Some(g) = pic.grade.clone() {
                    commands.spawn((
                        Node { position_type: PositionType::Absolute, left: want.0, top: want.1, width: want.2, height: want.3, ..default() },
                        bevy::ui_render::prelude::MaterialNode(g),
                        GlobalZIndex(i32::MIN + 2),
                        PlayerView(i),
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controllers_by_choice_and_auto() {
        // Auto everywhere: player 1 the first, then the next in order.
        assert_eq!(assign(&[10, 11, 12, 13], [0; 4], 4), [Some(10), Some(11), Some(12), Some(13)]);
        // Two players: the rest are not given out.
        assert_eq!(assign(&[10, 11, 12], [0; 4], 2), [Some(10), Some(11), None, None]);
        // Player 2 on controller 1: player 1 (Auto) takes the next free one.
        assert_eq!(assign(&[10, 11, 12], [0, 1, 0, 0], 3), [Some(11), Some(10), Some(12), None]);
        // A choice past the connected ones is none; the same controller twice goes to the first.
        assert_eq!(assign(&[10, 11], [0, 4, 1, 0], 3), [Some(11), None, Some(10), None]);
        // Fewer controllers than players: the last ones have none.
        assert_eq!(assign(&[10], [0; 4], 4), [Some(10), None, None, None]);
        // Player 1 on the keyboard alone (report 344) takes no controller, even a fifth.
        assert_eq!(assign(&[10, 11, 12, 13, 14], [crate::display::PAD_KEYBOARD, 1, 0, 0], 3), [None, Some(10), Some(11), None]);
    }

    /// Controller when joining (two windows, a controller each): the joining window plays with
    /// its controller alone; a host on Auto leaves it; with the row at As player 1, or offline,
    /// nothing changes.
    #[test]
    fn a_controller_for_each_window() {
        use crate::net::Role;
        let pads = [0, 1, 0, 0];
        assert_eq!(window_pads(Role::Join, pads, 2), ([2, 1, 0, 0], None));
        assert_eq!(window_pads(Role::Host, pads, 2), (pads, Some(2)));
        assert_eq!(window_pads(Role::Host, [1, 0, 0, 0], 2), ([1, 0, 0, 0], None));
        assert_eq!(window_pads(Role::Off, pads, 2), (pads, None));
        assert_eq!(window_pads(Role::Join, pads, 0), (pads, None));
        // The joining window's controller 2 is the second connected; the host on Auto has the rest.
        let connected = [10, 11, 12];
        let (join, _) = window_pads(Role::Join, [0; 4], 2);
        assert_eq!(assign(&connected, join, 2)[0], Some(11));
        let (host, left) = window_pads(Role::Host, [0; 4], 2);
        assert_eq!((host[0], left.and_then(|k| connected.get(k as usize - 1).copied())), (0, Some(11)));
        let e = |n: u32| Entity::from_raw_u32(n).unwrap();
        let ex = crate::bindings::PadExclude { only: None, others: vec![e(11)] };
        assert!(ex.p1(e(10)) && !ex.p1(e(11)) && ex.p1(e(12)));
        let joiner = crate::bindings::PadExclude { only: Some(e(11)), others: Vec::new() };
        assert!(!joiner.p1(e(10)) && joiner.p1(e(11)));
    }

    #[test]
    fn screen_parts() {
        assert_eq!(view_rect(1, false, 0), Some([0, 0, 2, 2]));
        assert_eq!(view_rect(2, false, 1), Some([0, 1, 2, 1]));
        assert_eq!(view_rect(2, true, 1), Some([1, 0, 1, 2]));
        assert_eq!(view_rect(3, false, 0), Some([0, 0, 2, 1]));
        assert_eq!(view_rect(3, true, 2), Some([1, 1, 1, 1]));
        assert_eq!(view_rect(4, false, 3), Some([1, 1, 1, 1]));
        assert_eq!(view_rect(4, false, 4), None);
        assert_eq!(view_rect(2, false, 2), None);
        // An odd size: the parts meet with no gap.
        assert_eq!(rect_pixels([0, 0, 1, 1], 1001, 601), (0, 0, 500, 300));
        assert_eq!(rect_pixels([1, 1, 1, 1], 1001, 601), (500, 300, 501, 301));
    }
}

/// A player tag (P1 to P4) drawn over another player, from a pool.
#[derive(Component)]
pub struct PlayerTag;

/// The tag colours of players 1 to 4.
pub(crate) const TAG_COLOURS: [Color; 4] = [Color::srgb(0.45, 0.75, 1.0), Color::srgb(1.0, 0.5, 0.65), Color::srgb(0.55, 1.0, 0.55), Color::srgb(1.0, 0.9, 0.4)];

/// Each frame (the Player tags row on, in play, no cutscene): over each other player in each
/// player's part of the screen, a tag with its number in its colour (this build's feature).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn player_tags(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    menu: Option<Res<crate::menu_view::Menu>>,
    settings: Res<crate::display::DisplaySettings>,
    mains: Query<(&Camera, &GlobalTransform), (With<Camera3d>, With<crate::orbit::Orbit>, Without<PlayerCam>)>,
    seconds: Query<(&Camera, &GlobalTransform, &PlayerCam)>,
    scene_views: Query<&Node, (With<crate::display::SceneView>, Without<PlayerTag>)>,
    mut tags: Query<(&mut Node, &mut Text, &mut TextColor, &mut Visibility), (With<PlayerTag>, Without<crate::display::SceneView>)>,
) {
    let mut want: Vec<(f32, f32, usize)> = Vec::new();
    let in_play = menu.as_ref().is_none_or(|m| m.flow.current == crate::menus::PLAY);
    let scene = scene_views.iter().next().and_then(|n| match (n.left, n.top, n.width, n.height) {
        (Val::Px(l), Val::Px(t), Val::Px(w), Val::Px(h)) => Some((l, t, w, h)),
        _ => None,
    });
    if let (Some(play), Some((left, top, width, height)), true) = (play.as_ref(), scene, in_play && settings.coop_tags) {
        let p = &play.play;
        let scene_on = p.cut.is_some_and(|c| c.state != 0) || (p.net_follow && p.net_cut.is_some());
        if !p.others.is_empty() && !scene_on {
            // Every player: (its place, its number).
            let mut players = vec![(p.player.loco.position(), 1)];
            players.extend(p.others.iter().enumerate().map(|(i, o)| (o.loco.position(), p.player_number(i))));
            let n = on_screen(p);
            let side = settings.coop_split == 1;
            for v in 0..n {
                // This part's camera and its own player (online: this side's player alone).
                let own = if n == 1 { if p.net_follow { 1 } else { 0 } } else { v };
                let cam = if v == 0 { mains.iter().next() } else { seconds.iter().find(|(_, _, c)| c.0 == v - 1).map(|(c, g, _)| (c, g)) };
                let (Some((cam, at)), Some(r)) = (cam, view_rect(n, side, v)) else { continue };
                let (rx, ry, rw, rh) = (left + width * r[0] as f32 / 2.0, top + height * r[1] as f32 / 2.0, width * r[2] as f32 / 2.0, height * r[3] as f32 / 2.0);
                let me = players[own].0;
                for (k, &(pos, number)) in players.iter().enumerate() {
                    let far = (pos[0] - me[0]).hypot(pos[2] - me[2]) > 80.0;
                    if k == own || far {
                        continue;
                    }
                    let head = Vec3::new(pos[0], pos[1] + neopets_sim::motion::HERO_HEIGHT + 0.6, pos[2]);
                    let Some(ndc) = cam.world_to_ndc(at, head) else { continue };
                    if ndc.z <= 0.0 || ndc.z > 1.0 || ndc.x.abs() > 1.0 || ndc.y.abs() > 1.0 {
                        continue;
                    }
                    want.push((rx + (ndc.x + 1.0) * 0.5 * rw, ry + (1.0 - ndc.y) * 0.5 * rh, number));
                }
            }
        }
    }
    // The pool: as many tags as wanted, the rest hidden.
    let have = tags.iter().count();
    for _ in have..want.len() {
        commands.spawn((
            Text::new(""),
            TextFont { font_size: bevy::text::FontSize::Px(16.0), ..default() },
            TextColor(Color::WHITE),
            Node { position_type: PositionType::Absolute, padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)), ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            GlobalZIndex(5),
            Visibility::Hidden,
            PlayerTag,
        ));
    }
    for (k, (mut node, mut text, mut colour, mut vis)) in tags.iter_mut().enumerate() {
        match want.get(k) {
            Some(&(x, y, number)) => {
                let label = format!("P{number}");
                if text.0 != label {
                    text.0 = label;
                }
                colour.0 = TAG_COLOURS[(number - 1).min(3)];
                let (l, t) = (Val::Px(x - 14.0), Val::Px(y - 22.0));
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
