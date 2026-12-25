//! Display settings (a feature of this build; the original has no display options, SPEC-0035
//! Behavior 3): window mode, resolution, aspect ratio, render scale and the upscale filter,
//! changed on the Options menu's Display page and kept in a settings file.
//!
//! The Sound page (this build's feature, the user's request; it takes the place of the
//! original's Audio page with its three sliders, SPEC-0035 Behavior 3) sets a volume for each
//! kind of sound: master, music, ambience (the looping recorded tracks and placed ambient loops,
//! such as the farm's birds), sound effects, voices, jingles, menu sounds and movies. The
//! defaults (75% for the kinds the original's sliders covered) give the original's mix after its
//! options are applied; see `SoundLevels`. Each volume is a slider bar: left and right step it
//! by 5%, and the mouse can click or drag it (`slider_mouse`).
//!
//! The 3D scene is drawn into an offscreen image the size of the game viewport (the window
//! fitted to the chosen aspect ratio) times the render scale, and a window camera shows that
//! image in the viewport, scaled with a sharp or smooth filter. Menus and the HUD draw on top at
//! the window's full resolution.

use bevy::camera::RenderTarget;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::{MonitorSelection, PrimaryWindow, VideoModeSelection, WindowMode, WindowPosition};

/// Where the settings are kept (local, not committed).
/// The Button pictures choices (`DisplaySettings::buttons`).
pub const BUTTON_PICTURES: [&str; 4] = ["PlayStation", "Xbox", "Keyboard", "Auto"];

pub const SETTINGS_FILE: &str = "private/display.txt";

/// Render scales in percent of the viewport.
pub const SCALES: [u32; 8] = [50, 67, 75, 85, 100, 125, 150, 200];
/// Aspect ratios: a name and the width over height (None fills the window).
pub const ASPECTS: [(&str, Option<f32>); 5] = [("Fill window", None), ("4:3", Some(4.0 / 3.0)), ("16:9", Some(16.0 / 9.0)), ("16:10", Some(16.0 / 10.0)), ("21:9", Some(21.0 / 9.0))];
const MODES: [&str; 3] = ["Windowed", "Borderless", "Fullscreen"];
/// Window sizes offered when the monitor lists no video modes.
const FALLBACK_SIZES: [(u32, u32); 8] = [(3840, 2160), (2560, 1440), (1920, 1200), (1920, 1080), (1600, 900), (1280, 960), (1280, 720), (1024, 768)];
/// The settings window's rows (the Display, Gameplay, Multiplayer, Sound and Mods pages').
pub const ROWS: usize = 107;
/// The Sound page's rows (page 3): Master, Music, Ambience, Sound effects, Voices, Jingles,
/// Menu sounds, Movies.
pub const SOUND_ROWS: [usize; 8] = [53, 54, 55, 56, 57, 58, 59, 60];
/// The Sound page's number.
pub const SOUND_PAGE: u8 = 3;
/// The rows on the Gameplay page, which shares the Display page's window and settings file; the
/// other rows are the Display page's.
pub const GAMEPLAY_ROWS: [usize; 8] = [17, OPENING_ROW, 18, 19, 20, ATTACK_TURN_ROW, CAMERA_TURN_ROW, DEV_MODE_ROW];
/// The Multiplayer page's Difficulty row, on its Players tab (on the Gameplay page until
/// 2026-12-07, when the user moved it: "I think most people would only use that there"): this
/// build's optional co-op difficulty scaling (the user's request of 2026-12-05;
/// neopets_sim::difficulty; not in the original game). Normal, the default, keeps the original
/// game's enemies; 2, 3 or 4 players scale hostile enemies and bosses up; Auto follows the
/// players in the game. Online, the host's applies. The setting stays in the display settings
/// file.
pub const DIFFICULTY_ROW: usize = 91;
/// The Difficulty chart (a box with what each level does): the request that opens it. Its row
/// is retired (2026-12-07, the user: "I would like the difficulty chart just to be a square
/// button that has a question mark in it ... just to the left of the left arrow on the
/// difficulty option"): the Difficulty row's ? button (`DispChartButton`) or Square (E) on that
/// row opens it.
pub const CHART_ROW: usize = 92;
/// The Multiplayer page's number.
pub const MULTI_PAGE: u8 = 2;
/// The Multiplayer page's Players tab (the Difficulty rows' tab).
pub const PLAYERS_TAB: u8 = 2;
/// The Gameplay page's Dev mode row (this build's option, the user's request of 2026-12-04): on,
/// the developer tools' keys work (README "Developer tools": F1 and the pad chord, F2 to F9 and
/// F12); off (the default), they do nothing. End's bug report works either way.
pub const DEV_MODE_ROW: usize = 90;
/// The Gameplay page's Opening movies row (this build's option, the user's request of 2026-12-16: "skips only the
/// first cutscenes when you open the game"): Play, the default, plays the two movies the start-up's attract queues
/// before the title (SPEC-0026 Attract, its first visit), as the original does; Skip goes on to the title without them
/// (and without the first visit's wait before them). The game's own movies and the attract's later visits (the title
/// left idle) play either way.
pub const OPENING_ROW: usize = 104;
/// The Gameplay page's Attack turn row (this build's option).
pub const ATTACK_TURN_ROW: usize = 44;
/// The Gameplay page's Camera turning row (this build's option).
pub const CAMERA_TURN_ROW: usize = 63;
/// The rows on the Multiplayer page (docs/MULTIPLAYER.md; this build's feature), in the order
/// shown: the tabs' rows in turn (This computer, Online, Players).
pub const MULTI_ROWS: [usize; 35] = [COOP_ROW, PLAYERS_ROW, 26, SPLIT_SOUND_ROW, OTHERS_VOLUME_ROW, CUTSCENE_ROW, PAD_ROWS[0], PAD_ROWS[1], PAD_ROWS[2], PAD_ROWS[3], HOST_ROW, REMOVE_ROW, UPNP_ROW, GAME_ROWS[0], GAME_ROWS[1], GAME_ROWS[2], GAME_ROWS[3], ADDRESS_ROW, JOIN_ROW, JOIN_PAD_ROW, PASSWORD_ROW, PORT_ROW, DOORS_ROW, TALK_ROW, COLOUR_ROWS[0], COLOUR_ROWS[1], COLOUR_ROWS[2], COLOUR_ROWS[3], TAGS_ROW, 25, TOGETHER_ROW, RANGE_ROW, KEEP_PLAYING_ROW, BUMP_ROW, DIFFICULTY_ROW];
/// A page's tabs: each tab's name and its rows, in the order shown.
pub type Tabs = [(&'static str, &'static [usize])];
/// The Display page's tabs: the window and speed; the preset and the picture; shadows and how far
/// things are drawn.
pub static DISPLAY_TABS: [(&str, &[usize]); 3] = [
    ("Screen", &[0, MONITOR_ROW, 1, 2, FOV_ROW, 3, 4, 16, 22]),
    ("Graphics", &[5, 6, 7, 10, 9, CHAR_LIGHT_ROW, 24]),
    ("Shadows & distance", &[12, 13, 14, 15, 11, 21]),
];
/// The Multiplayer page's tabs.
pub static MULTI_TABS: [(&str, &[usize]); 3] = [
    ("This computer", &[COOP_ROW, PLAYERS_ROW, 26, SPLIT_SOUND_ROW, OTHERS_VOLUME_ROW, CUTSCENE_ROW, PAD_ROWS[0], PAD_ROWS[1], PAD_ROWS[2], PAD_ROWS[3]]),
    ("Online", &[HOST_ROW, REMOVE_ROW, UPNP_ROW, GAME_ROWS[0], GAME_ROWS[1], GAME_ROWS[2], GAME_ROWS[3], ADDRESS_ROW, JOIN_ROW, JOIN_PAD_ROW, PASSWORD_ROW, PORT_ROW, DOORS_ROW, TALK_ROW]),
    ("Players", &[COLOUR_ROWS[0], COLOUR_ROWS[1], COLOUR_ROWS[2], COLOUR_ROWS[3], TAGS_ROW, 25, TOGETHER_ROW, RANGE_ROW, KEEP_PLAYING_ROW, BUMP_ROW, DIFFICULTY_ROW]),
];
/// The most tabs a page has (the tab bar's chips).
pub const MAX_TABS: usize = 3;
/// A page's tabs (none on the Gameplay page).
pub fn tabs(page: u8) -> &'static Tabs {
    match page {
        0 => &DISPLAY_TABS,
        2 => &MULTI_TABS,
        MODS_PAGE => &MODS_TABS,
        _ => &[],
    }
}
/// The headings over groups of a tabbed page's rows: (the row they come before, text).
pub const HEADINGS: [(usize, &str); 27] = [
    (0, "Window"),
    (FOV_ROW, "Picture"),
    (16, "Speed"),
    (5, "Preset"),
    (6, "Detail"),
    (9, "Look"),
    (12, "Shadows"),
    (11, "Distance"),
    (COOP_ROW, "Split screen co-op"),
    (PAD_ROWS[0], "Controllers"),
    (HOST_ROW, "Host"),
    (GAME_ROWS[0], "Games on this network"),
    (ADDRESS_ROW, "Join by address"),
    (PASSWORD_ROW, "Both"),
    (COLOUR_ROWS[0], "Look"),
    (25, "Rules"),
    (DIFFICULTY_ROW, "Difficulty"),
    (INPUT_ROW, "Input display"),
    (TIMER_ROW, "Speedrun timer"),
    (SAVES_ROW, "Save slots"),
    (SIGNS_ROW, "Signs"),
    (RIDING_ROW, "Whinny riding"),
    (RACES_ROW, "Whinny races"),
    (BARS_ROW, "Health bars"),
    (AS_ROW, "Play as"),
    (LOCKON_ROW, "Lock-on"),
    (MOD_ROWS[0], "Your mods (a later one wins)"),
];
/// The rows drawn as a button (an action, not a choice): start or stop local co-op, host, join,
/// remove the last joiner.
pub const ACTION_ROWS: [usize; 10] = [COOP_ROW, HOST_ROW, JOIN_ROW, REMOVE_ROW, GAME_ROWS[0], GAME_ROWS[1], GAME_ROWS[2], GAME_ROWS[3], RELOAD_ROW, FOLDER_ROW];
/// The game finder's rows (net.rs `Finder`): a game hosting on this home network each, a click
/// joining it; the first row says "Looking..." while none has answered.
pub const GAME_ROWS: [usize; 4] = [49, 50, 51, 52];
/// The rows typed into, drawn as a text box (the join address, the password, the port).
pub const TEXT_ROWS: [usize; 3] = [ADDRESS_ROW, PASSWORD_ROW, PORT_ROW];
/// The focus value of a tabbed page's tab bar (Left and Right change the tab).
pub const TAB_FOCUS: usize = ROWS + 1;

/// The rows a page shows, in order, with Back at the end; a tabbed page shows its tab bar first
/// and its current tab's rows, the Multiplayer page a controller row only for as many players
/// as play, and the Mods page a row for each of the `mods` mods found.
pub fn visible_rows(page: u8, tab: u8, players: usize, found: usize, mods: usize) -> Vec<usize> {
    let t = tabs(page);
    let mut v = if !t.is_empty() {
        let mut v = vec![TAB_FOCUS];
        // A game finder row for each game found (the first shows while none has); the same for
        // the mods.
        let shown = |r: &usize| {
            !PAD_ROWS.iter().position(|p| p == r).is_some_and(|k| k >= players) && !GAME_ROWS.iter().position(|g| g == r).is_some_and(|k| k > 0 && k >= found) && !MOD_ROWS.iter().position(|g| g == r).is_some_and(|k| k > 0 && k >= mods)
        };
        v.extend(t[(tab as usize).min(t.len() - 1)].1.iter().copied().filter(shown));
        v
    } else {
        page_rows(page)
    };
    // The graphics API is Windows' choice (Linux uses Vulkan).
    v.retain(|&r| r != GRAPHICS_API_ROW || cfg!(windows));
    v.push(ROWS);
    v
}
/// The graphics API row (Windows only).
pub const GRAPHICS_API_ROW: usize = 22;

/// The window is on Wayland: winit takes Wayland whenever WAYLAND_DISPLAY or WAYLAND_SOCKET is
/// set (not empty), else X11. Never on Windows.
pub fn wayland() -> bool {
    !cfg!(windows) && ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"].iter().any(|v| crate::envs::var_os(v).is_some_and(|x| !x.is_empty()))
}
/// Rows no page shows any more (27, the Player 2 partner choice: every player starts as Tor and
/// switches on its own; 8 and 23, Bloom and Light shafts, always off now; 92, the Difficulty
/// chart, now the Difficulty row's ? button).
#[cfg_attr(not(test), allow(dead_code))]
pub const RETIRED_ROWS: [usize; 4] = [27, 8, 23, CHART_ROW];
/// Local co-op on this computer: start or stop it.
pub const COOP_ROW: usize = 37;
/// How many players local co-op has (2 to 4).
pub const PLAYERS_ROW: usize = 38;
/// Each player's controller (players 1 to 4).
pub const PAD_ROWS: [usize; 4] = [39, 40, 41, 42];
/// Each player's colour (players 1 to 4; Tor's yellow fur recoloured; this build's option).
pub const COLOUR_ROWS: [usize; 4] = [45, 46, 47, 48];
/// Player tags (P1 to P4) over the other players.
pub const TAGS_ROW: usize = 43;
/// A controller choice: Auto, or controller 1 to this many (in the order they were connected).
pub const PAD_CHOICES: u8 = 4;

/// Player 1's controller choice past the controllers: the keyboard alone, no controller (user
/// report 344; a key pressed while the row waits for a button chooses it).
pub const PAD_KEYBOARD: u8 = PAD_CHOICES + 1;
/// The Multiplayer page's online rows (net.rs): host, the join address, join.
pub const HOST_ROW: usize = 28;
pub const ADDRESS_ROW: usize = 29;
pub const JOIN_ROW: usize = 30;
/// The host sends player 2 away (it keeps hosting).
pub const REMOVE_ROW: usize = 31;
/// The game's password (none by default), typed with letters and digits.
pub const PASSWORD_ROW: usize = 32;
/// Ask the router to forward the port while hosting (UPnP).
pub const UPNP_ROW: usize = 33;
/// The port to host and join on (default 47817), typed with the number keys.
pub const PORT_ROW: usize = 34;
/// Co-op: player 2 kept near player 1, or free to wander the loaded area.
pub const TOGETHER_ROW: usize = 35;
/// Online: a door takes both players, or only the one who goes through it.
pub const DOORS_ROW: usize = 36;
/// The Multiplayer page's Talk boxes row (this build's option, the user's report 448: "only the player [who] activates
/// [a talk] sees it"): Everyone, the default, shows a talk box in every window and holds every player until it closes,
/// as before; Only the talker shows it in the window of the player who talked alone, and the other players play on
/// meanwhile (play.rs `own_talk`). Online only; the host's choice counts.
pub const TALK_ROW: usize = 105;
/// The Display page's Character brightness row (the user's request of 2026-12-25: "a setting that lets me choose ...
/// between the improved character brightness vs the original character brightness"): Improved, the default, starts every
/// character from the default lights and darkens it with the ground it stands on (ground_shade.rs, this build's own);
/// Original starts it from the world's first gated light record (SPEC-0046 Character lights step 2) and leaves the ground
/// out. Never both: together they made characters nearly black in dim rooms. Each window's own choice online.
pub const CHAR_LIGHT_ROW: usize = 106;
/// Co-op: how far another player may get from player 1 before Stay together brings it back
/// (this build's option; the user's request).
pub const RANGE_ROW: usize = 61;
/// The distances on offer (60 by default, the distance Stay together always used).
pub const RANGES: [u16; 7] = [20, 30, 45, 60, 90, 120, 180];
/// The Multiplayer page's Menus row (Item screens before the user's report 433): a player's menu
/// pauses the game, or the others play on (this build's option; the user's request). Split screen:
/// the item screen, journal and map; online also the pause menu and settings (coop.rs `live_page`).
pub const KEEP_PLAYING_ROW: usize = 62;
/// The Multiplayer page's Players bump row (this build's option): the players push each other
/// apart.
pub const BUMP_ROW: usize = 64;
/// The Multiplayer page's Cutscenes row (this build's option): a story scene on the whole screen
/// in split screen.
pub const CUTSCENE_ROW: usize = 65;
/// The Multiplayer page's Split screen sound row (this build's option; the user's request of
/// 2026-12-14): every player's view hears the game's sounds, or player 1's alone.
pub const SPLIT_SOUND_ROW: usize = 100;
/// The Multiplayer page's Players 2 to 4 volume row (this build's option; the user's request of
/// 2026-12-14): a slider, how loud the sounds of players 2, 3 and 4 are (0 to 100%, 100 by
/// default; play.rs `others_volume`).
pub const OTHERS_VOLUME_ROW: usize = 101;
/// The Multiplayer page's Controller when joining row (this build's option; the user's request of
/// 2026-12-15, "I want to be able to use one controller for one window and another controller for
/// another window of the game"): the controller a window that joins a game plays with (0 the
/// Player 1 controller row's choice, k controller k). A host on Auto leaves that controller to
/// the joining window, and while online with it set each window reads its own controller in the
/// background too (coop.rs `read_coop`, controls_page.rs).
pub const JOIN_PAD_ROW: usize = 102;
/// The Display page's Monitor row (this build's option): which monitor the game's window is on.
pub const MONITOR_ROW: usize = 66;
/// The Display page's Field of view row (this build's option): the follow camera's view, a
/// slider in degrees from the picture's top to its bottom.
pub const FOV_ROW: usize = 67;
/// The Field of view's range in degrees and the original's (SPEC-0027 Projection: 2 atan(240 /
/// 512), 50.2 degrees; 50 here gives exactly that), and the step of Left and Right.
pub const FOV_RANGE: (u8, u8) = (40, 90);
pub const ORIGINAL_FOV: u8 = 50;
const FOV_STEP: i32 = 5;

/// The Mods page (mod_manager.rs; this build's own feature, not in the original): its number,
/// the built-in mods' rows (the input display: on or off, its corner, size and buttons), a row
/// for each mod found in the mods folder (the first says when none is), Reload and Open folder.
pub const MODS_PAGE: u8 = 4;
pub const INPUT_ROW: usize = 68;
/// The speedrun timer's rows (speedrun.rs): on or off, its cutscenes, its best times (Clear).
pub const TIMER_ROW: usize = 86;
pub const TIMER_ROWS: [usize; 3] = [TIMER_ROW, 87, 88];
/// The Extra save slots row (user report 213).
pub const SAVES_ROW: usize = 89;
/// The Readable signs row (sign_text.rs; the user's idea of 2026-12-03).
pub const SIGNS_ROW: usize = 93;
/// The Whinny riding row (play.rs `ride_offer`; the user's request of 2026-12-07).
pub const RIDING_ROW: usize = 94;
/// The Whinny races row (play/race.rs; the user's request of 2026-12-09).
pub const RACES_ROW: usize = 95;
/// The Stacked health bars row (play.rs `bar_stack`; the user's request in report 399).
pub const BARS_ROW: usize = 96;
/// The Play as row (play/play_as.rs): who Tor is drawn as.
pub const AS_ROW: usize = 97;
/// Roberta's Play as row (play/play_as.rs): who she is drawn as.
pub const AS_R_ROW: usize = 99;
/// Play as's sword and shield size row (play/play_as.rs): Fit, or 50% to 150%.
pub const AS_SIZE_ROW: usize = 98;
/// The Strafe lock-on row (neopets-sim lock_on.rs; the user's request of 2026-12-15).
pub const LOCKON_ROW: usize = 103;
pub const BUILT_IN_ROWS: [usize; 16] = [INPUT_ROW, 69, 70, 71, TIMER_ROW, 87, 88, SAVES_ROW, SIGNS_ROW, RIDING_ROW, RACES_ROW, BARS_ROW, AS_ROW, AS_R_ROW, AS_SIZE_ROW, LOCKON_ROW];
pub const MOD_ROWS: [usize; 12] = [72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83];
pub const RELOAD_ROW: usize = 84;
pub const FOLDER_ROW: usize = 85;
const INSTALLED_ROWS: [usize; 14] = [72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, RELOAD_ROW, FOLDER_ROW];
/// The Mods page's tabs.
pub static MODS_TABS: [(&str, &[usize]); 2] = [("Built-in", &BUILT_IN_ROWS), ("Installed", &INSTALLED_ROWS)];
/// A mod row's request to move that mod earlier (L2) or later (R2) in the load order.
pub const MOVE_EARLIER: i32 = -100;
pub const MOVE_LATER: i32 = 100;

/// The follow camera's focal length for a Field of view in degrees (on the 480-line screen of
/// SPEC-0027 Projection): 240 / tan(fov / 2); the original's 512 at ORIGINAL_FOV.
pub fn focal_for(fov: u8) -> f32 {
    if fov == ORIGINAL_FOV {
        return neopets_sim::camera::FOCAL;
    }
    (neopets_sim::camera::SCREEN.1 / 2.0) / (0.5 * fov as f32).to_radians().tan()
}

/// The rows drawn as a slider bar: the Sound page's volumes and the Field of view.
pub fn is_slider(row: usize) -> bool {
    SOUND_ROWS.contains(&row) || row == FOV_ROW || row == OTHERS_VOLUME_ROW
}
/// Split screen layouts.
pub const SPLITS: [&str; 2] = ["Top and bottom", "Side by side"];

