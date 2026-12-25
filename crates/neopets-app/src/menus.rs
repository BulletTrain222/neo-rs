//! The front-end screens (SPEC-0035 Behavior 1b, 2, 4, 9, 9b, 9d, 12 and 13): the screen
//! stack with its parent-index and back rules, the generic menu step (Cross to the focused
//! item's target, Triangle back, Down and Up on list pages with wrap, off for a screen's first
//! two passes), the focus rules, the states of the card check (0), logo countdown (29),
//! attract (1), title (12), play (11), pause page (7), Resume (5) and Quit (6) focus states, the
//! game-over page (26), the load (21) and save (22) screens with their slot picker (section 7;
//! the card jobs mapped onto the clean side's own file, SPEC-0025), and the page draw list
//! (condition modes and predicates, the focused flag of kind-4 items, row spacing, alignment and
//! scale) with the picker's rows by the journal row drawer (section 14.3).
//!
//! Not covered: the memory card (the card state passes at once), the quit box (Quit goes back to the card state without asking, and
//! the world is not torn down), options, credits, the item screens, journal and maps (their
//! pages open and Triangle leaves them), key masks
//! and animation slots, spatial pages, and the predicates other than those listed in
//! `predicate`. The card boxes cover the clean side's jobs only: no card, format or card-gone
//! records.

use neopets_data::frontend::Frontend;
use neopets_sim::save::{self, SaveFile};
use neopets_sim::mappage::{self, Icon, Journal, Pulses, PulseWords, Quest, Target, Treasure};
use neopets_sim::textbox::{self, TextBox};

pub const CARD: usize = 0;
pub const ATTRACT: usize = 1;
pub const PAUSE: usize = 2;
pub const PLAY: usize = 9;
pub const TITLE: usize = 10;
/// The save slots shown without the Mods page's Extra save slots (the original's four).
pub const SLOTS_SHOWN: usize = 4;
pub const GAME_OVER: usize = 23;
pub const LOGO: usize = 30;
/// The load prompt (record 17, state 21) and the save prompt (record 18, state 22).
pub const LOAD: usize = 17;
/// The credits roll (record 14, state 18) and the Options page (record 11).
pub const CREDITS: usize = 14;
pub const OPTIONS: usize = 11;
/// The Display page: no disc record; this build's display settings, opened from a "Display"
/// row added under the Options page's items.
pub const DISPLAY: usize = 1000;
pub const SAVE: usize = 18;
/// The item screen's tabs for Tor: records 6, 7 and 8 (states 8, 9 and 10; codes 0x78, 0x8C,
/// 0xA0), whose page pictures show Tor; Roberta's are records 3 to 5 (codes 0x3C, 0x50, 0x64).
/// The spec gives the six codes by tab and hero without the order (R-0031).
pub const ITEMS: usize = 6;
/// The quest journal (record 22, state 25; code 0x1B8) and the map pages (record 31 + area,
/// state 30; code 0x26C + 20 x area).
pub const JOURNAL: usize = 22;
/// The done-flag word marking a user's quest row in the journal's quest list (no flag id of the game's is below -1).
const USER_ROW: i32 = -2;

/// A user's quest as the journal and the map show it (docs/EDITOR-ROADMAP.md parts 19 and 49; `Play::journal_quests`):
/// its name, its words under it, whether done or a side quest, and its step's marker (map area, x, z).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserQuestRow {
    pub name: String,
    pub objective: String,
    pub done: bool,
    pub side: bool,
    pub marker: Option<(i32, f32, f32)>,
}
/// The book reader (record 20, state 24; code 0x190).
pub const BOOK: usize = 20;
/// The box host (record 19, state 23; code 0x17C): play while the dialogue box is busy.
pub const BOX_HOST: usize = 19;
pub const MAPS: usize = 31;

/// Menu bits of the rising-edge word (SPEC-0035 section 4).
pub const UP: u16 = 0x1000;
pub const DOWN: u16 = 0x4000;
pub const CROSS: u16 = 0x0040;
pub const TRIANGLE: u16 = 0x0010;
pub const CIRCLE: u16 = 0x0020;
pub const RIGHT: u16 = 0x2000;
pub const LEFT: u16 = 0x8000;
pub const SQUARE: u16 = 0x0080;
pub const SELECT: u16 = 0x0100;
pub const START: u16 = 0x0800;
pub const L1: u16 = 0x0004;
/// L2 and R2 (the page ring of SPEC-0051 section 9).
pub const L2: u16 = 0x0001;
pub const R2: u16 = 0x0002;
pub const R1: u16 = 0x0008;

/// What the game around the front end must do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    NewGame,
    Quit,
    /// Read the save file and report it with `Flow::scanned` (the load or the save scan).
    Scan,
    /// Rebuild slot k of the scanned file from the live game and set the session snapshot.
    Rebuild(usize),
    /// Write the scanned file (with its rebuilt slot) and report with `Flow::written`.
    Write,
    /// Apply slot k of the scanned file.
    Load(usize),
    /// Item screen (SPEC-0035 section 14.2): use the item, set the quick-item selection marker
    /// (-1 clears it), equip a Mote into equipment word k, or swap the Tattered Cloak.
    UseItem(u16),
    Marker(i32),
    EquipMote { word: usize, id: u16 },
    /// The Charms tab's Mote picker: the shared selection moved, or equipment word k cleared.
    MoteSelect(u8),
    ClearMote(usize),
    Cloak,
    /// The book reader's exit: the book cursor to -1, and with `true` the saved book word too.
    BookClose(bool),
}

/// The slot picker of the load and save screens (SPEC-0035 section 7): the stage, the cursor,
/// the scanned file, the selected row's pulse and its direction.
#[derive(Clone, Debug, PartialEq)]
pub struct Picker {
    pub stage: u8,
    pub cursor: usize,
    pub file: SaveFile,
    /// The scan found no readable file (the load screen shows record 14).
    failed: bool,
    /// The rows are up (from the end of a scan until the next scan).
    pub rows: bool,
    /// Passes counted by a waiting stage.
    wait: u32,
    pub pulse: f32,
    step: f32,
}

impl Default for Picker {
    fn default() -> Self {
        Self { stage: 0, cursor: 0, file: SaveFile::empty(), failed: false, rows: false, wait: 0, pulse: 0.0, step: 0.0 }
    }
}

/// A card message in the shared box (SPEC-0025 Card message records): a table-9 record, its
/// labels and colour; a question waits for Circle (1) or Triangle (0) and returns two passes
/// after the answer; a busy record has no labels and takes no input.
#[derive(Clone, Debug, PartialEq)]
pub struct CardBox {
    pub record: usize,
    pub text: TextBox,
    pub labels: [Vec<u8>; 2],
    pub colour: [u8; 3],
    pub busy: bool,
    passes: u32,
    answer: Option<i32>,
}

/// Busy box: 3 passes, then trunc(2.0 x 60) = 120 more before the card operation runs (the
/// seconds word at 0x2DD410 is read at start-up into `Flow::busy_hold`).
const BUSY_FIRST: u32 = 3;

// Load screen stages (state 21).
const L_BUSY: u8 = 0;
const L_READ: u8 = 1;
const L_PICK: u8 = 2;
const L_FAILED: u8 = 3;
const L_CANCEL: u8 = 4;
const L_AFTER: u8 = 5;
// Save screen stages (state 22).
const S_SCAN: u8 = 0;
const S_SCANNED: u8 = 1;
const S_PICK: u8 = 2;
const S_ASK: u8 = 3;
const S_BUSY: u8 = 4;
const S_WRITE: u8 = 5;
const S_DONE: u8 = 6;
const S_FAILED: u8 = 7;
const S_CANCEL: u8 = 8;

/// The row drawer's data words (SPEC-0035 section 14.3; boot 0x2DCDA8 to 0x2DCDD4): the pulse
/// bounds and step, the bar width, the objective wrap width, the title and objective colours.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RowWords {
    pub pulse_min: f32,
    pub pulse_max: f32,
    pub pulse_step: f32,
    pub bar_width: f32,
    pub wrap: i32,
    pub title_colour: [u8; 4],
    pub text_colour: [u8; 4],
}

impl RowWords {
    /// The words from the boot program (SPEC-0035 section 14.3: the wrap at 0x2DCDA8, the pulse at 0x2DCDB4 to
    /// 0x2DCDBC, the bar width at 0x2DCDC0, the colours at 0x2DCDC8 and 0x2DCDD0).
    pub fn read(boot: &[u8]) -> Result<Self, String> {
        let w = neopets_data::archive::boot_u32_table(boot, 0x002D_CDA8, 11)?;
        Ok(Self {
            wrap: w[0] as i32,
            pulse_min: f32::from_bits(w[3]),
            pulse_max: f32::from_bits(w[4]),
            pulse_step: f32::from_bits(w[5]),
            bar_width: w[6] as f32,
            title_colour: w[8].to_le_bytes(),
            text_colour: w[10].to_le_bytes(),
        })
    }
}

/// The save and load picker's bar colour (section 7.1; a constant of the row drawer, not a data
/// word).
const PICKER_BAR: [u8; 3] = [78, 119, 174];

/// One thing to draw on the canvas.
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    /// A sprite node's quad: canvas rect, the node's colour, and the texels it samples (one
    /// per pixel before the node scale; a wider quad shows more texels, section 12).
    Sprite { node: usize, x: f32, y: f32, w: f32, h: f32, colour: [u8; 4], texels: [u32; 2] },
    /// A label node's text, with its baseline at y.
    Label { node: usize, x: f32, y: f32, scale: f32 },
    /// A run of text in a font, with its baseline at y.
    Text { font: usize, text: Vec<u8>, spacing: i32, x: f32, y: f32, colour: [u8; 4] },
    /// The open book's flat page (SPEC-0035 6.1 rule 11): the 448 x 448 paper with the body, its
    /// top-left corner at (x, y) on the canvas.
    /// The map's hero marker (SPEC-0051 section 7): sprite node `node`'s whole 32 x 32 art as a
    /// quad centred on (x, y), turned by `angle` with the 0.857142 factor on its C x term, tinted.
    Marker { node: usize, x: f32, y: f32, angle: f32, colour: [u8; 4] },
    /// A picture file (docs/EDITOR-ROADMAP.md part 51: a user's world's map picture, made by the app in the user's
    /// levels folder) over the canvas rect; `stamp` is the file's time (a new picture is read again).
    Picture { path: std::path::PathBuf, stamp: u64, x: f32, y: f32, w: f32, h: f32 },
}

/// The map page's selected area for one of the user's worlds (part 51): past the game's 77 areas, so no table of the
/// game's names it.
pub const USER_AREA: i32 = 1000;

/// One of the user's worlds on the map page (docs/EDITOR-ROADMAP.md part 51, this build's own): its pack, its name,
/// the part of the world its picture shows (`neopets_sim::campaign::map_point`), the picture's file and time, and its
/// map icons (world x and z, the game's icon kind 0 to 2, the label).
#[derive(Clone, Debug, PartialEq)]
pub struct UserMap {
    pub pack: u32,
    pub name: Vec<u8>,
    pub rect: [f32; 4],
    pub picture: std::path::PathBuf,
    pub stamp: u64,
    pub icons: Vec<([f32; 2], u8, Vec<u8>)>,
}

/// What the mouse pointer is over on a menu page (this build's mouse support, not in the
/// original; menu_view.rs `menu_mouse`). A hover moves the page's cursor there; a click also
/// presses Cross, or the button of a clicked prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A generic page's item, by focus index (the Options page's added rows included).
    Focus(usize),
    /// An item-screen cell (the Items and Quest-items tabs).
    Cell(usize),
    /// A Mote of the Charms tab's panel by its selection (0 to 13, 255 "No Mote").
    Mote(u8),
    /// One of the item screen's three tabs.
    Tab(usize),
    /// A row of the load or save picker, by slot.
    Slot(usize),
    /// A row of the quest journal.
    Row(usize),
    /// A button prompt (an icon and its label): that menu button.
    Button(u16),
}

/// The map and journal's tables and words, read once: the quest rows (table 1), the treasure
/// rows (table 3), the area names (table 5), the pulse words (0x2DD310), the icon label colour
/// (0x2DD318) and the area name colour (0x2DD010).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapData {
    pub quests: Vec<Quest>,
    pub treasures: Vec<Treasure>,
    pub names: Vec<Vec<u8>>,
    pub pulse: PulseWords,
    pub label_colour: [u8; 4],
    pub name_colour: [u8; 4],
    /// The area id of each collected-table row (table 6); -1 names no area.
    pub collected_areas: Vec<i32>,
}

/// The game as the map and journal read it each pass: the hero map area (-1 none), the hero's
/// position and facing, the set story flags (sorted), the held maps and the collected entries.
#[derive(Clone, Debug, PartialEq)]
pub struct MapView {
    pub hero_area: i32,
    pub hero: [f32; 3],
    pub facing: [f32; 3],
    /// The other players (multiplayer): number (1 to 4), place and facing, drawn as markers
    /// in their tag colours with their number.
    pub others: Vec<(usize, [f32; 3], [f32; 3])>,
    pub flags: Vec<u16>,
    pub maps: Vec<u32>,
    pub collected: Vec<u32>,
}

impl Default for MapView {
    fn default() -> Self {
        Self { hero_area: -1, hero: [0.0; 3], facing: [0.0, 0.0, 1.0], others: Vec::new(), flags: Vec::new(), maps: Vec::new(), collected: Vec::new() }
    }
}

impl MapView {
    fn with_flags<R>(&self, f: impl FnOnce(&mappage::Flags) -> R) -> R {
        let flag = |id: i32| u16::try_from(id).is_ok_and(|id| self.flags.binary_search(&id).is_ok());
        let held = |i: usize| self.maps.contains(&(i as u32));
        let collected = |i: usize| self.collected.contains(&(200 + i as u32));
        f(&mappage::Flags { flag: &flag, held: &held, collected: &collected })
    }
}

/// The selected map area, the pending target, the map's icon list, cursor and pulses, and the
/// journal's rows and cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct MapState {
    pub area: i32,
    pub pending: Option<Target>,
    pub icons: Vec<Icon>,
    pub cursor: usize,
    pub pulses: Pulses,
    pub rows: Vec<Target>,
    pub journal: Journal,
    /// The journal's more-below flag of this pass's layout.
    pub more: bool,
}

impl Default for MapState {
    fn default() -> Self {
        Self { area: -1, pending: None, icons: Vec::new(), cursor: 0, pulses: Pulses::new(&PulseWords::default()), rows: Vec::new(), journal: Journal::default(), more: false }
    }
}

/// The book the reader holds (the one-slot cache of SPEC-0024 Book index) and its page timer.
#[derive(Clone, Debug, PartialEq)]
pub struct BookPage {
    pub index: usize,
    pub book: neopets_data::book::Book,
    pub timer: neopets_sim::book::PageTimer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    pub current: usize,
    /// Movies the attract queued (SPEC-0026 Attract), taken by the host's movie step.
    pub movies: Vec<u16>,
    stack: Vec<usize>,
    /// The current screen's pass count and focus index.
    pub pass: u32,
    pub focus: usize,
    attract_visits: u32,
    /// The Gameplay page's Opening movies set to Skip (`display::OPENING_ROW`; set each frame by main.rs): the
    /// attract's first visit goes on to the title without its wait and its two movies.
    pub skip_opening: bool,
    idle: u32,
    pub picker: Picker,
    pub rows: RowWords,
    /// The card message on screen, the table-9 records, the substitution slots (0: the card
    /// slot "1"; 1: the needed KB) and the busy hold in passes.
    pub card: Option<CardBox>,
    /// The map page's and the journal's tables, game state and own state (SPEC-0051; SPEC-0035
    /// section 14.3).
    pub map_data: MapData,
    pub map_view: MapView,
    /// The user's quests, listed after the game's in the journal, their markers on the map.
    pub user_quests: Vec<UserQuestRow>,
    pub map: MapState,
    /// The loaded book with its page timer, and the timer's start and minimum words
    /// (0x2DB2E0, 0x2DB2E4).
    pub book: Option<BookPage>,
    pub book_words: (f32, f32),
    /// The book page layout words (SPEC-0035 6.1 rule 5), read at start-up.
    pub page_words: Option<neopets_sim::book::PageWords>,
    /// SPEC-0035 section 6.1 rule 14: the style masks read from the boot program.
    pub style_masks: Vec<u32>,
    /// The pause page's quit box is open (SPEC-0035 Behavior 2, states 6 and 7): its record 26
    /// shows in `card`, and the input block hides the menu words from the focus states and
    /// the generic step.
    pub quit_box: bool,
    pub messages: Vec<neopets_data::design::Message>,
    pub slots: Vec<Vec<u8>>,
    pub busy_hold: u32,
    /// Front-end sounds this pass, as main-block cue ids (SPEC-0031 cue use table; SPEC-0035
    /// menu sounds: cursor move 0x9A, select 0x98, back 0x99, save complete 0xA9).
    pub sounds: Vec<i32>,
    /// The screen current before the last screen change.
    came_from: Option<usize>,
    /// The live options (SPEC-0035 Behavior 3) and the held menu word of this pass (sliders act
    /// on held Left and Right).
    pub options: neopets_sim::options::Options,
    pub held: u16,
    /// The title has been shown (the music controller's front-end pass gate).
    pub title_seen: bool,
    /// The music bank override the front end holds (SPEC-0035 Behavior 3a): the title sets 25,
    /// the credits 8 (it stays on the Options page); the pause page and play clear it.
    pub bank_override: Option<i32>,
    /// The credits (SPEC-0026 Credits): the rows (text, style, colour set), the colour table
    /// (two sets of 8 words), the roll's words, the roll and the rows shown this pass.
    pub credit_rows: Vec<(Option<Vec<u8>>, u16, u16)>,
    pub credit_colours: Vec<[u8; 4]>,
    pub credit_words: Option<neopets_sim::credits::Words>,
    pub roll: Option<neopets_sim::credits::Roll>,
    pub credits_shown: Vec<neopets_sim::credits::Shown>,
    /// The credits-pending flag (SPEC-0026 Credits): the roll was opened from play by story bit
    /// 368; Cross and Triangle are ignored and its end tears the world down to record 0.
    pub credits_pending: bool,
    /// The user's campaign (docs/EDITOR-ROADMAP.md part 51): its name, shown on the title when there is one, and
    /// whether the title's New Game starts it; the game's own credit rows while a campaign's roll (`campaign_credits`).
    pub campaign_name: Option<Vec<u8>>,
    pub campaign_on: bool,
    pub credit_game: Option<Vec<(Option<Vec<u8>>, u16, u16)>>,
    /// The map page of the user's world the hero is in, when it has a picture (part 51; `set_user_map`).
    pub user_map: Option<UserMap>,
    /// The item screen (SPEC-0035 section 14.1): the tab (kept for the session), the Items-tab
    /// cursor (kept between visits), the Charms-tab and Quest-tab cursors, the grid ids (boot
    /// 0x2DCF28) and the last item view the host gave.
    pub item_tab: usize,
    pub item_cursor: usize,
    pub charm_cursor: usize,
    pub quest_cursor: usize,
    pub grid_ids: [i32; 20],
    pub view: ItemView,
    /// The Display page (this build's display settings, not a disc page): its focused row, and
    /// the (row, step) changes for the host to apply.
    pub display_focus: usize,
    /// The window shows the Gameplay page's rows rather than the Display page's.
    /// The page the Display window shows: 0 Display, 1 Gameplay, 2 Multiplayer.
    pub display_page: u8,
    /// The Mods page: how many mods the mods folder holds (display.rs `take_requests`).
    pub display_mods: usize,
    /// How many save slots the load and save screens show (user report 213): the original's 4,
    /// or all 8 of the file with the Mods page's Extra save slots (display.rs `take_requests`).
    pub slots_shown: usize,
    /// The tab of a tabbed page (display.rs `tabs`: the Display and Multiplayer pages) and how
    /// many players play (the Multiplayer page's controller rows).
    pub display_tab: u8,
    pub display_players: usize,
    /// How many games the game finder lists (the Online tab's game rows).
    pub display_found: usize,
    pub display_requests: Vec<(usize, i32)>,
    /// The Multiplayer page waits for a button on a controller to give to this player (0 to 3;
    /// display.rs `listen_pads`); the page takes no other input meanwhile.
    pub display_listen: Option<usize>,
    /// The Multiplayer page's Difficulty chart is open (display.rs `chart_window`): Cross,
    /// Triangle, Circle, Select or Back close it, and the page takes no other input meanwhile.
    pub display_chart: bool,
    /// The Options page's "Keyboard & Gamepad" row was chosen: the host opens the bindings page
    /// (this build; controls_page.rs).
    pub controls_request: bool,
    /// The Display window's Back was clicked (this build; display.rs).
    pub display_back: bool,
    /// The mouse (this build): what the pointer moved onto or clicked, taken by the next pass,
    /// and whether it was a click.
    pub pointer: Option<Hit>,
    pub pointer_press: bool,
    /// The pointer moved the Charms tab's Mote selection this pass (sent to the game).
    pointed_mote: bool,
    /// SPEC-0035 section 11, the sprite auto-animator by node: [frame, draw counter, loops done,
    /// step] and the frame each sprite last showed; reset on every screen entry.
    sprite_anim: std::collections::HashMap<usize, [i32; 4]>,
    sprite_shown: std::collections::HashMap<usize, u8>,
    anim_record: usize,
    anim_reset: bool,
    /// A game is under the pages (this build): set when play or the pause page is entered,
    /// cleared on the cards, the attract and the title. The front end before a game draws black
    /// behind its pages though the start world is loaded under them (the user: "on the main
    /// menu it loads the first level behind it", 2026-12-07).
    pub game_on: bool,
}

/// What the predicates read: the pass count, the option words of slots 66 to 68 (Vibration,
/// Invert Left-Right, Invert Up-Down), the knob positions the last apply set, and the item
/// screen's view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pc {
    pub pass: u32,
    pub words: [u32; 3],
    pub knobs: Option<[i32; 3]>,
    pub items: ItemPc,
    /// The journal's and the map's slots: 26 the Cross hint, 69 the up arrow, 70 the down arrow
    /// (the more-below flag), 71 the row count.
    pub cross_hint: bool,
    pub up_arrow: bool,
    pub more_below: bool,
    pub rows: i32,
    /// The map page's Treasures line: the collected count and the area total (variables 16
    /// and 17; SPEC-0051 section 3).
    pub treasures: (i32, i32),
}

/// The item screen's predicate inputs: the tab, the cursor, the Items-tab grid ids (0 for a cell
/// with nothing held), the selected entry's id and usability, the game's item view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemPc {
    pub tab: usize,
    pub cursor: usize,
    pub grid: [i32; 20],
    pub selected: i32,
    pub view: ItemView,
}

/// The game's side of the item screen, filled by the host each pass: the counts of the grid ids,
/// the owned charms (category 8) and quest items (category 7) in list order (-1 past the end),
/// the quick-item selection marker, the active hero, its Mote words (-1 empty), which of its
/// weapon, body and shield entries is present, its cloak entry, and the counts of Motes 160 to
/// 173.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemView {
    pub grid_counts: [u32; 20],
    /// The party's Neopoints balance (party word +0x14), shown by the value text under element
    /// 0xBF (SPEC-0023 section 34).
    pub neopoints: i32,
    pub charms: [i32; 14],
    pub quests: [i32; 60],
    pub marker: i32,
    pub hero: usize,
    pub motes: [i32; 3],
    pub equipped: [bool; 3],
    /// The equipped items' ids for the equipment icons (element 0xBE: weapon, body, shield; -1
    /// for none).
    pub equipped_ids: [i32; 3],
    pub cloak: bool,
    /// The cloak group's two icons (SPEC-0035 G.12, Cloak group, cloak owned): the hero's cloak
    /// entry and its body entry (-1 for none).
    pub cloak_ids: [i32; 2],
    pub mote_counts: [u32; 14],
    /// The shared Mote selection (0 to 13, 255 "No Mote") and the boot direction table of the
    /// second quick panel (SPEC-0021), which the Charms tab runs.
    pub mote_selection: u8,
    pub mote_table: [u8; 120],
}

impl Default for ItemView {
    fn default() -> Self {
        Self { grid_counts: [0; 20], neopoints: 0, charms: [-1; 14], quests: [-1; 60], marker: -1, hero: 0, motes: [-1; 3], equipped: [false; 3], equipped_ids: [-1; 3], cloak: false, cloak_ids: [-1; 2], mote_counts: [0; 14], mote_selection: 255, mote_table: [255; 120] }
    }
}

/// This build's start-up options: the original's start-up block (SPEC-0035 Behavior 3) with the
/// camera's left-right and up-down inversion on, by the user's choice (2026-11-27). A loaded
/// save brings its own options, as in the original.
pub fn start_options() -> neopets_sim::options::Options {
    let mut o = neopets_sim::options::Options::default();
    o.block.invert_lr = 1;
    o.block.invert_ud = 1;
    // The inversion flags as the apply rule would set them (the gains stay 1.0 until the first
    // apply, as at the original's start-up).
    o.invert = (true, true);
    o
}

impl Flow {
    /// Front-end start-up: a direct set of record 0 (the card state).
    pub fn new(fe: &Frontend) -> Self {
        let mut f = Self { current: CARD, movies: Vec::new(), stack: vec![CARD], pass: 0, focus: 0, attract_visits: 0, skip_opening: false, idle: 0, picker: Picker::default(), rows: RowWords::default(), card: None, quit_box: false, messages: Vec::new(), slots: Vec::new(), busy_hold: 120, sounds: Vec::new(), came_from: None, options: start_options(), held: 0, title_seen: false, bank_override: None, credit_rows: Vec::new(), credit_colours: Vec::new(), credit_words: None, roll: None, credits_shown: Vec::new(), credits_pending: false, item_tab: 0, item_cursor: 0, charm_cursor: 0, quest_cursor: 0, grid_ids: [-1; 20], view: ItemView::default(), map_data: MapData::default(), map_view: MapView::default(), map: MapState::default(), book: None, book_words: (1.2, 0.12), page_words: None, style_masks: Vec::new(), display_focus: 0, display_page: 0, display_mods: 0, slots_shown: SLOTS_SHOWN, display_tab: 0, display_players: 2, display_found: 0, display_requests: Vec::new(), display_listen: None, display_chart: false, controls_request: false, display_back: false, pointer: None, pointer_press: false, pointed_mote: false, sprite_anim: std::collections::HashMap::new(), sprite_shown: std::collections::HashMap::new(), anim_record: usize::MAX, anim_reset: false, game_on: false,
            campaign_name: None,
            campaign_on: false,
            credit_game: None,
            user_map: None,
            user_quests: Vec::new(),
        };
        f.default_focus(fe, &Ctx::default());
        f
    }

    /// A direct screen set (record 0 at start-up, or play for a diagnostic start).
    pub fn set(&mut self, fe: &Frontend, r: usize) {
        self.stack = vec![r];
        self.current = r;
        self.pass = 0;
        self.default_focus(fe, &Ctx::default());
        self.note_game();
    }

    /// `game_on` from the current screen: play, the box host, the pause page and the game-over
    /// page are in a game; the cards, the attract, the logo and the title are not; any other
    /// page (Options, Load, Credits, the Display page) keeps what it was.
    fn note_game(&mut self) {
        match self.current {
            PLAY | BOX_HOST | PAUSE | GAME_OVER => self.game_on = true,
            CARD | ATTRACT | LOGO | TITLE => self.game_on = false,
            _ => {}
        }
    }

    /// The predicates' inputs of this pass.
    pub fn pc(&self) -> Pc {
        let b = self.options.block;
        let m = &self.map;
        let d = &self.map_data;
        let cross_hint = match self.current {
            JOURNAL => usize::try_from(m.journal.cursor).ok().and_then(|c| m.rows.get(c)).is_some_and(|&r| mappage::area_of(r, &d.quests, &d.treasures).is_some()),
            c if (MAPS..MAPS + mappage::AREAS).contains(&c) => m.icons.get(m.cursor).is_some(),
            _ => false,
        };
        Pc {
            pass: self.pass,
            words: [b.vibration, b.invert_lr, b.invert_ud],
            knobs: self.options.knobs,
            items: self.item_pc(),
            cross_hint,
            up_arrow: m.journal.top != 0,
            more_below: m.more,
            rows: m.rows.len() as i32,
            treasures: self.treasure_counts(),
        }
    }

    /// SPEC-0051 section 3 on the selected map page: the total is the number of collected-table
    /// rows naming the area; the collected count those of them that are set.
    fn treasure_counts(&self) -> (i32, i32) {
        if !(MAPS..MAPS + mappage::AREAS).contains(&self.current) || self.map.area == USER_AREA {
            return (0, 0);
        }
        let area = (self.current - MAPS) as i32;
        let rows = self.map_data.collected_areas.iter().enumerate().filter(|(_, a)| **a == area);
        let (mut n, mut m) = (0, 0);
        for (i, _) in rows {
            m += 1;
            n += self.map_view.collected.contains(&(i as u32)) as i32;
        }
        (n, m)
    }

    /// The first item-screen record of the active hero (SPEC-0035 section 14.4): Roberta's pages
    /// are records 3 to 5 (codes 0x3C, 0x50, 0x64), Tor's 6 to 8.
    pub fn items(&self) -> usize {
        if self.view.hero == 1 { 3 } else { ITEMS }
    }

    /// The item screen's predicate inputs for this pass.
    fn item_pc(&self) -> ItemPc {
        let v = &self.view;
        let grid = std::array::from_fn(|k| if v.grid_counts[k] > 0 { self.grid_ids[k] } else { 0 });
        let tab = self.current.saturating_sub(self.items()).min(2);
        let (cursor, selected) = match tab {
            0 => (self.item_cursor, if v.grid_counts[self.item_cursor] > 0 { self.grid_ids[self.item_cursor] } else { -1 }),
            1 => (self.charm_cursor, if v.mote_selection < 14 && v.mote_counts[v.mote_selection as usize] > 0 { 160 + v.mote_selection as i32 } else { -1 }),
            _ => (self.quest_cursor, v.quests[self.quest_cursor.min(59)]),
        };
        ItemPc { tab, cursor, grid, selected, view: *v }
    }

    /// The button that goes back from the current page (Esc and the right mouse button, this
    /// build): Select on the pause page (it closes the page, as Select does in the original),
    /// Triangle elsewhere (and in the pause page's quit box, where Triangle is Resume).
    pub fn back_button(&self) -> u16 {
        if self.current == PAUSE && !self.quit_box { SELECT } else { TRIANGLE }
    }

    /// The mouse (this build, menu_view.rs `menu_mouse`): a hover moves the page's cursor onto
    /// what the pointer is over (cue 0x9A as for a direction press); a click does that and
    /// presses Cross, or the clicked prompt's button. A tab click presses L1 or R1 towards it.
    fn point(&mut self, fe: &Frontend, hit: Hit, press: bool, (edge, second): (&mut u16, &mut u16), ctx: &Ctx) {
        let state = fe.screens.get(self.current).map_or(0xFFFF, |s| s.state);
        let mut press_cross = press;
        let moved = match hit {
            Hit::Button(b) => {
                if press {
                    *edge |= b;
                    *second |= b;
                }
                return;
            }
            Hit::Tab(t) => {
                let tab = self.current.wrapping_sub(self.items());
                if press && tab < 3 && t != tab {
                    let b = if t == (tab + 1) % 3 { R1 } else { L1 };
                    *edge |= b;
                    *second |= b;
                }
                return;
            }
            Hit::Focus(k) => {
                let list = items(fe, self.current);
                let fits = (k < list.len() && item_ok(fe, list[k], self.current, ctx, self)) || (self.current == OPTIONS && (list.len()..list.len() + 5).contains(&k));
                if !fits || self.quit_box || self.card.is_some() {
                    return;
                }
                std::mem::replace(&mut self.focus, k) != k
            }
            Hit::Cell(k) if state == 8 && k < 20 => std::mem::replace(&mut self.item_cursor, k) != k,
            Hit::Cell(k) if state == 10 && k < self.view.quests.iter().take_while(|&&c| c >= 0).count() => std::mem::replace(&mut self.quest_cursor, k) != k,
            Hit::Mote(a) if state == 9 => {
                let moved = std::mem::replace(&mut self.view.mote_selection, a) != a;
                self.pointed_mote = moved;
                if moved && press {
                    // The selection reaches the game this pass; the press waits for the next.
                    self.pointer = Some(hit);
                    self.pointer_press = true;
                    press_cross = false;
                }
                moved
            }
            Hit::Row(r) if state == 25 && r < self.map.rows.len() => std::mem::replace(&mut self.map.journal.cursor, r as i32) != r as i32,
            Hit::Slot(k) if self.picker.rows && self.picker.stage == L_PICK && self.card.is_none() && k < self.slot_count() => std::mem::replace(&mut self.picker.cursor, k) != k,
            _ => return,
        };
        if moved {
            self.sounds.push(0x9A);
        }
        if press_cross {
            *edge |= CROSS;
            *second |= CROSS;
        }
    }

    /// One pass of the item screen's tab states 8, 9 and 10 (SPEC-0035 sections 14.1 and 14.2).
    fn item_screen(&mut self, tab: usize, edge: u16, second: u16, command: &mut Option<Command>) -> Option<usize> {
        let buttons = edge | second;
        let v = self.view;
        if buttons & (TRIANGLE | START) != 0 {
            self.sounds.push(0x95);
            return Some(PLAY);
        }
        // The page ring (SPEC-0051 section 9): L2 the journal, R2 the map of the hero map area
        // (the journal when it is negative).
        if buttons & L2 != 0 {
            self.sounds.push(0x98);
            return Some(JOURNAL);
        }
        if buttons & R2 != 0 {
            self.sounds.push(0x99);
            return Some(self.open_map(self.map_view.hero_area).unwrap_or(JOURNAL));
        }
        if buttons & L1 != 0 {
            self.sounds.push(0x98);
            self.item_tab = (tab + 2) % 3;
            return Some(self.items() + self.item_tab);
        }
        if buttons & R1 != 0 {
            self.sounds.push(0x99);
            self.item_tab = (tab + 1) % 3;
            return Some(self.items() + self.item_tab);
        }
        let (up, down, left, right) = (edge & UP != 0, edge & DOWN != 0, edge & LEFT != 0, edge & RIGHT != 0);
        match tab {
            0 => {
                self.item_cursor = neopets_sim::inventory::grid_move(self.item_cursor, up, down, left, right);
                let k = self.item_cursor;
                let id = self.grid_ids[k];
                let held = v.grid_counts[k] > 0 && id >= 0;
                if buttons & CROSS != 0 {
                    if held {
                        *command = Some(Command::UseItem(id as u16));
                    } else {
                        self.sounds.push(0xA2);
                    }
                } else if buttons & CIRCLE != 0 && held {
                    self.sounds.push(0x9A);
                    *command = Some(Command::Marker(if v.marker == id { -1 } else { id }));
                } else if buttons & SQUARE != 0 && v.cloak {
                    *command = Some(Command::Cloak);
                }
            }
            1 => {
                // SPEC-0035 section 14.1: the Charms tab runs the Mote picker of the in-play second
                // quick panel (SPEC-0021): the one shared selection over Motes 160 to 173 and "No
                // Mote", moved by the boot direction table (diagonals included, unowned Motes
                // allowed, cue 0x9A on every direction edge); Cross equips word 0, Square word 1
                // (with a shield) and Circle word 2 (with a weapon), and a button on "No Mote", an
                // unowned Mote or the Mote already there clears that word.
                let i = neopets_sim::quick::MoteInput { left, right, up, down, cross: buttons & CROSS != 0, square: buttons & SQUARE != 0, circle: buttons & CIRCLE != 0, triangle: false };
                let mut panel = neopets_sim::quick::MotePanel { open: true, selection: v.mote_selection };
                let owns = |id: u16| (160..=173).contains(&id) && v.mote_counts[(id - 160) as usize] > 0;
                let words = v.motes.map(|m| u16::try_from(m).ok());
                let r = panel.tick(&i, &v.mote_table, v.equipped[2], v.equipped[0], &owns, words);
                if r.moved {
                    self.sounds.push(0x9A);
                    self.view.mote_selection = panel.selection;
                    *command = Some(Command::MoteSelect(panel.selection));
                }
                // A Mote the mouse moved onto (this build): the selection goes to the game.
                if std::mem::take(&mut self.pointed_mote) && command.is_none() && r.word.is_none() {
                    *command = Some(Command::MoteSelect(panel.selection));
                }
                match r.word {
                    Some((word, Some(id))) => *command = Some(Command::EquipMote { word, id }),
                    Some((word, None)) => *command = Some(Command::ClearMote(word)),
                    None => {}
                }
            }
            _ => {
                let n = v.quests.iter().take_while(|&&c| c >= 0).count();
                if n >= 2 && (up || down || left || right) {
                    self.quest_cursor = quest_move(self.quest_cursor, n, (up, down, left, right));
                    self.sounds.push(0x9A);
                }
                if buttons & (CROSS | CIRCLE) != 0 {
                    self.sounds.push(0xA2);
                }
            }
        }
        None
    }

    /// Whether play was entered from the pause page on this pass (the unpause cue).
    pub fn stack_was_pause(&self) -> bool {
        self.came_from == Some(PAUSE)
    }

    /// The save screen's opening from a save point (SPEC-0035 section 7.3): a direct set of
    /// record 18 with the stage and the slot cursor at 0.
    pub fn open_save(&mut self, fe: &Frontend) {
        self.set(fe, SAVE);
        self.picker.stage = 0;
        self.picker.cursor = 0;
    }

    /// The scan's result: the file read (`None`: missing, unreadable or not the eight- or four-slot size). The
    /// save scan does not check its read, so it goes on with four empty slots.
    pub fn scanned(&mut self, file: Option<SaveFile>) {
        self.picker.failed = file.is_none();
        self.picker.file = file.unwrap_or_default();
        if self.current == LOAD {
            self.picker.cursor = save::load_start(&self.shown_filled());
        }
    }

    /// The slots the load and save screens show: the original's four, or with the Mods page's
    /// Extra save slots as many as `save::shown_slots` gives for the file (at least 8, growing by
    /// 4 as they fill; user reports 213 and 336).
    pub fn slot_count(&self) -> usize {
        if self.slots_shown > SLOTS_SHOWN {
            save::shown_slots(&self.picker.file.filled())
        } else {
            self.slots_shown
        }
    }

    /// The filled slots among those shown (a save in a slot past them is kept in the file but
    /// not offered).
    fn shown_filled(&self) -> Vec<bool> {
        let count = self.slot_count();
        let mut f = self.picker.file.filled();
        for (k, v) in f.iter_mut().enumerate() {
            *v &= k < count;
        }
        f
    }

    /// The write job's result: written (the box clears and two passes later play resumes), or
    /// not (record 6, Save failed: Retry or Cancel save).
    pub fn written(&mut self, ok: bool) {
        if self.current != SAVE || self.picker.stage != S_WRITE {
            return;
        }
        if ok {
            self.sounds.push(0xA9);
            self.card = None;
            self.picker.stage = S_DONE;
            self.picker.wait = 0;
        } else {
            self.show(6, false);
            self.picker.stage = S_FAILED;
        }
    }

    /// The map page of an area (record 31 + area), setting the selected map area; none when the
    /// area is negative (or past the last page).
    fn open_map(&mut self, area: i32) -> Option<usize> {
        if area == USER_AREA {
            return self.open_user_map();
        }
        let k = usize::try_from(area).ok().filter(|&k| k < mappage::AREAS)?;
        self.map.area = area;
        Some(MAPS + k)
    }

    /// The user's quests put after the game's quest rows (parts 19 and 49), replacing those put before: a main
    /// quest's row gold and a side quest's or a done one's grey (the row kinds of SPEC-0035 section 14.3), its marker
    /// (stage 1 the primary icon, 2 the secondary; SPEC-0051 section 2) in its area while it is under way. Their
    /// start flag is -1, so the game's own lists never take them. Returns the first one's row index.
    fn put_user_rows(&mut self) -> usize {
        self.map_data.quests.retain(|q| q.done != USER_ROW);
        let first = self.map_data.quests.len();
        let latin = journal_bytes;
        for q in &self.user_quests {
            let (scene, x, z) = q.marker.filter(|_| !q.done).unwrap_or((i32::MIN, 0.0, 0.0));
            let stage = if q.done { 0 } else if q.side { 2 } else { 1 };
            self.map_data.quests.push(Quest { kind: u32::from(q.side || q.done), start: -1, done: USER_ROW, title: latin(&q.name), objective: latin(&q.objective), stage, x, z, scene });
        }
        first
    }

    /// Each journal row's objective line count (treasure rows have none), wrapped at the row
    /// drawer's width in the objective node's font.
    fn journal_lines(&self, fe: &Frontend) -> (Vec<usize>, i32) {
        let Some((font, line)) = objective_font(fe) else { return (vec![0; self.map.rows.len()], 14) };
        let d = &self.map_data;
        let lines = self
            .map
            .rows
            .iter()
            .map(|r| match r {
                Target::Quest(i) => d.quests.get(*i).map_or(0, |q| fe.wrap(font, &q.objective, self.rows.wrap, 0).len()),
                Target::Treasure(_) => 0,
            })
            .collect();
        (lines, line)
    }