/// The rows of the Display page (0), the Gameplay page (1), the Multiplayer page (2), the Sound
/// page (3) or the Mods page (4), in the order shown.
pub fn page_rows(page: u8) -> Vec<usize> {
    match page {
        1 => GAMEPLAY_ROWS.to_vec(),
        2 => MULTI_ROWS.to_vec(),
        SOUND_PAGE => SOUND_ROWS.to_vec(),
        MODS_PAGE => MODS_TABS.iter().flat_map(|t| t.1.iter().copied()).collect(),
        _ => DISPLAY_TABS.iter().flat_map(|t| t.1.iter().copied()).collect(),
    }
}
/// Character shadows: off, the original volumes as the game draws them (blocky hulls, a drop of
/// 8 of 255), or this build's detailed ones (each character's own shape, cast by the sun).
pub const CHAR_SHADOWS: [&str; 3] = ["Off", "Original", "Detailed"];

/// The sun shadow quality (shadow_view.rs: the map size and cascades of each level).
pub const SHADOW_QUALITY: [&str; 4] = ["Very Low", "Low", "Medium", "High"];
/// How far from the camera the sun's shadows reach, in world units (shadow_view.rs).
pub const SHADOW_DISTANCES: [f32; 5] = [50.0, 100.0, 150.0, 200.0, 300.0];
/// The frame rate limits, frames per second; 0 is uncapped. The saved settings hold the index,
/// so a new limit goes at the end; the row shows them in `FPS_ORDER`.
pub const FPS_LIMITS: [u32; 5] = [30, 60, 120, 0, 144];
/// The frame rate row's order of `FPS_LIMITS` indices: 30, 60, 120, 144, Uncapped. 144 (from
/// 2026-12-13) matches a 144 Hz monitor, a frame 1.4 ms sooner than at 120.
pub const FPS_ORDER: [usize; 5] = [0, 1, 2, 4, 3];

/// The volume of each kind of sound, in percent (0 is off; this build's Sound page). A kind's
/// gain is its level times the master level. The original's three sliders (SPEC-0035 Behavior 3,
/// SPEC-0009 Gains) were Music (the bank music), Sound effects (the cues, the looping streams and
/// the stingers) and Voice (the emote clips), each 75 by default; here the streams have their own
/// Ambience level, the stingers Jingles, the hero's voice cues join Voices, and menu sounds and
/// movies (fixed in the original) have their own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundLevels {
    pub master: u8,
    pub music: u8,
    pub ambience: u8,
    pub effects: u8,
    pub voices: u8,
    pub jingles: u8,
    pub menu: u8,
    pub movies: u8,
}

impl Default for SoundLevels {
    fn default() -> Self {
        Self { master: 100, music: 75, ambience: 75, effects: 75, voices: 75, jingles: 75, menu: 100, movies: 100 }
    }
}

/// The Sound page's step, in percent.
pub const SOUND_STEP: i32 = 5;

impl SoundLevels {
    /// The names, in row order, as the settings file keys and the rows show them.
    pub const NAMES: [(&'static str, &'static str); 8] = [
        ("master volume", "Master volume"),
        ("music volume", "Music"),
        ("ambience volume", "Ambience"),
        ("effects volume", "Sound effects"),
        ("voices volume", "Voices"),
        ("jingles volume", "Jingles"),
        ("menu volume", "Menu sounds"),
        ("movies volume", "Movies"),
    ];

    pub fn get(&self, k: usize) -> u8 {
        [self.master, self.music, self.ambience, self.effects, self.voices, self.jingles, self.menu, self.movies][k.min(7)]
    }

    pub fn get_mut(&mut self, k: usize) -> &mut u8 {
        match k {
            0 => &mut self.master,
            1 => &mut self.music,
            2 => &mut self.ambience,
            3 => &mut self.effects,
            4 => &mut self.voices,
            5 => &mut self.jingles,
            6 => &mut self.menu,
            _ => &mut self.movies,
        }
    }

    /// A kind's gain, 0 to 1: its level times the master level.
    fn gain(&self, level: u8) -> f32 {
        (self.master.min(100) as f32 / 100.0) * (level.min(100) as f32 / 100.0)
    }

    pub fn music(&self) -> f32 {
        self.gain(self.music)
    }

    pub fn ambience(&self) -> f32 {
        self.gain(self.ambience)
    }

    pub fn effects(&self) -> f32 {
        self.gain(self.effects)
    }

    pub fn voices(&self) -> f32 {
        self.gain(self.voices)
    }

    pub fn jingles(&self) -> f32 {
        self.gain(self.jingles)
    }

    pub fn menu(&self) -> f32 {
        self.gain(self.menu)
    }

    pub fn movies(&self) -> f32 {
        self.gain(self.movies)
    }

    /// The sound manager's group levels (neopets_sim::sound EFFECTS, VOICES, AMBIENCE, MENU).
    pub fn mix(&self) -> [f32; neopets_sim::sound::GROUPS] {
        [self.effects(), self.voices(), self.ambience(), self.menu()]
    }

    /// A level as shown: "Off" at 0, else a percentage.
    pub fn shown(level: u8) -> String {
        if level == 0 { "Off".into() } else { format!("{level}%") }
    }

    /// The level at a point on a slider bar, `x` from -0.5 (left end) to 0.5 (right end), in
    /// steps of 5%; past either end gives that end.
    pub fn at(x: f32) -> u8 {
        let steps = 100 / SOUND_STEP;
        (((x + 0.5).clamp(0.0, 1.0) * steps as f32).round() as i32 * SOUND_STEP) as u8
    }
}

/// The graphics APIs on offer (main.rs `render_settings`; Windows only, read at start).
pub const GRAPHICS_APIS: [&str; 2] = ["Vulkan", "DX12"];

/// The graphics presets (`DisplaySettings::apply_preset`).
pub const PRESETS: [&str; 3] = ["Low", "Medium", "High"];

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct DisplaySettings {
    /// 0 windowed, 1 borderless fullscreen, 2 exclusive fullscreen.
    pub mode: usize,
    /// The window (or exclusive fullscreen) size in physical pixels.
    pub size: (u32, u32),
    /// Index into ASPECTS.
    pub aspect: usize,
    /// Index into SCALES.
    pub scale: usize,
    /// Smooth (linear) or sharp (nearest) upscaling.
    pub smooth: bool,
    /// Graphics options (graphics.rs): anti-aliasing (index into graphics::AA), sharper
    /// textures at a distance, bloom and colour grade (indices), ambient occlusion.
    pub aa: usize,
    pub sharp_textures: bool,
    pub bloom: usize,
    pub colour: usize,
    pub ao: bool,
    /// Distant foliage as the original draws it (SPEC-0060: far sprites, fades out by distance;
    /// SPEC-0046: instanced meshes hidden past their draw distance) instead of full models at
    /// every distance (this build's default).
    pub original_foliage: bool,
    /// Character shadows (index into CHAR_SHADOWS; SPEC-0046 Character shadow volumes).
    pub char_shadows: usize,
    /// Shadows cast by everything (trees, buildings, props): this build's option, not in the
    /// original.
    pub world_shadows: bool,
    /// The sun shadow quality (index into SHADOW_QUALITY): this build's option.
    pub shadow_quality: usize,
    /// How far the sun's shadows reach (index into SHADOW_DISTANCES): this build's option.
    pub shadow_distance: usize,
    /// The frame rate limit (index into FPS_LIMITS): this build's option.
    pub fps: usize,
    /// Movie cutscenes played (on) or passed over at once, as if skipped (this build's testing
    /// option, not in the original).
    pub movies: bool,
    /// Button pictures (`BUTTON_PICTURES`): the game's PlayStation icons, Xbox-style A, B, X and
    /// Y, keyboard keys, or Auto (the default since the user's report 335: Xbox while a gamepad
    /// is used, keys while the keyboard or mouse is) (button_style.rs; this build's option).
    pub buttons: usize,
    /// The HUD's D-pad hint drawn (default) or hidden (this build's option, not in the original).
    pub dpad_hud: bool,
    /// Menu pictures carry their edges out to the window's sides (this build's option; off draws the original 512 x 448 frame).
    pub menu_edges: bool,
    /// The neighbouring world drawn in full (this build's default) or gated by the disc's zone
    /// tables as the original draws it (SPEC-0006 Zones), which hides some of its pieces from
    /// parts of the current world (user reports 112, 114 and 116).
    pub original_neighbour: bool,
    /// The graphics API on Windows (index into GRAPHICS_APIS), taken at the next start: this
    /// build's option. Vulkan is faster with the display on the discrete GPU; DX12 can be faster
    /// when a laptop's display hangs off its integrated GPU.
    pub graphics_api: usize,
    /// Light shafts and haze from the sun (godrays.rs): this build's option, not in the original.
    pub light_shafts: bool,
    /// Reflections on flat water (water_reflect.rs): this build's option, not in the original.
    pub water_reflections: bool,
    /// Local co-op: a player at 0 health is knocked down and can be revived (true), or the game is
    /// over at once (false).
    pub coop_revive: bool,
    /// Local co-op: the split screen's layout (`SPLITS`).
    pub coop_split: usize,
    /// Local co-op: player 2 is the partner hero when the story has one waiting (true), else
    /// always a second Tor.
    pub coop_partner: bool,
    /// Ask the router to forward the hosting port (UPnP; this build's option, off by default).
    pub upnp: bool,
    /// The UDP port to host on, and to join on when an address names none (default 47817).
    pub net_port: u16,
    /// Co-op: player 2 is brought back beside player 1 when far away (on by default).
    pub coop_together: bool,
    /// Online: a door takes only the player who goes through it (off by default: both).
    pub coop_doors_alone: bool,
    /// Online: a talk box only in the talker's window, the others playing on (`TALK_ROW`; off by default).
    /// NEOPETS_COOP_TALK_OWN=1 turns it on for a run (diagnostic, coop.rs).
    pub coop_talk_own: bool,
    /// Co-op: Stay together's distance (`RANGES`; 60 by default).
    pub coop_range: u16,
    /// Co-op on one PC, split screen: a player's own pages (item screen, journal, map) leave
    /// the game running for the others (off by default: they pause it, as one player's do).
    pub coop_keep_playing: bool,
    /// Co-op: a player who walks into another is stopped there and the other is not moved (off
    /// by default: they pass through each other; user report 175).
    pub coop_bump: bool,
    /// Co-op on one PC, split screen: every player's view hears the game's sounds, each sound
    /// from the player that hears it loudest (on by default); off, player 1's alone (play.rs
    /// `split_sound_all`).
    pub coop_sound_all: bool,
    /// Co-op on one PC, split screen: how loud players 2 to 4's sounds are, in percent (100 by
    /// default).
    pub coop_others_volume: u8,
    /// Co-op on one PC, split screen: a story scene (a scripted camera, or the scene bars) takes
    /// the whole screen while it plays (on by default; off: it plays in player 1's part).
    pub coop_scene_full: bool,
    /// Local co-op: how many players (2 to 4).
    pub coop_players: usize,
    /// Each player's controller: 0 Auto, k controller k in the order they were connected.
    pub coop_pads: [u8; 4],
    /// The controller a window that joins a game plays with: 0 the Player 1 controller row's
    /// choice, k controller k (`JOIN_PAD_ROW`).
    pub coop_join_pad: u8,
    /// A tag (P1 to P4) over each other player (on by default).
    pub coop_tags: bool,
    /// Each player's colour in multiplayer (`hero_colour::COLOURS`; 0 the original yellow).
    pub coop_colours: [u8; 4],
    /// Steady: an attack turns the hero toward the enemy's body; Original: toward its target
    /// point (SPEC-0040 Behavior 20 item 7, attachment point 7, which on some enemies swings
    /// with their limbs). This build's option, Steady by default (user report 150).
    pub steady_turn: bool,
    /// Free: while the player pushes the camera it goes through walls, and while they turn it
    /// (and 2.5 s after) it is not put back behind the hero when it loses sight of them; it is
    /// after a whole second stuck. Original: SPEC-0027's walls and timers. This build's option,
    /// Free by default (the user's requests of 2026-11-26).
    pub camera_waits: bool,
    /// The Display page's Field of view (this build's option), in degrees from the picture's top
    /// to its bottom (`FOV_RANGE`; ORIGINAL_FOV by default, the original's view). Camera plays
    /// (story scenes) keep their own.
    pub fov: u8,
    /// The Gameplay page's Dev mode (`DEV_MODE_ROW`; off by default). NEOPETS_DEV_MODE=1 turns
    /// it on for a run (diagnostic).
    pub dev_mode: bool,
    /// The Gameplay page's Opening movies (`OPENING_ROW`): true skips them (off by default).
    /// NEOPETS_SKIP_OPENING=1 turns it on for a run (diagnostic).
    pub skip_opening: bool,
    /// The Display page's Character brightness (`CHAR_LIGHT_ROW`): true is Original, false Improved (the default).
    pub original_char_light: bool,
    /// The Gameplay page's Difficulty (`DIFFICULTY_ROW`; neopets_sim::difficulty's levels,
    /// Normal by default). NEOPETS_DIFFICULTY (normal, 2 players, 3 players, 4 players or auto)
    /// sets it for a run (diagnostic, coop.rs).
    pub difficulty: u8,
    /// The Display page's Monitor (this build's option): the monitor's name the window is put on
    /// (`Screen::id`), or None for Current (the monitor the window is on, as before).
    pub monitor: Option<String>,
    /// The Sound page's volumes.
    pub sound: SoundLevels,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self { mode: 0, size: (1000, 600), aspect: 0, scale: 4, smooth: true, aa: 2, sharp_textures: true, bloom: 0, colour: 1, ao: true, original_foliage: false, char_shadows: 1, world_shadows: false, shadow_quality: 2, shadow_distance: 2, fps: 2, movies: true, buttons: 3, dpad_hud: true, menu_edges: true, original_neighbour: false, graphics_api: 0, light_shafts: false, water_reflections: false, coop_revive: true, coop_split: 0, coop_partner: true, upnp: false, net_port: crate::net::PORT, coop_together: true, coop_doors_alone: false, coop_talk_own: false, coop_range: 60, coop_keep_playing: false, coop_bump: false, coop_sound_all: true, coop_others_volume: 100, coop_scene_full: true, coop_players: 2, coop_pads: [0; 4], coop_join_pad: 0, coop_tags: true, steady_turn: true, camera_waits: true, coop_colours: [0, 1, 2, 3], fov: ORIGINAL_FOV, dev_mode: false, skip_opening: false, original_char_light: false, difficulty: neopets_sim::difficulty::NORMAL, monitor: None, sound: SoundLevels::default() }
    }
}

impl DisplaySettings {
    /// Parse "key = value" lines; unknown keys and bad values keep the defaults.
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "mode" => s.mode = v.parse().unwrap_or(s.mode).min(MODES.len() - 1),
                "size" => {
                    if let Some((w, h)) = v.split_once('x').and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?))) {
                        s.size = (w, h);
                    }
                }
                "aspect" => s.aspect = v.parse().unwrap_or(s.aspect).min(ASPECTS.len() - 1),
                "scale" => {
                    if let Some(i) = v.parse::<u32>().ok().and_then(|p| SCALES.iter().position(|&x| x == p)) {
                        s.scale = i;
                    }
                }
                "filter" => s.smooth = v != "sharp",
                "antialiasing" => s.aa = v.parse().unwrap_or(s.aa).min(crate::graphics::AA.len() - 1),
                "sharp textures" => s.sharp_textures = v == "true",
                // Bloom and light shafts are gone (the user's choice: they did not suit this
                // game); a saved value is passed over and both stay off.
                "bloom" => {}
                "colour" => s.colour = v.parse().unwrap_or(s.colour).min(crate::graphics::COLOUR.len() - 1),
                "ambient occlusion" => s.ao = v == "true",
                "original foliage" => s.original_foliage = v == "true",
                "character shadows" => s.char_shadows = v.parse().unwrap_or(s.char_shadows).min(CHAR_SHADOWS.len() - 1),
                "world shadows" => s.world_shadows = v == "true",
                "shadow level" => s.shadow_quality = v.parse().unwrap_or(s.shadow_quality).min(SHADOW_QUALITY.len() - 1),
                // The older key counted from Low, before Very Low was added.
                "shadow quality" => s.shadow_quality = v.parse::<usize>().map_or(s.shadow_quality, |q| q + 1).min(SHADOW_QUALITY.len() - 1),
                "shadow distance" => s.shadow_distance = v.parse().unwrap_or(s.shadow_distance).min(SHADOW_DISTANCES.len() - 1),
                "frame rate" => s.fps = v.parse().unwrap_or(s.fps).min(FPS_LIMITS.len() - 1),
                "movies" => s.movies = v != "false",
                "button pictures" => s.buttons = BUTTON_PICTURES.iter().position(|b| b.eq_ignore_ascii_case(v)).unwrap_or(0),
                "dpad hud" => s.dpad_hud = v != "false",
                "menu edges" => s.menu_edges = v != "false",
                "original neighbour" => s.original_neighbour = v == "true",
                "light shafts" => {}
                "water reflections" => s.water_reflections = v == "true",
                "coop revive" => s.coop_revive = v == "true",
                "coop split" => s.coop_split = v.parse().unwrap_or(0).min(SPLITS.len() - 1),
                "coop partner" => s.coop_partner = v == "true",
                "upnp" => s.upnp = v == "true",
                "coop together" => s.coop_together = v == "true",
                "coop doors alone" => s.coop_doors_alone = v == "true",
                "coop talk boxes" => s.coop_talk_own = v == "only the talker",
                "coop together distance" => s.coop_range = v.parse::<u16>().ok().filter(|d| RANGES.contains(d)).unwrap_or(s.coop_range),
                "coop item screens" => s.coop_keep_playing = v == "keep playing",
                "coop bump" => s.coop_bump = v == "true",
                "coop sound" => s.coop_sound_all = v != "player 1",
                "coop others volume" => s.coop_others_volume = v.parse::<u8>().map_or(s.coop_others_volume, |n| n.min(100)),
                "coop cutscenes" => s.coop_scene_full = v != "player 1",
                "coop tags" => s.coop_tags = v != "false",
                "attack turn" => s.steady_turn = v != "original",
                "camera turning" => s.camera_waits = v != "original",
                "dev mode" => s.dev_mode = v == "on",
                "opening movies" => s.skip_opening = v == "skip",
                "character brightness" => s.original_char_light = v == "original",
                "difficulty" => s.difficulty = neopets_sim::difficulty::parse(v).unwrap_or(s.difficulty),
                "field of view" => s.fov = v.parse::<u8>().map_or(s.fov, |d| d.clamp(FOV_RANGE.0, FOV_RANGE.1)),
                "monitor" => s.monitor = (!v.is_empty() && v != "current").then(|| v.to_string()),
                "coop colours" => {
                    for (k, n) in v.split(',').take(4).enumerate() {
                        s.coop_colours[k] = n.trim().parse::<u8>().unwrap_or(0).min(crate::hero_colour::COLOURS.len() as u8 - 1);
                    }
                }
                "coop players" => s.coop_players = v.parse().unwrap_or(2).clamp(2, 4),
                "coop join pad" => s.coop_join_pad = v.parse::<u8>().map_or(0, |n| n.min(PAD_CHOICES)),
                "coop pads" => {
                    for (k, n) in v.split(',').take(4).enumerate() {
                        let v = n.trim().parse::<u8>().unwrap_or(0);
                        s.coop_pads[k] = if k == 0 && v == PAD_KEYBOARD { v } else { v.min(PAD_CHOICES) };
                    }
                }
                "net port" => s.net_port = v.parse().ok().filter(|&p: &u16| p > 0).unwrap_or(crate::net::PORT),
                "graphics api" => s.graphics_api = GRAPHICS_APIS.iter().position(|a| a.eq_ignore_ascii_case(v)).unwrap_or(s.graphics_api),
                k => {
                    if let Some(i) = SoundLevels::NAMES.iter().position(|n| n.0 == k) {
                        if let Ok(n) = v.parse::<u8>() {
                            *s.sound.get_mut(i) = n.min(100);
                        }
                    }
                }
            }
        }
        s
    }

    pub fn text(&self) -> String {
        format!(
            "mode = {}\nsize = {}x{}\naspect = {}\nscale = {}\nfilter = {}\nantialiasing = {}\nsharp textures = {}\nbloom = {}\ncolour = {}\nambient occlusion = {}\noriginal foliage = {}\ncharacter shadows = {}\nworld shadows = {}\nshadow level = {}\nshadow distance = {}\nframe rate = {}\nmovies = {}\nbutton pictures = {}\ndpad hud = {}\nmenu edges = {}\noriginal neighbour = {}\ngraphics api = {}\nlight shafts = {}\nwater reflections = {}\ncoop revive = {}\ncoop split = {}\ncoop partner = {}\nupnp = {}\nnet port = {}\ncoop together = {}\ncoop together distance = {}\ncoop doors alone = {}\ncoop item screens = {}\ncoop bump = {}\ncoop sound = {}\ncoop others volume = {}\ncoop cutscenes = {}\ncoop players = {}\ncoop pads = {}\ncoop join pad = {}\ncoop tags = {}\nattack turn = {}\ncamera turning = {}\ncoop colours = {}\nfield of view = {}\nmonitor = {}\n",
            self.mode,
            self.size.0,
            self.size.1,
            self.aspect,
            SCALES[self.scale],
            if self.smooth { "smooth" } else { "sharp" },
            self.aa,
            self.sharp_textures,
            self.bloom,
            self.colour,
            self.ao,
            self.original_foliage,
            self.char_shadows,
            self.world_shadows,
            self.shadow_quality,
            self.shadow_distance,
            self.fps,
            self.movies,
            BUTTON_PICTURES[self.buttons].to_lowercase(),
            self.dpad_hud,
            self.menu_edges,
            self.original_neighbour,
            GRAPHICS_APIS[self.graphics_api].to_lowercase(),
            self.light_shafts,
            self.water_reflections,
            self.coop_revive,
            self.coop_split,
            self.coop_partner,
            self.upnp,
            self.net_port,
            self.coop_together,
            self.coop_range,
            self.coop_doors_alone,
            if self.coop_keep_playing { "keep playing" } else { "pause" },
            self.coop_bump,
            if self.coop_sound_all { "every player" } else { "player 1" },
            self.coop_others_volume,
            if self.coop_scene_full { "full screen" } else { "player 1" },
            self.coop_players,
            self.coop_pads.map(|n| n.to_string()).join(","),
            self.coop_join_pad,
            self.coop_tags,
            if self.steady_turn { "steady" } else { "original" },
            if self.camera_waits { "free" } else { "original" },
            self.coop_colours.map(|n| n.to_string()).join(","),
            self.fov,
            self.monitor.as_deref().unwrap_or("current")
        ) + &SoundLevels::NAMES.iter().enumerate().map(|(k, n)| format!("{} = {}\n", n.0, self.sound.get(k))).collect::<String>()
            + if self.dev_mode { "dev mode = on\n" } else { "dev mode = off\n" }
            + if self.skip_opening { "opening movies = skip\n" } else { "opening movies = play\n" }
            + if self.coop_talk_own { "coop talk boxes = only the talker\n" } else { "coop talk boxes = everyone\n" }
            + if self.original_char_light { "character brightness = original\n" } else { "character brightness = improved\n" }
            + &format!("difficulty = {}\n", neopets_sim::difficulty::key(self.difficulty))
    }

    pub fn load() -> Self {
        let mut s = std::fs::read_to_string(SETTINGS_FILE).map(|t| Self::parse(&t)).unwrap_or_default();
        // NEOPETS_DEV_MODE=1: Dev mode on for this run (diagnostic; not saved unless changed).
        if crate::envs::var("NEOPETS_DEV_MODE").is_ok_and(|v| v.trim() == "1") {
            s.dev_mode = true;
        }
        // NEOPETS_SKIP_OPENING=1: Opening movies set to Skip for this run (diagnostic; not saved unless changed).
        if crate::envs::var("NEOPETS_SKIP_OPENING").is_ok_and(|v| v.trim() == "1") {
            s.skip_opening = true;
        }
        // NEOPETS_GFX="aa,textures,bloom,colour,ao[,foliage]" (0/1 for the switches): the graphics options
        // for this run (diagnostic, for screenshot comparisons; not saved unless changed).
        // NEOPETS_SHADOWS="char,world[,quality]": the shadow settings for this run (diagnostic).
        if let Some(v) = crate::envs::var("NEOPETS_SHADOWS").ok() {
            let n: Vec<usize> = v.split(',').filter_map(|t| t.trim().parse().ok()).collect();
            if let Some(&c) = n.first() {
                s.char_shadows = c.min(CHAR_SHADOWS.len() - 1);
            }
            if let Some(&w) = n.get(1) {
                s.world_shadows = w != 0;
            }
            // An optional third value: the shadow quality (0 Very Low, 1 Low, 2 Medium, 3 High);
            // a fourth: the shadow distance index.
            if let Some(&q) = n.get(2) {
                s.shadow_quality = q.min(SHADOW_QUALITY.len() - 1);
            }
            if let Some(&d) = n.get(3) {
                s.shadow_distance = d.min(SHADOW_DISTANCES.len() - 1);
            }
        }
        // NEOPETS_FPS=index: the frame rate limit for this run (diagnostic).
        if let Some(i) = crate::envs::var("NEOPETS_FPS").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
            s.fps = i.min(FPS_LIMITS.len() - 1);
        }
        // NEOPETS_SCALE=percent: the render scale for this run (diagnostic).
        if let Some(i) = crate::envs::var("NEOPETS_SCALE").ok().and_then(|v| v.trim().parse::<u32>().ok()).and_then(|p| SCALES.iter().position(|&x| x == p)) {
            s.scale = i;
        }
        // NEOPETS_BUTTONS=xbox, keyboard or auto: those button pictures for this run (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_BUTTONS") {
            s.buttons = BUTTON_PICTURES.iter().position(|b| b.eq_ignore_ascii_case(v.trim())).unwrap_or(0);
        }
        // NEOPETS_DPAD_HUD=0 or 1: the D-pad HUD for this run (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_DPAD_HUD") {
            s.dpad_hud = v.trim() != "0";
        }
        // NEOPETS_FOV=degrees: the Field of view for this run (diagnostic).
        if let Some(d) = crate::envs::var("NEOPETS_FOV").ok().and_then(|v| v.trim().parse::<u8>().ok()) {
            s.fov = d.clamp(FOV_RANGE.0, FOV_RANGE.1);
        }
        // NEOPETS_MONITOR=k or a name: the window on that monitor for this run (diagnostic; k
        // counts from 1 in the Monitor row's order).
        if let Ok(v) = crate::envs::var("NEOPETS_MONITOR") {
            let v = v.trim();
            s.monitor = (!v.is_empty()).then(|| if v.bytes().all(|b| b.is_ascii_digit()) { format!("#{v}") } else { v.to_string() });
        }
        // NEOPETS_NEIGHBOUR=original or full: the Neighbour world option for this run (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_NEIGHBOUR") {
            s.original_neighbour = v.trim().eq_ignore_ascii_case("original");
        }
        // NEOPETS_MOVIES=0 or 1: Movie cutscenes for this run (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_MOVIES") {
            s.movies = v.trim() != "0";
        }
        if let Some(v) = crate::envs::var("NEOPETS_GFX").ok() {
            let n: Vec<usize> = v.split(',').filter_map(|t| t.trim().parse().ok()).collect();
            if let [aa, tex, bloom, colour, ao, ref rest @ ..] = n[..] {
                (s.aa, s.sharp_textures, s.bloom, s.colour, s.ao) = (aa.min(3), tex != 0, bloom.min(2), colour.min(2), ao != 0);
                // An optional sixth value: 1 for the original distant foliage.
                if let Some(&f) = rest.first() {
                    s.original_foliage = f != 0;
                }
            }
        }
        s
    }

    pub fn save(&self) {
        if let Some(dir) = std::path::Path::new(SETTINGS_FILE).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(SETTINGS_FILE, self.text()) {
            warn!("display settings not saved: {e}");
        }
    }

    /// A graphics preset's options: (anti-aliasing, bloom, ambient occlusion, world shadows,
    /// shadow quality). Low turns off the costly passes (FXAA, no bloom, no ambient occlusion,
    /// no world shadows, Low shadows); Medium is the new-player look (SMAA, bloom, ambient
    /// occlusion, Medium shadows, no world shadows); High adds world shadows at High quality.
    /// The other options (colour, textures, foliage, character shadows) are left as they are.
    fn preset_values(p: usize) -> (usize, usize, bool, bool, usize) {
        match p {
            0 => (3, 0, false, false, 1),
            1 => (2, 0, true, false, 2),
            _ => (2, 0, true, true, 3),
        }
    }

    /// The preset the options match, if any (the Display page shows Custom otherwise).
    pub fn preset(&self) -> Option<usize> {
        (0..PRESETS.len()).find(|&p| Self::preset_values(p) == (self.aa, self.bloom, self.ao, self.world_shadows, self.shadow_quality))
    }

    pub fn apply_preset(&mut self, p: usize) {
        (self.aa, self.bloom, self.ao, self.world_shadows, self.shadow_quality) = Self::preset_values(p);
    }

    /// The rows as (name, value) for the Display page.
    pub fn rows(&self) -> [(String, String); ROWS] {
        [
            ("Window".into(), MODES[self.mode].into()),
            ("Resolution".into(), if self.mode == 1 || self.mode == 2 && wayland() { "Desktop".into() } else { format!("{} x {}", self.size.0, self.size.1) }),
            ("Aspect ratio".into(), ASPECTS[self.aspect].0.into()),
            ("Render scale".into(), format!("{}%", SCALES[self.scale])),
            ("Upscale filter".into(), if self.smooth { "Smooth".into() } else { "Sharp".into() }),
            ("Graphics preset".into(), self.preset().map_or("Custom", |p| PRESETS[p]).into()),
            ("Anti-aliasing".into(), crate::graphics::AA[self.aa].into()),
            ("Distant textures".into(), if self.sharp_textures { "Sharp".into() } else { "Original".into() }),
            ("Bloom".into(), crate::graphics::BLOOM[self.bloom].into()),
            ("Colour".into(), crate::graphics::COLOUR[self.colour].into()),
            ("Ambient occlusion".into(), if self.ao { "On".into() } else { "Off".into() }),
            ("Distant foliage".into(), if self.original_foliage { "Original".into() } else { "Full".into() }),
            ("Character shadows".into(), CHAR_SHADOWS[self.char_shadows].into()),
            ("World shadows".into(), if self.world_shadows { "On".into() } else { "Off".into() }),
            ("Shadow quality".into(), SHADOW_QUALITY[self.shadow_quality].into()),
            ("Shadow distance".into(), format!("{}", SHADOW_DISTANCES[self.shadow_distance])),
            ("Frame rate limit".into(), match FPS_LIMITS[self.fps] { 0 => "Uncapped".into(), n => format!("{n}") }),
            ("Movie cutscenes".into(), if self.movies { "On".into() } else { "Off".into() }),
            ("Button pictures".into(), BUTTON_PICTURES[self.buttons].into()),
            ("D-pad HUD".into(), if self.dpad_hud { "On".into() } else { "Off".into() }),
            ("Menu edges".into(), if self.menu_edges { "Extended".into() } else { "Original".into() }),
            ("Neighbour world".into(), if self.original_neighbour { "Original".into() } else { "Full".into() }),
            ("Graphics API".into(), GRAPHICS_APIS[self.graphics_api].into()),
            ("Light shafts".into(), if self.light_shafts { "On".into() } else { "Off".into() }),
            ("Water reflections".into(), if self.water_reflections { "On".into() } else { "Off".into() }),
            ("Knocked out".into(), if self.coop_revive { "Revive".into() } else { "Game over".into() }),
            ("Split screen".into(), SPLITS[self.coop_split].into()),
            ("Player 2".into(), if self.coop_partner { "Partner".into() } else { "Second Tor".into() }),
            // The online rows' values come from the session (show_window).
            ("Host a game".into(), String::new()),
            ("Join address".into(), String::new()),
            ("Join a game".into(), String::new()),
            ("Remove a player".into(), String::new()),
            ("Password".into(), String::new()),
            ("Open the port (UPnP)".into(), if self.upnp { "On".into() } else { "Off".into() }),
            ("Port".into(), if self.net_port == crate::net::PORT { format!("{} (default)", self.net_port) } else { self.net_port.to_string() }),
            ("Stay together".into(), if self.coop_together { "On (recommended)".into() } else { "Off".into() }),
            ("Doors take".into(), if self.coop_doors_alone { "Only you".into() } else { "Both".into() }),
            // The Local co-op row's value comes from the game (show_window).
            ("Local co-op".into(), String::new()),
            ("Players".into(), self.coop_players.to_string()),
            ("Player 1 controller".into(), pad_name(self.coop_pads[0])),
            ("Player 2 controller".into(), pad_name(self.coop_pads[1])),
            ("Player 3 controller".into(), pad_name(self.coop_pads[2])),
            ("Player 4 controller".into(), pad_name(self.coop_pads[3])),
            ("Player tags".into(), if self.coop_tags { "On".into() } else { "Off".into() }),
            ("Attack turn".into(), if self.steady_turn { "Steady".into() } else { "Original".into() }),
            ("Player 1 colour".into(), crate::hero_colour::COLOURS[self.coop_colours[0] as usize].into()),
            ("Player 2 colour".into(), crate::hero_colour::COLOURS[self.coop_colours[1] as usize].into()),
            ("Player 3 colour".into(), crate::hero_colour::COLOURS[self.coop_colours[2] as usize].into()),
            ("Player 4 colour".into(), crate::hero_colour::COLOURS[self.coop_colours[3] as usize].into()),
            // The game finder's rows (their words come from what it found: show_window).
            ("Game 1".into(), String::new()),
            ("Game 2".into(), String::new()),
            ("Game 3".into(), String::new()),
            ("Game 4".into(), String::new()),
            // The Sound page.
            (SoundLevels::NAMES[0].1.into(), SoundLevels::shown(self.sound.get(0))),
            (SoundLevels::NAMES[1].1.into(), SoundLevels::shown(self.sound.get(1))),
            (SoundLevels::NAMES[2].1.into(), SoundLevels::shown(self.sound.get(2))),
            (SoundLevels::NAMES[3].1.into(), SoundLevels::shown(self.sound.get(3))),
            (SoundLevels::NAMES[4].1.into(), SoundLevels::shown(self.sound.get(4))),
            (SoundLevels::NAMES[5].1.into(), SoundLevels::shown(self.sound.get(5))),
            (SoundLevels::NAMES[6].1.into(), SoundLevels::shown(self.sound.get(6))),
            (SoundLevels::NAMES[7].1.into(), SoundLevels::shown(self.sound.get(7))),
            // The Multiplayer page's later rows.
            ("Teleport distance".into(), if self.coop_range == 60 { "60 (default)".into() } else { self.coop_range.to_string() }),
            ("Menus".into(), if self.coop_keep_playing { "Keep playing".into() } else { "Pause the game".into() }),
            ("Camera turning".into(), if self.camera_waits { "Free".into() } else { "Original".into() }),
            ("Players bump".into(), if self.coop_bump { "On".into() } else { "Off".into() }),
            ("Cutscenes".into(), if self.coop_scene_full { "Full screen".into() } else { "Player 1's view".into() }),
            // The Monitor row's words come from the monitors connected (show_window).
            ("Monitor".into(), if self.monitor.is_some() { "Chosen".into() } else { "Current".into() }),
            ("Field of view".into(), self.fov.to_string()),
            // The Mods page (its values come from mod_manager.rs: show_window).
            ("Input display".into(), String::new()),
            ("Corner".into(), String::new()),
            ("Size".into(), String::new()),
            ("Buttons".into(), String::new()),
            ("Mod 1".into(), String::new()),
            ("Mod 2".into(), String::new()),
            ("Mod 3".into(), String::new()),
            ("Mod 4".into(), String::new()),
            ("Mod 5".into(), String::new()),
            ("Mod 6".into(), String::new()),
            ("Mod 7".into(), String::new()),
            ("Mod 8".into(), String::new()),
            ("Mod 9".into(), String::new()),
            ("Mod 10".into(), String::new()),
            ("Mod 11".into(), String::new()),
            ("Mod 12".into(), String::new()),
            ("Look for mods again".into(), "Reload mods".into()),
            ("Mods folder".into(), "Open the folder".into()),
            // The speedrun timer (its values come from mod_manager.rs: show_window).
            ("Speedrun timer".into(), String::new()),
            ("Cutscenes".into(), String::new()),
            ("Best times".into(), String::new()),
            // Extra save slots (user report 213; its value from mod_manager.rs).
            ("Extra save slots".into(), String::new()),
            ("Dev mode".into(), if self.dev_mode { "On".into() } else { "Off".into() }),
            // The Difficulty row's value (show_window adds the recommendation and Auto's level).
            ("Difficulty".into(), neopets_sim::difficulty::label(self.difficulty).into()),
            ("Difficulty chart".into(), "Show the chart".into()),
            // Readable signs (sign_text.rs; its value from mod_manager.rs).
            ("Readable signs".into(), String::new()),
            // Whinny riding (play.rs; its value from mod_manager.rs).
            ("Whinny riding".into(), String::new()),
            // Whinny races (play/race.rs; its value from mod_manager.rs).
            ("Whinny races".into(), String::new()),
            // Stacked health bars (hud_view.rs; its value from mod_manager.rs).
            ("Stacked health bars".into(), String::new()),
            // Play as (play/play_as.rs; its value from mod_manager.rs).
            ("Tor".into(), String::new()),
            ("Sword, shield and wand size".into(), String::new()),
            ("Roberta".into(), String::new()),
            // The Multiplayer page's Split screen sound.
            ("Split screen sound".into(), if self.coop_sound_all { "Every player".into() } else { "Player 1".into() }),
            ("Players 2 to 4 volume".into(), SoundLevels::shown(self.coop_others_volume)),
            // The Multiplayer page's Controller when joining.
            ("Controller when joining".into(), if self.coop_join_pad == 0 { "As player 1".into() } else { pad_name(self.coop_join_pad) }),
            // Strafe lock-on (lock_on.rs; its value from mod_manager.rs).
            ("Strafe lock-on".into(), String::new()),
            ("Opening movies".into(), if self.skip_opening { "Skip".into() } else { "Play".into() }),
            ("Talk boxes".into(), if self.coop_talk_own { "Only the talker".into() } else { "Everyone".into() }),
            ("Character brightness".into(), if self.original_char_light { "Original".into() } else { "Improved".into() }),
        ]
    }

    /// Step row `row` by `delta` (Left -1, Right +1), wrapping; `sizes` are the resolutions on
    /// offer, largest first.
    pub fn change(&mut self, row: usize, delta: i32, sizes: &[(u32, u32)]) {
        let step = |i: usize, n: usize| (i as i32 + delta).rem_euclid(n as i32) as usize;
        match row {
            0 => self.mode = step(self.mode, MODES.len()),
            1 if !sizes.is_empty() => {
                // Larger first in the list, so Right (+1) moves to a smaller size: flip it. A size
                // not on the list steps to the nearest smaller (Right) or larger (Left) one.
                let area = |s: (u32, u32)| s.0 as u64 * s.1 as u64;
                self.size = match sizes.iter().position(|&s| s == self.size) {
                    Some(at) => sizes[(at as i32 - delta).rem_euclid(sizes.len() as i32) as usize],
                    None if delta > 0 => sizes.iter().copied().find(|&s| area(s) < area(self.size)).unwrap_or(sizes[0]),
                    None => sizes.iter().rev().copied().find(|&s| area(s) > area(self.size)).unwrap_or(sizes[sizes.len() - 1]),
                };
            }
            2 => self.aspect = step(self.aspect, ASPECTS.len()),
            3 => self.scale = (self.scale as i32 + delta).clamp(0, SCALES.len() as i32 - 1) as usize,
            4 => self.smooth = !self.smooth,
            5 => {
                let next = match self.preset() {
                    Some(p) => (p as i32 + delta).rem_euclid(PRESETS.len() as i32) as usize,
                    None if delta > 0 => 0,
                    None => PRESETS.len() - 1,
                };
                self.apply_preset(next);
            }
            6 => self.aa = step(self.aa, crate::graphics::AA.len()),
            7 => self.sharp_textures = !self.sharp_textures,
            8 => self.bloom = step(self.bloom, crate::graphics::BLOOM.len()),
            9 => self.colour = step(self.colour, crate::graphics::COLOUR.len()),
            10 => self.ao = !self.ao,
            11 => self.original_foliage = !self.original_foliage,
            12 => self.char_shadows = step(self.char_shadows, CHAR_SHADOWS.len()),
            13 => self.world_shadows = !self.world_shadows,
            14 => self.shadow_quality = step(self.shadow_quality, SHADOW_QUALITY.len()),
            15 => self.shadow_distance = step(self.shadow_distance, SHADOW_DISTANCES.len()),
            16 => {
                let at = FPS_ORDER.iter().position(|&i| i == self.fps).unwrap_or(0);
                self.fps = FPS_ORDER[step(at, FPS_ORDER.len())];
            }
            17 => self.movies = !self.movies,
            18 => self.buttons = step(self.buttons, BUTTON_PICTURES.len()),
            19 => self.dpad_hud = !self.dpad_hud,
            20 => self.menu_edges = !self.menu_edges,
            21 => self.original_neighbour = !self.original_neighbour,
            GRAPHICS_API_ROW => self.graphics_api = step(self.graphics_api, GRAPHICS_APIS.len()),
            23 => self.light_shafts = !self.light_shafts,
            24 => self.water_reflections = !self.water_reflections,
            25 => self.coop_revive = !self.coop_revive,
            26 => self.coop_split = step(self.coop_split, SPLITS.len()),
            27 => self.coop_partner = !self.coop_partner,
            UPNP_ROW => self.upnp = !self.upnp,
            // Left and Right step the port by one (1024 to 65535).
            PORT_ROW => self.net_port = (self.net_port as i32 + delta).clamp(1024, 65535) as u16,
            TOGETHER_ROW => self.coop_together = !self.coop_together,
            DOORS_ROW => self.coop_doors_alone = !self.coop_doors_alone,
            // Left nearer, Right further (no wrap); a distance not on the list starts at 60.
            RANGE_ROW => {
                let at = RANGES.iter().position(|&d| d == self.coop_range).unwrap_or(3);
                self.coop_range = RANGES[(at as i32 + delta).clamp(0, RANGES.len() as i32 - 1) as usize];
            }
            KEEP_PLAYING_ROW => self.coop_keep_playing = !self.coop_keep_playing,
            TAGS_ROW => self.coop_tags = !self.coop_tags,
            ATTACK_TURN_ROW => self.steady_turn = !self.steady_turn,
            CAMERA_TURN_ROW => self.camera_waits = !self.camera_waits,
            DEV_MODE_ROW => self.dev_mode = !self.dev_mode,
            OPENING_ROW => self.skip_opening = !self.skip_opening,
            TALK_ROW => self.coop_talk_own = !self.coop_talk_own,
            CHAR_LIGHT_ROW => self.original_char_light = !self.original_char_light,
            DIFFICULTY_ROW => self.difficulty = neopets_sim::difficulty::step(self.difficulty, delta),
            // The chart button opens the chart (take_requests); it changes no setting.
            CHART_ROW => {}
            BUMP_ROW => self.coop_bump = !self.coop_bump,
            SPLIT_SOUND_ROW => self.coop_sound_all = !self.coop_sound_all,
            // Left and Right step it by 5% (0 to 100, no wrap), as the Sound page's volumes.
            JOIN_PAD_ROW => self.coop_join_pad = step(self.coop_join_pad.min(PAD_CHOICES) as usize, PAD_CHOICES as usize + 1) as u8,
            OTHERS_VOLUME_ROW => self.coop_others_volume = (self.coop_others_volume as i32 + delta * SOUND_STEP).clamp(0, 100) as u8,
            CUTSCENE_ROW => self.coop_scene_full = !self.coop_scene_full,
            // Left narrower, Right wider, by 5 degrees (no wrap); the mouse sets single degrees.
            FOV_ROW => self.fov = (self.fov as i32 + delta * FOV_STEP).clamp(FOV_RANGE.0 as i32, FOV_RANGE.1 as i32) as u8,
            r if COLOUR_ROWS.contains(&r) => {
                let k = r - COLOUR_ROWS[0];
                self.coop_colours[k] = step(self.coop_colours[k] as usize, crate::hero_colour::COLOURS.len()) as u8;
            }
            PLAYERS_ROW => self.coop_players = 2 + step(self.coop_players.clamp(2, 4) - 2, 3),
            // A volume: Left and Right step it by 5% (0 to 100, no wrap).
            r if SOUND_ROWS.contains(&r) => {
                let v = self.sound.get_mut(r - SOUND_ROWS[0]);
                *v = (*v as i32 + delta * SOUND_STEP).clamp(0, 100) as u8;
            }
            r if PAD_ROWS.contains(&r) => {
                let k = r - PAD_ROWS[0];
                // Player 1's choices go on to the keyboard alone (report 344).
                let last = if k == 0 { PAD_KEYBOARD } else { PAD_CHOICES };
                self.coop_pads[k] = step(self.coop_pads[k] as usize, last as usize + 1) as u8;
            }
            _ => {}
        }
    }

    /// A slider row's bar filled, in percent (`is_slider`).
    pub fn slider_fill(&self, row: usize) -> f32 {
        if row == FOV_ROW {
            return 100.0 * (self.fov.clamp(FOV_RANGE.0, FOV_RANGE.1) - FOV_RANGE.0) as f32 / (FOV_RANGE.1 - FOV_RANGE.0) as f32;
        }
        if row == OTHERS_VOLUME_ROW {
            return self.coop_others_volume.min(100) as f32;
        }
        SOUND_ROWS.iter().position(|&r| r == row).map_or(0.0, |k| self.sound.get(k).min(100) as f32)
    }

    /// A slider row set from a point on its bar, `x` from -0.5 (left end) to 0.5 (right end),
    /// past the ends clamped: a volume in 5% steps, the Field of view in single degrees.
    pub fn set_slider(&mut self, row: usize, x: f32) {
        if row == FOV_ROW {
            let span = (FOV_RANGE.1 - FOV_RANGE.0) as f32;
            self.fov = (FOV_RANGE.0 as f32 + ((x + 0.5).clamp(0.0, 1.0) * span).round()) as u8;
        } else if row == OTHERS_VOLUME_ROW {
            self.coop_others_volume = SoundLevels::at(x);
        } else if let Some(k) = SOUND_ROWS.iter().position(|&r| r == row) {
            *self.sound.get_mut(k) = SoundLevels::at(x);
        }
    }
}