    /// Diagnostic: open the map of the hero map area (View Map) or the journal (View Quests).
    pub fn trace_open(&mut self, fe: &Frontend, page: &str) {
        let ctx = Ctx::default();
        if page == "pause" {
            self.enter(fe, PAUSE, &ctx);
        } else if page == "options" {
            self.enter(fe, OPTIONS, &ctx);
        } else if page == "save" {
            self.open_save(fe);
        } else if page == "keys" || page == "pad" {
            self.enter(fe, OPTIONS, &ctx);
            self.focus = items(fe, OPTIONS).len() + 3;
            self.controls_request = true;
        } else if page.starts_with("display") || page == "gameplay" || page == "sound" || page.starts_with("multiplayer") || page.starts_with("mods") {
            self.enter(fe, OPTIONS, &ctx);
            self.open_display(match page {
                "gameplay" => 1,
                "sound" => crate::display::SOUND_PAGE,
                p if p.starts_with("multiplayer") => 2,
                p if p.starts_with("mods") => crate::display::MODS_PAGE,
                _ => 0,
            });
            // "multiplayer1", "display2", "mods1" and so on: that tab of the page.
            if let Some(t) = page.strip_prefix("multiplayer").or_else(|| page.strip_prefix("display")).or_else(|| page.strip_prefix("mods")).and_then(|t| t.parse::<u8>().ok()) {
                let n = crate::display::tabs(self.display_page).len().max(1) as u8;
                self.display_tab = t.min(n - 1);
                let rows = crate::display::visible_rows(self.display_page, self.display_tab, self.display_players, self.display_found, self.display_mods);
                self.display_focus = rows.get(1).copied().unwrap_or(crate::display::TAB_FOCUS);
            }
            // NEOPETS_TRACE_LISTEN=k (diagnostic): the page waits for a controller for player k+1.
            if let Some(k) = crate::envs::var("NEOPETS_TRACE_LISTEN").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|&k| k < 4) {
                self.display_focus = crate::display::PAD_ROWS[k];
                self.display_listen = Some(k);
            }
        } else if let Some(tab) = page.strip_prefix("items") {
            // "items", "items1" or "items2": the item page's tab.
            self.item_tab = tab.parse::<usize>().unwrap_or(0).min(2);
            self.enter(fe, self.items() + self.item_tab, &ctx);
        } else if page == "journal" {
            self.map.area = self.map_view.hero_area;
            self.enter(fe, JOURNAL, &ctx);
        } else if let Some(r) = self.open_map(self.map_view.hero_area) {
            self.enter(fe, r, &ctx);
        }
    }

    /// NEOPETS_SHOT_DISPLAY (diagnostic, display.rs `shot_display`): a settings page opened at
    /// once, with the Difficulty chart open on the Multiplayer page's Players tab when asked.
    pub fn diag_open_display(&mut self, page: u8, chart: bool) {
        self.open_display(page);
        if chart && page == crate::display::MULTI_PAGE {
            self.display_tab = crate::display::PLAYERS_TAB;
            self.display_focus = crate::display::DIFFICULTY_ROW;
            self.display_chart = true;
        }
    }

    /// Open the Display, Gameplay or Multiplayer page from its row on the Options page.
    fn open_display(&mut self, page: u8) {
        self.came_from = Some(self.current);
        if self.stack.len() < 32 {
            self.stack.push(DISPLAY);
        }
        self.current = DISPLAY;
        self.pass = 0;
        self.display_page = page;
        // A tabbed page opens on its first tab's first row.
        self.display_tab = 0;
        self.display_listen = None;
        let rows = crate::display::visible_rows(page, self.display_tab, self.display_players, self.display_found, self.display_mods);
        self.display_focus = rows.iter().copied().find(|&r| r != crate::display::TAB_FOCUS).unwrap_or(rows[0]);
    }

    /// One pass of the Display page: Up and Down move between the rows, Left and Right (or
    /// Cross, as Right) change the focused row, Triangle returns to the Options page's Display
    /// row. Changes are silent, as the option rows' are (SPEC-0035 Behavior 3).
    fn display_tick(&mut self, fe: &Frontend, edge: u16, ctx: &Ctx) {
        // The page's settings rows, then Back.
        let page = crate::display::visible_rows(self.display_page, self.display_tab, self.display_players, self.display_found, self.display_mods);
        let at = page.iter().position(|&r| r == self.display_focus).unwrap_or(0);
        // Waiting for a controller's button (display.rs `listen_pads` ends it): no other input.
        if self.display_listen.is_some() {
            self.pass = (self.pass + 1).min(9999);
            return;
        }
        // The Difficulty chart (display.rs): its close buttons only.
        if self.display_chart {
            if std::mem::take(&mut self.display_back) || edge & (CROSS | TRIANGLE | CIRCLE | SELECT) != 0 {
                self.display_chart = false;
                self.sounds.push(0x99);
            }
            self.pass = (self.pass + 1).min(9999);
            return;
        }
        if self.pass >= 2 {
            // A tabbed page's tabs: L1 and R1 anywhere, Left and Right on the tab bar.
            let on_tabs = self.display_focus == crate::display::TAB_FOCUS;
            let n = crate::display::tabs(self.display_page).len() as i32;
            let tab_step = if n == 0 {
                0
            } else if edge & L1 != 0 || (on_tabs && edge & LEFT != 0) {
                -1
            } else if edge & R1 != 0 || (on_tabs && edge & RIGHT != 0) {
                1
            } else {
                0
            };
            if tab_step != 0 {
                self.display_tab = (self.display_tab as i32 + tab_step).rem_euclid(n) as u8;
                if !on_tabs {
                    let rows = crate::display::visible_rows(self.display_page, self.display_tab, self.display_players, self.display_found, self.display_mods);
                    self.display_focus = rows.get(1).copied().unwrap_or(crate::display::TAB_FOCUS);
                }
                self.sounds.push(0x9A);
                self.pass = (self.pass + 1).min(9999);
                return;
            }
            let on_back = self.display_focus == crate::display::ROWS;
            if std::mem::take(&mut self.display_back) || edge & (TRIANGLE | SELECT | CIRCLE) != 0 || (on_back && edge & CROSS != 0) {
                self.sounds.push(0x99);
                if self.stack.last() == Some(&DISPLAY) {
                    self.stack.pop();
                }
                self.current = OPTIONS;
                self.pass = 0;
                self.default_focus(fe, ctx);
                // Back on the row that opened the page: the Audio item for the Sound page.
                self.focus = match (self.display_page, audio_item(fe)) {
                    (crate::display::SOUND_PAGE, Some(k)) => k,
                    _ => items(fe, OPTIONS).len() + self.display_page as usize,
                };
                return;
            }
            if edge & DOWN != 0 {
                self.display_focus = page[(at + 1) % page.len()];
                self.sounds.push(0x9A);
            } else if edge & UP != 0 {
                self.display_focus = page[(at + page.len() - 1) % page.len()];
                self.sounds.push(0x9A);
            } else if on_back || on_tabs {
            } else if edge & CROSS != 0 && crate::display::PAD_ROWS.contains(&self.display_focus) {
                // A controller row: Cross waits for a button on the controller to give that player.
                self.display_listen = Some(self.display_focus - crate::display::PAD_ROWS[0]);
                self.sounds.push(0x9A);
            } else if edge & (L2 | R2) != 0 && crate::display::MOD_ROWS.contains(&self.display_focus) {
                // A mod row on the Mods page: L2 moves the mod earlier in the load order, R2
                // later, and the cursor goes with it.
                let rows = crate::display::MOD_ROWS;
                let k = self.display_focus - rows[0];
                let earlier = edge & L2 != 0;
                let n = self.display_mods.min(rows.len());
                if (earlier && k > 0 && k < n) || (!earlier && k + 1 < n) {
                    self.display_requests.push((self.display_focus, if earlier { crate::display::MOVE_EARLIER } else { crate::display::MOVE_LATER }));
                    self.display_focus = rows[if earlier { k - 1 } else { k + 1 }];
                    self.sounds.push(0x9A);
                }
            } else if edge & SQUARE != 0 && self.display_focus == crate::display::DIFFICULTY_ROW {
                // The Difficulty row: Square (E) opens the chart, as its ? button does.
                self.display_requests.push((crate::display::CHART_ROW, 1));
            } else if edge & LEFT != 0 {
                self.display_requests.push((self.display_focus, -1));
            } else if edge & (RIGHT | CROSS) != 0 {
                self.display_requests.push((self.display_focus, 1));
            }
        }
        self.pass = (self.pass + 1).min(9999);
    }

    /// The credits from play (SPEC-0026 Credits, SPEC-0035 section 6): the pending flag set and
    /// record 14 entered.
    pub fn open_credits_from_play(&mut self, fe: &Frontend) {
        self.credits_pending = true;
        self.set(fe, CREDITS);
    }

    /// A campaign's credits (docs/EDITOR-ROADMAP.md part 51): its lines before, after or in place of the game's rows
    /// for the next roll; the game's are given back at the roll's end.
    pub fn campaign_credits(&mut self, c: &neopets_sim::campaign::Campaign) {
        let game = self.credit_game.take().unwrap_or_else(|| self.credit_rows.clone());
        self.credit_rows = c.credits_with(&game);
        self.credit_game = Some(game);
    }

    /// The map page of the user's world the hero is in (part 51): with a picture, the hero map area names it, so View
    /// Map, D-pad Left and the journal's L2 open it as they open the game's areas.
    pub fn set_user_map(&mut self, m: Option<UserMap>) {
        if m.is_some() {
            self.map_view.hero_area = USER_AREA;
        }
        self.user_map = m;
    }

    /// A user's world's map page: the game's first map record (its picture replaced, `user_map_picture`).
    fn open_user_map(&mut self) -> Option<usize> {
        self.user_map.as_ref()?;
        self.map.area = USER_AREA;
        Some(MAPS)
    }

    /// A user's world's map page each pass (part 51), as the game's (SPEC-0051 section 4): the pulses, the cursor over
    /// its icons (Up or Right the next, Down or Left the one before), Select back to play, Cross on an icon or R2 to
    /// the journal, L2 to the item screen; Triangle goes back through the generic rule.
    fn user_map_tick(&mut self, edge: u16, second: u16) -> Option<usize> {
        let d = &self.map_data;
        if self.pass == 0 {
            self.map.icons.clear();
            self.map.pending = None;
            self.map.cursor = 0;
            self.map.pulses = Pulses::new(&d.pulse);
        }
        self.map.pulses.step(&d.pulse);
        let n = self.user_map.as_ref().map_or(0, |u| u.icons.len());
        self.map.cursor = mappage::map_cursor(self.map.cursor, n, edge & (UP | RIGHT) != 0, edge & (DOWN | LEFT) != 0);
        if edge & SELECT != 0 {
            Some(PLAY)
        } else if (edge & CROSS != 0 && n > 0) || second & R2 != 0 {
            self.sounds.push(0x98);
            Some(JOURNAL)
        } else if second & L2 != 0 {
            Some(self.items() + self.item_tab)
        } else {
            None
        }
    }

    /// Open the pause page's quit box (record 26 of the system message table).
    pub fn open_quit_box(&mut self) {
        self.quit_box = true;
        self.show(26, false);
    }

    /// Open a card message: a busy record, or a question.
    fn show(&mut self, record: usize, busy: bool) {
        let m = self.messages.get(record).cloned().unwrap_or_default();
        let mut text = TextBox::default();
        let body = textbox::substitute(&m.text, &self.slots);
        if busy {
            text.open(&body);
        } else {
            text.open_choice(&body);
        }
        // These messages are whole at once (SPEC-0022 G11).
        text.instant = true;
        let [a, b] = m.labels;
        self.card = Some(CardBox { record, text, labels: [a.unwrap_or_default(), b.unwrap_or_default()], colour: m.colour, busy, passes: 0, answer: None });
    }

    /// One pass of the card box: the reveal and paging, then the answer (returned two passes
    /// after it was given); a busy box counts its passes.
    fn card_pass(&mut self, edge: u16) -> Option<i32> {
        let c = self.card.as_mut()?;
        if c.busy {
            c.text.update(false, false);
            c.passes += 1;
            return None;
        }
        if let Some(a) = c.answer {
            c.passes += 1;
            if c.passes >= 2 {
                self.card = None;
                return Some(a);
            }
            return None;
        }
        c.text.update(false, edge & SQUARE != 0);
        if let Some(a) = c.text.choose(edge & CIRCLE != 0, edge & TRIANGLE != 0) {
            c.answer = Some(a);
            self.sounds.push(if a == 1 { 0x98 } else { 0x99 });
            c.passes = 0;
        }
        None
    }

    /// The busy box has been up for its minimum (3 + the hold passes).
    fn busy_done(&self) -> bool {
        self.card.as_ref().is_some_and(|c| c.busy && c.passes >= BUSY_FIRST + self.busy_hold)
    }

    /// The picker's pulse, once per pass: add the step, bounce at the bounds.
    fn pulse_tick(&mut self) {
        let (lo, hi) = (self.rows.pulse_min, self.rows.pulse_max);
        let p = &mut self.picker;
        if p.step == 0.0 {
            p.step = self.rows.pulse_step;
        }
        p.pulse += p.step;
        if p.pulse > hi {
            p.pulse = hi;
            p.step = -p.step;
        } else if p.pulse < lo {
            p.pulse = lo;
            p.step = -p.step;
        }
    }

    /// The picker's Down and Up (Down tested first), each with its cue; a move sets the pulse to its maximum.
    fn picker_moves(&mut self, edge: u16, load: bool) {
        let filled = self.shown_filled();
        let down = edge & DOWN != 0;
        if down || edge & UP != 0 {
            self.sounds.push(0x9A);
            let was = self.picker.cursor;
            self.picker.cursor = save::cursor_step(self.picker.cursor, down, load, &filled, self.slot_count());
            if self.picker.cursor != was {
                self.picker.pulse = self.rows.pulse_max;
            }
        }
    }

    fn back_code(fe: &Frontend, r: usize) -> i16 {
        fe.screens.get(r).map_or(-3, |s| s.back)
    }

    /// Enter a record by its parent-index rule (section 9), then make it current with its pass
    /// count at 0 and its default focus.
    fn enter(&mut self, fe: &Frontend, r: usize, ctx: &Ctx) {
        self.came_from = Some(self.current);
        if matches!(r, PLAY | PAUSE) {
            self.bank_override = None;
        }
        match Self::back_code(fe, r) {
            -1 => {
                if self.stack.last() != Some(&r) && self.stack.len() < 32 {
                    self.stack.push(r);
                }
            }
            -2 => self.stack = vec![r],
            -3 => {}
            p if p >= 0 => {
                let p = p as usize;
                match self.stack.iter().rposition(|&s| s == p) {
                    Some(i) => self.stack.truncate(i + 1),
                    None => self.stack = vec![p],
                }
                if self.stack.len() < 32 {
                    self.stack.push(r);
                }
            }
            _ => {}
        }
        self.current = r;
        self.pass = 0;
        self.anim_reset = true;
        self.default_focus(fe, ctx);
    }

    /// The back rule: pop and enter the new top (or the record's parent index when only the
    /// base entry was left).
    fn back(&mut self, fe: &Frontend, ctx: &Ctx) {
        let code = Self::back_code(fe, self.current);
        if self.stack.len() > 1 {
            self.stack.pop();
            let top = *self.stack.last().unwrap();
            self.current = top;
            self.pass = 0;
            self.anim_reset = true;
            self.default_focus(fe, ctx);
        } else if code >= 0 {
            self.enter(fe, code as usize, ctx);
        }
    }

    fn default_focus(&mut self, fe: &Frontend, ctx: &Ctx) {
        let items = items(fe, self.current);
        let page = page_of(fe, self.current);
        self.focus = page.map_or(0, |p| p.focus as usize);
        if items.get(self.focus).is_none_or(|&i| !item_ok(fe, i, self.current, ctx, self)) {
            self.focus = items.iter().position(|&i| item_ok(fe, i, self.current, ctx, self)).unwrap_or(0);
        }
    }

    /// SPEC-0035 section 11, the sprite auto-animator, once per front-end pass: on a screen
    /// entry every sprite starts again (frame 0, counter 0, loops 0, step +1); then each sprite
    /// quad the record's tree draws takes its current frame and steps its record: the draw
    /// counter rises to D, the frame moves by the step, and past the loop (S + N) it counts a
    /// loop and holds in the tail past the loop limit, restarts at S, or turns back (ping-pong).
    /// So the menu highlight bars show frame 0 for two draws, then loop frames 1 to 4, two
    /// draws each, while their item has focus.
    pub fn animate(&mut self, fe: &Frontend) {
        if self.anim_reset || self.anim_record != self.current {
            self.sprite_anim.clear();
            self.sprite_shown.clear();
            self.anim_record = self.current;
            self.anim_reset = false;
        }
        if matches!(self.current, PLAY | BOX_HOST) {
            return;
        }
        for d in draw_list(fe, self.current, self.focus, self.pc()) {
            let Draw::Sprite { node, .. } = d else { continue };
            let Some(s) = fe.sprite(node) else { continue };
            let st = self.sprite_anim.entry(node).or_insert([0, 0, 0, 1]);
            self.sprite_shown.insert(node, st[0].clamp(0, 255) as u8);
            sprite_step(st, s.anim);
        }
    }

    /// The frame sprite `node` shows: the animator's, else its record's.
    pub fn sprite_frame(&self, fe: &Frontend, node: usize) -> u8 {
        self.sprite_shown.get(&node).copied().unwrap_or_else(|| fe.sprite(node).map_or(0, |s| s.frame))
    }

    /// One front-end pass. `edge` is the rising-edge menu word, `second` the button-only word.
    pub fn tick(&mut self, fe: &Frontend, edge: u16, second: u16, ctx: &Ctx) -> Option<Command> {
        let command = self.tick_page(fe, edge, second, ctx);
        self.note_game();
        command
    }

    fn tick_page(&mut self, fe: &Frontend, edge: u16, second: u16, ctx: &Ctx) -> Option<Command> {
        let mut command = None;
        // The page driver runs on every pass while a book is loaded, whatever the screen.
        if let Some(b) = self.book.as_mut() {
            b.timer.tick();
        }
        // The mouse (this build): the pointer's hover or click, before the page reads its input.
        let (mut edge, mut second) = (edge, second);
        let pointer = (self.pointer.take(), std::mem::take(&mut self.pointer_press));
        if let (Some(h), press) = pointer {
            if self.current != DISPLAY {
                self.point(fe, h, press, (&mut edge, &mut second), ctx);
            }
        }
        if self.current == DISPLAY {
            self.display_tick(fe, edge, ctx);
            return command;
        }
        let state = fe.screens.get(self.current).map_or(0xFFFF, |s| s.state);
        // The screen state; 0 lets the generic step run, -4 keeps only the focus moves.
        let mut result: Option<usize> = None;
        let mut generic = true;
        match state {
            0 => result = Some(LOGO),
            29 if self.pass >= 300 => result = Some(ATTRACT),
            1 => {
                // Opening movies set to Skip (this build's option): the start-up's visit plays neither.
                let skip = self.skip_opening && self.attract_visits == 0;
                let wait = if self.attract_visits == 0 && !skip { 300 } else { 1 };
                if self.pass + 1 >= wait {
                    self.attract_visits += 1;
                    // Movie 0 (the first ACT1 movie), then 86 (the title movie), both appended.
                    if !skip {
                        self.movies.extend([0, 86]);
                    }
                    result = Some(TITLE);
                }
            }
            12 => {
                self.bank_override = Some(25);
                if self.pass >= 1 {
                    self.idle = if edge == 0 { self.idle + 1 } else { 0 };
                } else {
                    self.idle = 0;
                }
                // Opening movies set to Skip (bug report 453): the title left alone stays, as the
                // idle's way back through the logo and the attract would play the two movies.
                if self.idle > 1800 && !self.skip_opening {
                    result = Some(LOGO);
                } else if self.focus == 0 && self.pass >= 5 && edge & CROSS != 0 {
                    // SPEC-0035 section 5, index 0: cue 0x9A, the world reset, play.
                    self.sounds.push(0x9A);
                    command = Some(Command::NewGame);
                    result = Some(PLAY);
                } else if self.focus == 0 && self.pass >= 5 && edge & (LEFT | RIGHT) != 0 && self.campaign_name.is_some() {
                    // Part 51 (this build's own): Left or Right on New Game chooses the user's campaign or the game's.
                    self.campaign_on = !self.campaign_on;
                    self.sounds.push(0x9A);
                }
            }
            11 => {
                if ctx.game_over {
                    result = Some(GAME_OVER);
                } else if ctx.book_gate {
                    // Section 6 step 3: the book reader while the cursor (or saved word) is set.
                    result = Some(BOOK);
                } else if ctx.box_busy {
                    // A busy overlay box hands play to the box host (code 0x17C).
                    result = Some(BOX_HOST);
                } else if second & SELECT != 0 || ctx.pad_lost {
                    result = Some(PAUSE);
                } else if (edge | second) & START != 0 && !ctx.scene {
                    // SPEC-0035: Start opens the item screen on its current tab (Tor's records).
                    result = Some(self.items() + self.item_tab);
                } else if ctx.shortcuts && ctx.dpad & LEFT != 0 {
                    // Section 6: D-pad Left opens the map of the hero map area (cue 0x9A even
                    // when the area is negative and play stays).
                    self.sounds.push(0x9A);
                    result = self.open_map(self.map_view.hero_area);
                } else if ctx.shortcuts && ctx.dpad & RIGHT != 0 {
                    self.sounds.push(0x9A);
                    result = Some(JOURNAL);
                }
                // Play's own buttons belong to the hero; the HUD page has no menu items.
                generic = false;
            }
            // The pause page. While its quit box is open the box takes Circle (Quit: cue 0x98,
            // the world teardown, record 0) or Triangle (Resume: cue 0x99, the box closes and
            // the page stays), Square pages it, and the input block holds everything else.
            7 if self.quit_box => {
                // The answer's cue plays on the press; the box acts two passes later, as a
                // card's answer does (G-204, answered 2026-11-28).
                if let Some(a) = self.card_pass(edge) {
                    self.quit_box = false;
                    if a == 1 {
                        command = Some(Command::Quit);
                        result = Some(CARD);
                    }
                }
                // The answer's pass is still blocked.
                match result {
                    Some(r) => self.enter(fe, r, ctx),
                    None => self.pass = (self.pass + 1).min(9999),
                }
                return command;
            }
            7 if second & SELECT != 0 => result = Some(PLAY),
            // SPEC-0035 section 6.1: the book reader. With no index it leaves at once (the cursor
            // to -1, the music override cleared, no cue); Cross, once the book is loaded, plays
            // 0x9A, closes the book and returns to play. Triangle closes it too, with its own cue: in
            // the original it goes back to play with the book still chosen, which opens it again.
            24 => match ctx.book_index {
                None => {
                    command = Some(Command::BookClose(false));
                    self.bank_override = None;
                    result = Some(PLAY);
                }
                Some(_) if edge & CROSS != 0 && self.book.is_some() => {
                    self.sounds.push(0x9A);
                    command = Some(Command::BookClose(true));
                    self.book = None;
                    result = Some(PLAY);
                }
                Some(_) if edge & TRIANGLE != 0 && self.pass >= 2 => {
                    self.sounds.push(0x99);
                    command = Some(Command::BookClose(true));
                    self.book = None;
                    result = Some(PLAY);
                }
                _ => generic = false,
            },
            // The box host: the world runs while the box is up; when the box is idle it returns
            // to play (its cue 0x97 and its bars are the box's open and close in play).
            23 => {
                generic = false;
                if !ctx.box_busy {
                    result = Some(PLAY);
                }
            }
            // SPEC-0035 section 14.3: the quest journal.
            25 => {
                if self.pass == 0 {
                    let first = self.put_user_rows();
                    let d = &self.map_data;
                    self.map.rows = self.map_view.with_flags(|f| mappage::journal_rows(&d.quests, &d.treasures, f));
                    // The user's quests after the game's, before the treasures.
                    let at = self.map.rows.iter().take_while(|r| matches!(r, Target::Quest(_))).count();
                    self.map.rows.splice(at..at, (first..self.map_data.quests.len()).map(Target::Quest));
                    let pending = self.map.pending.take();
                    self.map.journal.open(&self.map.rows, pending);
                }
                let (lo, hi, step) = (self.rows.pulse_min, self.rows.pulse_max, self.rows.pulse_step);
                self.map.journal.pulse(lo, hi, step);
                if self.map.journal.keys(self.map.rows.len(), edge & DOWN != 0, edge & UP != 0, hi) {
                    self.sounds.push(0x9A);
                }
                let (lines, line) = self.journal_lines(fe);
                let (_, full, more) = mappage::layout(self.map.journal.top, &lines, line);
                self.map.more = more;
                self.map.journal.scroll(full);
                let row = usize::try_from(self.map.journal.cursor).ok().and_then(|c| self.map.rows.get(c)).copied();
                let d = &self.map_data;
                if edge & CROSS != 0 {
                    // Cross on a row with an area: that row pending, its area's map.
                    if let Some((r, a)) = row.and_then(|r| Some((r, mappage::area_of(r, &d.quests, &d.treasures)?))) {
                        self.map.pending = Some(r);
                        self.sounds.push(0x98);
                        result = self.open_map(a);
                    }
                } else if second & L2 != 0 {
                    self.sounds.push(0x99);
                    result = self.open_map(self.map_view.hero_area).or(Some(self.items() + self.item_tab));
                } else if second & R2 != 0 {
                    self.sounds.push(0x98);
                    result = Some(self.items() + self.item_tab);
                }
            }
            // SPEC-0051 section 4: the map page of the selected area.
            30 if self.map.area == USER_AREA => result = self.user_map_tick(edge, second),
            30 => {
                if self.pass == 0 {
                    let first = self.put_user_rows();
                    let d = &self.map_data;
                    let area = self.map.area;
                    self.map.icons = self.map_view.with_flags(|f| mappage::icons(&d.quests, &d.treasures, area, f));
                    // The user's quests' markers in this area after the game's quest icons (part 49), as its icons.
                    let at = self.map.icons.iter().take_while(|i| matches!(i.target, Target::Quest(_))).count();
                    let mine: Vec<Icon> = d.quests.iter().enumerate().skip(first).filter(|(_, q)| q.stage != 0 && q.scene == area).map(|(i, q)| Icon { x: q.x, z: q.z, kind: (q.stage - 1).min(1) as u8, target: Target::Quest(i) }).collect();
                    self.map.icons.splice(at..at, mine);
                    self.map.icons.truncate(mappage::ICONS);
                    let pending = self.map.pending.take();
                    self.map.cursor = pending.and_then(|p| self.map.icons.iter().position(|i| i.target == p)).unwrap_or(0);
                    self.map.pulses = Pulses::new(&d.pulse);
                }
                let d = &self.map_data;
                self.map.pulses.step(&d.pulse);
                self.map.cursor = mappage::map_cursor(self.map.cursor, self.map.icons.len(), edge & (UP | RIGHT) != 0, edge & (DOWN | LEFT) != 0);
                let icon = self.map.icons.get(self.map.cursor).copied();
                if edge & SELECT != 0 {
                    result = Some(PLAY);
                } else if (edge & CROSS != 0 && icon.is_some()) || second & R2 != 0 {
                    self.map.pending = icon.map(|i| i.target);
                    self.sounds.push(0x98);
                    result = Some(JOURNAL);
                } else if second & L2 != 0 {
                    result = Some(self.items() + self.item_tab);
                }
            }
            8..=10 => {
                if self.pass == 0 && self.current == self.items() && self.view.grid_counts[self.item_cursor] == 0 {
                    self.item_cursor = 0;
                }
                if self.pass == 0 && self.current == self.items() + 2 {
                    self.quest_cursor = 0;
                }
                result = self.item_screen(state as usize - 8, edge, second, &mut command);
                generic = false;
            }
            26 => {
                if !ctx.game_over {
                    result = Some(PLAY);
                }
                generic = false;
            }
            // SPEC-0026 Credits (state 18): the roll from pass 0; the bank override 8 each pass;
            // the end returns "back" (no cue) to the Options page. Triangle leaves early through
            // the generic back rule from pass 2.
            18 => {
                self.bank_override = Some(8);
                if self.credits_pending {
                    generic = false;
                }
                if self.pass == 0 {
                    self.roll = self.credit_words.map(|w| neopets_sim::credits::Roll::new(448, &w));
                }
                let styles: Vec<(bool, u16)> = self.credit_rows.iter().map(|r| (r.0.is_some(), r.1)).collect();
                match (self.roll.as_mut(), self.credit_words) {
                    (Some(roll), Some(w)) => {
                        self.credits_shown = roll.step(&styles, 448, &w);
                        if roll.ended(styles.len()) {
                            self.credits_shown.clear();
                            self.roll = None;
                            // A campaign's roll (part 51) gives the game's rows back.
                            if let Some(rows) = self.credit_game.take() {
                                self.credit_rows = rows;
                            }
                            if std::mem::take(&mut self.credits_pending) {
                                self.set(fe, CARD);
                                return Some(Command::Quit);
                            }
                            self.back(fe, ctx);
                            return command;
                        }
                    }
                    _ => self.credits_shown.clear(),
                }
            }
            // SPEC-0035 section 7.2 and SPEC-0025 Load scan, mapped onto the clean side's file:
            // the busy record 15 for its minimum, the read, then the picker (Cross loads the
            // chosen slot); a missing or bad file shows record 14 (Retry, or Cancel load and
            // record 17); no filled slot leaves at once. Only the picker lets Triangle back out.
            21 => {
                if self.pass == 0 {
                    self.picker.stage = L_BUSY;
                    self.card = None;
                }
                generic = false;
                let answer = self.card_pass(edge);
                match self.picker.stage {
                    L_BUSY => {
                        self.picker.rows = false;
                        self.show(15, true);
                        self.picker.stage = L_READ;
                    }
                    L_READ if self.busy_done() => {
                        command = Some(Command::Scan);
                        self.card = None;
                        self.picker.stage = L_AFTER;
                        self.picker.wait = 0;
                    }
                    L_AFTER => {
                        self.picker.wait += 1;
                        if self.picker.wait >= 2 {
                            if self.picker.failed {
                                self.show(14, false);
                                self.picker.stage = L_FAILED;
                            } else if !self.shown_filled().contains(&true) {
                                self.back(fe, ctx);
                                return command;
                            } else {
                                self.picker.stage = L_PICK;
                                self.picker.rows = true;
                                self.picker.pulse = self.rows.pulse_max;
                            }
                        }
                    }
                    L_PICK => {
                        generic = true;
                        self.pulse_tick();
                        self.picker_moves(edge, true);
                        if edge & CROSS != 0 {
                            if self.picker.cursor < self.slot_count() {
                                command = Some(Command::Load(self.picker.cursor));
                                result = Some(PLAY);
                            }
                            generic = false;
                        }
                    }
                    L_FAILED => match answer {
                        Some(1) => self.picker.stage = L_BUSY,
                        Some(_) => {
                            self.show(17, false);
                            self.picker.stage = L_CANCEL;
                        }
                        None => {}
                    },
                    L_CANCEL => match answer {
                        Some(1) => {
                            self.back(fe, ctx);
                            return command;
                        }
                        Some(_) => self.picker.stage = L_BUSY,
                        None => {}
                    },
                    _ => {}
                }
            }
            // Section 7.3 and SPEC-0025 Save write, mapped onto the clean side's file: scan,
            // picker; Cross rebuilds the slot and asks record 7 (overwrite) or 10 (save to the
            // card); Yes holds the busy record 5, then writes the whole file; No scans again. A
            // failed write shows record 6 (Retry scans again; Cancel save asks record 9, whose
            // Yes returns to play without writing: the original's save-complete cue on that path
            // is a quirk this build drops). Triangle in the picker returns to play.
            22 => {
                generic = false;
                let answer = self.card_pass(edge);
                match self.picker.stage {
                    S_SCAN => {
                        self.picker.rows = false;
                        command = Some(Command::Scan);
                        self.picker.stage = S_SCANNED;
                    }
                    S_SCANNED => {
                        self.picker.stage = S_PICK;
                        self.picker.rows = true;
                        self.picker.pulse = self.rows.pulse_max;
                    }
                    S_PICK => {
                        self.pulse_tick();
                        self.picker_moves(edge, false);
                        if edge & CROSS != 0 {
                            let k = self.picker.cursor.min(self.slot_count().max(1) - 1);
                            let present = self.picker.file.slot(k).is_some_and(|s| s.present());
                            command = Some(Command::Rebuild(k));
                            self.show(if present { 7 } else { 10 }, false);
                            self.picker.stage = S_ASK;
                        } else if edge & TRIANGLE != 0 {
                            result = Some(PLAY);
                        }
                    }
                    S_ASK => match answer {
                        Some(1) => {
                            self.show(5, true);
                            self.picker.stage = S_BUSY;
                        }
                        Some(_) => self.picker.stage = S_SCAN,
                        None => self.pulse_tick(),
                    },
                    S_BUSY if self.busy_done() => {
                        command = Some(Command::Write);
                        self.picker.stage = S_WRITE;
                    }
                    S_DONE => {
                        self.picker.wait += 1;
                        if self.picker.wait >= 2 {
                            result = Some(PLAY);
                        }
                    }
                    S_FAILED => match answer {
                        Some(1) => self.picker.stage = S_SCAN,
                        Some(_) => {
                            self.show(9, false);
                            self.picker.stage = S_CANCEL;
                        }
                        None => {}
                    },
                    S_CANCEL => match answer {
                        Some(1) => result = Some(PLAY),
                        Some(_) => self.picker.stage = S_SCAN,
                        None => {}
                    },
                    _ => {}
                }
            }
            _ => {}
        }
        // The focused item: refocus to the first passing item when it fails; its focus state.
        let list = items(fe, self.current);
        // The Options page's added rows sit after its items: Display (index = item count), then
        // Gameplay, Multiplayer, Keyboard & Gamepad and Mods.
        let on_display_row = self.current == OPTIONS && self.focus >= list.len();
        if !on_display_row && list.get(self.focus).is_none_or(|&i| !item_ok(fe, i, self.current, ctx, self)) {
            self.focus = list.iter().position(|&i| item_ok(fe, i, self.current, ctx, self)).unwrap_or(0);
        }
        // Moves into, out of and between the added rows (this build).
        let mut moved = false;
        if result.is_none() && generic && self.pass >= 2 && self.current == OPTIONS {
            let passing: Vec<usize> = (0..list.len()).filter(|&k| item_ok(fe, list[k], self.current, ctx, self)).collect();
            let (first, last) = (passing.first().copied(), passing.last().copied());
            let (display_row, keys_row, mods_row) = (list.len(), list.len() + 3, list.len() + 4);
            if on_display_row {
                if edge & CROSS != 0 {
                    self.sounds.push(0x98);
                    if self.focus == keys_row {
                        self.controls_request = true;
                    } else if self.focus == mods_row {
                        self.open_display(crate::display::MODS_PAGE);
                    } else {
                        self.open_display((self.focus - display_row) as u8);
                    }
                    return command;
                } else if edge & DOWN != 0 {
                    self.focus = if self.focus == mods_row { first.unwrap_or(0) } else { self.focus + 1 };
                    moved = true;
                } else if edge & UP != 0 {
                    self.focus = if self.focus == display_row { last.unwrap_or(0) } else { self.focus - 1 };
                    moved = true;
                }
            } else if edge & DOWN != 0 && Some(self.focus) == last {
                self.focus = display_row;
                moved = true;
            } else if edge & UP != 0 && Some(self.focus) == first {
                self.focus = mods_row;
                moved = true;
            }
            if moved {
                self.sounds.push(0x9A);
            }
        }
        if result.is_none() {
            let focus_state = list.get(self.focus).and_then(|i| fe.targets.get(i)).map_or(-1, |t| t.state);
            // SPEC-0035 Behavior 3: the option rows. A toggle changes once per Left or Right
            // press; an invert row and a slider run the apply rule on every pass; sliders act on
            // held Left and Right. Option changes are silent.
            use neopets_sim::options as opt;
            let press = edge & (LEFT | RIGHT) != 0;
            let (hl, hr) = (self.held & LEFT != 0, self.held & RIGHT != 0);
            let b = &mut self.options.block;
            match focus_state {
                13 if press => b.vibration = opt::toggle(b.vibration),
                14 => {
                    if press {
                        if self.focus == 1 {
                            b.invert_lr = opt::toggle(b.invert_lr);
                        } else {
                            b.invert_ud = opt::toggle(b.invert_ud);
                        }
                    }
                    self.options.apply();
                }
                15..=17 => {
                    let v = match focus_state {
                        15 => &mut b.music,
                        16 => &mut b.effects,
                        _ => &mut b.voice,
                    };
                    *v = opt::slide(*v, hl, hr);
                    self.options.apply();
                }
                _ => {}
            }
            match focus_state {
                // View Map: the map of the hero map area (nothing when it is negative).
                2 if second & CROSS != 0 => {
                    if let Some(r) = self.open_map(self.map_view.hero_area) {
                        result = Some(r);
                    }
                }
                // View Quests: the selected area becomes the hero's; the journal.
                3 if second & CROSS != 0 => {
                    self.map.area = self.map_view.hero_area;
                    result = Some(JOURNAL);
                }
                5 if second & CROSS != 0 => result = Some(PLAY),
                // Quit opens the quit box (cue 0x9A); its answer is taken by the pause state.
                6 if second & CROSS != 0 && self.current == PAUSE => {
                    self.sounds.push(0x9A);
                    self.open_quit_box();
                    generic = false;
                }
                _ => {}
            }
        }
        // The generic step, from the screen's third pass.
        if result.is_none() && generic && self.pass >= 2 {
            if edge & CROSS != 0 {
                if let Some(t) = list.get(self.focus).and_then(|i| fe.targets.get(i)) {
                    if t.target != -3 {
                        self.sounds.push(0x98);
                    }
                    match t.target {
                        -3 => {}
                        -1 => {
                            self.back(fe, ctx);
                            return command;
                        }
                        // The Options page's Audio item opens this build's Sound page in place of
                        // the original's Audio page (the user's request).
                        _ if self.current == OPTIONS && audio_item(fe) == Some(self.focus) => {
                            self.open_display(crate::display::SOUND_PAGE);
                            return command;
                        }
                        r if r >= 0 => result = Some(r as usize),
                        _ => {}
                    }
                }
            } else if edge & TRIANGLE != 0 {
                let code = Self::back_code(fe, self.current);
                if code != -3 && code != -2 {
                    self.sounds.push(0x99);
                    self.back(fe, ctx);
                    return command;
                }
            } else if !moved && page_of(fe, self.current).is_some_and(|p| p.list) && edge & (DOWN | UP) != 0 {
                let passing: Vec<usize> = (0..list.len()).filter(|&k| item_ok(fe, list[k], self.current, ctx, self)).collect();
                if let Some(at) = passing.iter().position(|&k| k == self.focus) {
                    self.sounds.push(0x9A);
                    let n = passing.len();
                    self.focus = passing[if edge & DOWN != 0 { (at + 1) % n } else { (at + n - 1) % n }];
                }
            }
        }
        match result {
            Some(r) => {
                self.card = None;
                self.enter(fe, r, ctx);
            }
            None => self.pass = (self.pass + 1).min(9999),
        }
        command
    }
}