/// A controller choice as shown: Auto, or Controller k.
pub fn pad_name(n: u8) -> String {
    match n {
        0 => "Auto".into(),
        PAD_KEYBOARD => "Keyboard".into(),
        n => format!("Controller {n}"),
    }
}

/// The frame rate limit while the window has the focus: Bevy's window loop waits out the rest
/// of each frame before the next one begins (`UpdateMode::Reactive` with the frame's time), so the
/// keys, the mouse and the controllers are read after the wait, just before the frame is drawn.
/// Until 2026-12-13 the wait was at the end of the frame (`limit_frame`), between reading them and
/// drawing, which added the wait to the time a press takes to reach the screen (about 3 ms at
/// 120 frames a second on the user's PC; scripts/perf_bench.py). Uncapped, the loop runs on.
pub fn pace_frames(settings: Res<DisplaySettings>, mut winit: ResMut<bevy::winit::WinitSettings>) {
    let limit = FPS_LIMITS[settings.fps];
    let want = if limit == 0 || crate::envs::var_os("NEOPETS_PERF_NOVSYNC").is_some() || crate::envs::var_os("NEOPETS_PERF_WAIT_LAST").is_some() {
        bevy::winit::UpdateMode::Continuous
    } else {
        bevy::winit::UpdateMode::Reactive {
            wait: std::time::Duration::from_secs_f64(1.0 / limit as f64),
            react_to_device_events: false,
            react_to_user_events: false,
            react_to_window_events: false,
        }
    };
    // NEOPETS_AS_UNFOCUSED (diagnostic): this window runs as one without the focus does (two
    // windows on one computer, where neither may get the focus from Windows; scripts/net_lag.py).
    let want = if crate::envs::var_os("NEOPETS_AS_UNFOCUSED").is_some() { winit.unfocused_mode } else { want };
    if winit.focused_mode != want {
        winit.focused_mode = want;
    }
}

/// The frame rate limit when the window loop does not wait (`pace_frames`: the window is not
/// focused): the frame waits out the rest of its time (the last millisecond by spinning, as a
/// sleep can overrun). Runs last in the frame; the game's ticks are timed apart from it.
pub fn limit_frame(settings: Res<DisplaySettings>, winit: Res<bevy::winit::WinitSettings>, mut windows: Query<&mut Window, With<PrimaryWindow>>, mut next: Local<Option<std::time::Instant>>) {
    let limit = FPS_LIMITS[settings.fps];
    // The limit is a timer alone, vsync off: measured exact at 30, 60 and 120, where vsync held
    // this laptop at about 30 whatever the limit (with its lid closed; not tested open).
    let mut focused = false;
    for mut w in &mut windows {
        if w.present_mode != bevy::window::PresentMode::AutoNoVsync {
            w.present_mode = bevy::window::PresentMode::AutoNoVsync;
        }
        focused |= w.focused;
    }
    let focused = focused && crate::envs::var_os("NEOPETS_AS_UNFOCUSED").is_none();
    let paced = focused && matches!(winit.focused_mode, bevy::winit::UpdateMode::Reactive { .. });
    crate::perf::lag_note_focus(focused);
    if let Some(t) = crate::net::lag_trace() {
        println!("NETLAG frame {t} {}", focused as u8);
    }
    if limit == 0 || paced || crate::envs::var_os("NEOPETS_PERF_NOVSYNC").is_some() {
        *next = None;
        return;
    }
    let period = std::time::Duration::from_secs_f64(1.0 / limit as f64);
    let now = std::time::Instant::now();
    let due = next.filter(|&d| d > now);
    if let Some(d) = due {
        if let Some(rest) = d.checked_duration_since(now + std::time::Duration::from_millis(1)) {
            std::thread::sleep(rest);
        }
        while std::time::Instant::now() < d {
            std::hint::spin_loop();
        }
    }
    *next = Some(due.unwrap_or(now) + period);
}

/// The game viewport inside a window of size (w, h): the largest rectangle of the aspect ratio,
/// centred (x, y, w, h), in the window's units.
pub fn viewport(w: f32, h: f32, aspect: Option<f32>) -> (f32, f32, f32, f32) {
    match aspect {
        None => (0.0, 0.0, w, h),
        Some(a) if w / h > a => {
            let vw = (h * a).round();
            (((w - vw) / 2.0).floor(), 0.0, vw, h)
        }
        Some(a) => {
            let vh = (w / a).round();
            (0.0, ((h - vh) / 2.0).floor(), w, vh)
        }
    }
}

/// The 3D camera's offscreen image and the UI node that shows it.
#[derive(Resource, Default)]
pub struct SceneTarget {
    pub(crate) image: Option<Handle<Image>>,
    pub(crate) size: (u32, u32),
    smooth: bool,
}

#[derive(Component)]
pub struct SceneView;

/// The window camera, which draws the scene image and the UI.
#[derive(Component)]
pub struct WindowCamera;

/// Spawn the window camera (the default UI camera) and the scene view node behind every UI.
pub fn setup(mut commands: Commands, mut grades: ResMut<Assets<crate::graphics::SceneGrade>>) {
    commands.spawn((
        Camera2d,
        Camera { order: 2, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        IsDefaultUiCamera,
        WindowCamera,
    ));
    // The 3D picture, drawn with the colour grade (graphics.rs).
    let grade = grades.add(crate::graphics::SceneGrade { grade: Default::default(), image: Handle::default() });
    commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, bevy::ui_render::prelude::MaterialNode(grade), GlobalZIndex(i32::MIN + 1), SceneView));
}

/// The monitors bevy_winit lists (an entity each), with the main one marked.
pub type Monitors<'w, 's> = Query<'w, 's, (Entity, &'static bevy::window::Monitor, Has<bevy::window::PrimaryMonitor>)>;

/// A monitor as the Display page's Monitor row offers it.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub entity: Entity,
    /// The name the settings file keeps: the system's own (on Windows the device name, such as
    /// DISPLAY2 after its backslashes), else its place.
    pub id: String,
    /// Its size and its top-left corner, in physical pixels.
    pub size: (u32, u32),
    pub at: (i32, i32),
    /// The system's main monitor.
    pub main: bool,
}

/// The monitors in the Monitor row's order: left to right, then top to bottom.
pub fn screens(monitors: &Monitors) -> Vec<Screen> {
    let mut v: Vec<Screen> = monitors
        .iter()
        .map(|(entity, m, main)| Screen {
            entity,
            id: m.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("at {},{}", m.physical_position.x, m.physical_position.y)),
            size: (m.physical_width, m.physical_height),
            at: (m.physical_position.x, m.physical_position.y),
            main,
        })
        .collect();
    v.sort_by_key(|s| s.at);
    v
}

/// The chosen monitor among `screens`: the one with the saved name, or for "#k" (NEOPETS_MONITOR)
/// the k-th from 1. None for Current, or a saved monitor not connected now (Current is used).
pub fn chosen_screen<'a>(choice: Option<&str>, screens: &'a [Screen]) -> Option<&'a Screen> {
    let c = choice?;
    screens.iter().find(|s| s.id == c).or_else(|| c.strip_prefix('#').and_then(|k| k.parse::<usize>().ok()).and_then(|k| k.checked_sub(1)).and_then(|k| screens.get(k)))
}

/// The Monitor row stepped by `delta`: Current, then each monitor in order, wrapping.
pub fn monitor_step(choice: Option<&str>, screens: &[Screen], delta: i32) -> Option<String> {
    let at = chosen_screen(choice, screens).and_then(|c| screens.iter().position(|s| s.id == c.id)).map_or(0, |k| k + 1);
    let next = (at as i32 + delta).rem_euclid(screens.len() as i32 + 1) as usize;
    next.checked_sub(1).map(|k| screens[k].id.clone())
}

/// The Monitor row's words: Current, or the monitor's number, size and "main" for the system's
/// main one.
pub fn monitor_label(choice: Option<&str>, screens: &[Screen]) -> String {
    match chosen_screen(choice, screens) {
        Some(c) => {
            let k = screens.iter().position(|s| s.id == c.id).unwrap_or(0);
            format!("{}: {} x {}{}", k + 1, c.size.0, c.size.1, if c.main { " (main)" } else { "" })
        }
        None => "Current".into(),
    }
}

/// The resolutions on offer: the chosen monitor's video mode sizes, else the main monitor's
/// (largest first, at least 640 x 480), else a fixed list.
pub fn sizes(monitors: &Monitors, choice: Option<&str>) -> Vec<(u32, u32)> {
    let want = chosen_screen(choice, &screens(monitors)).map(|s| s.entity);
    let mut v: Vec<(u32, u32)> = monitors
        .iter()
        .filter(|(e, _, main)| want.map_or(*main, |w| *e == w))
        .flat_map(|(_, m, _)| m.video_modes.iter().map(|vm| (vm.physical_size.x, vm.physical_size.y)))
        .filter(|&(w, h)| w >= 640 && h >= 480)
        .collect();
    v.sort_by(|a, b| (b.0 * b.1).cmp(&(a.0 * a.1)).then(b.0.cmp(&a.0)));
    v.dedup();
    if v.is_empty() {
        v = FALLBACK_SIZES.to_vec();
    }
    v
}

/// Apply the Display page's changes from the menu flow, and save them.
pub fn take_requests(
    menu: Option<ResMut<crate::menu_view::Menu>>,
    mut settings: ResMut<DisplaySettings>,
    monitors: Monitors,
    mut net: ResMut<crate::net::Net>,
    mut address: ResMut<crate::net::JoinAddress>,
    mut coop: ResMut<crate::coop::Coop>,
    mut mods: ResMut<crate::mod_manager::Mods>,
) {
    let _span = crate::perf::span("take_requests");
    let Some(mut menu) = menu else { return };
    // The Multiplayer page shows a controller row per player, and a game row per game found.
    let players = settings.coop_players.clamp(2, 4);
    if menu.flow.display_players != players {
        menu.flow.display_players = players;
    }
    let found = net.finder.found.len();
    if menu.flow.display_found != found {
        menu.flow.display_found = found;
    }
    // The Mods page shows a row per mod found.
    let installed = mods.installed.len();
    if menu.flow.display_mods != installed {
        menu.flow.display_mods = installed;
    }
    // The load and save screens' slot mode (Extra save slots, user reports 213 and 336).
    let slots = mods.save_slots();
    if menu.flow.slots_shown != slots {
        menu.flow.slots_shown = slots;
    }
    if menu.flow.display_requests.is_empty() {
        return;
    }
    let mut mods_changed = false;
    let sizes = sizes(&monitors, settings.monitor.as_deref());
    for (row, delta) in std::mem::take(&mut menu.flow.display_requests) {
        // The online rows act on the session (net.rs): host, join, or leave the one running.
        let leave = net.role != crate::net::Role::Off;
        match row {
            // A dimmed button does nothing: hosting while joined, or joining while hosting.
            HOST_ROW | JOIN_ROW if (row == HOST_ROW && net.role == crate::net::Role::Join) || (row == JOIN_ROW && net.role == crate::net::Role::Host) => {}
            HOST_ROW => net.request = Some(if leave && net.role == crate::net::Role::Host { crate::net::Request::Leave } else { crate::net::Request::Host }),
            JOIN_ROW => {
                net.request = Some(if leave && net.role == crate::net::Role::Join { crate::net::Request::Leave } else { crate::net::Request::Join(address.0.clone()) });
                let _ = std::fs::write("private/join.txt", &address.0);
            }
            ADDRESS_ROW => {}
            PASSWORD_ROW => {}
            // A game the finder found: its address goes in the Join address box, and it is joined.
            r if GAME_ROWS.contains(&r) => {
                let game = net.finder.found.get(r - GAME_ROWS[0]).filter(|g| g.joinable()).map(|g| g.join_text());
                if let (Some(a), crate::net::Role::Off) = (game, net.role) {
                    address.0 = a.clone();
                    let _ = std::fs::write("private/join.txt", &a);
                    net.request = Some(crate::net::Request::Join(a));
                }
            }
            // Local co-op: Cross (or Left and Right) starts it, or stops it while on.
            COOP_ROW => coop.request = Some(!coop.wanted),
            // The Monitor row steps through the monitors connected now.
            MONITOR_ROW => settings.monitor = monitor_step(settings.monitor.as_deref(), &screens(&monitors), delta),
            REMOVE_ROW => {
                if net.role == crate::net::Role::Host && net.any_peer() {
                    net.request = Some(crate::net::Request::Remove);
                }
            }
            // The Mods page (mod_manager.rs): the built-in mods' settings, a mod switched on or
            // off or moved in the load order, the mods folder looked at again or opened.
            r if BUILT_IN_ROWS.contains(&r) => {
                let which = BUILT_IN_ROWS.iter().position(|&b| b == r).unwrap_or(0);
                mods.change_built_in(which, delta);
                mods_changed = true;
            }
            r if MOD_ROWS.contains(&r) => {
                let k = r - MOD_ROWS[0];
                match delta {
                    MOVE_EARLIER => mods.move_mod(k, true),
                    MOVE_LATER => mods.move_mod(k, false),
                    _ => mods.toggle(k),
                }
                mods_changed = true;
            }
            RELOAD_ROW => {
                mods.scan(std::path::Path::new(crate::mod_manager::MODS_DIR));
                println!("{}", mods.summary());
                mods_changed = true;
            }
            FOLDER_ROW => crate::mod_manager::open_folder(),
            CHART_ROW => menu.flow.display_chart = true,
            _ => settings.change(row, delta, &sizes),
        }
    }
    if mods_changed {
        mods.save();
    }
    settings.save();
}

/// How long the Multiplayer page waits for a controller's button, in seconds, and how long it
/// passes over buttons at first (the press that started the wait).
const LISTEN_SECONDS: f32 = 10.0;
const LISTEN_GRACE: f32 = 0.25;

/// The Multiplayer page waits for a button on a controller (Cross or a click on a Player N
/// controller row): the first controller pressed is given to that player. A player who had that
/// controller chosen takes the waiting player's old choice. Esc or Backspace on the keyboard,
/// a click, or ten seconds cancel.
pub fn listen_pads(menu: Option<ResMut<crate::menu_view::Menu>>, mut settings: ResMut<DisplaySettings>, pads: Query<(Entity, &Gamepad)>, keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut since: Local<f32>) {
    let Some(mut menu) = menu else { return };
    let flow = &mut menu.flow;
    let Some(k) = flow.display_listen else {
        *since = 0.0;
        return;
    };
    if flow.current != crate::menus::DISPLAY || flow.display_page != 2 || k >= PAD_ROWS.len() {
        flow.display_listen = None;
        return;
    }
    *since += time.delta_secs();
    let cancel = *since > LISTEN_SECONDS || keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Backspace);
    let mut connected: Vec<(Entity, &Gamepad)> = pads.iter().collect();
    connected.sort_by_key(|(e, _)| *e);
    let pressed = if *since < LISTEN_GRACE { None } else { connected.iter().position(|(_, g)| g.get_just_pressed().next().is_some()).map(|n| n as u8 + 1) };
    // Player 1's row: a key (not Esc or Backspace, which cancel) chooses the keyboard alone
    // (user report 344). Another player's row waits for a controller.
    let key = k == 0 && *since >= LISTEN_GRACE && !cancel && keys.get_just_pressed().any(|c| !matches!(c, KeyCode::Escape | KeyCode::Backspace));
    let pressed = pressed.or(key.then_some(PAD_KEYBOARD));
    if let Some(choice) = pressed {
        settings.coop_pads = give_pad(settings.coop_pads, k, choice);
        settings.save();
        flow.sounds.push(0x9A);
    }
    if cancel || pressed.is_some() {
        // The press that ended the wait does not also act on the page.
        flow.display_listen = None;
        flow.pass = 0;
        *since = 0.0;
    }
}

/// Give controller `choice` (1 to 4) to player `k`; a player who had it chosen takes player `k`'s
/// old choice.
pub fn give_pad(mut pads: [u8; 4], k: usize, choice: u8) -> [u8; 4] {
    let old = pads[k];
    for (j, p) in pads.iter_mut().enumerate() {
        if j != k && *p == choice {
            *p = old;
        }
    }
    pads[k] = choice;
    pads
}

/// Apply the window mode, size and monitor when the settings change.
pub fn apply_window(
    mut settings: ResMut<DisplaySettings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    monitors: Monitors,
    mut last: Local<Option<(usize, (u32, u32), Option<Entity>)>>,
    mut listed: Local<usize>,
) {
    let _span = crate::perf::span("apply_window");
    let Ok(mut window) = windows.single_mut() else { return };
    let list = screens(&monitors);
    // The monitors in the log when their number changes (for reports about the Monitor row).
    if *listed != list.len() && !list.is_empty() {
        *listed = list.len();
        let each: Vec<String> = list.iter().enumerate().map(|(k, s)| format!("{}: {} {} x {} at {},{}{}", k + 1, s.id, s.size.0, s.size.1, s.at.0, s.at.1, if s.main { " (main)" } else { "" })).collect();
        info!("monitors: {}", each.join("; "));
    }
    // A chosen monitor waits for bevy_winit to list the monitors (its first frames).
    if settings.monitor.is_some() && list.is_empty() {
        return;
    }
    // The Monitor row's monitor (None: Current, the one the window is on).
    let target = chosen_screen(settings.monitor.as_deref(), &list).map(|s| s.entity);
    // The first run keeps the window as built unless a settings file asked for something; the
    // size then starts as the window's own size in physical pixels (a scaled display makes the
    // built 1000 x 600 larger). A chosen monitor still takes the window.
    if last.is_none() {
        let default = DisplaySettings::default();
        // NEOPETS_WINDOW (diagnostic) keeps the window as built over the settings file.
        let keep = crate::envs::var_os("NEOPETS_WINDOW").is_some();
        if settings.mode == default.mode && settings.size == default.size || keep {
            settings.mode = 0;
            settings.size = (window.physical_width(), window.physical_height());
            if keep || target.is_none() {
                *last = Some((settings.mode, settings.size, target));
                return;
            }
        }
    }
    let now = (settings.mode, settings.size, target);
    if last.replace(now) == Some(now) {
        return;
    }
    let on = target.map_or(MonitorSelection::Current, MonitorSelection::Entity);
    let (w, h) = settings.size;
    window.mode = match settings.mode {
        // Wayland lets no program take a monitor's own mode (winit ignores the exclusive kind
        // there): Fullscreen is the borderless kind (docs/LINUX.md).
        1 => WindowMode::BorderlessFullscreen(on),
        2 if wayland() => WindowMode::BorderlessFullscreen(on),
        2 => {
            // Exclusive fullscreen needs one of the monitor's own modes: the highest refresh
            // rate at this size, else the current mode (the chosen monitor's, else the main one's).
            let mode = monitors
                .iter()
                .filter(|(e, _, main)| target.map_or(*main, |t| *e == t))
                .flat_map(|(_, m, _)| m.video_modes.iter())
                .filter(|vm| vm.physical_size == UVec2::new(w, h))
                .max_by_key(|vm| (vm.refresh_rate_millihertz, vm.bit_depth))
                .copied();
            WindowMode::Fullscreen(on, mode.map_or(VideoModeSelection::Current, VideoModeSelection::Specific))
        }
        _ => WindowMode::Windowed,
    };
    if !matches!(window.mode, WindowMode::BorderlessFullscreen(_)) {
        window.resolution.set_physical_resolution(w, h);
    }
    // Windowed on a chosen monitor: the window is centred on it, after a change of size or mode
    // too (leaving fullscreen puts a window back where it was before).
    if let (0, Some(e)) = (settings.mode, target) {
        window.position = WindowPosition::Centered(MonitorSelection::Entity(e));
    }
}