/// What the predicates read from the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ctx {
    pub game_over: bool,
    /// Play's map and journal shortcuts (SPEC-0035 section 6): the D-pad's Left and Right press
    /// edges (LEFT, RIGHT) and whether the shortcuts may run (both quick panels closed, no
    /// D-pad Up or Down press opening one this tick, no dialogue box).
    pub dpad: u16,
    pub shortcuts: bool,
    /// Play's book gate (the book cursor or the saved book word is 0 or more) and the reader's
    /// book index (SPEC-0035 section 6.1).
    pub book_gate: bool,
    pub book_index: Option<usize>,
    /// The overlay (dialogue) box is busy: a page is shown or one follows (Behavior 6).
    pub box_busy: bool,
    /// A scene holds the hero (`Play::in_scene`): Start waits. Select's pause page doesn't, unlike the original's.
    pub scene: bool,
    /// Player 1's controller has gone while it was in use: the pause page opens (SPEC-0035 sections 2b and 6).
    pub pad_lost: bool,
}

/// The Quest-items tab's cursor move (SPEC-0035 section 14.1, R-0130): the cursor is an index
/// into the owned records on a 4-row by 5-column grid; nothing moves with fewer than two. Up
/// and Down move a row, wrapping between rows 0 and 3; Left and Right a column, wrapping within
/// the row; a step onto an index of n or more is repeated until it lands below n, so empty cells
/// are skipped. Opposite presses cancel. The cursor stays 0 to 19 and the tab never scrolls.
pub fn quest_move(cursor: usize, n: usize, (up, down, left, right): (bool, bool, bool, bool)) -> usize {
    if n < 2 {
        return cursor;
    }
    let (mut row, mut col) = (cursor / 5 % 4, cursor % 5);
    let at = |r: usize, c: usize| r * 5 + c;
    if up != down {
        for _ in 0..4 {
            row = if down { (row + 1) % 4 } else { (row + 3) % 4 };
            if at(row, col) < n {
                break;
            }
        }
    }
    if left != right {
        for _ in 0..5 {
            col = if right { (col + 1) % 5 } else { (col + 4) % 5 };
            if at(row, col) < n {
                break;
            }
        }
    }
    at(row, col)
}

/// Predicate table A (section 9c), the slots this build implements: 0, 2 and 56 always 1;
/// 12, 27, 39 and 40 always 0; 66 to 68 the option words (Vibration, Invert Left-Right, Invert
/// Up-Down); 72 the game-over page's pass count above twice the tick rate. Other slots read 0.
fn predicate(slot: i16, arg: u8, pc: Pc) -> i32 {
    let it = &pc.items;
    let v = &it.view;
    let a = arg as usize;
    let count_of = |id: i32| -> u32 { if (160..=173).contains(&id) { v.mote_counts[(id - 160) as usize] } else { 0 } };
    match slot {
        // SPEC-0035 section 9c, the item screen's slots.
        1 => (it.tab == 0 && a < 20 && it.grid[a] != 0 && it.grid[a] == v.marker) as i32,
        3 => (a == it.cursor) as i32,
        4 => if it.tab == 0 && a < 20 { it.grid[a] } else { 0 },
        5 | 7 => (it.selected >= 0 && it.tab != 2) as i32,
        6 => (it.selected >= 0 && it.selected == v.marker) as i32,
        // Slots 8 and 9 test the cloak entry on the Items tab only: on the Charms and
        // Quest-items tabs the strip's body icon stays shown (SPEC-0035 14.1; it was hidden on
        // the Charms tab while the cloak was owned, user's report 288).
        8 => (it.tab == 0 && v.cloak) as i32,
        9 => if a == 1 { (!(it.tab == 0 && v.cloak)) as i32 } else { 1 },
        13 => (a < 3 && v.equipped[a]) as i32,
        14 => (v.hero == 0) as i32,
        52 => (v.hero == 1) as i32,
        // The Mote panel's cells: the selection equals the argument (0 to 13 a Mote, 255 the
        // centre "No Mote" cell).
        15 => (it.tab == 1 && v.mote_selection as usize == a) as i32,
        16 => if a < 14 { v.mote_counts[a] as i32 } else { 0 },
        17 => (count_of(v.motes[2]) > 0) as i32,
        19 => (count_of(v.motes[0]) > 0) as i32,
        20 => (count_of(v.motes[1]) > 0) as i32,
        0 | 2 | 56 => 1,
        66 => pc.words[0] as i32,
        67 => pc.words[1] as i32,
        68 => pc.words[2] as i32,
        72 => (pc.pass > 120) as i32,
        // SPEC-0035 section 9c: the journal's and the map's slots; 73, the selected area's
        // total is nonzero (SPEC-0051 section 3).
        26 => pc.cross_hint as i32,
        69 => pc.up_arrow as i32,
        70 => pc.more_below as i32,
        71 => pc.rows,
        73 => (pc.treasures.1 != 0) as i32,
        _ => 0,
    }
}

fn mode_passes(fe: &Frontend, n: usize, p: i32, focused: bool) -> bool {
    match fe.nodes[n].mode {
        0 => true,
        1 => focused,
        2 => p != 0,
        3 => p == 0,
        _ => false,
    }
}

/// The predicate value a node's own handler gives (1 with none).
fn own_predicate(fe: &Frontend, n: usize, pc: Pc) -> i32 {
    let node = fe.nodes[n];
    if node.handler >= 0 { predicate(node.handler, node.arg, pc) } else { 1 }
}

/// The Options page's Audio item: the index of the item whose target page holds the Music slider
/// (focus state 15, SPEC-0035 Behavior 3). This build opens its Sound page from it.
pub fn audio_item(fe: &Frontend) -> Option<usize> {
    let list = items(fe, OPTIONS);
    list.iter().position(|i| {
        let Some(t) = fe.targets.get(i) else { return false };
        t.target >= 0 && t.target as usize != OPTIONS && items(fe, t.target as usize).iter().any(|j| fe.targets.get(j).is_some_and(|u| u.state == 15))
    })
}

/// A selectable item passes when the mode tests from its parent up to the record's node pass.
fn item_ok(fe: &Frontend, item: usize, record: usize, _ctx: &Ctx, flow: &Flow) -> bool {
    // This build (the user's choice): the Options page's Controls item is left out.
    if record == OPTIONS && controls_item(fe) == Some(item) {
        return false;
    }
    let top = fe.screens.get(record).and_then(|s| s.node);
    let mut at = fe.nodes[item].parent;
    while let Some(i) = at {
        let n = fe.nodes[i];
        let p = if n.handler >= 0 { predicate(n.handler, n.arg, flow.pc()) } else { 1 };
        let ok = match n.mode {
            0 | 1 => true,
            2 => p != 0,
            3 => p == 0,
            _ => true,
        };
        if !ok {
            return false;
        }
        if Some(i) == top {
            break;
        }
        at = n.parent;
    }
    true
}

/// The kind-4 items of a record's tree in search order (their children are not searched).
pub fn items(fe: &Frontend, record: usize) -> Vec<usize> {
    fn walk(fe: &Frontend, n: usize, out: &mut Vec<usize>) {
        if fe.nodes[n].kind == 4 {
            out.push(n);
            return;
        }
        for c in fe.children(n) {
            walk(fe, c, out);
        }
    }
    let mut out = Vec::new();
    if let Some(root) = fe.screens.get(record).and_then(|s| s.node) {
        walk(fe, root, &mut out);
    }
    out
}