/// Each frame: fit the viewport to the window and the aspect ratio, keep the 3D camera's
/// image at the viewport times the render scale, and place the scene view over the viewport.
#[allow(clippy::too_many_arguments)]
pub fn sync_scene(
    mut commands: Commands,
    settings: Res<DisplaySettings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<Entity, (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    mut views: Query<(&mut Node, &bevy::ui_render::prelude::MaterialNode<crate::graphics::SceneGrade>), With<SceneView>>,
    mut grades: ResMut<Assets<crate::graphics::SceneGrade>>,
    mut images: ResMut<Assets<Image>>,
    mut target: ResMut<SceneTarget>,
) {
    let _span = crate::perf::span("sync_scene");
    let Ok(window) = windows.single() else { return };
    let (pw, ph) = (window.physical_width() as f32, window.physical_height() as f32);
    if pw < 1.0 || ph < 1.0 {
        return;
    }
    let (vx, vy, vw, vh) = viewport(pw, ph, ASPECTS[settings.aspect].1);
    let s = SCALES[settings.scale] as f32 / 100.0;
    let size = (((vw * s).round() as u32).clamp(16, 8192), ((vh * s).round() as u32).clamp(16, 8192));
    if target.image.is_none() || target.size != size || target.smooth != settings.smooth {
        let mut image = Image::new_target_texture(size.0, size.1, TextureFormat::Rgba8UnormSrgb, None);
        image.sampler = if settings.smooth { ImageSampler::linear() } else { ImageSampler::nearest() };
        let handle = images.add(image);
        if let Some(old) = target.image.replace(handle.clone()) {
            images.remove(&old);
        }
        target.size = size;
        target.smooth = settings.smooth;
        for e in &cameras {
            commands.entity(e).insert(RenderTarget::from(handle.clone()));
        }
        for (_, m) in &views {
            if let Some(mut g) = grades.get_mut(&m.0) {
                g.image = handle.clone();
            }
        }
    }
    // The node is in logical pixels.
    let f = window.scale_factor();
    for (mut node, _) in &mut views {
        let want = (px(vx / f), px(vy / f), px(vw / f), px(vh / f));
        if (node.left, node.top, node.width, node.height) != want {
            (node.left, node.top, node.width, node.height) = want;
        }
    }
}

/// The Display page's window (this build), in the bindings page's look: a row per setting with
/// its value between < and > buttons, a Back row, and a line about the focused setting. The
/// front end's Display page (menus.rs) keeps the cursor and the changes; the window shows them
/// and takes the mouse.
#[derive(Component)]
pub struct DispWindow;
#[derive(Component)]
pub struct DispTitle;
#[derive(Component)]
pub struct DispRow(usize);
#[derive(Component)]
pub struct DispLabel(usize);
#[derive(Component)]
pub struct DispValue(usize);
#[derive(Component)]
pub struct DispStep(usize, i32);
#[derive(Component)]
pub struct DispHelp;
/// A tabbed page's tab bar, its tabs and their names, and a heading over a group of rows.
#[derive(Component)]
pub struct DispTabs;
#[derive(Component)]
pub struct DispTab(u8);
#[derive(Component)]
pub struct DispTabText(u8);
/// An action button's text (its colour follows the button's state).
#[derive(Component)]
pub struct DispActionText;
/// The keys line under the title.
#[derive(Component)]
pub struct DispKeys;
#[derive(Component)]
pub struct DispHeading(usize);
/// An action row's button.
#[derive(Component)]
pub struct DispAction(usize);
/// A typing row's text box.
#[derive(Component)]
pub struct DispInput(usize);

/// A Sound row's slider bar, and the gold part of it that shows the level.
#[derive(Component)]
pub struct DispSlider(usize);
#[derive(Component)]
pub struct DispFill(usize);
/// The Multiplayer page's Difficulty chart (this build's optional co-op difficulty scaling): a box
/// over the window with what each level does. A click, Cross, Triangle, Circle or Back closes it.
#[derive(Component)]
pub struct DispChart;
/// The Difficulty row's ? button, just left of its < arrow: a click opens the Difficulty chart.
#[derive(Component)]
pub struct DispChartButton;
/// A chart row's texts (its player count, 1 to 4), gold on the scale in use.
#[derive(Component)]
pub struct DispChartRow(u32);
/// The chart's line with the scale in use and the one recommended.
#[derive(Component)]
pub struct DispChartNow;
/// The chart's backdrop and Close button: a click closes it.
#[derive(Component)]
pub struct DispChartClose;

/// A slider bar's track and its edge, plain and while selected or under the mouse.
const TRACK: Color = Color::srgb(0.03, 0.03, 0.04);
const TRACK_EDGE: Color = Color::srgba(1.0, 1.0, 1.0, 0.22);
const TRACK_HOT: Color = Color::srgba(0.98, 0.80, 0.35, 0.80);

const PANEL: Color = Color::srgb(0.05, 0.06, 0.10);
const ROW: Color = Color::srgba(1.0, 1.0, 1.0, 0.04);
const ROW_HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.10);
const ROW_CURSOR: Color = Color::srgba(0.95, 0.75, 0.25, 0.22);
const ARROW: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
const ARROW_HOVER: Color = Color::srgba(0.95, 0.75, 0.25, 0.65);
const GOLD: Color = Color::srgb(0.98, 0.80, 0.35);
const TEXT: Color = Color::srgb(0.92, 0.93, 0.96);
const DIM: Color = Color::srgb(0.60, 0.63, 0.70);
/// Headings over groups of rows: a muted gold, under the title's.
const ACCENT: Color = Color::srgb(0.80, 0.66, 0.40);
/// The Difficulty chart button's ?: blue (the user's request of 2026-12-07).
const CHART_MARK: Color = Color::srgb(0.38, 0.68, 1.0);
/// A tab: not chosen, chosen, and chosen with the cursor on the tab bar.
const TAB: Color = Color::srgba(1.0, 1.0, 1.0, 0.05);
const TAB_ON: Color = Color::srgba(0.95, 0.75, 0.25, 0.22);
const TAB_ON_HOT: Color = Color::srgba(0.95, 0.75, 0.25, 0.45);
/// An action button (square, in the menu's gold): its fill, edge and text when ready; selected or
/// hovered; when it stops something (a muted red); and when not available now (grey).
const ACTION: (Color, Color, Color) = (Color::srgba(0.95, 0.75, 0.25, 0.12), Color::srgba(0.98, 0.80, 0.35, 0.55), GOLD);
const ACTION_HOT: (Color, Color, Color) = (Color::srgba(0.95, 0.75, 0.25, 0.38), GOLD, Color::srgb(1.0, 0.96, 0.85));
const ACTION_STOP: (Color, Color, Color) = (Color::srgba(0.70, 0.25, 0.20, 0.22), Color::srgba(0.85, 0.42, 0.35, 0.60), Color::srgb(0.95, 0.68, 0.60));
const ACTION_STOP_HOT: (Color, Color, Color) = (Color::srgba(0.70, 0.25, 0.20, 0.50), Color::srgb(0.92, 0.50, 0.42), Color::srgb(1.0, 0.90, 0.86));
const ACTION_OFF: (Color, Color, Color) = (Color::srgba(1.0, 1.0, 1.0, 0.03), Color::srgba(1.0, 1.0, 1.0, 0.14), Color::srgb(0.45, 0.47, 0.52));
/// A text box: its field and edge, and the edge while it is being typed into or hovered.
const INPUT: Color = Color::srgb(0.03, 0.03, 0.04);
const INPUT_EDGE: Color = Color::srgba(1.0, 1.0, 1.0, 0.30);
const INPUT_HOT: Color = Color::srgb(0.98, 0.80, 0.35);

/// What each setting does, shown under the rows.
const HELP: [&str; ROWS + 1] = [
    "Windowed, borderless or full screen.",
    "The window size, or the screen mode in full screen.",
    "The shape of the game picture; bars fill the rest of the window.",
    "How sharp the 3D world is drawn. Higher looks better and costs speed.",
    "How the world picture is scaled to the window: Sharp keeps pixels crisp, Smooth blends them.",
    "Sets the costly options on every tab at once. Low runs best on slower computers; High adds shadows from everything. Changing one of them shows Custom.",
    "Smooths jagged edges. SMAA also smooths leaves and fences; MSAA turns to SMAA while ambient occlusion is on.",
    "Keeps ground and walls crisp at a distance and at an angle, without shimmer.",
    "A soft glow around bright light, magic and sky.",
    "Vivid and Rich lift colour and contrast a little; Original is the game's own colour.",
    "Soft shade where walls meet floors and in corners.",
    "Full keeps trees, bushes and props in 3D at any distance; Original turns far trees into sprites, fades distant plants out and hides props past their draw distance, as the PS2 game.",
    "Original is the game's own faint, blocky hero shadow; Detailed casts every character's real shape from the area's main light.",
    "Shadows cast by everything, trees and buildings too, from the area's main light. Not in the original game.",
    "How sharp the shadows from the area's main light are (World shadows and Detailed character shadows). Lower is faster.",
    "How far from the camera those shadows reach. Shorter is faster; shadows end at this distance.",
    "The most frames drawn each second; Uncapped draws as fast as it can. Exclusive full screen may tear. The game's speed does not change.",
    "Off passes over every movie cutscene at once, as if skipped (for testing). Not in the original game.",
    "The button pictures in boxes and menus. Auto (the default) switches by what you play with: Xbox A, B, X and Y as soon as you press a gamepad button or push a stick, your keyboard keys as soon as you press a key or click. Or pick one to keep: the game's PlayStation ones, Xbox, or your keyboard keys.",
    "The D-pad picture on the HUD during play, with the quest symbol that flashes on it when the journal has news. Off hides both; the D-pad still works.",
    "How menus fill a wide window. Extended carries each picture's edge colours out to the sides; Original keeps the 512 x 448 frame with bars.",
    "Full always draws the whole of the next area beside you; Original hides some of its pieces from parts of this area, as the PS2 game does.",
    "Vulkan runs fastest on most computers. DX12 can be faster on a laptop whose screen is wired to its built-in graphics (for example a gaming laptop in its hybrid or battery GPU mode). Takes effect after a restart.",
    "Beams of sunlight through trees and a soft haze toward the sun. Shafts need World shadows on. Not in the original game.",
    "Flat water mirrors the scenery and sky around it, more at low angles. Not in the original game.",
    "Revive: a fallen player gets up when the other stands beside them. Game over: any fall ends the game.",
    "How two players share the screen: one above the other, or side by side. Three or four players always have quarters.",
    "Partner: player 2 is Roberta when the story has her waiting. Second Tor: always Tor. Players 3 and 4 are always Tor.",
    "Play with a friend on your home network. Start a game first, then host; your friend joins with the address shown.",
    "The host's address (shown on their Host row). Type it with the number keys; Backspace deletes.",
    "Join the host's game. Each player needs their own copy of the game disc.",
    "Hosting: sends the last player who joined back to their title screen. You keep hosting, and they can join again.",
    "Optional. The host types one before hosting; a friend must type the same before joining. Letters and digits; Backspace deletes.",
    "On: while you host, your router is asked to let a friend on the internet in (UPnP). It closes when you stop hosting. Some routers have UPnP off.",
    "The UDP port to host and join on (47817 by default; both computers should match). Type it, or step it with Left and Right.",
    "Recommended on: a player who goes a little past the Teleport distance from player 1 goes back to where they stood about a second before; one far out is brought back beside player 1, so no one is lost or left behind. Off: everyone roams the area; doors and loads still take everyone.",
    "Both: a door anyone takes moves everyone. Only you: a joiner can go through a door alone into a world of its own, and comes back when they walk into the host's world.",
    "Starts (or stops) play on this computer: players 2 to 4 join beside player 1, each with a part of the screen. Not while online.",
    "Players on this computer: 2, 3 or 4. Three or four share the screen in quarters (with three, player 1 has the top half).",
    "Player 1's controller: Cross or a click, then press a button on it, or a key for the keyboard alone. Auto: the keyboard and every controller no other player has. Player 1 always has the keyboard.",
    "Player 2's controller: Cross or a click, then press a button on it. Left and right step through Auto and Controllers 1 to 4.",
    "Player 3's controller: Cross or a click, then press a button on it. Auto: the next free controller.",
    "Player 4's controller: Cross or a click, then press a button on it. Auto: the next free controller.",
    "On: a coloured tag (P1 to P4) over each other player, so you can tell who is who. Not in the original game.",
    "Steady: an attack turns your hero toward the enemy's body. Original: toward the game's aim point, which on some enemies (the Swamp Tentacle) swings with them and can turn a swing away.",
    "Player 1's colour in multiplayer: Tor's fur or Roberta's skin (Original keeps them). The host's choices count online.",
    "Player 2's colour in multiplayer: Tor's yellow fur or Roberta's blue skin in another colour. Original keeps them.",
    "Player 3's colour in multiplayer: Tor's yellow fur or Roberta's blue skin in another colour. Original keeps them.",
    "Player 4's colour in multiplayer: Tor's yellow fur or Roberta's blue skin in another colour. Original keeps them.",
    "Games hosting on this home network, found by themselves while this tab shows. Press or click a game to join it.",
    "Games hosting on this home network. Press or click a game to join it.",
    "Games hosting on this home network. Press or click a game to join it.",
    "Games hosting on this home network. Press or click a game to join it.",
    "Turns every sound up or down together.",
    "The background music.",
    "The looping background sounds of a place, such as the birds on the farm, water and wind. Off silences them.",
    "Swords, footsteps, doors, enemies and everything else that makes a noise.",
    "The heroes' grunts and shouts and the characters' spoken lines.",
    "The short tunes for finding items and finishing quests.",
    "The clicks and beeps of the menus.",
    "The sound of the movie cutscenes.",
    "How far another player can get from player 1 before Stay together brings it back: to where it stood about a second before, or beside player 1 when it is more than twice this far. Larger lets the players spread out further; 60 is the default.",
    "What happens while a player has a menu open. Pause the game stops everyone; Keep playing lets the other players play on (the player with the menu open stands still). Online: the item screen, quest journal, map, pause menu and settings. Split screen on one computer: the item screen, quest journal and map (the pause menu and settings cover the whole window, so they still pause).",
    "Free: push the camera and it goes through walls, and it stays where you turn it instead of jumping back behind your hero. Original: walls stop it, and it jumps back when it loses sight of your hero or gets stuck, even while you turn it, as the PS2 game does.",
    "On: a player who walks into another is stopped there, as at a wall, and the other stays where it stands, so no one walks through another. Off: they pass through each other. Not in the original game.",
    "Split screen on one computer: Full screen shows a story scene on the whole screen while it plays, and the split comes back after it. Player 1's view plays it in player 1's part only. Not in the original game.",
    "Which monitor the game is on. Current leaves it on the monitor its window is on; a numbered monitor (left to right, with its size) moves the window there, and fullscreen fills that monitor. Not in the original game.",
    "How much the camera sees, in degrees from the top of the picture to the bottom: higher is wider. 50 is the original game's view. Story scenes keep their own. Left and Right step by 5; drag the bar for single degrees. Not in the original game.",
    "On: the buttons and sticks you press, drawn in a corner of the screen, for videos and speedruns. A built-in mod: it comes with the game. Not in the original game.",
    "Which corner of the screen the input display sits in.",
    "How big the input display is.",
    "What the input display's buttons show: the Xbox letters (A, B, X, Y) or the PlayStation shapes. The controller is drawn in the Xbox style either way.",
    "", "", "", "", "", "", "", "", "", "", "", "",
    "Looks in the mods folder again: a new mod folder joins the end of the list (off), and a removed one leaves it. Your on and off choices and the order are kept.",
    "Opens the mods folder beside the game in the file manager. Each mod is a folder there with a mod.txt; mods/README.md says how to write one.",
    "On: a speedrun timer in the top right of the screen. A run starts with a new game and ends at the credits; loading a save makes no run, but Continue after a game over keeps it going. It splits when a quest is done and when a boss is beaten, each with your best time for it, in green when faster and red when slower; your best whole run is under the clock. A built-in mod: it comes with the game. Not in the original game.",
    "Included: the clock runs through the story scenes and the movies too. Left out: it stops while a movie plays or a scene holds your hero, so only your play counts.",
    "Forgets your best times (kept in private/speedrun.txt). Press twice: the first press asks.",
    "On: the load and save screens show 8 save slots, and 4 more each time they are all used, with no limit. Off: the original's 4. Saves past slot 4 stay in the save file while this is off and come back when it is on. A built-in mod.",
    "On: the developer tools work: F1 (or LB + L3 + A) the developer menu, F2 the free camera, F3 the performance overlay, F4 and F5 pause and step, F6 the info panel, F7 the autopilot, F8 save a view, F9 save states, F12 name what is in the middle of the screen. Off: those keys do nothing, and turning it off closes the tools and ends the cheats. End's bug report works either way.",
    "Optional co-op difficulty scaling, not in the original game. Normal (the default) keeps the original game's enemies; Easy gives them 70% health and 90% damage; 2, 3 or 4 players make enemies and bosses tougher; Auto follows the players in the game. Online, the host's setting applies. ? or Square (E) shows the chart.",
    "Shows the chart of each difficulty's enemy and boss health and damage.",
    "On: the signposts' boards show the words their Examine prompt gives, in the game's own lettering, instead of the made-up script painted on them. The words come from your game disc. Shop signs and gravestones keep their pictures. A built-in mod. Not in the original game.",
    "On: Square beside a Whinny in the fields gets on its back, and the stick rides it, faster than running. Square again gets off. No attacking or jumping while riding, and doors, talking, shops and save points wait until you are off; a hit or a cutscene gets you off. One player only: co-op gets you off. A built-in mod. Not in the original game.",
    "On: a door beside the spin wheel in Meridell leads to a racetrack in the countryside. Talk to the bookie there to bet 50 NP on one of six Whinnies to win, place or show, then watch them race one lap. Not while playing online. A built-in mod. Not in the original game.",
    "On: when you hit another enemy while an enemy's health bar is up, the first bar moves up and the new one shows under it, up to three bars, each with its own health. Off: only the Faerie Sisters' fight stacks them.",
    "Who Tor looks like: himself, Lucy, Papa Hubert, King Skarl, the Black Knight, the Darkest Faerie or one of the Faerie Sisters (Vanity, Spite, Malice). Only the look changes: Tor still moves and fights. Lucy, Papa Hubert and King Skarl take his moves, with his sword and shield in their hands. The others play their own moves for what he does; the Black Knight swings his own sword. Tor's armour and the Tattered Cloak don't show. Read from your game disc.",
    "How big the sword, shield, wand and other held things are in a stand-in's hands. Fit sizes them to the one you play as (smaller for Lucy); or pick 50% to 150% of their usual size. The heroes' own are never changed.",
    "Who Roberta looks like: herself, or one of the same choices as Tor. Only the look changes: Roberta still moves, casts and shields. Lucy, Papa Hubert and King Skarl move as Tor would for each of her moves; the others play their own moves for what she does. Her wand is in their hand when it's out, and her magic shield and the wand's glows sit at it; the Black Knight swings his own sword instead. Her outfits don't show. Read from your game disc.",
    "Split screen on one computer: whose view the game's sounds are heard from. Every player: each sound is heard from the player nearest to it, on that player's left or right, so footsteps, swings and the world's sounds near any player are heard. Player 1: from player 1's view alone; sounds near the other players are quiet or not heard. Not in the original game.",
    "Split screen on one computer: how loud players 2, 3 and 4 are, all together: their footsteps, landings, sword swings and what they hit, jump grunt, hurt grunt and low-health beep. Player 1 stays at the Sound page's levels. Not in the original game.",
    "The controller a window that joins a game plays with: As player 1 (the Player 1 controller row), or Controller 1 to 4. Two windows on one computer, each with its own controller: set this to Controller 2, and the joining window plays with controller 2 alone while the hosting window on Auto leaves it to it. While online with this set, each window reads its own controller even when it is not the window in front. Each open window keeps its own copy of the setting: set it before opening the second window, or in both. Not in the original game.",
    "On: holding L2 (strafe) locks onto the enemy nearest the middle of your view, within about 25 steps, and an arrow over its head shows which. While you hold L2 you face it, strafing circles it, your attacks turn to it and the camera swings behind you to keep it in view. Let go to drop it; let go and press L2 again within a second to move to the next enemy. In co-op each player has their own lock and arrow, in their colour; online the host's choice counts. A built-in mod. Not in the original game.",
    "Play: when the game starts, its two opening movies play before the title screen, as in the original game. Skip: the game goes straight on to the title after the company logo. The title left alone stays on the title instead of going back to them. The movies in the game itself still play. Not in the original game.",
    "Online: who sees a talk box. Everyone: every window shows it and every player waits until it is read, as in one player's game. Only the talker: only the window of the player who talked to someone shows it, and the other players play on meanwhile. Story scenes show for everyone either way. The host's choice counts. Not in the original game.",
    "How bright characters are in dark places. Improved keeps them easy to see and darkens them in shade; Original lights them as the PS2 game does, darker in dungeons and rooms.",
    "Back to Options.",
];