fn page_of(fe: &Frontend, record: usize) -> Option<neopets_data::frontend::Page> {
    let root = fe.screens.get(record)?.node?;
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if let Some(p) = fe.pages.get(&n) {
            return Some(*p);
        }
        stack.extend(fe.children(n));
    }
    None
}

/// The draw list of a record's tree (section 12): conditions with the nearest handler's
/// predicate, the focused flag under the focused kind-4 item, row spacing over visible
/// siblings, alignment by the node's width, and scale.
/// One step of a sprite record's auto-animator (SPEC-0035 section 11): `st` is [frame, draw
/// counter, loops done, step], `anim` the record's S, N, T, restart flag, loop limit and D.
pub fn sprite_step(st: &mut [i32; 4], anim: [u8; 6]) {
    let [sn, nn, tn, restart, limit, dd] = anim.map(|b| b as i32);
    if sn == 0 && nn == 0 && tn == 0 {
        return;
    }
    st[1] += 1;
    if st[1] < dd {
        return;
    }
    st[1] = 0;
    st[0] += st[3];
    let f = st[0];
    if f < sn + nn && (st[3] > 0 || f >= sn) {
        return;
    }
    if st[3] == 1 {
        st[2] += 1;
    }
    if limit != 0 && st[2] > limit {
        st[0] = st[0].min(sn + nn + tn - 1);
    } else if restart != 0 {
        st[0] = sn;
    } else {
        st[3] = -st[3];
        st[0] += 2 * st[3];
    }
}

pub fn draw_list(fe: &Frontend, record: usize, focus: usize, pc: Pc) -> Vec<Draw> {
    let mut out = Vec::new();
    let Some(root) = fe.screens.get(record).and_then(|s| s.node) else { return out };
    let mut counter = 0usize;
    draw_node(fe, root, (0.0, 0.0, 1.0, 1.0), false, focus, pc, &mut counter, &mut out);
    out
}

/// Whether node n lies under an item node (kind 4).
/// The Options page's Controls item (the item whose label reads "Controls"), which this build
/// leaves out by the user's choice: its three options (the camera's inversion and the
/// vibration, SPEC-0035 Behavior 3) are on the Keyboard & Gamepad page (controls_page.rs).
pub fn controls_item(fe: &Frontend) -> Option<usize> {
    let text = |item: usize| (0..fe.nodes.len()).find(|&n| fe.label(n).is_some() && {
        let mut at = fe.nodes[n].parent;
        let mut found = false;
        while let Some(p) = at {
            if p == item {
                found = true;
                break;
            }
            at = fe.nodes[p].parent;
        }
        found
    }).and_then(|n| fe.label(n)).map(|l| l.text.clone());
    items(fe, OPTIONS).into_iter().find(|&i| text(i).is_some_and(|t| t.trim_ascii().eq_ignore_ascii_case(b"Controls")))
}

/// The rows this build adds under the Options page's own items (Display, Gameplay, Multiplayer,
/// Keyboard & Gamepad, Mods).
const ADDED_OPTIONS: usize = 5;

/// The Options page's row spacing (the user's report 349: "There is a huge gap between audio and
/// credits all the other ones have the same spacings"): the page's `visible` items and the added
/// rows spread evenly over the height they took before (the items one disc pitch apart, the
/// added rows 0.66 of it, so the last row stays clear of the button prompts).
fn options_step(pitch: f32, visible: usize) -> f32 {
    let gaps = visible.saturating_sub(1);
    (gaps as f32 + ADDED_OPTIONS as f32 * 0.66) * pitch / (gaps + ADDED_OPTIONS) as f32
}

/// The Options page without its Controls item (this build, the user's choice): the item's
/// draws go, and the items below the first move up to even places (`options_step`, the added
/// rows following at the same spacing), so the list has no gap; the mouse's hits follow the
/// moved draws.
pub fn hide_controls_item(fe: &Frontend, flow: &Flow, draws: &mut Vec<Draw>) {
    if flow.current != OPTIONS {
        return;
    }
    let list = items(fe, OPTIONS);
    let gone = controls_item(fe).and_then(|c| list.iter().position(|&i| i == c));
    let item_of = |n: usize| -> Option<usize> {
        let mut at = Some(n);
        while let Some(i) = at {
            if let Some(k) = list.iter().position(|&x| x == i) {
                return Some(k);
            }
            at = fe.nodes[i].parent;
        }
        None
    };
    let node_of = |d: &Draw| match d {
        Draw::Sprite { node, .. } | Draw::Label { node, .. } => Some(*node),
        _ => None,
    };
    // Each item's place: its first label's baseline.
    let mut place: Vec<Option<f32>> = vec![None; list.len()];
    for d in draws.iter() {
        if let Draw::Label { node, y, .. } = d {
            if let Some(k) = item_of(*node) {
                place[k].get_or_insert(*y);
            }
        }
    }
    let (Some(top), Some(foot)) = (place.first().copied().flatten(), place.last().copied().flatten()) else { return };
    if list.len() < 2 {
        return;
    }
    let pitch = (foot - top) / (list.len() - 1) as f32;
    let step = options_step(pitch, list.len() - gone.is_some() as usize);
    if gone.is_some() {
        draws.retain(|d| node_of(d).and_then(item_of) != gone);
    }
    for d in draws.iter_mut() {
        let (Some(k), Draw::Sprite { y, .. } | Draw::Label { y, .. }) = (node_of(d).and_then(item_of), d) else { continue };
        // The item's place among the shown ones.
        let v = k - gone.is_some_and(|g| k > g) as usize;
        if let Some(own) = place[k] {
            *y += top + v as f32 * step - own;
        }
    }
}

fn under_item(fe: &Frontend, mut n: usize) -> bool {
    while let Some(p) = fe.nodes[n].parent {
        if fe.nodes[p].kind == 4 {
            return true;
        }
        n = p;
    }
    false
}

/// The Display row and page (this build), drawn in the Options page's item label font: on the
/// Options page the added rows (Display, Gameplay, Multiplayer, Keyboard & Gamepad, Mods) under
/// the last item at the page's even spacing (`options_step`), in the focused colour when focused; on the Display page the Options page without its item labels, and the rows
/// "name: value" from the first item's place (with "< >" around the focused value).
pub fn display_draws(fe: &Frontend, flow: &Flow) -> Vec<Draw> {
    if !matches!(flow.current, OPTIONS | DISPLAY) {
        return Vec::new();
    }
    let pc = flow.pc();
    // The item labels with focus on item 0 (focused colour) and on none (plain colour).
    let item_labels = |focus: usize| -> Vec<(usize, f32, f32)> {
        draw_list(fe, OPTIONS, focus, pc)
            .into_iter()
            .filter_map(|d| match d {
                Draw::Label { node, x, y, .. } if under_item(fe, node) => Some((node, x, y)),
                _ => None,
            })
            .collect()
    };
    let (on, off) = (item_labels(0), item_labels(usize::MAX));
    let (Some(&(first, fx, fy)), Some(&(last, lx, ly))) = (off.first(), off.last()) else { return Vec::new() };
    // The disc's item pitch: the first item's label to the last's, over the items between.
    let count = items(fe, OPTIONS).len();
    let pitch = if count >= 2 { (ly - fy) / (count - 1) as f32 } else { 40.0 };
    let label = |n: usize| fe.label(n);
    let Some(plain) = label(last) else { return Vec::new() };
    let font = plain.font.max(0) as usize;
    // The focused item's highlight: the first label drawn with focus on item 0 whose colour is
    // not the plain one.
    let focused = on.iter().filter_map(|&(n, ..)| label(n)).map(|l| l.colour).find(|&c| c != plain.colour).unwrap_or(plain.colour);
    // The first spelling the font can draw in full (the disc fonts lack some symbols).
    let drawable = |options: &[String]| -> String {
        let has = |t: &str| fe.fonts.get(font).is_some_and(|f| t.bytes().all(|c| c == b' ' || f.glyph(c).is_some()));
        options.iter().find(|t| has(t)).or(options.last()).cloned().unwrap_or_default()
    };
    let centre = |n: usize, x: f32| x + fe.label(n).map_or(0, |l| fe.fonts.get(font).map_or(0, |f| f.measure(&l.text, l.spacing as i32))) as f32 / 2.0;
    let cx = (centre(first, fx) + centre(last, lx)) / 2.0;
    let text = |t: &str, y: f32, colour: [u8; 4]| {
        let bytes = t.as_bytes().to_vec();
        let w = fe.fonts.get(font).map_or(0, |f| f.measure(&bytes, plain.spacing as i32));
        Draw::Text { font, text: bytes, spacing: plain.spacing as i32, x: (cx - w as f32 / 2.0).round(), y, colour }
    };
    if flow.current == OPTIONS {
        let n = items(fe, OPTIONS).len();
        let colour = |k: usize| if flow.focus == k { focused } else { plain.colour };
        let keys = drawable(&["Keyboard & Gamepad".to_string(), "Keyboard and Gamepad".to_string()]);
        // The added rows after the shown items, at the page's even spacing (hide_controls_item).
        let visible = n - controls_item(fe).is_some() as usize;
        let step = options_step(pitch, visible);
        let row = |j: usize| fy + (visible + j) as f32 * step;
        return vec![
            text("Display", row(0), colour(n)),
            text("Gameplay", row(1), colour(n + 1)),
            text("Multiplayer", row(2), colour(n + 2)),
            text(&keys, row(3), colour(n + 3)),
            text("Mods", row(4), colour(n + 4)),
        ];
    }
    // The Display page: the Options page without its item labels; the page's window is the
    // host's (display.rs).
    draw_list(fe, OPTIONS, usize::MAX, pc).into_iter().filter(|d| !matches!(d, Draw::Label { node, .. } if under_item(fe, *node))).collect()
}

/// The credits rows of this pass: font 0 with spacing -2, centred at x 256, the row's y the
/// baseline (G-203, answered 2026-11-28), in the colour of the row's style and set, with the
/// roll's alpha.
pub fn credits_draws(fe: &Frontend, flow: &Flow) -> Vec<Draw> {
    if flow.current != CREDITS {
        return Vec::new();
    }
    let font = 0usize;
    flow.credits_shown
        .iter()
        .filter_map(|s| {
            let (text, style, set) = flow.credit_rows.get(s.row)?;
            let text = text.as_ref()?;
            let c = flow.credit_colours.get(*set as usize * 8 + *style as usize).copied().unwrap_or([128; 4]);
            let w = fe.fonts.get(font).map_or(0, |f| f.measure(text, -2));
            Some(Draw::Text { font, text: text.clone(), spacing: -2, x: 256.0 - (w / 2) as f32, y: s.y, colour: [c[0], c[1], c[2], s.alpha as u8] })
        })
        .collect()
}

/// Whether node `n` is node `root` or lies under it.
fn under(fe: &Frontend, n: usize, root: usize) -> bool {
    let mut at = Some(n);
    while let Some(i) = at {
        if i == root {
            return true;
        }
        at = fe.nodes[i].parent;
    }
    false
}

/// The item screen's two text lines (SPEC-0035 section 14.1): the selected entry's name line
/// and its description, at the two value-text nodes of the record's group at (63, 388), in each
/// node's font and colour. The lines' texts come from the host (`lines`).
pub fn item_draws(fe: &Frontend, flow: &Flow, lines: &[Vec<u8>; 2]) -> Vec<Draw> {
    if !(flow.items()..flow.items() + 3).contains(&flow.current) {
        return Vec::new();
    }
    // The group with key 0xC2 (cells, frames, counts and the action box) is a library group of
    // record 3's tree under the slot-12 gate; the tab states of either hero draw it themselves
    // (section 9c). The two text lines are the value-text nodes beside it.
    let Some(g) = fe.key(0xC2) else { return Vec::new() };
    let mut out = Vec::new();
    // The Items tab draws the 0xC2 group; the Charms tab draws the Mote panel (key 0xC0) on its
    // own. The Quest-items tab shows its owned category-7 entries in at most 20 cells (section
    // 14.1) without saying how they are drawn: this build draws the 0xC2 cells with the page of
    // 20 entries that holds the cursor as their ids (each shown once, no count).
    let tab = flow.current - flow.items();
    let mut pc = flow.pc();
    if tab == 2 {
        let page = 0;
        pc.items.tab = 0;
        pc.items.cursor = flow.quest_cursor.min(19);
        pc.items.grid = std::array::from_fn(|k| pc.items.view.quests.get(page + k).copied().filter(|&id| id >= 0).unwrap_or(0));
        pc.items.view.grid_counts = std::array::from_fn(|k| u32::from(pc.items.view.quests.get(page + k).is_some_and(|&id| id >= 0)));
        pc.items.view.marker = -1;
    }
    let group = match tab {
        0 | 2 => Some(g),
        1 => fe.key(0xC0),
        _ => None,
    };
    // SPEC-0035 section 14.4, Charms tab draw list: the NeoPoints group (with the equipped-item
    // strip 0xBE) is drawn before the Mote group, so the Mote group's equipped-Mote overlay and
    // button hints lie over the sword, armour and shield (the user saw the shield over the Cross
    // hint). The Items and Quest tabs draw their cell group first.
    let group_first = tab != 1;
    let draw_group = |out: &mut Vec<Draw>| {
        if let Some(n) = group {
            let (x, y) = node_xy(fe, n);
            let mut counter = 0;
            draw_node(fe, n, (x, y, 1.0, 1.0), false, flow.focus, pc, &mut counter, out);
        }
    };
    if group_first {
        draw_group(&mut out);
    }
    // NEOPETS_TRACE_BE: element 0xBE's subtree (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_BE").is_some() && flow.pass % 120 == 1 {
        fn dump(fe: &Frontend, n: usize, depth: usize) {
            let d = fe.nodes[n];
            println!("{:indent$}node {n}: kind {} handler {} arg {} mode {} at {},{} size {}x{} data {}", "", d.kind, d.handler, d.arg, d.mode, d.x, d.y, d.width, d.height, d.data, indent = depth * 2);
            for c in fe.children(n) {
                dump(fe, c, depth + 1);
            }
        }
        if let Some(n) = fe.key(0xBE) {
            dump(fe, n, 0);
        }
    }
    // NEOPETS_TRACE_NODES=n,m: the subtrees of nodes n and m (or kXX, of section C key XX), once
    // (diagnostic).
    static NODES_DUMPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_NODES") {
        if !NODES_DUMPED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            fn dump(fe: &Frontend, n: usize, depth: usize) {
                let d = fe.nodes[n];
                println!("{:indent$}node {n}: kind {} handler {} arg {} mode {} at {},{} size {}x{} data {}", "", d.kind, d.handler, d.arg, d.mode, d.x, d.y, d.width, d.height, d.data, indent = depth * 2);
                for c in fe.children(n) {
                    dump(fe, c, depth + 1);
                }
            }
            // "kC2" names the node of section C key 0xC2.
            let node_of = |t: &str| match t.trim().strip_prefix('k') {
                Some(k) => u32::from_str_radix(k, 16).ok().and_then(|k| fe.key(k)),
                None => t.trim().parse::<usize>().ok(),
            };
            for n in v.split(',').filter_map(node_of).filter(|&n| n < fe.nodes.len()) {
                dump(fe, n, 0);
            }
        }
    }
    // Every tab state also draws element 0xBF (the NeoPoints label and balance) and 0xBE (the
    // equipped-item icons of categories 1, 5 and 2; section 14.1, HUD lines).
    for key in [0xBF, 0xBE] {
        if let Some(n) = fe.key(key) {
            let (x, y) = node_xy(fe, n);
            let mut counter = 0;
            draw_node(fe, n, (x, y, 1.0, 1.0), false, flow.focus, pc, &mut counter, &mut out);
        }
    }
    if !group_first {
        draw_group(&mut out);
    }
    // The equipped-Mote overlay (section 14.4, Slot overlay; slots 17, 19 and 20 gate words 2, 0
    // and 1) draws the Mote in that word. Which art it uses is not given (R-0247); this build
    // shows the Mote panel's own icon of that Mote: the sprite under the handler-16 node whose
    // argument is the Mote's index (id - 160). The overlay's own art is the Bubble Mote, so every
    // slot showed Bubble (user's reports 28 and 37).
    let mote_icons: std::collections::HashMap<u8, usize> = {
        let mut m = std::collections::HashMap::new();
        if let Some(g) = fe.key(0xC0) {
            let mut sub = Vec::new();
            fn walk(fe: &Frontend, n: usize, out: &mut Vec<usize>) {
                out.push(n);
                for c in fe.children(n) {
                    walk(fe, c, out);
                }
            }
            walk(fe, g, &mut sub);
            for &n in &sub {
                let d = fe.nodes[n];
                if d.handler == 16 && d.arg < 14 {
                    let mut s = Vec::new();
                    walk(fe, n, &mut s);
                    if let Some(&icon) = s.iter().find(|&&k| fe.sprite(k).is_some() && fe.nodes[k].kind == 1) {
                        m.entry(d.arg).or_insert(icon);
                    }
                }
            }
        }
        m
    };
    let overlay_word = |node: usize| -> Option<usize> {
        let mut at = Some(node);
        while let Some(i) = at {
            match fe.nodes[i].handler {
                17 => return Some(2),
                19 => return Some(0),
                20 => return Some(1),
                _ => {}
            }
            at = fe.nodes[i].parent;
        }
        None
    };
    let motes = pc.items.view.motes;
    out = out
        .into_iter()
        .map(|d| match d {
            Draw::Sprite { node, x, y, w, h, colour, texels } if fe.nodes[node].kind == 1 => {
                let art = overlay_word(node)
                    .and_then(|w| motes.get(w).copied())
                    .and_then(|id| u8::try_from(id - 160).ok())
                    .and_then(|a| mote_icons.get(&a).copied());
                Draw::Sprite { node: art.unwrap_or(node), x, y, w, h, colour, texels }
            }
            d => d,
        })
        .collect();
    // The art of an item's icon is the child of node 0x9F at the item's id (SPEC-0023 section
    // 11; R-0020). Element 0xBE's three icons show the equipped weapon, body and shield (an
    // empty one is drawn with alpha 0, so it is left out); the Quest-items cells show their
    // entries' icons.
    let art: Vec<usize> = fe.key(0x9F).map(|g| fe.children(g)).unwrap_or_default();
    let art_of = |id: i32| usize::try_from(id).ok().and_then(|i| art.get(i).copied());
    let equip_icons: Vec<usize> = fe.key(0xBE).map(|g| fe.children(g)).unwrap_or_default();
    // The cloak group (SPEC-0035 G.12, Cloak group, cloak owned): the slot-8 group of element
    // 0xC2 shown while the cloak is owned holds two ringed icons (handler 9), at left edges 105
    // and 82. The spec names them "the cloak's icon and the current body item's icon", taken here
    // in that order: the first holds the cloak entry, the second the body entry, so the cloak
    // swap trades their art. Their disc art is a wand, which both showed (user's reports 264 and
    // 265).
    let cloak_icons: Vec<usize> = {
        fn walk(fe: &Frontend, n: usize, out: &mut Vec<usize>) {
            out.push(n);
            for c in fe.children(n) {
                walk(fe, c, out);
            }
        }
        let mut sub = Vec::new();
        if let Some(g) = fe.key(0xC2) {
            walk(fe, g, &mut sub);
        }
        sub.iter()
            .find(|&&n| fe.nodes[n].handler == 8 && fe.nodes[n].mode == 2)
            .map(|&g| fe.children(g).into_iter().filter(|&c| fe.nodes[c].handler == 9).collect())
            .unwrap_or_default()
    };
    out = out
        .into_iter()
        .filter_map(|d| match d {
            Draw::Sprite { node, x, y, w, h, colour, texels } => {
                let nd = fe.nodes[node];
                // The use and activate emblems (handler 4 and their children) belong to the
                // Items-tab entries, so the Quest tab leaves them out.
                if tab == 2 && (nd.handler == 4 || nd.parent.is_some_and(|p| fe.nodes[p].handler == 4)) {
                    return None;
                }
                let id = if let Some(k) = equip_icons.iter().position(|&c| c == node) {
                    Some(pc.items.view.equipped_ids.get(k).copied().unwrap_or(-1))
                } else if let Some(k) = cloak_icons.iter().position(|&c| c == node) {
                    Some(pc.items.view.cloak_ids.get(k).copied().unwrap_or(-1))
                } else if tab == 2 && nd.handler == 2 && (nd.arg as usize) < 20 {
                    // A cell past the owned quest items is empty: no icon. (The grid's 0 means
                    // empty, but item 0 is a real quest item, a note, so the id alone drew that
                    // note in every empty cell.)
                    if pc.items.view.grid_counts[nd.arg as usize] == 0 {
                        return None;
                    }
                    Some(pc.items.grid[nd.arg as usize])
                } else {
                    None
                };
                match id {
                    None => Some(Draw::Sprite { node, x, y, w, h, colour, texels }),
                    Some(id) => art_of(id).map(|a| {
                        if crate::envs::var_os("NEOPETS_TRACE_BE").is_some() {
                            println!("swap {node} -> art {a}: quad {w}x{h} texels {texels:?}, art node {}x{}", fe.nodes[a].width, fe.nodes[a].height);
                        }
                        Draw::Sprite { node: a, x, y, w, h, colour, texels }
                    }),
                }
            }
            d => Some(d),
        })
        .collect();
    // SPEC-0035 section 14.1: a cell with an owned count of 0 is hidden. The icon layer's
    // predicate (slot 2) is always 1, so the rule is applied here (R-0031).
    out.retain(|d| match d {
        Draw::Sprite { node, .. } => {
            let n = fe.nodes[*node];
            !(n.handler == 2 && pc.items.tab == 0 && (n.arg as usize) < 20 && pc.items.grid[n.arg as usize] == 0)
        }
        _ => true,
    });
    let mut nodes = Vec::new();
    fn walk(fe: &Frontend, n: usize, out: &mut Vec<usize>) {
        if fe.nodes[n].kind == 6 {
            out.push(n);
        }
        for c in fe.children(n) {
            walk(fe, c, out);
        }
    }
    if let Some(parent) = fe.nodes[g].parent {
        for c in fe.children(parent).into_iter().filter(|&c| c != g) {
            walk(fe, c, &mut nodes);
        }
    }
    // SPEC-0035 G.12: each cell whose owned count is above 1 shows the count, font 1, neutral
    // colour, centred on the icon centre x (its left edge not left of 16), baseline 8 under the
    // icon (icon top + 40).
    if tab == 0 {
        if let Some(font) = fe.fonts.get(1) {
            for (k, &n) in pc.items.view.grid_counts.iter().enumerate().filter(|&(_, &n)| n > 1) {
                let text = n.to_string().into_bytes();
                let w = font.measure(&text, 0) as f32;
                let (cx, top) = cell_place(k);
                out.push(Draw::Text { font: 1, text, spacing: 0, x: (cx - w / 2.0).round().max(16.0), y: top + 40.0, colour: [128, 128, 128, 128] });
            }
        }
    }
    // The name and description lines are the last two (the pair at (63, 388)).
    let pair = &nodes[nodes.len().saturating_sub(2)..];
    out.extend(pair.iter().zip(lines.iter()).filter_map(|(&n, text)| {
        let v = fe.values.get(&fe.nodes[n].data)?;
        let (x, y) = node_xy(fe, n);
        Some(Draw::Text { font: v.font as usize, text: text.clone(), spacing: v.spacing as i32, x, y, colour: v.colour })
    }));
    out
}

/// An item-screen cell's icon centre x and icon top (SPEC-0035 G.12: 51 apart from x 208; rows
/// at 141, 188, 237 and 286).
fn cell_place(k: usize) -> (f32, f32) {
    (208.0 + 51.0 * (k % 5) as f32, [141.0, 188.0, 237.0, 286.0][(k / 5).min(3)])
}

/// The menu buttons of the face-button icons (button_style.rs `face_index` order).
const FACE_BUTTONS: [u16; 4] = [CROSS, CIRCLE, SQUARE, TRIANGLE];

/// Whether a page's own items take the mouse: not play, the box host, the item screen, the
/// credits, the load and save pickers (their rows are the picker's), the book, the journal,
/// the game-over page or the map.
fn pointer_items(state: u16) -> bool {
    !matches!(state, 8..=11 | 18 | 21..=26 | 30)
}

/// The mouse's targets among a page's draws (this build, not in the original): each draw index
/// with what it stands for. A face-button icon and the labels and sprites beside it in its group
/// (each with the nearest icon on its left) are that button's prompt; a draw under one of a
/// generic page's items is that item; the Charms tab's Mote icons (where the panel puts them,
/// not the equipped-Mote overlays drawn with the same art) are those Motes; on the item screen,
/// journal and map a small picture at (within 8 of) the frame's left or right edge is the L2
/// or R2 arrow.
pub fn hits(fe: &Frontend, flow: &Flow, draws: &[Draw]) -> Vec<(usize, Hit)> {
    let state = fe.screens.get(flow.current).map_or(0xFFFF, |s| s.state);
    let node_of = |d: &Draw| match d {
        Draw::Sprite { node, .. } | Draw::Label { node, .. } => Some(*node),
        _ => None,
    };
    let face = |n: usize| fe.sprite(n).and_then(|s| crate::button_style::face_index(s.asset)).map(|k| FACE_BUTTONS[k]);
    // The icons: (draw index, parent, x, button).
    let icons: Vec<(usize, usize, f32, u16)> = draws
        .iter()
        .enumerate()
        .filter_map(|(i, d)| match d {
            Draw::Sprite { node, x, .. } => Some((i, fe.nodes[*node].parent?, *x, face(*node)?)),
            _ => None,
        })
        .collect();
    // A prompt group is small: its icons and their labels.
    let small = |p: usize| draws.iter().filter(|d| node_of(d).is_some_and(|n| fe.nodes[n].parent == Some(p))).count() <= 6;
    let list = if pointer_items(state) { items(fe, flow.current) } else { Vec::new() };
    let mut out = Vec::new();
    for (i, d) in draws.iter().enumerate() {
        let Some(n) = node_of(d) else { continue };
        if let Some(&(.., b)) = icons.iter().find(|ic| ic.0 == i) {
            out.push((i, Hit::Button(b)));
            continue;
        }
        let x = match d {
            Draw::Sprite { x, .. } | Draw::Label { x, .. } => *x,
            _ => 0.0,
        };
        let parent = fe.nodes[n].parent;
        let beside = icons.iter().filter(|ic| Some(ic.1) == parent && ic.2 <= x + 1.0 && small(ic.1)).max_by(|a, b| a.2.total_cmp(&b.2));
        if let Some(&(.., b)) = beside {
            out.push((i, Hit::Button(b)));
            continue;
        }
        if let Some(k) = list.iter().position(|&it| under(fe, n, it)) {
            out.push((i, Hit::Focus(k)));
            continue;
        }
        if state == 9 {
            if let (Draw::Sprite { x, y, .. }, Some(a)) = (d, mote_of(fe, n)) {
                let (nx, ny) = node_xy(fe, n);
                if (nx - x).abs() < 1.0 && (ny - y).abs() < 1.0 {
                    out.push((i, Hit::Mote(a)));
                    continue;
                }
            }
        }
        if matches!(state, 8..=10 | 25 | 30) {
            if let Draw::Sprite { x, w, .. } = d {
                if *w < 256.0 && *x <= 8.0 {
                    out.push((i, Hit::Button(L2)));
                } else if *w < 256.0 && x + w >= 504.0 {
                    out.push((i, Hit::Button(R2)));
                }
            }
        }
    }
    out
}

/// The Mote panel index of a node under a handler-16 node (its argument, 0 to 13).
fn mote_of(fe: &Frontend, n: usize) -> Option<u8> {
    let mut at = Some(n);
    while let Some(i) = at {
        let d = fe.nodes[i];
        if d.handler == 16 && d.arg < 14 {
            return Some(d.arg);
        }
        at = d.parent;
    }
    None
}

/// The mouse's fixed targets of a page, as canvas rects (x, y, w, h): what the page's picture
/// shows without a draw of its own. The item screen's three tabs and its L1 and R1 marks
/// (measured on the screen), the 20 cells of the Items and Quest-items tabs, and the Charms
/// tab's Mote places (each place's selection ring, whose art sits about 10 right and 12 below
/// the Mote it circles), so a Mote not owned and "No Mote" can be pointed at too.
pub fn zones(fe: &Frontend, flow: &Flow) -> Vec<([f32; 4], Hit)> {
    let state = fe.screens.get(flow.current).map_or(0xFFFF, |s| s.state);
    let mut out = Vec::new();
    if !(8..=10).contains(&state) {
        return out;
    }
    for (t, x) in [212.0, 287.0, 362.0].into_iter().enumerate() {
        out.push(([x, 81.0, 48.0, 43.0], Hit::Tab(t)));
    }
    out.push(([175.0, 103.0, 24.0, 20.0], Hit::Button(L1)));
    out.push(([424.0, 103.0, 24.0, 20.0], Hit::Button(R1)));
    if state != 9 {
        for k in 0..20 {
            let (cx, top) = cell_place(k);
            out.push(([cx - 25.0, top - 4.0, 50.0, 44.0], Hit::Cell(k)));
        }
        return out;
    }
    let Some(panel) = fe.key(0xC0) else { return out };
    let mut stack = vec![panel];
    while let Some(n) = stack.pop() {
        stack.extend(fe.children(n));
        let d = fe.nodes[n];
        if d.kind == 5 && d.handler == 15 && (d.arg < 14 || d.arg == 255) {
            if let Some(ring) = fe.children(n).into_iter().find(|&c| fe.nodes[c].kind == 1) {
                let (x, y) = node_xy(fe, ring);
                let (w, h) = (fe.nodes[ring].width as f32, fe.nodes[ring].height as f32);
                let (cx, cy) = (x + w / 2.0 - 10.0, y + h / 2.0 - 12.0);
                out.push(([cx - 20.0, cy - 20.0, 40.0, 40.0], Hit::Mote(d.arg)));
            }
        }
    }
    out
}

/// A node's canvas position: its offset plus its parents' up to an absolute node or the root
/// (the item screen's nodes have scale 1).
fn node_xy(fe: &Frontend, n: usize) -> (f32, f32) {
    let (mut x, mut y) = (0.0, 0.0);
    let mut at = Some(n);
    while let Some(i) = at {
        let d = fe.nodes[i];
        x += d.x as f32;
        y += d.y as f32;
        if d.absolute {
            break;
        }
        at = d.parent;
    }
    (x, y)
}

/// The book reader's page (SPEC-0035 6.1 rules 8 to 13): the flat page (paper and body, drawn
/// from the book's own glyphs) shown flat with its 448-wide spread centred on the canvas, and the
/// title in front-end font 0 centred on x 256 at baseline 40 in (112, 112, 2, 128). The page sheet
/// and its pictures are drawn by book_view.
pub fn book_draws(fe: &Frontend, flow: &Flow) -> Vec<Draw> {
    let mut out = Vec::new();
    let (true, Some(b)) = (flow.current == BOOK, flow.book.as_ref()) else { return out };
    let tw = fe.fonts.first().map_or(0, |f| f.measure(&b.book.title, 0));
    out.push(Draw::Text { font: 0, text: b.book.title.clone(), spacing: 0, x: (256.0 - tw as f32 / 2.0).trunc(), y: 40.0, colour: [112, 112, 2, 128] });
    out
}

/// A user's quest's words as the journal draws them: Latin-1 bytes (its fonts have the accented vowels), anything
/// past Latin-1 a question mark.
pub(crate) fn journal_bytes(t: &str) -> Vec<u8> {
    t.chars().map(|c| if c == '\n' { b'\n' } else { u8::try_from(u32::from(c)).unwrap_or(b'?') }).collect()
}

/// The journal title node's font (key 0x34).
pub(crate) fn title_font(fe: &Frontend) -> Option<usize> {
    fe.label(fe.key(0x34)?).filter(|l| l.font >= 0).map(|l| l.font as usize)
}

/// The objective node's font (key 0x33) and its line height.
pub(crate) fn objective_font(fe: &Frontend) -> Option<(usize, i32)> {
    let n = fe.key(0x33)?;
    let font = fe.label(n).filter(|l| l.font >= 0)?.font as usize;
    Some((font, fe.fonts.get(font).map_or(14, |f| f.line_height())))
}

/// The players' tag colours on the map (coop.rs tags; 128 is full), players 1 to 4.
const PLAYER_MAP_COLOURS: [[u8; 3]; 4] = [[58, 96, 128], [128, 64, 83], [70, 128, 70], [128, 115, 51]];

/// The map page's own parts (SPEC-0051 sections 4, 7 and 8): the hero marker (node key 26)
/// when the hero's area is shown, the icons (the children of the group node with key 210) at
/// their projected points with the cursor icon scaled by the integer pulse, the cursor icon's
/// label (font 2) 14 pixels above it, the overlay group (key 214) and the area name (font 0,
/// centred at x 256, baseline 40).
pub fn map_draws(fe: &Frontend, flow: &Flow) -> Vec<Draw> {
    let mut out = Vec::new();
    if !(MAPS..MAPS + mappage::AREAS).contains(&flow.current) {
        return out;
    }
    if flow.map.area == USER_AREA {
        return user_map_draws(fe, flow);
    }
    let area = (flow.current - MAPS) as i32;
    let d = &flow.map_data;
    // The cursor label is front-end font 2 (line height 14), the area name font 0 (R-0070).
    let (label_font, name_font) = (2usize, 0usize);
    let measure = |font: usize, t: &[u8]| fe.fonts.get(font).map_or(0, |f| f.measure(t, 0));
    // The marker first (section 7): node key 26, centred on its point, turned by the marker
    // angle with the 0.857142 factor on the C x term, its colour bytes the pulse's.
    let v = &flow.map_view;
    if v.hero_area == area {
        if let (Some((x, y)), Some(node)) = (mappage::project_exact(area, v.hero[0], v.hero[2]), fe.key(26)) {
            let c = mappage::marker_channel(flow.map.pulses.bright);
            let alpha = fe.sprite(node).map_or(128, |s| s.colour[3]);
            let angle = mappage::marker_angle(area, mappage::facing_angle(v.facing));
            out.push(Draw::Marker { node, x, y, angle, colour: [c, c, c, alpha] });
        }
        // The other players (this build's multiplayer): the same marker in each one's tag colour
        // (P1 blue, P2 pink, P3 green, P4 yellow), with its number above it.
        if let Some(node) = fe.key(26) {
            let alpha = fe.sprite(node).map_or(128, |s| s.colour[3]);
            for &(number, at, facing) in &v.others {
                let Some((x, y)) = mappage::project(area, at[0], at[2]) else { continue };
                let rgb = PLAYER_MAP_COLOURS[(number.max(1) - 1).min(3)];
                let angle = mappage::marker_angle(area, mappage::facing_angle(facing));
                out.push(Draw::Marker { node, x: x as f32, y: y as f32, angle, colour: [rgb[0], rgb[1], rgb[2], alpha] });
                let text = format!("P{number}").into_bytes();
                let w = fe.fonts.get(2).map_or(0, |f| f.measure(&text, 0));
                out.push(Draw::Text { font: 2, text, spacing: 0, x: (x - w / 2) as f32, y: (y - 18) as f32, colour: [rgb[0], rgb[1], rgb[2], 128] });
            }
        }
    }
    // The icons (section 4): the art of kind k is child k of the group node with key 210, drawn
    // centred on the projected point; the cursor icon scaled by the integer pulse.
    let arts: Vec<usize> = fe.key(210).map(|g| fe.children(g).into_iter().take(3).collect()).unwrap_or_default();
    for (k, icon) in flow.map.icons.iter().enumerate() {
        let Some((x, y)) = mappage::project(area, icon.x, icon.z) else { continue };
        let Some((fx, fy)) = mappage::project_exact(area, icon.x, icon.z) else { continue };
        let Some(&art) = arts.get(icon.kind as usize) else { continue };
        let nd = fe.nodes[art];
        let (w, h) = (nd.width.max(1) as f32, nd.height.max(1) as f32);
        let s = if k == flow.map.cursor { flow.map.pulses.scale as f32 / 4096.0 } else { 1.0 };
        let (dw, dh) = (w * s, h * s);
        let colour = fe.sprite(art).map_or([128; 4], |sp| sp.colour);
        out.push(Draw::Sprite { node: art, x: fx - dw / 2.0, y: fy - dh / 2.0, w: dw, h: dh, colour, texels: [w as u32, h as u32] });
        if k == flow.map.cursor {
            let label = match icon.target {
                Target::Quest(i) => d.quests.get(i).map(|q| q.title.clone()),
                Target::Treasure(i) => d.treasures.get(i).map(|t| t.name.clone()),
            };
            if let Some(text) = label {
                // Centred on x (half the width toward zero), at least x 16, baseline 14 above.
                let start = (x - measure(label_font, &text) / 2).max(16);
                out.push(Draw::Text { font: label_font, text, spacing: 0, x: start as f32, y: (y - 14) as f32, colour: d.label_colour });
            }
        }
    }
    // The overlay group (section 8): node key 214, every tick, draw offset (0, 0).
    if let Some(n) = fe.key(214) {
        let mut counter = 0;
        draw_node(fe, n, (0.0, 0.0, 1.0, 1.0), false, flow.focus, flow.pc(), &mut counter, &mut out);
        // The area-name node (key 215) has its text replaced by the page each tick: its stored
        // text is not drawn; the name is drawn below.
        let name_node = fe.key(215);
        out.retain(|d| !matches!(d, Draw::Label { node, .. } if Some(*node) == name_node));
    }
    // The area name: font 0, centred at x 256, baseline 40.
    if let Some(name) = d.names.get(area as usize) {
        let x = (256.0 - measure(name_font, name) as f32 / 2.0).trunc();
        out.push(Draw::Text { font: name_font, text: name.clone(), spacing: 0, x, y: 40.0, colour: d.name_colour });
    }
    out
}

/// A user's world's map page (docs/EDITOR-ROADMAP.md part 51) as the game draws an area's (SPEC-0051 sections 4, 7
/// and 8): the hero marker (and the other players'), the icons with the cursor's pulse and label, the overlay group
/// and the world's name; its picture is `user_map_picture`'s. The picture is straight down with world +x to the right
/// and +z down, so the marker's angle is the facing's with no yaw (`mappage::marker_angle` of no area).
fn user_map_draws(fe: &Frontend, flow: &Flow) -> Vec<Draw> {
    let mut out = Vec::new();
    let Some(u) = flow.user_map.as_ref() else { return out };
    let d = &flow.map_data;
    let (label_font, name_font) = (2usize, 0usize);
    let measure = |font: usize, t: &[u8]| fe.fonts.get(font).map_or(0, |f| f.measure(t, 0));
    let at = |x: f32, z: f32| neopets_sim::campaign::map_point(u.rect, x, z);
    let v = &flow.map_view;
    if let Some(node) = fe.key(26) {
        let alpha = fe.sprite(node).map_or(128, |s| s.colour[3]);
        let (x, y) = at(v.hero[0], v.hero[2]);
        let c = mappage::marker_channel(flow.map.pulses.bright);
        out.push(Draw::Marker { node, x, y, angle: mappage::marker_angle(-1, mappage::facing_angle(v.facing)), colour: [c, c, c, alpha] });
        for &(number, p, facing) in &v.others {
            let (x, y) = at(p[0], p[2]);
            let rgb = PLAYER_MAP_COLOURS[(number.max(1) - 1).min(3)];
            out.push(Draw::Marker { node, x, y, angle: mappage::marker_angle(-1, mappage::facing_angle(facing)), colour: [rgb[0], rgb[1], rgb[2], alpha] });
            let text = format!("P{number}").into_bytes();
            let w = measure(2, &text);
            out.push(Draw::Text { font: 2, text, spacing: 0, x: (x.round() as i32 - w / 2) as f32, y: y.round() - 18.0, colour: [rgb[0], rgb[1], rgb[2], 128] });
        }
    }
    let arts: Vec<usize> = fe.key(210).map(|g| fe.children(g).into_iter().take(3).collect()).unwrap_or_default();
    for (k, (p, kind, label)) in u.icons.iter().enumerate() {
        let (fx, fy) = at(p[0], p[1]);
        let Some(&art) = arts.get(*kind as usize) else { continue };
        let nd = fe.nodes[art];
        let (w, h) = (nd.width.max(1) as f32, nd.height.max(1) as f32);
        let s = if k == flow.map.cursor { flow.map.pulses.scale as f32 / 4096.0 } else { 1.0 };
        let (dw, dh) = (w * s, h * s);
        let colour = fe.sprite(art).map_or([128; 4], |sp| sp.colour);
        out.push(Draw::Sprite { node: art, x: fx - dw / 2.0, y: fy - dh / 2.0, w: dw, h: dh, colour, texels: [w as u32, h as u32] });
        if k == flow.map.cursor && !label.is_empty() {
            let (x, y) = (fx.round() as i32, fy.round() as i32);
            let start = (x - measure(label_font, label) / 2).max(16);
            out.push(Draw::Text { font: label_font, text: label.clone(), spacing: 0, x: start as f32, y: (y - 14) as f32, colour: d.label_colour });
        }
    }
    if let Some(n) = fe.key(214) {
        let mut counter = 0;
        draw_node(fe, n, (0.0, 0.0, 1.0, 1.0), false, flow.focus, flow.pc(), &mut counter, &mut out);
        let name_node = fe.key(215);
        out.retain(|d| !matches!(d, Draw::Label { node, .. } if Some(*node) == name_node));
    }
    let x = (256.0 - measure(name_font, &u.name) as f32 / 2.0).trunc();
    out.push(Draw::Text { font: name_font, text: u.name.clone(), spacing: 0, x, y: 40.0, colour: d.name_colour });
    out
}

/// A user's world's map page (part 51): the record's own area picture (a sprite of a background picture) taken out of
/// its draws and the world's picture put where it was.
pub fn user_map_picture(fe: &Frontend, flow: &Flow, draws: &mut Vec<Draw>) {
    if flow.current != MAPS || flow.map.area != USER_AREA {
        return;
    }
    let Some(u) = flow.user_map.as_ref() else { return };
    let picture = |d: &Draw| matches!(d, Draw::Sprite { node, .. } if fe.sprite(*node).and_then(|s| fe.assets.get(s.asset as usize)).is_some_and(|a| matches!(a, neopets_data::frontend::Asset::Picture(_))));
    let at = draws.iter().position(picture).unwrap_or(0);
    draws.retain(|d| !picture(d));
    draws.insert(at.min(draws.len()), Draw::Picture { path: u.picture.clone(), stamp: u.stamp, x: 0.0, y: 0.0, w: 512.0, h: 448.0 });
}

/// The title's campaign line (docs/EDITOR-ROADMAP.md part 51, this build's own): with a campaign in the user's levels
/// folder, which game New Game starts, under the page's items in front-end font 1, centred (brighter for the
/// campaign); Left or Right on New Game changes it.
pub fn campaign_draws(fe: &Frontend, flow: &Flow) -> Vec<Draw> {
    let Some(name) = flow.campaign_name.as_ref().filter(|_| flow.current == TITLE) else { return Vec::new() };
    let mut text = b"Left or Right: New Game starts ".to_vec();
    if flow.campaign_on {
        text.extend_from_slice(b"the campaign \"");
        text.extend_from_slice(name);
        text.extend_from_slice(b"\"");
    } else {
        text.extend_from_slice(b"the game's own");
    }
    let w = fe.fonts.get(1).map_or(0, |f| f.measure(&text, 0));
    let colour = if flow.campaign_on { [128, 128, 128, 128] } else { [96, 96, 96, 128] };
    vec![Draw::Text { font: 1, text, spacing: 0, x: (256.0 - w as f32 / 2.0).trunc(), y: 428.0, colour }]
}