fn font(size: f32) -> TextFont {
    TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }
}

pub fn spawn_window(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: px(16),
                margin: UiRect::left(px(-300)),
                width: px(600),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(14)),
                row_gap: px(3),
                display: Display::None,
                ..default()
            },
            crate::ui_fit::FitToWindow::Centre,
            BackgroundColor(PANEL),
            GlobalZIndex(5003),
            DispWindow,
        ))
        .with_children(|ui| {
            ui.spawn((Text::new("Display"), font(22.0), TextColor(GOLD), DispTitle));
            ui.spawn((Text::default(), font(12.0), TextColor(DIM), Node { margin: UiRect::bottom(px(8)), ..default() }, DispKeys));
            // A tabbed page's tabs (L1 and R1, or Left and Right on the bar, or a click); the
            // chosen tab is gold with a gold line under it.
            ui.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(4), margin: UiRect::bottom(px(2)), display: Display::None, ..default() }, DispTabs)).with_children(|bar| {
                for t in 0..MAX_TABS as u8 {
                    bar.spawn((Button, Node { flex_grow: 1.0, justify_content: JustifyContent::Center, padding: UiRect::axes(px(8), px(5)), border: UiRect::bottom(px(2)), ..default() }, BackgroundColor(TAB), BorderColor::all(Color::NONE), DispTab(t))).with_children(|b| {
                        b.spawn((Text::default(), font(15.0), TextColor(TEXT), TextLayout::no_wrap(), DispTabText(t)));
                    });
                }
            });
            let order: Vec<usize> = (0..=MODS_PAGE).flat_map(page_rows).chain([ROWS]).collect();
            for k in order {
                let back = k == ROWS;
                if let Some(&(_, text)) = HEADINGS.iter().find(|h| h.0 == k) {
                    ui.spawn((Text::new(text.to_uppercase()), font(12.0), TextColor(ACCENT), Node { margin: UiRect { top: px(8), bottom: px(1), left: px(4), ..default() }, display: Display::None, ..default() }, DispHeading(k)));
                }
                ui.spawn((
                    Button,
                    Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(3)), min_height: px(25), margin: UiRect::top(px(if back { 8.0 } else { 0.0 })), ..default() },
                    BackgroundColor(ROW),
                    DispRow(k),
                ))
                .with_children(|row| {
                    row.spawn((Text::new(if back { "Back" } else { "" }), font(15.0), TextColor(TEXT), TextLayout::no_wrap(), DispLabel(k)));
                    if back {
                        return;
                    }
                    if TEXT_ROWS.contains(&k) {
                        row.spawn((
                            Button,
                            Node { width: px(290), height: px(28), justify_content: JustifyContent::FlexStart, align_items: AlignItems::Center, padding: UiRect::horizontal(px(10)), border: UiRect::all(px(1)), ..default() },
                            BackgroundColor(INPUT),
                            BorderColor::all(INPUT_EDGE),
                            DispInput(k),
                        ))
                        .with_children(|b| {
                            b.spawn((Text::default(), font(15.0), TextColor(TEXT), TextLayout::no_wrap(), DispValue(k)));
                        });
                        return;
                    }
                    if ACTION_ROWS.contains(&k) {
                        row.spawn((
                            Button,
                            Node { width: px(290), height: px(28), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(1)), ..default() },
                            BackgroundColor(ACTION.0),
                            BorderColor::all(ACTION.1),
                            DispAction(k),
                        ))
                        .with_children(|b| {
                            b.spawn((Text::default(), font(15.0), TextColor(ACTION.2), TextLayout::no_wrap(), DispValue(k), DispActionText));
                        });
                        return;
                    }
                    row.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        let arrow = |r: &mut ChildSpawnerCommands, d: i32| {
                            r.spawn((Button, Node { width: px(24), height: px(22), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(ARROW), DispStep(k, d))).with_children(|b| {
                                b.spawn((Text::new(if d < 0 { "<" } else { ">" }), font(15.0), TextColor(TEXT)));
                            });
                        };
                        // The Difficulty row: a square ? button left of its < arrow opens the chart.
                        if k == DIFFICULTY_ROW {
                            r.spawn((Button, Node { width: px(22), height: px(22), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(ARROW), DispChartButton)).with_children(|b| {
                                b.spawn((Text::new("?"), font(15.0), TextColor(CHART_MARK)));
                            });
                        }
                        arrow(r, -1);
                        if is_slider(k) {
                            // A volume or the Field of view: a slider bar with its value beside it,
                            // in the same width.
                            r.spawn(Node { width: px(230), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(10), ..default() }).with_children(|v| {
                                v.spawn((
                                    Button,
                                    Node { width: px(166), height: px(14), padding: UiRect::all(px(2)), border: UiRect::all(px(1)), ..default() },
                                    BackgroundColor(TRACK),
                                    BorderColor::all(TRACK_EDGE),
                                    bevy::ui::RelativeCursorPosition::default(),
                                    DispSlider(k),
                                ))
                                .with_children(|t| {
                                    t.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(GOLD), DispFill(k)));
                                });
                                v.spawn((Text::default(), font(15.0), TextColor(GOLD), TextLayout::justify(Justify::Right).with_no_wrap(), Node { width: px(44), ..default() }, DispValue(k)));
                            });
                        } else {
                            r.spawn(Node { width: px(230), justify_content: JustifyContent::Center, ..default() }).with_children(|v| {
                                v.spawn((Text::default(), font(15.0), TextColor(GOLD), TextLayout::no_wrap(), DispValue(k)));
                            });
                        }
                        arrow(r, 1);
                    });
                });
            }
            ui.spawn((Text::default(), font(13.0), TextColor(TEXT), Node { margin: UiRect::top(px(10)), min_height: px(54), ..default() }, DispHelp));
        });
    spawn_chart(&mut commands);
}

/// A percentage for the chart (1.03 is "103%").
fn chart_pct(f: f32) -> String {
    format!("{}%", (f * 100.0).round() as i32)
}

/// The Difficulty chart's box (`DispChart`), hidden until asked for.
fn spawn_chart(commands: &mut Commands) {
    use neopets_sim::difficulty as dif;
    commands
        .spawn((
            Button,
            Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, display: Display::None, ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
            GlobalZIndex(5004),
            DispChart,
            DispChartClose,
        ))
        .with_children(|back| {
            back.spawn((Node { width: px(580), flex_direction: FlexDirection::Column, padding: UiRect::all(px(16)), row_gap: px(4), border: UiRect::all(px(1)), ..default() }, BackgroundColor(PANEL), BorderColor::all(ACTION.1))).with_children(|ui| {
                ui.spawn((Text::new("Difficulty chart"), font(22.0), TextColor(GOLD)));
                ui.spawn((
                    Text::new("Optional difficulty scaling. This build's own: the original game has no difficulty setting, and Normal is its enemies as they are."),
                    font(13.0),
                    TextColor(DIM),
                    Node { margin: UiRect::bottom(px(8)), ..default() },
                ));
                let line = |ui: &mut ChildSpawnerCommands, cells: [String; 5], size: f32, colour: Color, tag: Option<u32>| {
                    ui.spawn((Node { flex_direction: FlexDirection::Row, padding: UiRect::axes(px(4), px(3)), ..default() }, BackgroundColor(ROW))).with_children(|r| {
                        for (k, c) in cells.into_iter().enumerate() {
                            r.spawn(Node { width: px(if k == 0 { 100.0 } else { 110.0 }), justify_content: if k == 0 { JustifyContent::FlexStart } else { JustifyContent::Center }, ..default() }).with_children(|cell| {
                                let mut e = cell.spawn((Text::new(c), font(size), TextColor(colour), TextLayout::no_wrap()));
                                if let Some(n) = tag {
                                    e.insert(DispChartRow(n));
                                }
                            });
                        }
                    });
                };
                line(ui, ["Players".into(), "Enemy health".into(), "Enemy damage".into(), "Boss health".into(), "Boss damage".into()], 13.0, ACCENT, None);
                for n in dif::EASY_SCALE..=dif::MAX_PLAYERS {
                    let name = match n {
                        dif::EASY_SCALE => "Easy".to_string(),
                        1 => "1 (Normal)".to_string(),
                        _ => n.to_string(),
                    };
                    line(ui, [name, chart_pct(dif::health(false, n)), chart_pct(dif::damage(false, n)), chart_pct(dif::health(true, n)), chart_pct(dif::damage(true, n))], 15.0, TEXT, Some(n));
                }
                ui.spawn((Text::default(), font(14.0), TextColor(TEXT), Node { margin: UiRect::top(px(8)), ..default() }, DispChartNow));
                ui.spawn((
                    Text::new(format!(
                        "Easy gives hostile enemies and bosses 70% of their health and 90% of their damage. Each player past the first adds +{}% health and +{}% damage to hostile enemies, and +{}% health and +{}% damage to bosses; the steps add up, they do not multiply. Only hits, shots and boss attacks hit harder: poison, burns, falls, traps and story damage stay the same, and townsfolk, petpets and the training dummy are not changed.",
                        (dif::ENEMY_HEALTH * 100.0).round(),
                        (dif::ENEMY_DAMAGE * 100.0).round(),
                        (dif::BOSS_HEALTH * 100.0).round(),
                        (dif::BOSS_DAMAGE * 100.0).round()
                    )),
                    font(12.0),
                    TextColor(DIM),
                    Node { margin: UiRect::top(px(4)), ..default() },
                ));
                ui.spawn((
                    Button,
                    Node { align_self: AlignSelf::Center, width: px(160), height: px(28), margin: UiRect::top(px(10)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(1)), ..default() },
                    BackgroundColor(ACTION_HOT.0),
                    BorderColor::all(ACTION_HOT.1),
                    DispChartClose,
                ))
                .with_children(|b| {
                    b.spawn((Text::new("Close"), font(15.0), TextColor(ACTION_HOT.2), TextLayout::no_wrap()));
                });
            });
        });
}

/// NEOPETS_SHOT_DISPLAY="page" or "page:chart" (diagnostic, to picture the window): two seconds
/// in, the settings window opens on that page (1 Gameplay, 2 Multiplayer), with the Difficulty
/// chart open (on the Multiplayer page's Players tab).
pub fn shot_display(menu: Option<ResMut<crate::menu_view::Menu>>, time: Res<Time>, mut waited: Local<f32>, mut done: Local<bool>) {
    if *done {
        return;
    }
    let Some(v) = crate::envs::var("NEOPETS_SHOT_DISPLAY").ok() else {
        *done = true;
        return;
    };
    let Some(mut menu) = menu else { return };
    *waited += time.delta_secs();
    if *waited < 2.0 {
        return;
    }
    *done = true;
    let (page, chart) = v.split_once(':').map_or((v.as_str(), false), |(p, c)| (p, c.trim() == "chart"));
    menu.flow.diag_open_display(page.trim().parse().unwrap_or(1), chart);
}

/// The players in the game, for the Difficulty row's recommendation: those playing now, or, with
/// local co-op on but not yet in play, as many as the Players row asks for.
fn party_size(play: Option<&crate::play::Play>, coop_wanted: bool, coop_players: usize) -> usize {
    let now = play.map_or(1, |p| 1 + p.others.len());
    if coop_wanted && now == 1 { coop_players.clamp(2, 4) } else { now }
}

/// The Difficulty row's value: the level, "(recommended)" on the level that matches the players
/// in the game, Auto with the scale it uses now, or on a joiner the host's scale.
fn difficulty_value(level: u8, party: usize, host: Option<u32>) -> String {
    use neopets_sim::difficulty as dif;
    let scale = dif::scale_label;
    match host {
        Some(n) => format!("Host's: {}", scale(n)),
        None if level == dif::AUTO => format!("Auto: {}", scale(dif::players(level, party))),
        None if level == dif::recommended(party) => format!("{} (recommended)", dif::label(level)),
        None => dif::label(level).into(),
    }
}