/// The journal's rows (SPEC-0035 section 14.3) by the row drawer: quest rows (type 0 main, 1
/// side) with title and wrapped objective, treasure rows (type 2) with the name; the selected
/// row's bar pulsed. No row is drawn on the first pass. The arrows, the empty-list message and
/// the hints are not drawn (their nodes are not identified; R-0070).
/// Returns the draws, and each shown row's bar (its draw index) with the row (the mouse's
/// rows).
pub fn journal_rows(fe: &Frontend, flow: &Flow) -> (Vec<Draw>, Vec<(usize, usize)>) {
    let mut bars = Vec::new();
    let out = journal_rows_into(fe, flow, &mut bars);
    (out, bars)
}

fn journal_rows_into(fe: &Frontend, flow: &Flow, bars: &mut Vec<(usize, usize)>) -> Vec<Draw> {
    let mut out = Vec::new();
    if flow.current != JOURNAL || flow.pass == 0 {
        return out;
    }
    let node = |k: u32| fe.key(k);
    let (Some(left), Some(right), Some(bar), Some(icons), Some(title), Some(objective)) = (node(0xD3), node(0x37), node(0x36), node(0xDD), node(0x34), node(0x33)) else {
        return out;
    };
    let (Some(title_font), Some((text_font, line))) = (title_font(fe), objective_font(fe)) else { return out };
    let w = &flow.rows;
    let d = &flow.map_data;
    let sprite = |n: usize, p: f32, width: Option<f32>, colour: Option<[u8; 4]>| {
        let nd = fe.nodes[n];
        let width = width.unwrap_or(nd.width as f32);
        Draw::Sprite { node: n, x: nd.x as f32, y: nd.y as f32 + p, w: width, h: nd.height as f32, texels: [width.max(1.0) as u32, nd.height.max(1) as u32], colour: colour.unwrap_or_else(|| fe.sprite(n).map_or([128; 4], |s| s.colour)) }
    };
    let (lines, _) = flow.journal_lines(fe);
    let (laid, _, _) = mappage::layout(flow.map.journal.top, &lines, line);
    for l in laid {
        let Some(&row) = flow.map.rows.get(l.row) else { continue };
        let (kind, head, text): (usize, &[u8], &[u8]) = match row {
            Target::Quest(i) => d.quests.get(i).map_or((1, &b""[..], &b""[..]), |q| ((q.kind == 1) as usize, &q.title[..], &q.objective[..])),
            Target::Treasure(i) => (2, d.treasures.get(i).map_or(&b""[..], |t| &t.name[..]), &b""[..]),
        };
        let base: [u8; 3] = if kind == 0 { [222, 160, 1] } else { [155, 155, 129] };
        let colour = if l.row as i32 == flow.map.journal.cursor {
            let c = |v: u8| (v as f32 * flow.map.journal.pulse).round().clamp(0.0, 255.0) as u8;
            [c(base[0]), c(base[1]), c(base[2]), 128]
        } else {
            [base[0], base[1], base[2], 128]
        };
        let p = l.p as f32;
        out.push(sprite(left, p, None, None));
        out.push(sprite(right, p, None, None));
        out.push(sprite(bar, p, Some(w.bar_width), Some(colour)));
        bars.push((out.len() - 1, l.row));
        if let Some(&icon) = fe.children(icons).get(kind) {
            out.push(sprite(icon, p, None, None));
        }
        out.push(Draw::Text { font: title_font, text: head.to_vec(), spacing: 0, x: fe.nodes[title].x as f32, y: fe.nodes[title].y as f32 + p, colour: w.title_colour });
        let (ox, oy) = (fe.nodes[objective].x as f32, fe.nodes[objective].y as f32 + p);
        for (i, &(a, b)) in fe.wrap(text_font, text, w.wrap, 0).iter().take(l.lines).enumerate() {
            out.push(Draw::Text { font: text_font, text: text[a..b].to_vec(), spacing: 0, x: ox, y: oy + (line as usize * i) as f32, colour: w.text_colour });
        }
    }
    out
}

/// The slot picker's rows (sections 7.1 and 14.3): four rows by the journal row drawer, each at
/// offset p below the first; the cursor's row has its bar pulsed. Shown from the picker stage.
/// Returns the draws, and each shown row's bar (its draw index) with the row's slot (the
/// mouse's rows).
pub fn picker_rows(fe: &Frontend, flow: &Flow) -> (Vec<Draw>, Vec<(usize, usize)>) {
    let mut bars = Vec::new();
    let out = picker_rows_into(fe, flow, &mut bars);
    (out, bars)
}

fn picker_rows_into(fe: &Frontend, flow: &Flow, bars: &mut Vec<(usize, usize)>) -> Vec<Draw> {
    let mut out = Vec::new();
    if !matches!(flow.current, LOAD | SAVE) || !flow.picker.rows {
        return out;
    }
    let w = &flow.rows;
    let node = |k: u32| fe.key(k);
    let (Some(left), Some(right), Some(bar), Some(icons), Some(title), Some(objective)) =
        (node(0xD3), node(0x37), node(0x36), node(0xDD), node(0x34), node(0x33))
    else {
        return out;
    };
    let font_of = |n: usize| fe.label(n).filter(|l| l.font >= 0).map(|l| (l.font as usize, l.spacing as i32));
    // The fonts come from the two label bindings; the objective binding's spacing word (9990
    // on disc) is not a letter spacing, so both texts are drawn with spacing 0 (R-0019).
    let (Some((title_font, _)), Some((text_font, _))) = (font_of(title), font_of(objective)) else { return out };
    let (title_spacing, text_spacing) = (0, 0);
    let line = fe.fonts.get(text_font).map_or(14, |f| f.line_height());
    let sprite = |n: usize, p: f32, w0: Option<f32>, colour: Option<[u8; 4]>| {
        let d = fe.nodes[n];
        let width = w0.unwrap_or(d.width as f32);
        Draw::Sprite {
            node: n,
            x: d.x as f32,
            y: d.y as f32 + p,
            w: width,
            h: d.height as f32,
            texels: [width.max(1.0) as u32, d.height.max(1) as u32],
            colour: colour.unwrap_or_else(|| fe.sprite(n).map_or([128; 4], |s| s.colour)),
        }
    };
    // A row's text and the page offset after it, from the offset before it.
    let slots = &flow.picker.file.slots;
    let row = |k: usize, p: f32| {
        let (kind, line1, line2): (usize, &[u8], &[u8]) = match slots.get(k).filter(|s| !s.is_empty()) {
            None => (7, b"Empty", b""),
            Some(slot) => ((slot.tier() as i32 + 2).clamp(0, 7) as usize, slot.location(), slot.date()),
        };
        let lines = fe.wrap(text_font, line2, w.wrap, text_spacing);
        let limit = ((360.0 - (128.0 + p)) / line as f32).trunc() as i32 + 2;
        let shown = lines.len().min(limit.max(0) as usize);
        let next = p + 79f32.max(75.0 + line as f32 * shown as f32);
        (kind, line1, line2, lines, limit, shown, next)
    };
    // The page fits about four rows; with more slots (the Mods page's Extra save slots; the
    // original has four) the list starts at the earliest row that still keeps the cursor's row
    // on the page.
    let count = flow.slot_count().max(1);
    let cursor = flow.picker.cursor.min(count - 1);
    let fits = |first: usize| {
        let mut p = 0.0f32;
        for k in first..=cursor {
            p = row(k, p).6;
            if p >= 360.0 {
                return false;
            }
        }
        true
    };
    let first = (0..=cursor).find(|&f| fits(f)).unwrap_or(cursor);
    let mut p = 0.0f32;
    for k in first..count {
        let (kind, line1, line2, lines, limit, shown, next) = row(k, p);
        if next >= 360.0 {
            break;
        }
        let colour = if k == flow.picker.cursor {
            let c = |v: u8| (v as f32 * flow.picker.pulse).round().clamp(0.0, 255.0) as u8;
            [c(PICKER_BAR[0]), c(PICKER_BAR[1]), c(PICKER_BAR[2]), 128]
        } else {
            [PICKER_BAR[0], PICKER_BAR[1], PICKER_BAR[2], 128]
        };
        out.push(sprite(left, p, None, None));
        out.push(sprite(right, p, None, None));
        out.push(sprite(bar, p, Some(w.bar_width), Some(colour)));
        bars.push((out.len() - 1, k));
        if let Some(&icon) = fe.children(icons).get(kind) {
            out.push(sprite(icon, p, None, None));
        }
        let (tx, ty) = (fe.nodes[title].x as f32, fe.nodes[title].y as f32 + p);
        // With eight slots (this build) each row is numbered, so the scrolled list shows which
        // slot is which.
        let mut text = format!("{}. ", k + 1).into_bytes();
        text.extend_from_slice(line1);
        out.push(Draw::Text { font: title_font, text, spacing: title_spacing, x: tx, y: ty, colour: w.title_colour });
        let (ox, oy) = (fe.nodes[objective].x as f32, fe.nodes[objective].y as f32 + p);
        if limit != 0 {
            for (i, &(a, b)) in lines.iter().take(shown).enumerate() {
                out.push(Draw::Text { font: text_font, text: line2[a..b].to_vec(), spacing: text_spacing, x: ox, y: oy + (line as usize * i) as f32, colour: w.text_colour });
            }
        }
        p = next;
    }
    out
}

fn nearest_predicate(fe: &Frontend, n: usize, pc: Pc) -> i32 {
    let mut at = Some(n);
    while let Some(i) = at {
        if fe.nodes[i].handler >= 0 {
            return own_predicate(fe, i, pc);
        }
        at = fe.nodes[i].parent;
    }
    1
}