/// The Difficulty chart: shown while asked for on the Multiplayer page (closed when the page goes),
/// the scale in use in gold, and a click on it closes it.
#[allow(clippy::type_complexity)]
pub fn chart_window(
    menu: Option<ResMut<crate::menu_view::Menu>>,
    settings: Res<DisplaySettings>,
    (play, coop, net): (Option<Res<crate::PlayState>>, Res<crate::coop::Coop>, Res<crate::net::Net>),
    mut nodes: Query<&mut Node, With<DispChart>>,
    mut cells: Query<(&DispChartRow, &mut TextColor)>,
    mut now: Query<&mut Text, With<DispChartNow>>,
    closes: Query<&Interaction, (With<DispChartClose>, Changed<Interaction>)>,
    mut frames: Local<u32>,
) {
    use neopets_sim::difficulty as dif;
    let Some(mut menu) = menu else { return };
    let flow = &mut menu.flow;
    if flow.display_chart && (flow.current != crate::menus::DISPLAY || flow.display_page != MULTI_PAGE) {
        flow.display_chart = false;
    }
    let open = flow.display_chart;
    for mut n in &mut nodes {
        let d = if open { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    if !open {
        *frames = 0;
        return;
    }
    // The press that opened it is not a close.
    *frames += 1;
    if *frames > 1 && closes.iter().any(|i| *i == Interaction::Pressed) {
        flow.display_chart = false;
        return;
    }
    let p = play.as_ref().map(|p| &p.play);
    let party = party_size(p, coop.wanted, settings.coop_players);
    let host = p.and_then(|p| p.difficulty_host).filter(|_| net.role == crate::net::Role::Join);
    let used = host.unwrap_or_else(|| dif::players(settings.difficulty, party));
    for (r, mut c) in &mut cells {
        let want = if r.0 == used { GOLD } else { TEXT };
        if c.0 != want {
            c.0 = want;
        }
    }
    let scale = dif::scale_label;
    let line = match host {
        Some(n) => format!("Online, the host's setting applies: {} (in gold).", scale(n)),
        None => format!(
            "In use: {}{} (in gold). {} player{} in the game: {} is recommended.",
            dif::label(settings.difficulty),
            if settings.difficulty == dif::AUTO { format!(", now {}", scale(used)) } else { String::new() },
            party,
            if party == 1 { "" } else { "s" },
            dif::label(dif::recommended(party))
        ),
    };
    for mut t in &mut now {
        if t.0 != line {
            t.0 = line.clone();
        }
    }
}

/// The mouse on the Display window: hovering a row focuses it, a click on < or > changes it (a
/// click on the row steps it forward), the Difficulty row's ? opens the chart, and Back returns
/// to Options.
#[allow(clippy::type_complexity)]
pub fn window_mouse(menu: Option<ResMut<crate::menu_view::Menu>>, rows: Query<(&Interaction, &DispRow), Changed<Interaction>>, steps: Query<(&Interaction, &DispStep), Changed<Interaction>>, (tabs, actions, inputs, charts): (Query<(&Interaction, &DispTab), Changed<Interaction>>, Query<(&Interaction, &DispAction), Changed<Interaction>>, Query<(&Interaction, &DispInput), Changed<Interaction>>, Query<&Interaction, (With<DispChartButton>, Changed<Interaction>)>)) {
    let _span = crate::perf::span("window_mouse");
    let Some(mut menu) = menu else { return };
    let flow = &mut menu.flow;
    if flow.current != crate::menus::DISPLAY || flow.display_chart {
        return;
    }
    // Waiting for a controller's button: a click anywhere cancels.
    if flow.display_listen.is_some() {
        if rows.iter().any(|(i, _)| *i == Interaction::Pressed) || steps.iter().any(|(i, _)| *i == Interaction::Pressed) || tabs.iter().any(|(i, _)| *i == Interaction::Pressed) || actions.iter().any(|(i, _)| *i == Interaction::Pressed) || inputs.iter().any(|(i, _)| *i == Interaction::Pressed) || charts.iter().any(|i| *i == Interaction::Pressed) {
            flow.display_listen = None;
            flow.pass = 0;
        }
        return;
    }
    let mut stepped_action = false;
    for (i, t) in &tabs {
        if *i == Interaction::Pressed {
            flow.display_tab = t.0;
            flow.display_focus = TAB_FOCUS;
        }
    }
    for (i, a) in &actions {
        if *i == Interaction::Pressed {
            flow.display_focus = a.0;
            flow.display_requests.push((a.0, 1));
            stepped_action = true;
        }
    }
    for (i, t) in &inputs {
        if *i == Interaction::Pressed {
            flow.display_focus = t.0;
            stepped_action = true;
        }
    }
    for i in &charts {
        if *i == Interaction::Pressed {
            flow.display_focus = DIFFICULTY_ROW;
            flow.display_requests.push((CHART_ROW, 1));
            stepped_action = true;
        }
    }
    let mut stepped = stepped_action;
    for (i, s) in &steps {
        if *i == Interaction::Pressed {
            flow.display_focus = s.0;
            flow.display_requests.push((s.0, s.1));
            stepped = true;
        }
    }
    for (i, r) in &rows {
        match i {
            Interaction::Hovered => flow.display_focus = r.0,
            Interaction::Pressed if !stepped => {
                flow.display_focus = r.0;
                if TEXT_ROWS.contains(&r.0) {
                    // A typing row is clicked to type into it (before, a click stepped the port).
                } else if PAD_ROWS.contains(&r.0) {
                    // A controller row waits for a button on the controller to give that player.
                    flow.display_listen = Some(r.0 - PAD_ROWS[0]);
                } else if r.0 == ROWS {
                    flow.display_back = true;
                } else {
                    flow.display_requests.push((r.0, 1));
                }
            }
            _ => {}
        }
    }
}

/// The mouse on a slider (a Sound level, the Field of view): while its button is held the value
/// follows the mouse along the bar (past its ends too), live, and the settings file is written
/// when it is let go.
pub fn slider_mouse(menu: Option<ResMut<crate::menu_view::Menu>>, mut settings: ResMut<DisplaySettings>, sliders: Query<(&Interaction, &bevy::ui::RelativeCursorPosition, &DispSlider)>, mut held: Local<bool>) {
    let Some(mut menu) = menu else { return };
    let mut holding = false;
    if menu.flow.current == crate::menus::DISPLAY && menu.flow.display_listen.is_none() {
        for (i, at, s) in &sliders {
            let Some(n) = at.normalized.filter(|_| *i == Interaction::Pressed) else { continue };
            holding = true;
            if menu.flow.display_focus != s.0 {
                menu.flow.display_focus = s.0;
            }
            let mut want = settings.clone();
            want.set_slider(s.0, n.x);
            if *settings != want {
                *settings = want;
            }
        }
    }
    if *held && !holding {
        settings.save();
    }
    *held = holding;
}

/// The sliders: each bar's gold part as long as its value, and the bar's edge gold while its row
/// is selected or the mouse is on it.
pub fn show_sliders(menu: Option<Res<crate::menu_view::Menu>>, settings: Res<DisplaySettings>, mut fills: Query<(&DispFill, &mut Node)>, mut bars: Query<(&DispSlider, &Interaction, &mut BorderColor)>) {
    let Some(flow) = menu.as_ref().map(|m| &m.flow).filter(|f| f.current == crate::menus::DISPLAY) else { return };
    for (f, mut node) in &mut fills {
        let want = percent(settings.slider_fill(f.0));
        if node.width != want {
            node.width = want;
        }
    }
    for (s, i, mut edge) in &mut bars {
        let want = BorderColor::all(if s.0 == flow.display_focus || *i != Interaction::None { TRACK_HOT } else { TRACK_EDGE });
        if *edge != want {
            *edge = want;
        }
    }
}

/// Show the Display window while the front end is on the Display page.
#[allow(clippy::type_complexity)]
pub fn show_window(
    menu: Option<Res<crate::menu_view::Menu>>,
    settings: Res<DisplaySettings>,
    mut windows: Query<&mut Node, With<DispWindow>>,
    mut rows: Query<(&Interaction, &DispRow, &mut BackgroundColor, &mut Node), (Without<DispStep>, Without<DispWindow>)>,
    mut steps: Query<(&Interaction, &mut BackgroundColor), (Or<(With<DispStep>, With<DispChartButton>)>, Without<DispRow>, Without<DispTab>, Without<DispAction>)>,
    mut labels: Query<(&DispLabel, &mut Text, &mut TextColor), (Without<DispValue>, Without<DispHelp>, Without<DispTitle>)>,
    mut values: Query<(&DispValue, &mut Text), (Without<DispLabel>, Without<DispHelp>, Without<DispTitle>)>,
    mut help: Query<&mut Text, (With<DispHelp>, Without<DispLabel>, Without<DispValue>, Without<DispTitle>)>,
    mut titles: Query<&mut Text, (With<DispTitle>, Without<DispHelp>, Without<DispLabel>, Without<DispValue>)>,
    (net, address, password): (Res<crate::net::Net>, Res<crate::net::JoinAddress>, Res<crate::net::NetPassword>),
    (coop, play, gamepads, monitors, mods): (Res<crate::coop::Coop>, Option<Res<crate::PlayState>>, Query<Entity, With<Gamepad>>, Monitors, Res<crate::mod_manager::Mods>),
    mut tab_bar: Query<&mut Node, (With<DispTabs>, Without<DispWindow>, Without<DispRow>, Without<DispHeading>)>,
    mut tab_chips: Query<(&DispTab, &Interaction, &mut BackgroundColor, &mut BorderColor, &mut Node), (Without<DispRow>, Without<DispStep>, Without<DispAction>, Without<DispInput>, Without<DispWindow>, Without<DispTabs>, Without<DispHeading>)>,
    mut headings: Query<(&DispHeading, &mut Node), (Without<DispWindow>, Without<DispRow>, Without<DispTabs>)>,
    mut actions: Query<(&DispAction, &Interaction, &mut BackgroundColor, &mut BorderColor), (Without<DispRow>, Without<DispStep>, Without<DispTab>, Without<DispInput>)>,
    (mut boxes, mut action_text, mut tab_text, mut keys): (
        Query<(&DispInput, &Interaction, &mut BorderColor), (Without<DispAction>, Without<DispTab>)>,
        Query<(&DispValue, &mut TextColor), (With<DispActionText>, Without<DispLabel>, Without<DispTabText>)>,
        Query<(&DispTabText, &mut Text, &mut TextColor), (Without<DispLabel>, Without<DispValue>, Without<DispHelp>, Without<DispTitle>, Without<DispKeys>)>,
        Query<&mut Text, (With<DispKeys>, Without<DispLabel>, Without<DispValue>, Without<DispHelp>, Without<DispTitle>)>,
    ),
) {
    let _span = crate::perf::span("show_window");
    let flow = menu.as_ref().map(|m| &m.flow);
    let open = flow.is_some_and(|f| f.current == crate::menus::DISPLAY);
    for mut n in &mut windows {
        let d = if open { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    let Some(flow) = flow.filter(|_| open) else { return };
    let focus = if flow.display_focus == TAB_FOCUS { TAB_FOCUS } else { flow.display_focus.min(ROWS) };
    let mut shown = settings.rows();
    shown[MONITOR_ROW].1 = monitor_label(settings.monitor.as_deref(), &screens(&monitors));
    // The Mods page's rows (mod_manager.rs).
    {
        use crate::mod_manager as mm;
        shown[INPUT_ROW].1 = match (mods.input_display, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On".into(),
            (false, _) => "Off".into(),
        };
        shown[BUILT_IN_ROWS[1]].1 = mm::CORNERS[mods.input_corner].into();
        shown[BUILT_IN_ROWS[2]].1 = mm::SIZES[mods.input_size].0.into();
        shown[BUILT_IN_ROWS[3]].1 = mm::STYLES[mods.input_style].into();
        shown[TIMER_ROW].1 = match (mods.speedrun, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On".into(),
            (false, _) => "Off".into(),
        };
        shown[TIMER_ROWS[1]].1 = if mods.speedrun_cutscenes { "Included".into() } else { "Left out".into() };
        shown[TIMER_ROWS[2]].1 = if mods.clear_armed { "Press again to clear".into() } else { "Clear".into() };
        shown[SAVES_ROW].1 = match (mods.extra_saves, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On (8 slots)".into(),
            (false, _) => "Off (4 slots)".into(),
        };
        shown[SIGNS_ROW].1 = match (mods.readable_signs, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On".into(),
            (false, _) => "Off".into(),
        };
        shown[RIDING_ROW].1 = match (mods.whinny_riding, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On".into(),
            (false, _) => "Off".into(),
        };
        shown[RACES_ROW].1 = match (mods.whinny_races, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On".into(),
            (false, _) => "Off".into(),
        };
        shown[BARS_ROW].1 = match (mods.stacked_bars, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On".into(),
            (false, _) => "Off".into(),
        };
        shown[LOCKON_ROW].1 = match (mods.lock_on, mods.safe) {
            (true, true) => "Off this run".into(),
            (true, false) => "On".into(),
            (false, _) => "Off".into(),
        };
        shown[AS_ROW].1 = match (mm::PLAY_AS.get(mods.play_as).map_or("Tor", |c| c.0), mods.safe) {
            (name, true) if mods.play_as != 0 => format!("{name} (Tor this run)"),
            (name, _) => name.into(),
        };
        shown[AS_R_ROW].1 = match (mm::play_as_choice(1, mods.play_as_roberta).0, mods.safe) {
            (name, true) if mods.play_as_roberta != 0 => format!("{name} (Roberta this run)"),
            (name, _) => name.into(),
        };
        shown[AS_SIZE_ROW].1 = mm::ITEM_SIZES.get(mods.play_as_size).map_or("Fit", |c| c.0).into();
        for (k, &row) in MOD_ROWS.iter().enumerate() {
            shown[row] = match mods.row(k) {
                Some(r) => r,
                None if k == 0 => ("No mods found".into(), String::new()),
                None => (String::new(), String::new()),
            };
        }
    }
    let mut action_colours: Vec<(usize, Color)> = Vec::new();
    {
        use crate::net::Role;
        shown[HOST_ROW].1 = match net.role {
            Role::Host => "Stop hosting".into(),
            Role::Join => "Leave first to host".into(),
            _ => "Host".into(),
        };
        shown[ADDRESS_ROW].1 = match (address.0.is_empty(), focus == ADDRESS_ROW) {
            (true, false) => "Click to type an address".into(),
            (_, f) => format!("{}{}", address.0, if f { "_" } else { "" }),
        };
        shown[JOIN_ROW].1 = match net.role {
            Role::Join if net.following() => "Leave".into(),
            Role::Join => "Joining... (cancel)".into(),
            Role::Host => "Stop hosting to join".into(),
            _ => "Join".into(),
        };
        shown[REMOVE_ROW].1 = if net.role == Role::Host && net.any_peer() { format!("Remove Player {}", net.peers() + 1) } else { "No one online".into() };
        if focus == PORT_ROW {
            shown[PORT_ROW].1 = format!("{}_", if settings.net_port == 0 { String::new() } else { settings.net_port.to_string() });
        }
        // Local co-op: on or off, and each controller row's controller as it is now.
        let here = play.as_ref().map_or(0, |p| if p.play.net_follow || p.play.coop_remote { 0 } else { p.play.others.len() });
        shown[COOP_ROW].1 = if net.role != Role::Off {
            "Not while online".into()
        } else if coop.wanted {
            if here == 0 { "Stop (starts in play)".into() } else { format!("Stop ({} playing)", here + 1) }
        } else {
            "Start".into()
        };
        // The action buttons: gold ready, red when it stops something, grey when not available.
        let state = |row: usize| -> u8 {
            match row {
                COOP_ROW if net.role != Role::Off => 0,
                COOP_ROW if coop.wanted => 2,
                HOST_ROW if net.role == Role::Join => 0,
                HOST_ROW if net.role == Role::Host => 2,
                JOIN_ROW if net.role == Role::Host => 0,
                JOIN_ROW if net.role == Role::Join => 2,
                REMOVE_ROW if !(net.role == Role::Host && net.any_peer()) => 0,
                REMOVE_ROW => 2,
                r if GAME_ROWS.contains(&r) => net.finder.found.get(r - GAME_ROWS[0]).is_some_and(|g| g.joinable() && net.role == Role::Off) as u8,
                _ => 1,
            }
        };
        for (t, i, mut edge) in &mut boxes {
            let want = BorderColor::all(if t.0 == focus || *i != Interaction::None { INPUT_HOT } else { INPUT_EDGE });
            if *edge != want {
                *edge = want;
            }
        }
        for (a, i, mut bg, mut edge) in &mut actions {
            let hot = a.0 == focus || *i != Interaction::None;
            let want = match (state(a.0), hot) {
                (0, _) => ACTION_OFF,
                (2, false) => ACTION_STOP,
                (2, true) => ACTION_STOP_HOT,
                (_, false) => ACTION,
                (_, true) => ACTION_HOT,
            };
            if bg.0 != want.0 {
                bg.0 = want.0;
            }
            let e = BorderColor::all(want.1);
            if *edge != e {
                *edge = e;
            }
            action_colours.push((a.0, want.2));
        }
        let mut connected: Vec<Entity> = gamepads.iter().collect();
        connected.sort();
        // While on, as many as are playing (a test switch can ask for another number).
        let count = if coop.wanted && here > 0 { here + 1 } else { settings.coop_players.clamp(2, 4) };
        let pads = crate::coop::assign(&connected, settings.coop_pads, count);
        for (k, &row) in PAD_ROWS.iter().enumerate() {
            let number = pads[k].and_then(|e| connected.iter().position(|&c| c == e)).map(|n| n + 1);
            let choice = settings.coop_pads[k];
            shown[row].1 = match (k, choice, number) {
                _ if k >= count => format!("{} (not playing)", pad_name(choice)),
                (0, 0, _) => "Auto (keyboard + rest)".into(),
                (0, PAD_KEYBOARD, _) => "Keyboard".into(),
                (_, 0, Some(n)) => format!("Auto (Controller {n})"),
                // A player with no controller: Cross or a click, then a button on one, gives it.
                (_, _, None) => "Press a button".into(),
                (_, c, Some(_)) => pad_name(c),
            };
        }
        // The game finder's rows: each game's address and players, and what its button does.
        for (k, &row) in GAME_ROWS.iter().enumerate() {
            shown[row] = match net.finder.found.get(k) {
                Some(g) => (
                    format!("Game at {}", g.join_text()),
                    if !g.same_build {
                        "Another version".into()
                    } else if !g.ready {
                        "Not playing yet".into()
                    } else if g.players >= g.max {
                        format!("Full ({} of {})", g.players, g.max)
                    } else {
                        format!("Join ({} of {}{})", g.players, g.max, if g.password { ", password" } else { "" })
                    },
                ),
                None if net.role != Role::Off => ("Games found".into(), "Not while online".into()),
                None => ("Games found".into(), "Looking...".into()),
            };
        }
        if let Some(k) = flow.display_listen.filter(|&k| k < PAD_ROWS.len()) {
            shown[PAD_ROWS[k]].1 = "Waiting for a button...".into();
        }
        shown[PASSWORD_ROW].1 = match (password.0.is_empty(), focus == PASSWORD_ROW) {
            (true, false) => "None (click to type one)".into(),
            (true, true) => "_".into(),
            (false, f) => "*".repeat(password.0.len()) + if f { "_" } else { "" },
        };
    }
    // The Multiplayer page's Difficulty: the recommendation for the players in the game.
    {
        let p = play.as_ref().map(|p| &p.play);
        let host = p.and_then(|p| p.difficulty_host).filter(|_| net.role == crate::net::Role::Join);
        shown[DIFFICULTY_ROW].1 = difficulty_value(settings.difficulty, party_size(p, coop.wanted, settings.coop_players), host);
    }
    let page = visible_rows(flow.display_page, flow.display_tab, flow.display_players, flow.display_found, flow.display_mods);
    for (i, r, mut bg, mut node) in &mut rows {
        bg.0 = if r.0 == focus { ROW_CURSOR } else if *i == Interaction::Hovered { ROW_HOVER } else { ROW };
        let d = if page.contains(&r.0) { Display::Flex } else { Display::None };
        if node.display != d {
            node.display = d;
        }
    }
    // A tabbed page's tab bar and headings.
    let page_tabs = tabs(flow.display_page);
    let tabbed = !page_tabs.is_empty();
    for mut n in &mut tab_bar {
        let d = if tabbed { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    for (t, i, mut bg, mut edge, mut node) in &mut tab_chips {
        // A page with fewer tabs than the bar has chips (the Mods page's two) hides the rest.
        let d = if (t.0 as usize) < page_tabs.len() { Display::Flex } else { Display::None };
        if node.display != d {
            node.display = d;
        }
        let on = t.0 == flow.display_tab;
        let want = if on {
            if focus == TAB_FOCUS { TAB_ON_HOT } else { TAB_ON }
        } else if *i == Interaction::Hovered {
            ROW_HOVER
        } else {
            TAB
        };
        if bg.0 != want {
            bg.0 = want;
        }
        let e = BorderColor::all(if on { GOLD } else { Color::NONE });
        if *edge != e {
            *edge = e;
        }
    }
    for (t, mut text, mut colour) in &mut tab_text {
        let name = page_tabs.get(t.0 as usize).map_or("", |p| p.0);
        if text.0 != name {
            text.0 = name.to_string();
        }
        colour.0 = if t.0 == flow.display_tab { GOLD } else { DIM };
    }
    let keys_line = if flow.display_page == MODS_PAGE && flow.display_tab == 1 {
        "Up/down pick, left/right switch a mod on or off, L2/R2 (Z/C) move it, L1/R1 switch tabs, Esc or B go back."
    } else if tabbed {
        "Up/down pick, left/right change, L1/R1 switch tabs, Esc or B go back."
    } else if flow.display_page == SOUND_PAGE {
        "Up/down pick, left/right change, or drag a bar. Esc or B go back."
    } else {
        "Up and down pick, left and right or a click change. Esc or B go back."
    };
    for mut t in &mut keys {
        if t.0 != keys_line {
            t.0 = keys_line.to_string();
        }
    }
    for (h, mut n) in &mut headings {
        let d = if tabbed && page.contains(&h.0) { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    let title = ["Display", "Gameplay", "Multiplayer", "Sound", "Mods"][flow.display_page.min(MODS_PAGE) as usize];
    for mut t in &mut titles {
        if t.0 != title {
            t.0 = title.to_string();
        }
    }
    for (i, mut bg) in &mut steps {
        bg.0 = if *i == Interaction::None { ARROW } else { ARROW_HOVER };
    }
    for (l, mut t, mut c) in &mut labels {
        let s = shown.get(l.0).map_or("Back".to_string(), |r| r.0.clone());
        if t.0 != s {
            t.0 = s;
        }
        c.0 = if l.0 == focus { GOLD } else { TEXT };
    }
    for (v, mut t) in &mut values {
        let s = shown.get(v.0).map_or(String::new(), |r| r.1.clone());
        if t.0 != s {
            t.0 = s;
        }
    }
    // An action button's text: gold when ready, light while selected, grey when not available.
    for (v, mut c) in &mut action_text {
        if let Some(&(_, want)) = action_colours.iter().find(|a| a.0 == v.0) {
            if c.0 != want {
                c.0 = want;
            }
        }
    }
    // On the Multiplayer page the session's status follows the help line.
    let listen_help = flow.display_listen.map(|k| format!("Press any button on the controller Player {} should use. Esc or a click cancels.", k + 1));
    // A mod row's help is that mod's details (mod_manager.rs).
    let mod_help = MOD_ROWS.iter().position(|&r| r == focus).map(|k| mods.details(k));
    let help_text = match (focus == TAB_FOCUS, flow.display_page) {
        _ if listen_help.is_some() => listen_help.as_deref().unwrap_or(""),
        _ if mod_help.is_some() => mod_help.as_deref().unwrap_or(""),
        (true, 0) => "Screen: the window, picture size and frame rate. Graphics: the preset and the picture's detail and look. Shadows & distance: shadows and how far things are drawn.",
        (true, MODS_PAGE) => "Built-in: the mods that come with the game. Installed: the mods in your mods folder, in load order (where two change the same thing, the later one wins). Not in the original game.",
        (true, _) => "This computer: split screen and controllers. Online: host or join. Players: colours, the rules for everyone and the difficulty.",
        _ => HELP[focus],
    };
    let line = if flow.display_page == 2 && !net.status.is_empty() && flow.display_tab == 1 { format!("{}\n{}", help_text, net.status_line()) } else { help_text.to_string() };
    for mut t in &mut help {
        if t.0 != line {
            t.0 = line.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_fits_the_aspect() {
        assert_eq!(viewport(1920.0, 1080.0, None), (0.0, 0.0, 1920.0, 1080.0));
        // The two pages share the rows between them.
        assert_eq!(page_rows(1), [17, 104, 18, 19, 20, 44, 63, 90]);
        // The Camera turning row: Free by default, kept in the settings file.
        let mut c = DisplaySettings::default();
        assert!(c.camera_waits && c.rows()[CAMERA_TURN_ROW].1 == "Free");
        c.change(CAMERA_TURN_ROW, 1, &[]);
        assert!(!c.camera_waits && c.rows()[CAMERA_TURN_ROW].1 == "Original");
        assert!(!DisplaySettings::parse(&c.text()).camera_waits, "the choice is saved");
        // The Dev mode row: Off by default (and in a settings file from before it), kept.
        let mut c = DisplaySettings::default();
        assert!(!c.dev_mode && c.rows()[DEV_MODE_ROW].1 == "Off");
        assert!(!DisplaySettings::parse("camera turning = free\n").dev_mode);
        c.change(DEV_MODE_ROW, 1, &[]);
        assert!(c.dev_mode && c.rows()[DEV_MODE_ROW].0 == "Dev mode" && c.rows()[DEV_MODE_ROW].1 == "On");
        assert!(DisplaySettings::parse(&c.text()).dev_mode, "the choice is saved");
        assert!(!HELP[DEV_MODE_ROW].is_empty() && HELP[ROWS] == "Back to Options.");
        // Opening movies: Play by default, Skip saved.
        assert!(!c.skip_opening && c.rows()[OPENING_ROW] == ("Opening movies".to_string(), "Play".to_string()));
        c.change(OPENING_ROW, 1, &[]);
        assert!(c.skip_opening && c.rows()[OPENING_ROW].1 == "Skip" && DisplaySettings::parse(&c.text()).skip_opening);
        assert!(!DisplaySettings::parse("opening movies = play\n").skip_opening && HELP[OPENING_ROW].starts_with("Play: when the game starts"));
        // The Difficulty row: Normal by default (and in a settings file from before it), steps
        // through the levels and Auto, kept; the chart row is a button.
        use neopets_sim::difficulty as dif;
        let mut c = DisplaySettings::default();
        assert!(c.difficulty == dif::NORMAL && c.rows()[DIFFICULTY_ROW] == ("Difficulty".to_string(), "Normal".to_string()));
        assert_eq!(DisplaySettings::parse("dev mode = off\n").difficulty, dif::NORMAL);
        c.change(DIFFICULTY_ROW, -2, &[]);
        assert_eq!((c.difficulty, c.rows()[DIFFICULTY_ROW].1.as_str()), (dif::AUTO, "Auto"));
        assert_eq!(DisplaySettings::parse(&c.text()).difficulty, dif::AUTO, "the choice is saved");
        c.change(DIFFICULTY_ROW, 1, &[]);
        c.change(DIFFICULTY_ROW, 1, &[]);
        c.change(DIFFICULTY_ROW, 1, &[]);
        assert_eq!(DisplaySettings::parse(&c.text()).difficulty, dif::TWO);
        assert!(!GAMEPLAY_ROWS.contains(&DIFFICULTY_ROW));
        // It is on the Multiplayer page's Players tab, last, under its own heading; the chart
        // is its ? button (and Square), no row of its own.
        assert!(MULTI_TABS[PLAYERS_TAB as usize].0 == "Players" && MULTI_TABS[PLAYERS_TAB as usize].1.ends_with(&[DIFFICULTY_ROW]));
        assert!(HEADINGS.contains(&(DIFFICULTY_ROW, "Difficulty")));
        let shown = visible_rows(MULTI_PAGE, PLAYERS_TAB, 2, 0, 0);
        assert!(shown.contains(&DIFFICULTY_ROW) && !shown.contains(&CHART_ROW));
        assert!(!ACTION_ROWS.contains(&CHART_ROW) && RETIRED_ROWS.contains(&CHART_ROW) && HELP[DIFFICULTY_ROW].ends_with("? or Square (E) shows the chart."));
        assert!(HELP[DIFFICULTY_ROW].starts_with("Optional co-op difficulty scaling"));
        // The value: recommended on the level of the players in the game, Auto with its scale.
        assert_eq!(difficulty_value(dif::NORMAL, 1, None), "Normal (recommended)");
        assert_eq!(difficulty_value(dif::NORMAL, 2, None), "Normal");
        assert_eq!(difficulty_value(dif::TWO, 2, None), "2 players (recommended)");
        assert_eq!(difficulty_value(dif::AUTO, 3, None), "Auto: 3 players");
        assert_eq!(difficulty_value(dif::FOUR, 2, Some(1)), "Host's: Normal");
        assert_eq!(difficulty_value(dif::EASY, 1, None), "Easy");
        assert_eq!(difficulty_value(dif::NORMAL, 2, Some(0)), "Host's: Easy");
        // Easy comes before Normal on screen, and is kept in the settings file.
        let mut c = DisplaySettings::default();
        c.change(DIFFICULTY_ROW, -1, &[]);
        assert_eq!((c.difficulty, c.rows()[DIFFICULTY_ROW].1.as_str()), (dif::EASY, "Easy"));
        assert_eq!(DisplaySettings::parse(&c.text()).difficulty, dif::EASY);
        assert_eq!(party_size(None, true, 3), 3);
        assert_eq!(party_size(None, false, 3), 1);
        assert_eq!(chart_pct(dif::health(true, 4)), "355%");
        assert_eq!(page_rows(2), [37, 38, 26, SPLIT_SOUND_ROW, OTHERS_VOLUME_ROW, 65, 39, 40, 41, 42, 28, 31, 33, 49, 50, 51, 52, 29, 30, JOIN_PAD_ROW, 32, 34, 36, TALK_ROW, 45, 46, 47, 48, 43, 25, 35, 61, 62, 64, DIFFICULTY_ROW]);
        // Talk boxes (report 448): Everyone by default, Only the talker kept in the settings file.
        let mut c = DisplaySettings::default();
        assert!(!c.coop_talk_own && c.rows()[TALK_ROW] == ("Talk boxes".to_string(), "Everyone".to_string()));
        c.change(TALK_ROW, 1, &[]);
        assert!(c.coop_talk_own && c.rows()[TALK_ROW].1 == "Only the talker" && DisplaySettings::parse(&c.text()).coop_talk_own);
        assert!(!DisplaySettings::parse("coop talk boxes = everyone\n").coop_talk_own && HELP[TALK_ROW].starts_with("Online: who sees a talk box"));
        // Character brightness: Improved by default (and in a settings file from before it), Original kept; on the Graphics tab.
        let mut c = DisplaySettings::default();
        assert!(!c.original_char_light && c.rows()[CHAR_LIGHT_ROW] == ("Character brightness".to_string(), "Improved".to_string()));
        assert!(!DisplaySettings::parse("colour = 1\n").original_char_light && DISPLAY_TABS[1].1.contains(&CHAR_LIGHT_ROW));
        c.change(CHAR_LIGHT_ROW, 1, &[]);
        assert!(c.rows()[CHAR_LIGHT_ROW].1 == "Original" && DisplaySettings::parse(&c.text()).original_char_light);
        c.change(CHAR_LIGHT_ROW, 1, &[]);
        assert!(!DisplaySettings::parse(&c.text()).original_char_light && HELP[CHAR_LIGHT_ROW].starts_with("How bright characters are"));
        // The Cutscenes row: Full screen by default, kept in the settings file.
        let mut c = DisplaySettings::default();
        assert!(c.coop_scene_full && c.rows()[CUTSCENE_ROW].1 == "Full screen");
        c.change(CUTSCENE_ROW, 1, &[]);
        assert!(!DisplaySettings::parse(&c.text()).coop_scene_full, "the choice is saved");
        // The Players bump row: off by default, kept in the settings file.
        let mut b = DisplaySettings::default();
        assert!(!b.coop_bump && b.rows()[BUMP_ROW].1 == "Off");
        b.change(BUMP_ROW, 1, &[]);
        assert!(DisplaySettings::parse(&b.text()).coop_bump, "the choice is saved");
        // The Split screen sound row: Every player by default, Player 1 kept in the settings file.
        let mut h = DisplaySettings::default();
        assert!(h.coop_sound_all && h.rows()[SPLIT_SOUND_ROW] == ("Split screen sound".to_string(), "Every player".to_string()));
        h.change(SPLIT_SOUND_ROW, -1, &[]);
        assert_eq!(h.rows()[SPLIT_SOUND_ROW].1, "Player 1");
        assert!(!DisplaySettings::parse(&h.text()).coop_sound_all, "the choice is saved");
        assert!(DisplaySettings::parse("coop sound = every player\n").coop_sound_all && DisplaySettings::parse("").coop_sound_all);
        // The Players 2 to 4 volume slider: 100% by default, 5% steps, Off at 0, kept in the
        // settings file.
        let mut o = DisplaySettings::default();
        assert!(is_slider(OTHERS_VOLUME_ROW) && o.rows()[OTHERS_VOLUME_ROW] == ("Players 2 to 4 volume".to_string(), "100%".to_string()));
        assert_eq!(o.slider_fill(OTHERS_VOLUME_ROW), 100.0);
        o.change(OTHERS_VOLUME_ROW, -1, &[]);
        o.change(OTHERS_VOLUME_ROW, 1, &[]);
        o.change(OTHERS_VOLUME_ROW, 1, &[]);
        assert_eq!(o.rows()[OTHERS_VOLUME_ROW].1, "100%");
        o.set_slider(OTHERS_VOLUME_ROW, -0.1);
        assert_eq!((o.coop_others_volume, o.slider_fill(OTHERS_VOLUME_ROW)), (40, 40.0));
        assert_eq!(DisplaySettings::parse(&o.text()).coop_others_volume, 40, "the level is saved");
        o.set_slider(OTHERS_VOLUME_ROW, -0.9);
        assert_eq!(o.rows()[OTHERS_VOLUME_ROW].1, "Off");
        assert_eq!(DisplaySettings::parse("coop others volume = 250\n").coop_others_volume, 100);
        // Controller when joining: As player 1 by default, then Controllers 1 to 4, wrapping;
        // kept in the settings file; out of range is cut to 4.
        let mut j = DisplaySettings::default();
        assert_eq!(j.rows()[JOIN_PAD_ROW], ("Controller when joining".to_string(), "As player 1".to_string()));
        j.change(JOIN_PAD_ROW, 1, &[]);
        j.change(JOIN_PAD_ROW, 1, &[]);
        assert_eq!(j.rows()[JOIN_PAD_ROW].1, "Controller 2");
        assert_eq!(DisplaySettings::parse(&j.text()).coop_join_pad, 2, "the choice is saved");
        j.change(JOIN_PAD_ROW, -1, &[]);
        j.change(JOIN_PAD_ROW, -1, &[]);
        j.change(JOIN_PAD_ROW, -1, &[]);
        assert_eq!(j.coop_join_pad, PAD_CHOICES, "it wraps");
        assert_eq!(DisplaySettings::parse("coop join pad = 9\n").coop_join_pad, PAD_CHOICES);
        // Every Multiplayer row is in one tab; two players show two controller rows.
        let mut all: Vec<usize> = MULTI_TABS.iter().flat_map(|t| t.1.iter().copied()).collect();
        all.sort();
        let mut want = page_rows(2);
        want.sort();
        assert_eq!(all, want);
        assert_eq!(visible_rows(2, 0, 2, 0, 0), [TAB_FOCUS, 37, 38, 26, SPLIT_SOUND_ROW, OTHERS_VOLUME_ROW, CUTSCENE_ROW, 39, 40, ROWS]);
        assert_eq!(visible_rows(2, 0, 4, 0, 0).len(), 12);
        // The game finder: one row while none is found, a row a game after.
        assert_eq!(visible_rows(2, 1, 2, 0, 0).iter().filter(|r| GAME_ROWS.contains(r)).count(), 1);
        assert_eq!(visible_rows(2, 1, 2, 3, 0).iter().filter(|r| GAME_ROWS.contains(r)).count(), 3);
        // The Display page's tabs hold every row no other page has, once each.
        let mut display = page_rows(0);
        display.sort();
        assert_eq!(display, (0..ROWS).filter(|k| !GAMEPLAY_ROWS.contains(k) && !MULTI_ROWS.contains(k) && !SOUND_ROWS.contains(k) && !RETIRED_ROWS.contains(k) && !page_rows(MODS_PAGE).contains(k)).collect::<Vec<_>>());
        assert_eq!(visible_rows(0, 1, 2, 0, 0), [TAB_FOCUS, 5, 6, 7, 10, 9, CHAR_LIGHT_ROW, 24, ROWS]);
        assert!(tabs(1).is_empty() && visible_rows(1, 0, 2, 0, 0)[0] == 17);
        // Every heading comes before a row of a tabbed page.
        assert!(HEADINGS.iter().all(|h| page_rows(0).contains(&h.0) || page_rows(2).contains(&h.0) || page_rows(MODS_PAGE).contains(&h.0)));
        // The Mods page: the built-in rows, then a row per mod found (one while none is).
        assert_eq!(visible_rows(MODS_PAGE, 0, 2, 0, 0), [TAB_FOCUS, 68, 69, 70, 71, TIMER_ROW, 87, 88, SAVES_ROW, SIGNS_ROW, RIDING_ROW, RACES_ROW, BARS_ROW, AS_ROW, AS_R_ROW, AS_SIZE_ROW, LOCKON_ROW, ROWS]);
        assert_eq!(visible_rows(MODS_PAGE, 1, 2, 0, 0), [TAB_FOCUS, 72, RELOAD_ROW, FOLDER_ROW, ROWS]);
        assert_eq!(visible_rows(MODS_PAGE, 1, 2, 0, 3).iter().filter(|r| MOD_ROWS.contains(r)).count(), 3);
        assert_eq!(HELP.len(), ROWS + 1);
        // The Screen tab: Monitor after Window, the Field of view first under Picture; the
        // Graphics API row on Windows only.
        let screen: Vec<usize> = [TAB_FOCUS, 0, MONITOR_ROW, 1, 2, FOV_ROW, 3, 4, 16, GRAPHICS_API_ROW, ROWS].into_iter().filter(|&r| r != GRAPHICS_API_ROW || cfg!(windows)).collect();
        assert_eq!(visible_rows(0, 0, 2, 0, 0), screen);
        // 4:3 in a 16:9 window: pillarbox 1440 wide.
        assert_eq!(viewport(1920.0, 1080.0, Some(4.0 / 3.0)), (240.0, 0.0, 1440.0, 1080.0));
        // 21:9 in a 16:9 window: letterbox 823 high.
        assert_eq!(viewport(1920.0, 1080.0, Some(21.0 / 9.0)), (0.0, 128.0, 1920.0, 823.0));
    }

    #[test]
    fn the_field_of_view_and_the_monitor() {
        // The Field of view: the original's 50 by default (its focal length exactly), 5 degrees a
        // step from 40 to 90 with no wrap, the slider in single degrees, kept in the file.
        let mut s = DisplaySettings::default();
        assert_eq!((s.fov, s.rows()[FOV_ROW].1.as_str()), (ORIGINAL_FOV, "50"));
        assert_eq!(focal_for(ORIGINAL_FOV), neopets_sim::camera::FOCAL);
        assert!((focal_for(90) - 240.0).abs() < 0.01 && focal_for(40) > focal_for(60));
        s.change(FOV_ROW, 1, &[]);
        assert_eq!(s.fov, 55);
        for _ in 0..20 {
            s.change(FOV_ROW, 1, &[]);
        }
        assert_eq!(s.fov, 90);
        for _ in 0..20 {
            s.change(FOV_ROW, -1, &[]);
        }
        assert_eq!(s.fov, 40);
        assert!(is_slider(FOV_ROW) && is_slider(SOUND_ROWS[0]) && !is_slider(MONITOR_ROW));
        s.set_slider(FOV_ROW, 0.0);
        assert_eq!((s.fov, s.slider_fill(FOV_ROW)), (65, 50.0));
        s.set_slider(FOV_ROW, 0.9);
        assert_eq!(s.fov, 90);
        s.set_slider(FOV_ROW, -0.9);
        assert_eq!(s.fov, 40);
        s.set_slider(FOV_ROW, -0.5 + 13.0 / 50.0);
        assert_eq!(s.fov, 53);
        assert_eq!(DisplaySettings::parse(&s.text()).fov, 53, "the choice is saved");
        assert_eq!(DisplaySettings::parse("field of view = 200").fov, 90);
        // The Monitor row: Current, then the monitors left to right, wrapping; a saved monitor not
        // connected counts as Current; the name is kept in the file as it is.
        let screen = |id: &str, x: i32, main: bool| Screen { entity: Entity::PLACEHOLDER, id: id.into(), size: (1920, 1080), at: (x, 0), main };
        let list = [screen("A", -1920, false), screen("B", 0, true)];
        assert_eq!((s.monitor.as_deref(), monitor_label(None, &list).as_str()), (None, "Current"));
        let one = monitor_step(None, &list, 1);
        assert_eq!(one.as_deref(), Some("A"));
        assert_eq!(monitor_step(one.as_deref(), &list, 1).as_deref(), Some("B"));
        assert_eq!(monitor_step(Some("B"), &list, 1), None);
        assert_eq!(monitor_step(None, &list, -1).as_deref(), Some("B"));
        assert_eq!(monitor_step(Some("gone"), &list, 1).as_deref(), Some("A"));
        assert_eq!(monitor_label(Some("B"), &list), "2: 1920 x 1080 (main)");
        assert_eq!(monitor_label(Some("gone"), &list), "Current");
        assert_eq!(chosen_screen(Some("#1"), &list).map(|c| c.id.as_str()), Some("A"));
        let name = format!("{0}{0}.{0}DISPLAY2", char::from(92u8));
        s.monitor = Some(name.clone());
        assert_eq!(DisplaySettings::parse(&s.text()).monitor, Some(name));
        assert_eq!(DisplaySettings::parse("monitor = current").monitor, None);
    }

    #[test]
    fn teleport_distance_and_item_screens() {
        // Stay together is shown as recommended; the distance starts at 60 and steps through
        // the list without wrapping; Menus pause by default.
        let mut s = DisplaySettings::default();
        assert_eq!((s.coop_range, s.coop_keep_playing), (60, false));
        assert_eq!(s.rows()[TOGETHER_ROW].1, "On (recommended)");
        assert_eq!((s.rows()[RANGE_ROW].1.as_str(), s.rows()[KEEP_PLAYING_ROW].1.as_str()), ("60 (default)", "Pause the game"));
        s.change(RANGE_ROW, 1, &[]);
        assert_eq!(s.coop_range, 90);
        for _ in 0..9 {
            s.change(RANGE_ROW, 1, &[]);
        }
        assert_eq!(s.coop_range, 180);
        for _ in 0..9 {
            s.change(RANGE_ROW, -1, &[]);
        }
        assert_eq!(s.coop_range, 20);
        s.change(KEEP_PLAYING_ROW, 1, &[]);
        assert_eq!(s.rows()[KEEP_PLAYING_ROW].1, "Keep playing");
        // Saved and read back; a distance not on the list keeps the default.
        let t = DisplaySettings::parse(&s.text());
        assert_eq!((t.coop_range, t.coop_keep_playing), (20, true));
        assert_eq!(DisplaySettings::parse("coop together distance = 77\n").coop_range, 60);
    }

    #[test]
    fn graphics_presets() {
        let sizes = [(1920, 1080)];
        let mut s = DisplaySettings::default();
        // The new-player options are the Medium preset.
        assert_eq!((s.preset(), s.rows()[5].1.as_str()), (Some(1), "Medium"));
        s.change(5, 1, &sizes);
        assert_eq!((s.preset(), s.aa, s.bloom, s.ao, s.world_shadows, s.shadow_quality), (Some(2), 2, 0, true, true, 3));
        s.change(5, 1, &sizes);
        assert_eq!((s.preset(), s.aa, s.bloom, s.ao, s.world_shadows, s.shadow_quality), (Some(0), 3, 0, false, false, 1));
        // Changing an option below shows Custom; Right from Custom goes to Low.
        s.change(10, 1, &sizes);
        assert_eq!(s.rows()[5].1, "Custom");
        s.change(5, 1, &sizes);
        assert_eq!(s.preset(), Some(0));
    }

    #[test]
    fn settings_round_trip_and_rows() {
        let mut s = DisplaySettings::default();
        let sizes = [(1920, 1080), (1280, 720), (1000, 600)];
        s.change(0, 1, &sizes);
        s.change(0, 1, &sizes);
        assert_eq!(s.mode, 2);
        s.change(1, 1, &sizes);
        assert_eq!(s.size, (1280, 720), "Right steps to the next smaller size");
        s.change(2, -1, &sizes);
        assert_eq!(ASPECTS[s.aspect].0, "21:9", "Left wraps");
        s.change(3, 1, &sizes);
        s.change(3, 1, &sizes);
        assert_eq!(SCALES[s.scale], 150);
        s.change(4, 1, &sizes);
        assert!(!s.smooth);
        assert!(s.buttons == 3 && s.rows()[18].1 == "Auto", "Auto by default (report 335)");
        s.change(18, 1, &sizes);
        assert!(s.buttons == 0 && s.rows()[18].1 == "PlayStation", "Right wraps from Auto");
        s.change(17, 1, &sizes);
        assert!(!s.movies && s.rows()[17].1 == "Off", "Movie cutscenes off");
        s.change(19, 1, &sizes);
        assert!(!s.dpad_hud && s.rows()[19].1 == "Off", "D-pad HUD off");
        assert!(!DisplaySettings::parse(&s.text()).dpad_hud, "the choice is saved");
        // The frame rate limit steps 120, 144, Uncapped, 30 and back (the saved index of 144 is 4);
        // the distance steps down from 150 to 100.
        assert_eq!(s.rows()[16].1, "120");
        s.change(16, 1, &sizes);
        assert_eq!((s.fps, s.rows()[16].1.as_str()), (4, "144"));
        assert_eq!(DisplaySettings::parse(&s.text()).fps, 4, "144 is saved");
        s.change(16, 1, &sizes);
        assert_eq!(s.rows()[16].1, "Uncapped");
        s.change(16, 1, &sizes);
        assert_eq!(s.rows()[16].1, "30");
        s.change(16, -1, &sizes);
        assert_eq!(s.rows()[16].1, "Uncapped", "Left wraps");
        s.change(16, -1, &sizes);
        assert_eq!(s.rows()[16].1, "144");
        s.change(16, 1, &sizes);
        s.change(16, 1, &sizes);
        assert_eq!(s.rows()[15].1, "150");
        s.change(15, -1, &sizes);
        assert_eq!(s.rows()[15].1, "100");
        assert_eq!(s.rows()[14].1, "Medium");
        s.change(14, 1, &sizes);
        s.change(14, 1, &sizes);
        assert_eq!((s.shadow_quality, s.rows()[14].1.as_str()), (0, "Very Low"), "wraps to Very Low");
        assert_eq!(DisplaySettings::parse(&s.text()), s);
        // Local co-op: 2 to 4 players (wrapping), each controller Auto or 1 to 4, saved.
        s.change(PLAYERS_ROW, 1, &sizes);
        s.change(PLAYERS_ROW, 1, &sizes);
        assert_eq!(s.rows()[PLAYERS_ROW].1, "4");
        s.change(PLAYERS_ROW, 1, &sizes);
        assert_eq!(s.coop_players, 2, "wraps");
        s.change(PAD_ROWS[1], -1, &sizes);
        assert_eq!(s.rows()[PAD_ROWS[1]].1, "Controller 4", "Left from Auto wraps");
        s.change(PAD_ROWS[3], 1, &sizes);
        assert_eq!(DisplaySettings::parse(&s.text()), s);
        assert_eq!(DisplaySettings::parse("coop pads = 9,x,2").coop_pads, [4, 0, 2, 0]);
        // Player 1's keyboard-alone choice is kept; another player's becomes the last controller.
        assert_eq!(DisplaySettings::parse("coop pads = 5,5").coop_pads, [PAD_KEYBOARD, 4, 0, 0]);
        assert_eq!((pad_name(PAD_KEYBOARD), pad_name(0), pad_name(2)), ("Keyboard".to_string(), "Auto".to_string(), "Controller 2".to_string()));
        // A pressed controller goes to the waiting player; one who had it takes the old choice.
        assert_eq!(give_pad([0, 0, 0, 0], 1, 2), [0, 2, 0, 0]);
        assert_eq!(give_pad([0, 3, 2, 0], 1, 2), [0, 2, 3, 0]);
        assert_eq!(give_pad([1, 0, 0, 0], 2, 1), [0, 0, 1, 0]);
        // A settings file from before Very Low keeps its level.
        assert_eq!(SHADOW_QUALITY[DisplaySettings::parse("shadow quality = 1").shadow_quality], "Medium");
        assert_eq!(SHADOW_QUALITY[DisplaySettings::parse("shadow quality = 0").shadow_quality], "Low");
        assert_eq!(s.rows()[3].1, "150%");
        assert_eq!(DisplaySettings::parse("scale = 33\nmode = 9\n").mode, 2, "bad values clamp or keep");
        // A size off the list steps to its neighbours.
        let mut t = DisplaySettings { size: (2000, 1200), ..Default::default() };
        t.change(1, 1, &sizes);
        assert_eq!(t.size, (1920, 1080));
        let mut t = DisplaySettings { size: (1100, 650), ..Default::default() };
        t.change(1, -1, &sizes);
        assert_eq!(t.size, (1280, 720));
    }

    #[test]
    fn sound_levels() {
        let sizes = [(1000, 600)];
        let mut s = DisplaySettings::default();
        assert_eq!(page_rows(SOUND_PAGE), SOUND_ROWS.to_vec());
        assert_eq!((s.rows()[SOUND_ROWS[2]].0.as_str(), s.rows()[SOUND_ROWS[2]].1.as_str()), ("Ambience", "75%"));
        // Ambience down to Off in 5% steps, and no further; Master up stops at 100.
        for _ in 0..20 {
            s.change(SOUND_ROWS[2], -1, &sizes);
        }
        assert_eq!((s.sound.ambience, s.rows()[SOUND_ROWS[2]].1.as_str()), (0, "Off"));
        s.change(SOUND_ROWS[0], 1, &sizes);
        assert_eq!(s.sound.master, 100);
        s.change(SOUND_ROWS[0], -1, &sizes);
        assert_eq!(s.sound.master, 95);
        // Gains: level x master; the mixer groups in the sound manager's order.
        assert!((s.sound.music() - 0.75 * 0.95).abs() < 1e-6);
        assert_eq!(s.sound.mix()[neopets_sim::sound::AMBIENCE], 0.0);
        // Saved and read back; an old file without the keys keeps the defaults; bad values clamp.
        assert_eq!(DisplaySettings::parse(&s.text()), s);
        assert_eq!(DisplaySettings::parse("mode = 0\n").sound, SoundLevels::default());
        assert_eq!(DisplaySettings::parse("music volume = 250\n").sound.music, 100);
        // A slider bar: the ends are Off and 100%, the middle 50%, in 5% steps, past the ends clamped.
        assert_eq!([SoundLevels::at(-0.5), SoundLevels::at(0.0), SoundLevels::at(0.5)], [0, 50, 100]);
        assert_eq!([SoundLevels::at(0.26), SoundLevels::at(-0.9), SoundLevels::at(3.0)], [75, 0, 100]);
    }
}