#[allow(clippy::too_many_arguments)]
fn draw_node(fe: &Frontend, n: usize, t: (f32, f32, f32, f32), focused: bool, focus: usize, pc: Pc, counter: &mut usize, out: &mut Vec<Draw>) {
    let node = fe.nodes[n];
    if node.kind != 4 && !mode_passes(fe, n, nearest_predicate(fe, n, pc), focused) {
        return;
    }
    let (px, py, psx, psy) = t;
    let (sx, sy) = (psx * node.scale_x as f32 / 4096.0, psy * node.scale_y as f32 / 4096.0);
    let (w, h) = (node.width as f32, node.height as f32);
    let x = px;
    let y = py;
    let mut child_focused = focused;
    match node.kind {
        1 => {
            if let Some(s) = fe.sprite(n) {
                out.push(Draw::Sprite { node: n, x, y, w: w * sx, h: h * sy, colour: s.colour, texels: [node.width.max(1) as u32, node.height.max(1) as u32] });
            }
        }
        2 => out.push(Draw::Label { node: n, x, y, scale: sx }),
        // A value-text node (section K): the map's Treasures numbers (variables 16 and 17) as
        // decimals in the record's font, spacing and colour; other variables are not drawn.
        6 => {
            if let Some(v) = fe.values.get(&node.data).filter(|v| v.gate != 0 && matches!(v.format, 0 | 1)) {
                let value = match v.variable {
                    16 => Some(pc.treasures.0),
                    17 => Some(pc.treasures.1),
                    _ => None,
                };
                // Format 0, variable 0 under element 0xBF: the item screens' Neopoints balance,
                // formatted each tick in 9 cells (SPEC-0023 sections 15 and 34).
                if v.variable == 0 && fe.key(0xBF).is_some_and(|b| under(fe, n, b)) {
                    out.push(Draw::Text { font: v.font as usize, text: neopets_sim::shop::number_field(pc.items.view.neopoints, 9), spacing: v.spacing as i32, x, y, colour: v.colour });
                }
                if let Some(value) = value {
                    out.push(Draw::Text { font: v.font as usize, text: value.to_string().into_bytes(), spacing: v.spacing as i32, x, y, colour: v.colour });
                }
            }
        }
        4 => {
            child_focused = *counter == focus;
            *counter += 1;
        }
        _ => {}
    }
    // Children: placed from this node's transform, row spacing over visible siblings.
    let children = fe.children(n);
    let mut visible_after_first = 0;
    for (i, &c) in children.iter().enumerate() {
        let cn = fe.nodes[c];
        let passes = cn.kind == 4 || mode_passes(fe, c, nearest_predicate(fe, c, pc), child_focused);
        if i > 0 && passes {
            visible_after_first += 1;
        }
        let rows = if i == 0 { 0 } else { visible_after_first };
        let (bx, by, bsx, bsy) = if cn.absolute { (0.0, 0.0, 1.0, 1.0) } else { (x, y, sx, sy) };
        let csx = bsx * cn.scale_x as f32 / 4096.0;
        let shift = match cn.align {
            1 => cn.width as f32 * csx / 2.0,
            2 => cn.width as f32 * csx,
            _ => 0.0,
        };
        // A slider knob (elements 0xCE to 0xD0) sits at the x the last apply wrote.
        let x0 = match (cn.key, pc.knobs) {
            (0xCE..=0xD0, Some(k)) => k[(cn.key - 0xCE) as usize] as f32,
            _ => cn.x as f32,
        };
        // Offsets are added in canvas pixels; scales multiply only drawn sizes, own and
        // inherited (SPEC-0035 J Node transform, corrected 2026-11-28: the offsets were scaled
        // by the ancestors' scales, which moved the item screen's second health badges and the
        // card page's black squares).
        let cx = bx + x0 - shift;
        let cy = by + cn.y as f32 + node.spacing as f32 * rows as f32;
        draw_node(fe, c, (cx, cy, bsx, bsy), child_focused, focus, pc, counter, out);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn options_rows_are_evenly_spaced() {
        // Report 349: Audio and Credits (the Controls item left out) and the five added rows sit
        // one step apart, the last row where it was (Credits one pitch down, then 0.66 pitches each).
        let (pitch, step) = (100.0, super::options_step(100.0, 2));
        assert!((step * 6.0 - (pitch + 5.0 * 0.66 * pitch)).abs() < 1e-3);
        assert!(step > 0.66 * pitch && step < pitch);
    }

    #[test]
    fn highlight_bar_animates() {
        // SPEC-0035 section 11: S 1, N 4, restart, D 2: frame 0 for two draws, then frames 1 to
        // 4, two draws each, for ever; the spinner (S 0, N 10, restart, D 2) loops 0 to 9.
        let mut st = [0, 0, 0, 1];
        let shown: Vec<i32> = (0..14).map(|_| {
            let f = st[0];
            super::sprite_step(&mut st, [1, 4, 0, 1, 0, 2]);
            f
        }).collect();
        assert_eq!(shown, [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 1, 1, 2, 2]);
        let mut st = [0, 0, 0, 1];
        let shown: Vec<i32> = (0..22).map(|_| {
            let f = st[0];
            super::sprite_step(&mut st, [0, 10, 0, 1, 0, 2]);
            f
        }).collect();
        assert_eq!(shown[18..], [9, 9, 0, 0]);
    }

    use super::*;
    use neopets_data::frontend::{Node, Page, Screen, Target};

    /// A two-screen front end: record 0 (state 0) and a title record 10 (state 12) whose page
    /// holds three items; item 1 targets record 11 (state none, back -1).
    fn fe() -> Frontend {
        let mut f = Frontend::default();
        let node = |kind: u8, parent: Option<usize>| Node { kind, parent, scale_x: 4096, scale_y: 4096, handler: -1, key: 0xFFFF, ..Node::default() };
        // 0: card root; 1: title container; 2: page root; 3, 4, 5: items; 6: options container.
        f.nodes = vec![node(0, None), node(0, None), node(3, Some(1)), node(4, Some(2)), node(4, Some(2)), node(4, Some(2)), node(0, None)];
        f.nodes[1].child = Some(2);
        f.nodes[2].child = Some(3);
        f.nodes[3].sibling = Some(4);
        f.nodes[4].sibling = Some(5);
        f.nodes[2].spacing = 31;
        f.screens = vec![Screen { node: Some(0), back: -2, state: 0 }; 31];
        f.screens[10] = Screen { node: Some(1), back: -2, state: 12 };
        f.screens[11] = Screen { node: Some(6), back: -1, state: 0xFFFF };
        f.screens[9] = Screen { node: Some(0), back: -2, state: 11 };
        f.screens[30] = Screen { node: Some(0), back: -2, state: 29 };
        f.screens[1] = Screen { node: Some(0), back: -2, state: 1 };
        f.pages.insert(2, Page { focus: 0, list: true });
        f.targets.insert(3, Target { target: -3, state: -1 });
        f.targets.insert(4, Target { target: 11, state: -1 });
        f
    }

    #[test]
    fn cloak_slots_items_tab_only() {
        // SPEC-0035 9c slots 8 and 9 and 14.1: with the cloak owned, the strip's body icon
        // (slot 9, argument 1) is hidden and the cloak group (slot 8) shown on the Items tab
        // only; on the Charms and Quest-items tabs the body icon stays shown (report 288).
        let mut pc = Pc::default();
        pc.items.view.cloak = true;
        let at = |pc: Pc, tab: usize| {
            let mut pc = pc;
            pc.items.tab = tab;
            (predicate(8, 0, pc), predicate(9, 1, pc), predicate(9, 0, pc))
        };
        assert_eq!(at(pc, 0), (1, 0, 1));
        assert_eq!(at(pc, 1), (0, 1, 1));
        assert_eq!(at(pc, 2), (0, 1, 1));
        pc.items.view.cloak = false;
        assert_eq!(at(pc, 0), (0, 1, 1));
    }

    #[test]
    fn quest_tab_cursor_vectors() {
        // SPEC-0035 section 14.1 vectors, n = 23: Down x4 from 0 gives 5, 10, 15, 0.
        let mut c = 0;
        let down = (false, true, false, false);
        let seq: Vec<usize> = (0..4).map(|_| { c = quest_move(c, 23, down); c }).collect();
        assert_eq!(seq, vec![5, 10, 15, 0]);
        // Right x3 gives 1, 2, 3; Up x5 then gives 18, 13, 8, 3, 18.
        let seq: Vec<usize> = (0..3).map(|_| { c = quest_move(c, 23, (false, false, false, true)); c }).collect();
        assert_eq!(seq, vec![1, 2, 3]);
        let seq: Vec<usize> = (0..5).map(|_| { c = quest_move(c, 23, (true, false, false, false)); c }).collect();
        assert_eq!(seq, vec![18, 13, 8, 3, 18]);
        // n = 7: from 6 Right gives 5, Left from 5 gives 6, Down from 6 gives 1, Up from 1 gives 6.
        assert_eq!(quest_move(6, 7, (false, false, false, true)), 5);
        assert_eq!(quest_move(5, 7, (false, false, true, false)), 6);
        assert_eq!(quest_move(6, 7, (false, true, false, false)), 1);
        assert_eq!(quest_move(1, 7, (true, false, false, false)), 6);
    }

    #[test]
    fn square_on_the_difficulty_row_asks_for_the_chart() {
        use crate::display as d;
        let f = fe();
        let mut flow = Flow::new(&f);
        flow.open_display(d::MULTI_PAGE);
        flow.display_tab = d::PLAYERS_TAB;
        flow.display_focus = d::DIFFICULTY_ROW;
        let ctx = Ctx::default();
        for _ in 0..3 {
            flow.tick(&f, 0, 0, &ctx);
        }
        flow.tick(&f, SQUARE, SQUARE, &ctx);
        assert_eq!(flow.display_requests, vec![(d::CHART_ROW, 1)]);
        // On another row Square changes nothing.
        flow.display_requests.clear();
        flow.display_focus = d::BUMP_ROW;
        flow.tick(&f, SQUARE, SQUARE, &ctx);
        assert!(flow.display_requests.is_empty());
    }

    #[test]
    fn credits_from_play_end_in_the_teardown() {
        // SPEC-0026 Credits from play: Cross and Triangle are ignored; the roll's end returns
        // the teardown and record 0 (CARD).
        let mut f = fe();
        f.screens[CREDITS] = Screen { node: Some(0), back: -1, state: 18 };
        let mut flow = Flow::new(&f);
        flow.credit_rows = vec![(Some(b"A".to_vec()), 0, 0), (None, 0, 0)];
        flow.credit_words = Some(neopets_sim::credits::Words { pitch: 24.0, slow: 1.0, fast: 1.5, ramp: 1.0 / 512.0, fade_top: 32, fade_bottom: 32, drop: -20, offset: 1 });
        flow.open_credits_from_play(&f);
        let ctx = Ctx::default();
        let mut out = None;
        for k in 0..2000 {
            let edge = if k % 50 == 10 { TRIANGLE | CIRCLE } else { 0 };
            out = flow.tick(&f, edge, edge, &ctx);
            if out.is_some() {
                break;
            }
            assert_eq!(flow.current, CREDITS, "pass {k}");
        }
        assert_eq!((out, flow.current, flow.credits_pending), (Some(Command::Quit), CARD, false));
    }

    #[test]
    fn start_up_reaches_the_title_after_the_logo_and_attract() {
        let f = fe();
        let mut flow = Flow::new(&f);
        let ctx = Ctx::default();
        let mut ticks = 0;
        while flow.current != TITLE && ticks < 1000 {
            flow.tick(&f, 0, 0, &ctx);
            ticks += 1;
        }
        // Card 1 pass, logo 301 passes, attract 300 passes on the first visit.
        assert_eq!(ticks, 1 + 301 + 300);
        assert_eq!(flow.movies, [0, 86]);
    }

    #[test]
    fn opening_movies_skipped_reach_the_title_without_them_at_start_up_only() {
        let f = fe();
        let mut flow = Flow::new(&f);
        flow.skip_opening = true;
        let ctx = Ctx::default();
        let mut ticks = 0;
        while flow.current != TITLE && ticks < 1000 {
            flow.tick(&f, 0, 0, &ctx);
            ticks += 1;
        }
        // Card 1 pass, logo 301 passes, the attract's one pass: no wait and no movies.
        assert_eq!((ticks, flow.movies.len()), (1 + 301 + 1, 0));
        // Bug report 453: with Skip, the title left alone stays on the title (no movies).
        for _ in 0..4000 {
            flow.tick(&f, 0, 0, &ctx);
        }
        assert_eq!((flow.current, flow.movies.len()), (TITLE, 0));
        // With Play, the title left idle comes back through the logo and the attract, whose
        // movies play.
        flow.skip_opening = false;
        let mut ticks = 0;
        while flow.current != LOGO && ticks < 1900 {
            flow.tick(&f, 0, 0, &ctx);
            ticks += 1;
        }
        assert_eq!(flow.current, LOGO);
        flow.set(&f, LOGO);
        let mut ticks = 0;
        while flow.current != TITLE && ticks < 1000 {
            flow.tick(&f, 0, 0, &ctx);
            ticks += 1;
        }
        assert_eq!(flow.movies, [0, 86]);
    }

    #[test]
    fn title_menu_moves_opens_and_starts() {
        let f = fe();
        let mut flow = Flow::new(&f);
        let ctx = Ctx::default();
        flow.set(&f, TITLE);
        // The generic step is off for the first two passes.
        flow.tick(&f, DOWN, 0, &ctx);
        assert_eq!(flow.focus, 0);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, DOWN, 0, &ctx);
        assert_eq!(flow.focus, 1);
        flow.tick(&f, UP, 0, &ctx);
        flow.tick(&f, UP, 0, &ctx);
        assert_eq!(flow.focus, 2, "Up wraps from the first item to the last");
        flow.tick(&f, DOWN, 0, &ctx);
        flow.tick(&f, DOWN, 0, &ctx);
        // Cross on item 1 opens record 11 (pushed); Triangle comes back.
        flow.tick(&f, CROSS, 0, &ctx);
        assert_eq!(flow.current, 11);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, TRIANGLE, 0, &ctx);
        assert_eq!((flow.current, flow.focus), (TITLE, 0), "back to the title, default focus");
        // New Game: focus 0, pass 5 or more, Cross.
        for _ in 0..5 {
            flow.tick(&f, 0, 0, &ctx);
        }
        assert_eq!(flow.tick(&f, CROSS, 0, &ctx), Some(Command::NewGame));
        assert_eq!(flow.current, PLAY);
    }

    #[test]
    fn a_game_is_under_the_pages_only_once_play_has_begun() {
        // The user's request of 2026-12-07: the title and its pages have black behind them, the
        // start world loaded under them or not; the pause page and the Options page from it don't.
        let mut f = fe();
        f.screens[PAUSE] = Screen { node: Some(6), back: -1, state: 7 };
        let mut flow = Flow::new(&f);
        let ctx = Ctx::default();
        assert!(!flow.game_on);
        flow.set(&f, TITLE);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, DOWN, 0, &ctx);
        flow.tick(&f, CROSS, 0, &ctx);
        assert_eq!((flow.current, flow.game_on), (11, false), "the title's Options page");
        flow.set(&f, PLAY);
        assert!(flow.game_on);
        flow.tick(&f, SELECT, SELECT, &ctx);
        assert_eq!((flow.current, flow.game_on), (PAUSE, true));
        flow.set(&f, OPTIONS);
        assert!(flow.game_on, "the pause page's Options page");
        flow.set(&f, TITLE);
        assert!(!flow.game_on, "back at the title after Quit");
    }

    #[test]
    fn select_pauses_and_resumes() {
        let mut f = fe();
        f.screens[PAUSE] = Screen { node: Some(6), back: -1, state: 7 };
        let mut flow = Flow::new(&f);
        let ctx = Ctx::default();
        flow.set(&f, PLAY);
        flow.tick(&f, SELECT, SELECT, &ctx);
        assert_eq!(flow.current, PAUSE);
        flow.tick(&f, SELECT, SELECT, &ctx);
        assert_eq!(flow.current, PLAY);
        // A game over takes play to the game-over page, and its end back to play.
        f.screens[GAME_OVER] = Screen { node: Some(6), back: -2, state: 26 };
        flow.tick(&f, 0, 0, &Ctx { game_over: true, ..Default::default() });
        assert_eq!(flow.current, GAME_OVER);
        flow.tick(&f, 0, 0, &Ctx { game_over: false, ..Default::default() });
        assert_eq!(flow.current, PLAY);
    }

    #[test]
    fn mouse_pointer_hovers_and_clicks() {
        let mut f = fe();
        f.screens[PAUSE] = Screen { node: Some(6), back: -1, state: 7 };
        let mut flow = Flow::new(&f);
        let ctx = Ctx::default();
        flow.set(&f, TITLE);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        // A hover moves the focus (cue 0x9A); an item past the list is not pointed at.
        flow.sounds.clear();
        flow.pointer = Some(Hit::Focus(2));
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!((flow.focus, flow.sounds.first().copied()), (2, Some(0x9A)));
        flow.pointer = Some(Hit::Focus(7));
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.focus, 2);
        // A click focuses and presses Cross: item 1 opens record 11.
        flow.pointer = Some(Hit::Focus(1));
        flow.pointer_press = true;
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.current, 11);
        // The back button: Triangle, Select on the pause page, Triangle in its quit box.
        assert_eq!(flow.back_button(), TRIANGLE);
        flow.pointer = Some(Hit::Button(TRIANGLE));
        flow.pointer_press = true;
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        flow.pointer = Some(Hit::Button(TRIANGLE));
        flow.pointer_press = true;
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.current, TITLE, "a clicked Triangle prompt goes back");
        flow.set(&f, PAUSE);
        assert_eq!(flow.back_button(), SELECT);
        flow.quit_box = true;
        assert_eq!(flow.back_button(), TRIANGLE);
    }

    #[test]
    fn quit_box() {
        let mut f = fe();
        f.screens[PAUSE] = Screen { node: Some(6), back: -1, state: 7 };
        let mut flow = Flow::new(&f);
        flow.messages = vec![neopets_data::design::Message { text: b"Quit?".to_vec(), labels: [Some(b"Quit".to_vec()), Some(b"Resume".to_vec())], colour: [128; 3] }; 27];
        let ctx = Ctx::default();
        flow.set(&f, PAUSE);
        // The box as the Quit item opens it (record 26).
        let open = |flow: &mut Flow| {
            flow.open_quit_box();
            while !flow.card.as_ref().is_some_and(|c| c.text.asking()) {
                flow.tick(&f, SQUARE, 0, &ctx);
            }
        };
        open(&mut flow);
        // Select is blocked while it is open.
        flow.tick(&f, SELECT, SELECT, &ctx);
        assert_eq!((flow.current, flow.quit_box), (PAUSE, true));
        // Triangle: cue 0x99 on the press; two passes later the box closes, the pause page stays.
        flow.sounds.clear();
        assert_eq!(flow.tick(&f, TRIANGLE, TRIANGLE, &ctx), None);
        assert_eq!((flow.quit_box, flow.sounds.clone()), (true, vec![0x99]));
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!((flow.current, flow.quit_box, flow.card.is_none()), (PAUSE, false, true));
        // Circle: cue 0x98, then the teardown command and record 0 two passes later.
        open(&mut flow);
        flow.sounds.clear();
        assert_eq!(flow.tick(&f, CIRCLE, CIRCLE, &ctx), None);
        assert_eq!(flow.sounds.clone(), vec![0x98]);
        assert_eq!(flow.tick(&f, 0, 0, &ctx), None);
        assert_eq!(flow.tick(&f, 0, 0, &ctx), Some(Command::Quit));
        assert_eq!((flow.current, flow.quit_box), (CARD, false));
    }

    #[test]
    fn box_host() {
        let mut f = fe();
        f.screens[BOX_HOST] = Screen { node: Some(0), back: -1, state: 23 };
        f.screens[PAUSE] = Screen { node: Some(6), back: -1, state: 7 };
        let mut flow = Flow::new(&f);
        flow.set(&f, PLAY);
        let busy = Ctx { box_busy: true, ..Default::default() };
        // A busy box takes play to the box host, where Select does not pause.
        flow.tick(&f, SELECT, SELECT, &busy);
        assert_eq!(flow.current, BOX_HOST);
        flow.tick(&f, SELECT, SELECT, &busy);
        assert_eq!(flow.current, BOX_HOST);
        // The box idle: back to play.
        flow.tick(&f, 0, 0, &Ctx::default());
        assert_eq!(flow.current, PLAY);
    }

    #[test]
    fn book_reader_flow() {
        let mut f = fe();
        f.screens[BOOK] = Screen { node: Some(0), back: -1, state: 24 };
        let mut flow = Flow::new(&f);
        flow.set(&f, PLAY);
        let open = Ctx { book_gate: true, book_index: Some(81), ..Default::default() };
        // The gate opens the reader; it waits while the book is not loaded (Cross does nothing).
        flow.tick(&f, 0, 0, &open);
        assert_eq!(flow.current, BOOK);
        assert_eq!(flow.tick(&f, CROSS, CROSS, &open), None);
        assert_eq!(flow.current, BOOK);
        // Loaded: the page timer steps each pass; Cross plays 0x9A, closes the book (cursor and
        // saved word) and returns to play.
        flow.book = Some(BookPage { index: 81, book: Default::default(), timer: neopets_sim::book::PageTimer::new(1.2, 0.12) });
        flow.tick(&f, 0, 0, &open);
        assert!((flow.book.as_ref().unwrap().timer.angle - 1.1856).abs() < 1e-5);
        flow.sounds.clear();
        assert_eq!(flow.tick(&f, CROSS, CROSS, &open), Some(Command::BookClose(true)));
        assert_eq!((flow.current, flow.sounds.clone(), flow.book.is_none()), (PLAY, vec![0x9A], true));
        // Triangle (from pass 2) closes the book as well.
        flow.tick(&f, 0, 0, &open);
        for _ in 0..2 {
            flow.tick(&f, 0, 0, &open);
        }
        flow.sounds.clear();
        assert_eq!(flow.tick(&f, TRIANGLE, TRIANGLE, &open), Some(Command::BookClose(true)));
        assert_eq!((flow.current, flow.sounds.clone()), (PLAY, vec![0x99]));
        flow.tick(&f, 0, 0, &open);
        assert_eq!(flow.current, BOOK);
        // No index: the reader leaves at once with no cue.
        flow.sounds.clear();
        assert_eq!(flow.tick(&f, 0, 0, &Ctx { book_gate: true, book_index: None, ..Default::default() }), Some(Command::BookClose(false)));
        assert_eq!((flow.current, flow.sounds.is_empty()), (PLAY, true));
    }

    #[test]
    fn map_and_journal_ring() {
        let mut f = fe();
        f.screens.resize(MAPS + mappage::AREAS, Screen { node: Some(0), back: 9, state: 30 });
        f.screens[JOURNAL] = Screen { node: Some(0), back: 9, state: 25 };
        f.screens[ITEMS] = Screen { node: Some(0), back: -2, state: 8 };
        let mut flow = Flow::new(&f);
        flow.map_data.quests = vec![mappage::Quest { start: 107, done: 108, stage: 1, scene: 9, title: b"Q".to_vec(), ..Default::default() }];
        flow.map_data.treasures = vec![mappage::Treasure { area: 9, ..Default::default() }];
        flow.map_view = MapView { hero_area: 9, flags: vec![107], maps: vec![0], ..Default::default() };
        let ctx = Ctx::default();
        flow.set(&f, PLAY);
        // D-pad Left in play with the shortcuts on: cue 0x9A and the hero area's map; its first
        // pass builds the quest icon, then the treasure icon.
        flow.tick(&f, 0, 0, &Ctx { dpad: LEFT, shortcuts: false, ..Default::default() });
        assert_eq!(flow.current, PLAY);
        flow.tick(&f, 0, 0, &Ctx { dpad: LEFT, shortcuts: true, ..Default::default() });
        assert_eq!((flow.current, flow.sounds.last()), (MAPS + 9, Some(&0x9A)));
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.map.icons.iter().map(|i| i.target).collect::<Vec<_>>(), vec![mappage::Target::Quest(0), mappage::Target::Treasure(0)]);
        // Up to the treasure; Cross opens the journal with it pending.
        flow.tick(&f, UP, 0, &ctx);
        assert_eq!(flow.map.cursor, 1);
        flow.sounds.clear();
        flow.tick(&f, CROSS, CROSS, &ctx);
        assert_eq!((flow.current, flow.sounds.clone()), (JOURNAL, vec![0x98]));
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!((flow.map.rows.len(), flow.map.journal.cursor), (2, 1));
        // Up to the quest row; Cross opens its area's map with the quest pending: cursor 0.
        flow.tick(&f, UP, 0, &ctx);
        flow.tick(&f, CROSS, CROSS, &ctx);
        assert_eq!(flow.current, MAPS + 9);
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.map.cursor, 0);
        // The ring: map L2 to the item screen; item L2 to the journal; journal R2 to the item
        // screen; item R2 to the map; map R2 to the journal; journal L2 to the map.
        flow.tick(&f, L2, L2, &ctx);
        assert_eq!(flow.current, ITEMS);
        flow.tick(&f, L2, L2, &ctx);
        assert_eq!(flow.current, JOURNAL);
        flow.tick(&f, R2, R2, &ctx);
        assert_eq!(flow.current, ITEMS);
        flow.tick(&f, R2, R2, &ctx);
        assert_eq!(flow.current, MAPS + 9);
        flow.tick(&f, R2, R2, &ctx);
        assert_eq!(flow.current, JOURNAL);
        flow.tick(&f, L2, L2, &ctx);
        assert_eq!(flow.current, MAPS + 9);
        // Select leaves the map for play; with no hero area D-pad Left stays in play.
        flow.tick(&f, SELECT, SELECT, &ctx);
        assert_eq!(flow.current, PLAY);
        flow.map_view.hero_area = -1;
        flow.tick(&f, 0, 0, &Ctx { dpad: LEFT, shortcuts: true, ..Default::default() });
        assert_eq!(flow.current, PLAY);
        // D-pad Right: the journal.
        flow.tick(&f, 0, 0, &Ctx { dpad: RIGHT, shortcuts: true, ..Default::default() });
        assert_eq!(flow.current, JOURNAL);
    }

    /// Run passes until the flow emits a command (or a limit).
    fn until(flow: &mut Flow, f: &Frontend, ctx: &Ctx, limit: usize) -> (Option<Command>, usize) {
        for n in 1..=limit {
            if let Some(c) = flow.tick(f, 0, 0, ctx) {
                return (Some(c), n);
            }
        }
        (None, limit)
    }

    /// Reveal the open card box and answer it (Circle 1 or Triangle 0), then the two passes.
    fn answer(flow: &mut Flow, f: &Frontend, ctx: &Ctx, circle: bool) {
        for _ in 0..400 {
            if flow.card.as_ref().is_some_and(|c| c.text.asking()) {
                break;
            }
            flow.tick(f, SQUARE, 0, ctx);
        }
        let b = if circle { CIRCLE } else { TRIANGLE };
        flow.tick(f, b, b, ctx);
        flow.tick(f, 0, 0, ctx);
        flow.tick(f, 0, 0, ctx);
    }

    #[test]
    fn load_and_save_pickers() {
        let mut f = fe();
        f.screens[LOAD] = Screen { node: Some(6), back: -1, state: 21 };
        f.screens[SAVE] = Screen { node: Some(6), back: -2, state: 22 };
        let ctx = Ctx::default();
        let mut flow = Flow::new(&f);
        flow.rows.pulse_max = 1.8;
        flow.messages = vec![neopets_data::design::Message { text: b"Message".to_vec(), labels: [Some(b"Yes".to_vec()), Some(b"No".to_vec())], colour: [128; 3] }; 27];
        flow.set(&f, TITLE);
        // The load screen: busy record 15 for 123 passes, then the read.
        flow.enter(&f, LOAD, &ctx);
        let (c, n) = until(&mut flow, &f, &ctx, 400);
        assert_eq!((c, n), (Some(Command::Scan), 124), "the busy box holds 3 + 120 passes first");
        assert_eq!(flow.card.as_ref().map(|c| c.record), None);
        // A missing file: record 14; Cancel load, then Yes on record 17 leaves.
        flow.scanned(None);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.card.as_ref().map(|c| c.record), Some(14));
        answer(&mut flow, &f, &ctx, false);
        assert_eq!(flow.card.as_ref().map(|c| c.record), Some(17));
        answer(&mut flow, &f, &ctx, true);
        assert_eq!(flow.current, TITLE);
        // With slots 1 and 3 filled the cursor starts on 1 and skips 2; Cross loads.
        let mut file = SaveFile::empty();
        file.slots[1].set_key(0, 11);
        file.slots[3].set_key(0, 602);
        flow.enter(&f, LOAD, &ctx);
        until(&mut flow, &f, &ctx, 400);
        flow.scanned(Some(file.clone()));
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!((flow.picker.stage, flow.picker.cursor, flow.picker.rows), (L_PICK, 1, true));
        flow.tick(&f, DOWN, 0, &ctx);
        assert_eq!(flow.picker.cursor, 3);
        assert_eq!(flow.tick(&f, CROSS, CROSS, &ctx), Some(Command::Load(3)));
        assert_eq!(flow.current, PLAY);
        // The save screen: opened at slot 0; Cross on filled slot 1 rebuilds it and asks
        // record 7; Yes holds busy record 5, then writes; a good write returns to play.
        flow.open_save(&f);
        assert_eq!(flow.tick(&f, 0, 0, &ctx), Some(Command::Scan));
        flow.scanned(Some(file.clone()));
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, DOWN, 0, &ctx);
        assert_eq!(flow.picker.cursor, 1);
        assert_eq!(flow.tick(&f, CROSS, CROSS, &ctx), Some(Command::Rebuild(1)));
        assert_eq!(flow.card.as_ref().map(|c| c.record), Some(7));
        answer(&mut flow, &f, &ctx, true);
        assert_eq!(flow.card.as_ref().map(|c| (c.record, c.busy)), Some((5, true)));
        let (c, _) = until(&mut flow, &f, &ctx, 400);
        assert_eq!(c, Some(Command::Write));
        flow.written(true);
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.current, PLAY);
        // An empty slot asks record 10; No scans again with the cursor kept.
        flow.open_save(&f);
        flow.tick(&f, 0, 0, &ctx);
        flow.scanned(Some(file.clone()));
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, DOWN, 0, &ctx);
        flow.tick(&f, DOWN, 0, &ctx);
        assert_eq!(flow.tick(&f, CROSS, CROSS, &ctx), Some(Command::Rebuild(2)));
        assert_eq!(flow.card.as_ref().map(|c| c.record), Some(10));
        answer(&mut flow, &f, &ctx, false);
        assert_eq!(flow.tick(&f, 0, 0, &ctx), Some(Command::Scan));
        assert_eq!(flow.picker.cursor, 2);
        // A failed write: record 6; Cancel save, then Yes on record 9 returns to play.
        flow.scanned(Some(file));
        flow.tick(&f, 0, 0, &ctx);
        flow.tick(&f, CROSS, CROSS, &ctx);
        answer(&mut flow, &f, &ctx, true);
        until(&mut flow, &f, &ctx, 400);
        flow.written(false);
        assert_eq!(flow.card.as_ref().map(|c| c.record), Some(6));
        answer(&mut flow, &f, &ctx, false);
        assert_eq!(flow.card.as_ref().map(|c| c.record), Some(9));
        answer(&mut flow, &f, &ctx, true);
        assert_eq!(flow.current, PLAY);
        // Triangle in the picker returns to play without writing.
        flow.open_save(&f);
        flow.tick(&f, 0, 0, &ctx);
        flow.scanned(None);
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.tick(&f, TRIANGLE, TRIANGLE, &ctx), None);
        assert_eq!(flow.current, PLAY);
    }

    #[test]
    fn option_rows() {
        // A page of three items with focus states 15 (Music), 14 (Invert) and 13 (Vibration).
        let mut f = fe();
        f.targets.insert(3, Target { target: -3, state: 15 });
        f.targets.insert(4, Target { target: -3, state: 14 });
        f.targets.insert(5, Target { target: -3, state: 13 });
        let ctx = Ctx::default();
        let mut flow = Flow::new(&f);
        flow.set(&f, TITLE);
        assert_eq!(flow.options.gains, [1.0; 3], "1.0 until the first apply");
        // The Music row applies on every pass, held or not: 0.75 from the defaults; held Right
        // adds 1.0 per pass.
        flow.tick(&f, 0, 0, &ctx);
        assert_eq!(flow.options.gains, [0.75; 3]);
        flow.held = RIGHT;
        for _ in 0..10 {
            flow.tick(&f, 0, 0, &ctx);
        }
        assert_eq!(flow.options.block.music, 85.0);
        flow.held = 0;
        // Focus 1 is the invert row: a Left press toggles Invert Left-Right (on at this build's
        // start, the user's choice: start_options).
        assert_eq!((flow.options.block.invert_lr, flow.options.invert.0), (1, true));
        flow.focus = 1;
        flow.tick(&f, LEFT, 0, &ctx);
        assert_eq!((flow.options.block.invert_lr, flow.options.invert.0), (0, false));
        // The Vibration row toggles once per press.
        flow.focus = 2;
        flow.tick(&f, RIGHT, 0, &ctx);
        assert_eq!(flow.options.block.vibration, 0);
        assert_eq!(flow.pc().words, [0, 0, 1]);
    }

    #[test]
    fn list_items_are_spaced_by_visible_rows() {
        let f = fe();
        let draws = draw_list(&f, TITLE, 0, Pc::default());
        assert!(draws.is_empty(), "items have no sprites here");
        let mut g = fe();
        for i in [3, 4, 5] {
            g.nodes[i].child = None;
        }
        // Give each item a sprite child.
        for (k, item) in [3usize, 4, 5].iter().enumerate() {
            let mut s = Node { kind: 1, parent: Some(*item), scale_x: 4096, scale_y: 4096, width: 10, height: 10, handler: -1, data: 1000 + k as u32, ..Node::default() };
            s.key = 0xFFFF;
            g.nodes.push(s);
            let at = g.nodes.len() - 1;
            g.nodes[*item].child = Some(at);
            g.sprites.insert(1000 + k as u32, neopets_data::frontend::Sprite { colour: [128; 4], ..Default::default() });
        }
        let ys: Vec<f32> = draw_list(&g, TITLE, 0, Pc::default())
            .iter()
            .filter_map(|d| match d {
                Draw::Sprite { y, .. } => Some(*y),
                _ => None,
            })
            .collect();
        assert_eq!(ys, vec![0.0, 31.0, 62.0]);
    }
}
