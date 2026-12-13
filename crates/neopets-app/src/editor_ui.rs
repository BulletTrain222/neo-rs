//! The level editor's panels, laid out as Unity lays out its editor (docs/LEVEL-EDITOR.md, "Unity's layout"): the
//! toolbar along the top, the Hierarchy on the left, the Inspector on the right, the Project along the bottom
//! (`level_add`) and a status bar under them, with the level in the middle under the Scene tab; and the camera's
//! Unity controls (`editor_view`) and the scene gizmo. A tool of this build, not part of the game.
//!
//! The panels are worked out here from their laid-out boxes (`ui_pointer`), not by Bevy's buttons, so that
//! NEOPETS_EDITOR_TEST's cursor clicks them as the mouse does.

use super::*;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::window::PrimaryWindow;

/// The Timeline, beside the Project along the bottom (part 31).
#[path = "timeline.rs"]
pub(crate) mod timeline;
/// The flag browser, a third tab along the bottom (part 49).
#[path = "flags_panel.rs"]
pub(crate) mod flags_panel;
/// The scroll bars of the Hierarchy, the Project's folders and tiles and the Inspector (bug report 407).
#[path = "scroll_bar.rs"]
pub(crate) mod scroll_bar;

pub(crate) const TOOLBAR_H: f32 = 34.0;
pub(crate) const TAB_H: f32 = 22.0;
pub(crate) const STATUS_H: f32 = 22.0;
/// The panels' sizes at first: the Hierarchy's width, the Inspector's and the Project's height. Their borders are
/// dragged to change them (report 379), and the sizes are kept in the editor's settings file (`panels W W H`).
pub(crate) const PANELS: [f32; 3] = [250.0, 320.0, 270.0];
/// The smallest each panel goes, and how much of the scene stays between them.
const PANELS_MIN: [f32; 3] = [150.0, 260.0, 120.0];
const SCENE_MIN: f32 = 200.0;
static PANEL_SIZE: [std::sync::atomic::AtomicU32; 3] = [const { std::sync::atomic::AtomicU32::new(0) }; 3];

fn panel(k: usize) -> f32 {
    match PANEL_SIZE[k].load(std::sync::atomic::Ordering::Relaxed) {
        0 => PANELS[k],
        bits => f32::from_bits(bits),
    }
}

pub(crate) fn set_panel(k: usize, v: f32) {
    PANEL_SIZE[k].store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// The Hierarchy's width.
pub(crate) fn hier_w() -> f32 {
    panel(0)
}

/// The Inspector's width.
pub(crate) fn insp_w() -> f32 {
    panel(1)
}

/// The Project's (and the Timeline's) height.
pub(crate) fn proj_h() -> f32 {
    panel(2)
}

/// Where border `k` (0 the Hierarchy's right, 1 the Inspector's left, 2 the Project's top) dragged to `cursor` puts
/// its panel's size in a window of `size`, the others as they are (`sizes`): each panel keeps its smallest, and the
/// scene keeps some room.
pub(crate) fn border_to(k: usize, cursor: Vec2, size: Vec2, sizes: [f32; 3]) -> f32 {
    let want = match k {
        0 => cursor.x,
        1 => size.x - cursor.x,
        _ => size.y - STATUS_H - cursor.y,
    };
    let room = match k {
        0 => size.x - sizes[1] - SCENE_MIN,
        1 => size.x - sizes[0] - SCENE_MIN,
        _ => size.y - STATUS_H - TOOLBAR_H - TAB_H - SCENE_MIN / 2.0,
    };
    want.min(room).max(PANELS_MIN[k]).round()
}

/// The settings file's `panels W W H` line (report 379), read when the editor opens.
pub(crate) fn read_panels(text: &str) {
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if let ["panels", rest @ ..] = w.as_slice() {
            for (k, v) in rest.iter().take(3).enumerate() {
                if let Ok(v) = v.parse::<f32>() {
                    set_panel(k, v.max(PANELS_MIN[k]));
                }
            }
        }
    }
}

/// The panels' sizes kept in the settings file, its other lines as they were.
fn save_panels() {
    if super::scripted() {
        return;
    }
    let file = crate::level_add::SETTINGS_FILE;
    let old = std::fs::read_to_string(file).unwrap_or_default();
    let mut s = String::new();
    for line in old.lines().filter(|l| l.split_whitespace().next() != Some("panels")) {
        s.push_str(line);
        s.push('\n');
    }
    if s.is_empty() {
        s.push_str("# The level editor's own settings (this build's, not the game's).\n");
    }
    s += &format!("panels {} {} {}\n", hier_w(), insp_w(), proj_h());
    let _ = std::fs::create_dir_all("private").and_then(|_| std::fs::write(file, s));
}

/// A sum of the panels' sizes (how many of each) and pixels: where a part placed by them goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lin {
    hier: f32,
    insp: f32,
    proj: f32,
    px: f32,
}

impl Lin {
    fn at(&self) -> f32 {
        self.hier * hier_w() + self.insp * insp_w() + self.proj * proj_h() + self.px
    }
}

/// The Hierarchy's width and `px` more.
pub(crate) fn by_hier(px: f32) -> Lin {
    Lin { hier: 1.0, insp: 0.0, proj: 0.0, px }
}

/// The Inspector's width and `px` more.
pub(crate) fn by_insp(px: f32) -> Lin {
    Lin { hier: 0.0, insp: 1.0, proj: 0.0, px }
}

/// The Project's height and `px` more.
pub(crate) fn by_proj(px: f32) -> Lin {
    Lin { hier: 0.0, insp: 0.0, proj: 1.0, px }
}

/// A part of the editor's panels whose edges or size follow the panels' sizes (report 379): `dock_panels` puts them
/// there again when a border is dragged.
#[derive(Component, Clone, Copy, Default)]
pub(crate) struct Docked {
    pub(crate) left: Option<Lin>,
    pub(crate) right: Option<Lin>,
    pub(crate) bottom: Option<Lin>,
    pub(crate) width: Option<Lin>,
    pub(crate) height: Option<Lin>,
}

/// The docked parts moved when the panels' sizes change.
pub fn dock_panels(mut nodes: Query<(&Docked, &mut Node)>, mut seen: Local<[f32; 3]>) {
    let now = [hier_w(), insp_w(), proj_h()];
    if *seen == now {
        return;
    }
    *seen = now;
    for (d, mut n) in &mut nodes {
        let n = &mut *n;
        for (want, val) in [(d.left, &mut n.left), (d.right, &mut n.right), (d.bottom, &mut n.bottom), (d.width, &mut n.width), (d.height, &mut n.height)] {
            if let Some(l) = want {
                *val = px(l.at());
            }
        }
    }
}

/// The resize arrows over a panel's border, and while one is dragged (report 379).
pub fn border_cursor(mut commands: Commands, ed: Res<Editor>, ui: Res<EditorUi>, windows: Query<Entity, With<PrimaryWindow>>, mut was: Local<Option<bool>>) {
    let k = ui.border.or(match ui.under {
        Some(Hit::Border(k)) => Some(k),
        _ => None,
    });
    let want = k.filter(|_| ed.open).map(|k| k == 2);
    if *was == want {
        return;
    }
    *was = want;
    let Some(w) = windows.iter().next() else { return };
    let icon = match want {
        Some(true) => bevy::window::SystemCursorIcon::RowResize,
        Some(false) => bevy::window::SystemCursorIcon::ColResize,
        None => bevy::window::SystemCursorIcon::Default,
    };
    commands.entity(w).insert(bevy::window::CursorIcon::from(icon));
}
const ROW_H: f32 = 20.0;
/// The Hierarchy's rows made (more than a tall window shows).
const ROWS: usize = 60;
/// The event actions the Inspector shows.
const ACTS: usize = 8;
/// How many tests the Inspector shows for an event.
const TESTS: usize = 4;
/// The conversation lines the Inspector shows.
const NODES: usize = 10;
/// The quest steps the Inspector lists (part 49; more can be typed in the level file).
const STEPS: usize = 10;

// Unity's dark theme.
pub(crate) const BG: Color = Color::srgb(0.22, 0.22, 0.22);
pub(crate) const STRIP: Color = Color::srgb(0.157, 0.157, 0.157);
pub(crate) const TOOLBAR: Color = Color::srgb(0.098, 0.098, 0.098);
pub(crate) const TAB: Color = Color::srgb(0.235, 0.235, 0.235);
pub(crate) const FIELD: Color = Color::srgb(0.165, 0.165, 0.165);
pub(crate) const BUTTON: Color = Color::srgb(0.345, 0.345, 0.345);
pub(crate) const BUTTON_HOVER: Color = Color::srgb(0.404, 0.404, 0.404);
pub(crate) const BUTTON_ON: Color = Color::srgb(0.275, 0.376, 0.486);
pub(crate) const SELECTED: Color = Color::srgb(0.173, 0.365, 0.529);
pub(crate) const ROW_HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.07);
pub(crate) const TEXT: Color = Color::srgb(0.77, 0.77, 0.77);
pub(crate) const DIM: Color = Color::srgb(0.54, 0.54, 0.54);
pub(crate) const EDGE: Color = Color::srgb(0.10, 0.10, 0.10);
/// A field being typed into.
pub(crate) const TYPING: Color = Color::srgb(0.20, 0.30, 0.42);
/// A button that does nothing now (Undo with nothing to undo), and its words.
pub(crate) const DISABLED: Color = Color::srgb(0.25, 0.25, 0.25);
pub(crate) const DISABLED_TEXT: Color = Color::srgb(0.42, 0.42, 0.42);

pub(crate) fn font(size: f32) -> TextFont {
    TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }
}

const HELP: &str = "Scene view, as in Unity\n\
  Hold the right mouse button to look around, and fly with W A S D (E and Q up and down, Shift faster)\n\
  Middle button drag pans; Alt + left drag orbits; Alt + right drag or the wheel zooms; F frames what is picked\n\
  The arrow keys move the camera; the gizmo at the top right turns the view to look along an axis\n\
Tools: Q hand (the left button pans), W move, E rotate, R scale; Z Pivot or Center, X Global or Local; Ctrl snaps\n\
Picking: click a thing; Shift or Ctrl + click adds or lets one go; drag a box to pick everything in it\n\
  (Shift adds to what is picked, Ctrl takes away)\n\
Hierarchy: click picks, Ctrl + click adds, Shift + click picks a run, double-click frames; + makes pieces;\n\
  Ctrl+G groups what is picked, rows dragged onto a group go in it, F2 renames; H and L at a row's left hide it in\n\
  the view or lock it there; the Scene bar's Layers hide each kind; the search takes words (hidden, locked too)\n\
Events: an event area is a green outline (click an edge to pick it; a click inside goes through). In the Inspector,\n\
  + adds what it does when the hero walks in: a text, show or hide a thing added, set or clear a flag, or a warp\n\
  (the kind button changes it); they run in order, a text waiting for its box to close\n\
Inspector: click a number to type it (Tab goes to the next, Enter sets it, Esc leaves it); drag an X, Y or Z\n\
  label to slide its number (Shift faster, Alt finer); the box by the name hides the thing or shows it again\n\
  A button that steps through choices (a look, the music, a size) steps on at a click and back at a right click\n\
Project: pick a folder and a tile; double-click it, or drag it into the scene, to add it; A searches; a tile's\n\
  star keeps it in Favourites; a right click names it (a model, scenery, character, effect, plant or texture:\n\
  `stone well tags well, stone`, kept in names.txt; the search finds names and tags; an item's right click is a\n\
  favourite); All folders searches every folder, Solid and World filter\n\
  the tiles, Recent has what you placed last, Stamp places the picked tile at each click in the view (Esc stops)\n\
Keys: Delete hides or removes, G drops to the floor, Ctrl+D duplicates, Ctrl+Z and Ctrl+Y undo and redo,\n\
  [ and ] turn what is picked a quarter, M measures (click two places), H shows hidden things,\n\
  Ctrl+P plays from here (Ctrl+P or Insert comes back), Insert closes the editor\n\
  The level's own models and scenery: Ctrl+D, Ctrl+C and Save as prefab copy them as your own pieces;\n\
  the Inspector's Favourite puts any model, scenery piece, character or item picked in Favourites\n\
File (toolbar): each change is written as you make it; Save (Ctrl+S) also keeps a version to come back to\n\
  (Revert to saved, Saved versions); Open (Ctrl+O) lists your worlds and the game's; Save as (Ctrl+Shift+S)\n\
  copies one of your worlds as a new one; AI live link lets an AI's MCP server see this window, pick, frame and\n\
  play-test here (this computer only, with a key kept in the levels folder; off until you turn it on)\n\
Grid: the Scene bar's Grid draws it, its step button sets the step moves snap to, Snap makes moves and turns snap\n\
  without Ctrl (Ctrl then lets them go free), its turn button sets the turns' step. Several picked: a number typed\n\
  sets it on all of them; the Inspector's Arrange lines them up, spaces them out, or makes copies in a row\n\
Kits: the Project's Kits folder has each world's walls, floors, roofs, fences, stairs and rocks (found by their\n\
  shapes); a kit piece is solid by its box, and moved near another kit piece it snaps to it, corner to corner or\n\
  edge to edge (rocks don't snap)\n\
  ([ and ] turn it a quarter; the Inspector's Kit turns snapping off)";

/// A search box that can have the keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Search {
    Hierarchy,
    Project,
}

/// One of the panels.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pane {
    Toolbar,
    SceneBar,
    Hierarchy,
    Inspector,
    Project,
    Status,
    Menu,
    Help,
    Timeline,
    /// A panel's border, dragged to size it (report 379).
    Border,
}

/// The + menu, in its order: each entry's words and what it makes. A new kind of piece is one more entry here (the menu,
/// the check that keeps it open while it is clicked, and its hover colour all read this).
const CREATE_MENU: &[(&str, Hit)] = &[
    ("Box (a solid)", Hit::CreateBox),
    ("Ramp (a solid)", Hit::CreateRamp),
    ("Cylinder (a solid)", Hit::CreateCylinder),
    ("Steps (a solid)", Hit::CreateSteps),
    ("Invisible wall", Hit::CreateWall),
    ("Save point", Hit::CreateSave),
    ("Door", Hit::CreateDoor),
    ("Area exit (a walk-in door)", Hit::CreateExit),
    ("Map icon", Hit::CreateMapIcon),
    ("Chest", Hit::CreateChest),
    ("Dig site", Hit::CreateDig),
    ("Breakable", Hit::CreateBreak),
    ("Hill", Hit::CreateHill),
    ("Cliff, cave or tunnel", Hit::CreateRock),
    ("Ground paint", Hit::CreatePaint),
    ("Water", Hit::CreateWater),
    ("Cut out floors and walls", Hit::CreateCut),
    ("Boss fight", Hit::CreateBoss),
    ("Lamp", Hit::CreateLamp),
    ("Haze zone", Hit::CreateHazeZone),
    ("Light zone", Hit::CreateLightZone),
    ("Music zone", Hit::CreateMusicZone),
    ("Falls", Hit::CreateFall),
    ("Camera", Hit::CreateCamera),
    ("Walking path", Hit::CreatePath),
    ("Event area (box)", Hit::CreateEventBox),
    ("Event area (cylinder)", Hit::CreateEventCylinder),
    ("Event (talk, pickup, ...)", Hit::CreateEventWhen),
    ("Entry point", Hit::CreatePoint),
    ("Conversation (talk)", Hit::CreateTalk),
    ("Quest (journal)", Hit::CreateQuest),
    ("Enemy spawner", Hit::CreateSpawner),
    ("Shop", Hit::CreateShop),
    ("Hazard", Hit::CreateHazard),
    ("Effect", Hit::CreateEffect),
    ("Mover (lift, turntable, door)", Hit::CreateMover),
    ("Prize wheel", Hit::CreateGame(0)),
    ("Time trial", Hit::CreateGame(1)),
    ("Find game", Hit::CreateGame(2)),
    ("Targets", Hit::CreateGame(3)),
    ("Delivery", Hit::CreateGame(4)),
    ("Petpet shrine (Mortog yard)", Hit::CreateGame(5)),
    ("Ladder", Hit::CreateClimb(0)),
    ("Climb wall", Hit::CreateClimb(1)),
    ("Climb ceiling", Hit::CreateClimb(2)),
    ("Ledge", Hit::CreateClimb(3)),
    ("Grab line", Hit::CreateClimb(4)),
    ("Rope Gun anchor", Hit::CreateClimb(5)),
    ("Book station", Hit::CreateBook),
    ("Sign", Hit::CreateSign),
    ("Mode (minigame camera and controls)", Hit::CreateMode),
    ("Push block", Hit::CreatePuzzle(0)),
    ("Pressure plate", Hit::CreatePuzzle(1)),
    ("Hit switch", Hit::CreatePuzzle(2)),
    ("Turning statue", Hit::CreatePuzzle(3)),
    ("Gate (switches open it)", Hit::CreatePuzzle(4)),
    ("Reaction object", Hit::CreatePuzzle(5)),
    ("Paste  Ctrl+V", Hit::ClipPaste),
    ("Group the picked  Ctrl+G", Hit::CreateGroup),
    ("New world", Hit::CreateWorld),
    ("New world on this land", Hit::CreateLand),
    ("Editable copy of this world", Hit::CreateCopy),
    ("Campaign: start in this world", Hit::CampaignStart),
    ("Campaign: add this world", Hit::CampaignWorld),
    ("Map picture of this world (plays)", Hit::MapPicture),
];

/// Part 64: the toolbar's File menu, as Unity's: worlds made, opened, saved, copied, put back and brought in or out.
const FILE_MENU: &[(&str, Hit)] = &[
    ("New world", Hit::CreateWorld),
    ("New world on this land", Hit::CreateLand),
    ("Editable copy of this world", Hit::CreateCopy),
    ("Open world...  Ctrl+O", Hit::FileOpen),
    ("Save  Ctrl+S", Hit::FileSave),
    ("Save as new world  Ctrl+Shift+S", Hit::FileSaveAs),
    ("Revert to saved", Hit::FileRevert),
    ("Saved versions...", Hit::FileVersions),
    ("Export world file", Hit::FileExport),
    ("Import world file...", Hit::FileImport),
    // Part 70: its words say whether it is on (`Txt::LiveLink`).
    ("AI live link", Hit::FileLiveLink),
    // Part 78: its words say how the last run went (`Txt::WorldTests`).
    ("Run this world's tests", Hit::FileTests),
    // Part 86: the campaign's quest map (quest_map_view.rs).
    ("Quest map", Hit::FileQuestMap),
];

/// Whether a hit is an entry of the + menu.
fn in_create_menu(h: Hit) -> bool {
    CREATE_MENU.iter().any(|(_, m)| *m == h)
}

/// A part of the panels the mouse can click.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Hit {
    Pane(Pane),
    /// Bug report 407: a list's scroll bar (its track; the thumb is found on it by where the mouse is).
    Bar(scroll_bar::Bar),
    /// Part 64: the toolbar's File menu and its own entries (`FILE_MENU`).
    File,
    FileOpen,
    FileSave,
    FileSaveAs,
    FileRevert,
    FileVersions,
    FileExport,
    FileImport,
    /// Part 70: the AI live link turned on or off (`live_link::switch`).
    FileLiveLink,
    /// Part 78: the world's tests run in the background (`world_tests::start`).
    FileTests,
    FileQuestMap,
    /// A panel's border (0 the Hierarchy's, 1 the Inspector's, 2 the Project's), dragged to size it (report 379).
    Border(usize),
    Tool(Tool),
    Pivot,
    Space,
    Play,
    /// Play here, where the camera looks, and Play from the picked entry point (part 37).
    PlayHere,
    PointPlay,
    Step,
    Help,
    Close,
    Hidden,
    Ids,
    Create,
    CreateBox,
    CreateRamp,
    CreateEventBox,
    CreateEventCylinder,
    HierSearch,
    Row(usize),
    /// A Hierarchy row's eye (hidden in the editor's view), lock (not picked in the Scene view) and fold boxes; the
    /// scene bar's Layers button, its menu's Show all and its row k; the + menu's group of the pick (part 43).
    Eye(usize),
    Lock(usize),
    Fold(usize),
    Layers,
    LayersAll,
    Layer(usize),
    CreateGroup,
    Active,
    Reset,
    /// The Inspector's X, Y or Z label before number i (dragged to slide it), and the number itself.
    Label(usize),
    Value(usize),
    Floor,
    Copy,
    Delete,
    /// The clipboard, a prefab of the pieces picked and the world exported (part 33).
    ClipCopy,
    ClipCut,
    ClipPaste,
    PrefabSave,
    WorldExport,
    ProjSearch,
    Folder(usize),
    Tile(usize),
    /// The Project bar's All folders, Solid, World and Stamp buttons, and the World list's rows (part 44; `level_add`
    /// works them and colours them).
    Proj(crate::level_add::ProjHit),
    /// The picked event's trigger button, its target's number, how often it runs; its test k's kind, first value,
    /// switch (a comparison, set-or-clear or a quest's state), second value and remove button; and the add button.
    EvShape,
    EvOnce,
    EvTarget,
    TestKind(usize),
    TestA(usize),
    TestOp(usize),
    TestB(usize),
    TestDel(usize),
    TestAdd,
    /// The + menu's event with no area and entry point.
    CreateEventWhen,
    CreatePoint,
    /// The + menu's new world; the World section's name, ground, sky and start buttons (a user's own world, nothing
    /// picked).
    CreateWorld,
    /// The + menu's new world on the current world's land, with its characters and items (docs/EDITOR-ROADMAP.md part
    /// 26).
    CreateLand,
    /// Part 102: an editable copy of the world of the game the editor is in (its script kept, its characters brought in).
    CreateCopy,
    WorldName,
    WorldGround,
    WorldSky,
    WorldStart,
    /// The + menu's conversation; the Talk section's character, how often, a line's words and its remove button, and
    /// the add button (docs/EDITOR-ROADMAP.md part 27).
    CreateTalk,
    TalkWho,
    TalkOnce,
    NodeLine(usize),
    NodeDel(usize),
    NodeAdd,
    /// The + menu's quest; the Quest section's step k's words and its remove button, and the add button (part 49).
    CreateQuest,
    StepLine(usize),
    StepDel(usize),
    StepAdd,
    /// Its action k's kind button, first and second values and remove button; and the add button.
    ActKind(usize),
    ActA(usize),
    ActB(usize),
    ActDel(usize),
    ActAdd,
    /// The + menu's walking path; the Path section's look, width, ends, and its add and remove buttons; a character's
    /// path; the World section's music; the picked thing's name (typed to rename it).
    CreatePath,
    PathLook,
    PathWidth,
    PathLoop,
    PathAdd,
    PathDel,
    Walks,
    Emerge,
    OwnWays,
    WorldMusic,
    WorldLight,
    WorldHaze,
    /// Part 102: whether a world on a land keeps the land's own script (`base PACK script`).
    WorldScript,
    /// The World section's sun and ambient light, typed (part 52).
    WorldSun,
    Rename,
    /// The + menu's invisible wall, and the Solid section's "Drawn in the game".
    CreateWall,
    SolidSeen,
    /// The + menu's save point, door and chest; the Door section's way (a point or an entry), world, point or entry
    /// and prompt; the Chest section's look (back, on), what it gives and its two numbers.
    CreateSave,
    CreateDoor,
    CreateExit,
    CreateMapIcon,
    CampaignStart,
    CampaignWorld,
    MapPicture,
    CreateChest,
    CreateDig,
    DoorBy,
    DoorWorld,
    DoorWhere,
    DoorPrompt,
    ChestBack,
    ChestOn,
    ChestGives,
    ChestA,
    ChestB,
    /// The + menu's breakable, hill and water; the Chest section's "Once" (for a breakable); the Hill
    /// section's shape; the Water section's kind and where the hero comes back.
    CreateBreak,
    CreateHill,
    CreateWater,
    CreateCut,
    BreakOnce,
    HillShape,
    WaterKind,
    WaterBack,
    WaterLook,
    /// The Water section's flow (part 52).
    WaterFlow,
    CutBack,
    /// The + menu's camera; the Camera section's field of view, Align with view and View through it.
    CreateCamera,
    CamFov,
    PointSound,
    CamAlign,
    CamView,
    /// The + menu's boss fight; the Boss fight section's boss, reach, way back and things.
    CreateBoss,
    BossFight,
    BossNear,
    BossBack,
    BossKit,
    /// The Chest section's camera shots (a chest's) and the breakable it comes after (a breakable's).
    ChestShot,
    ChestShot2,
    BreakAfter,
    /// A breakable's element (part 47).
    BreakElement,
    /// The + menu's lamp, haze zone and falls; the Looks section's settings (typed as the file has them).
    CreateLamp,
    CreateHazeZone,
    /// The + menu's light zone (docs/EDITOR-ROADMAP.md part 52).
    CreateLightZone,
    CreateMusicZone,
    CreateSpawner,
    CreateShop,
    CreateHazard,
    CreateEffect,
    CreateMover,
    /// The + menu's book station and sign (part 50).
    CreateBook,
    CreateSign,
    /// The + menu's mode (part 87).
    CreateMode,
    /// The + menu's minigames (part 39), by `GAME_WORDS`' order.
    CreateGame(u8),
    /// The + menu's climbing pieces (part 46), by `level_editor::CLIMB_KINDS`' order.
    CreateClimb(u8),
    /// A puzzle piece (part 53), by its place in `PUZZLE_WORDS`.
    CreatePuzzle(u8),
    CreateFall,
    LookSettings,
    GridShown,
    NavShown,
    GridStep,
    Snap,
    Angle,
    Measure,
    Align(usize),
    Spread(usize),
    Copies,
    /// The + menu's cylinder, steps, rock and ground paint; the Solid section's shape, the Cut section's two
    /// switches and the Paint section's look and edge.
    CreateCylinder,
    CreateSteps,
    CreateRock,
    CreatePaint,
    SolidShape,
    CutObjects,
    CutBoxes,
    PaintLook,
    PaintEdge,
    /// The toolbar's Undo and Redo; the Model section's Solid (an added model or scenery copy); a Project tile's star.
    Undo,
    Redo,
    ModelSolid,
    /// The Model section's Kit: kit snapping on or off (part 56).
    KitSnap,
    /// The Model section's Favourite (report 405): the picked thing put in the Project panel's Favourites or taken out.
    Favourite,
    Star(usize),
    /// The animation names' and Try boxes (the Character section's and the World section's hero's; part 31).
    Anim(AnimBox),
    /// The Timeline's parts (timeline.rs).
    Tl(timeline::TlHit),
    /// The flag browser's parts (flags_panel.rs, part 49).
    Fl(flags_panel::FlHit),
    /// The Terrain section's and the Scene bar's sculpting buttons (part 32).
    Sculpt(SculptHit),
    /// The Plants section's and the Scene bar's plant brush buttons (part 36).
    Plant(PlantHit),
    /// The Textures section's and the Scene bar's texture brush buttons (part 40).
    Texture(TextureHit),
}

/// A texture brush button: painting on or off, the look (a floor look in turn; the Project's Ground textures folder
/// picks a disc world's), the floor's own look (it takes the layers away), the repeat, the size and the strength.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TextureHit {
    On,
    Look,
    Floor,
    Repeat,
    Size,
    Strength,
}

/// A plant brush button: painting on or off, the plant (the Project's Plants folder picks it), the brush's size,
/// density, spacing and scales.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PlantHit {
    On,
    Pick,
    Size,
    Density,
    Apart,
    Scale,
}

/// A sculpting button: sculpting on or off, a brush (`Brush::ALL`), the size, the strength, the terrain's spacing, and
/// the sculpted ground taken away.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SculptHit {
    On,
    Brush(usize),
    Size,
    Strength,
    Spacing,
    Flat,
}

/// A text the panels keep up to date.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Txt {
    Pivot,
    Space,
    Hidden,
    Search,
    Row(usize),
    /// A Hierarchy row's eye, lock and fold marks; the Layers button's words and its menu's row k (part 43).
    Eye(usize),
    Lock(usize),
    Fold(usize),
    Layers,
    Layer(usize),
    Name,
    Kind,
    About,
    Value(usize),
    Note,
    Counts,
    EvShape,
    EvOnce,
    EvTarget,
    TestKind(usize),
    TestA(usize),
    TestOp(usize),
    TestB(usize),
    WorldName,
    WorldGround,
    WorldSky,
    ActKind(usize),
    ActA(usize),
    ActB(usize),
    PathLook,
    PathWidth,
    PathLoop,
    PathPoints,
    Walks,
    Emerge,
    OwnWays,
    WorldMusic,
    WorldLight,
    WorldHaze,
    WorldScript,
    /// Part 102: what the land's script does (`script_info`), under the Script row.
    WorldScriptList,
    WorldSun,
    SolidSeen,
    DoorBy,
    DoorWorld,
    DoorWhere,
    DoorWhereLabel,
    DoorPrompt,
    ChestLook,
    ChestGives,
    ChestA,
    ChestALabel,
    ChestB,
    ChestTitle,
    BreakOnce,
    HillShape,
    WaterKind,
    WaterBack,
    WaterLook,
    /// The Water section's flow (part 52).
    WaterFlow,
    CutBack,
    CamFov,
    PointSound,
    BossFight,
    BossNear,
    BossBack,
    BossKit,
    ChestShot,
    ChestShot2,
    BreakAfter,
    BreakElement,
    LookTitle,
    LookSettings,
    GridStep,
    Angle,
    Copies,
    ArrangeHelp,
    LookHelp,
    SolidShape,
    CutObjects,
    CutBoxes,
    PaintLook,
    PaintEdge,
    Undo,
    Redo,
    ModelSolid,
    ModelHelp,
    KitSnap,
    /// The Model section's heading, name, world, size and Favourite (report 405).
    ModelHead,
    ModelName,
    ModelFrom,
    ModelSize,
    Favourite,
    TalkWho,
    TalkOnce,
    NodeNum(usize),
    NodeLine(usize),
    StepNum(usize),
    StepLine(usize),
    Anim(AnimBox),
    /// The animations a character (false) or the hero (true) has.
    AnimHas(bool),
    /// A sculpting button's words, and the Terrain section's help.
    Sculpt(SculptHit),
    SculptHelp,
    /// A plant brush button's words, and the Plants section's help.
    Plant(PlantHit),
    PlantHelp,
    /// A texture brush button's words, and the Textures section's help.
    Texture(TextureHit),
    TextureHelp,
    /// Part 70: the File menu's AI live link, on or off.
    LiveLink,
    /// Part 78: the File menu's world tests, and how the last run went.
    WorldTests,
}

/// A part shown, hidden or moved.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Bit {
    Row(usize),
    Menu,
    /// Part 64: the File menu.
    FileMenu,
    /// The Layers menu and its row k (part 43).
    LayerMenu,
    LayerRow(usize),
    Help,
    Marquee,
    Axis(usize),
    Persp,
    /// Shown only while something is picked.
    Picked,
    /// The tick in the Inspector's box.
    Check,
    /// The Event section (while an event area is picked), its ticks, its action rows, a row's second value (not
    /// for a text) and the empty list's words.
    Event,
    TargetRow,
    World,
    /// The Terrain section (nothing picked, in a world of the user's with a flat floor; part 32).
    Terrain,
    /// The Plants section (nothing picked, or plants; part 36).
    Plants,
    /// The Textures section (nothing picked, in a world of the user's with a flat floor; part 40).
    Textures,
    TestRow(usize),
    TestEmpty,
    ActRow(usize),
    ActB(usize),
    ActEmpty,
    /// The Path section (a path or one of its points picked) and the Character section (an added character picked).
    Path,
    Walks,
    /// The Transform's Rotation and Scale rows (not for a path's point, which has a place only).
    TurnSize,
    /// The Solid section (a box or ramp of the user's picked).
    Solid,
    /// The Door and Chest sections, and the chest's number rows (none for nothing; the count for an item only).
    Door,
    Chest,
    ChestA,
    ChestB,
    /// The Chest section's "Once" row (a breakable's), the Hill and Water sections, and the deep water's row.
    BreakOnce,
    Hill,
    Water,
    WaterBack,
    Cut,
    /// The Camera section.
    Camera,
    /// A point's section (its looping sound).
    Point,
    /// The Boss fight section.
    Boss,
    /// The Chest section's camera rows (a chest's; the second while the first is one of the level's cameras) and
    /// its After row (a breakable's).
    ChestShot,
    ChestShot2,
    BreakAfter,
    BreakElement,
    /// The Looks section (a lamp, a haze zone or falls picked), and its Looks like row (falls only).
    Looks,
    Arrange,
    Many,
    Copies,
    FallLook,
    /// The Paint section.
    Paint,
    /// The Model section (since report 405: any model, scenery piece, character or item picked, the level's own too),
    /// its Solid row (an added model or scenery copy) and its Kit row (a model or scenery piece).
    Model,
    ModelOwn,
    ModelKit,
    /// The Talk section (a conversation picked), its line rows and the empty list's words.
    Talk,
    NodeRow(usize),
    NodeEmpty,
    /// The Quest section (a quest picked, part 49), its step rows and the empty list's words.
    Quest,
    StepRow(usize),
    StepEmpty,
}

/// One of the picked event area's values that can be typed: its flag test's number, or action k's first or second.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EvField {
    WorldName,
    /// The user's world's sun and ambient (part 52).
    WorldSun,
    /// The picked thing's name, and the picked path's width.
    Name,
    PathWidth,
    /// The picked camera's field of view.
    CamFov,
    PointSound,
    /// The picked lamp's, haze zone's or fall's settings.
    LookSettings,
    Copies,
    /// The picked door's world and its point or entry; the picked chest's item or NeoPoints, and the item's count.
    DoorWorld,
    DoorWhere,
    ChestA,
    ChestB,
    Target,
    TestA(usize),
    TestB(usize),
    A(usize),
    B(usize),
    /// The picked conversation's character (or townsfolk's name) and its line k (typed whole).
    TalkWho,
    Node(usize),
    Anim(AnimBox),
    /// A Hierarchy row's name typed in place (part 43): the piece's or the group's with this id.
    RowName(u32),
    /// The picked quest's step k (typed whole), and a note of the flag browser's: a story flag's (by its number) or
    /// listed value k's (part 49).
    Step(usize),
    FlagNote(u32),
    ValueNote(usize),
}

/// The boxes for animations' names (`animname` lines) and for trying one: a character's (the picked one's) and the
/// hero's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AnimBox {
    Names,
    Try,
    HeroNames,
    HeroTry,
}

/// A Hierarchy row's icon.
#[derive(Component)]
pub(crate) struct Icon(usize);

/// The Hierarchy's rows' box (how many fit).
#[derive(Component)]
pub(crate) struct HierList;

/// A Hierarchy row's fold box, icon and name, set in by how deep in the groups it is (part 43).
#[derive(Component)]
pub(crate) struct Indent(usize);

/// The note shown while playing from the editor.
#[derive(Component)]
pub struct PlayHint;

/// What a Hierarchy row is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    World,
    Object,
    Scenery,
    Model,
    Character,
    Item,
    Solid,
    Event,
    Path,
    /// The game's own pieces: save points, doors, chests and breakables.
    Game,
    /// Hills and water.
    Land,
    /// Cameras.
    Camera,
    /// A group of the Hierarchy (part 43).
    Group,
}

impl Kind {
    fn color(self) -> Color {
        match self {
            Kind::World => Color::srgb(0.85, 0.85, 0.85),
            Kind::Object => Color::srgb(0.55, 0.62, 0.72),
            Kind::Scenery => Color::srgb(0.62, 0.52, 0.38),
            Kind::Model => Color::srgb(0.35, 0.60, 0.90),
            Kind::Character => Color::srgb(0.90, 0.58, 0.25),
            Kind::Item => Color::srgb(0.90, 0.80, 0.30),
            Kind::Solid => Color::srgb(0.62, 0.60, 0.56),
            Kind::Event => EVENT_COLOR,
            Kind::Path => Color::srgb(0.85, 0.70, 0.45),
            Kind::Game => crate::level_editor::GAME_COLOR,
            Kind::Land => crate::level_editor::LAND_COLOR,
            Kind::Camera => crate::level_editor::CAMERA_COLOR,
            Kind::Group => Color::srgb(0.35, 0.78, 0.72),
        }
    }
}

pub(crate) struct Row {
    sel: Option<Sel>,
    /// A group's row (part 43; `sel` is None): its id.
    group: Option<u32>,
    name: String,
    kind: Kind,
    hidden: bool,
    /// How deep it is: the world 0, its things 1, a group's things one more than the group.
    depth: usize,
    /// Hidden in the editor's view, and locked there (part 43): Some(true) its own, Some(false) a group's it is in
    /// (or, hidden, its kind's layer).
    hide: Option<bool>,
    lock: Option<bool>,
    /// A group's (or a kind of the world's own things'): folded shut, and holds something.
    shut: bool,
    has: bool,
    /// The row over a kind of the world's own things (0 placed objects, 1 characters, 2 scenery pieces): a click
    /// folds it.
    own: Option<u8>,
    /// One of the world's own characters (not a piece: the editor doesn't move them): where it is, which a click looks
    /// at.
    look: Option<[f32; 3]>,
}

impl Row {
    fn thing(sel: Sel, name: String, kind: Kind, hidden: bool, depth: usize) -> Row {
        Row { sel: Some(sel), name, hidden, ..Row::head(kind, depth) }
    }

    /// A row of `kind` with nothing picked by it yet.
    fn head(kind: Kind, depth: usize) -> Row {
        Row { sel: None, group: None, name: String::new(), kind, hidden: false, depth, hide: None, lock: None, shut: false, has: false, own: None, look: None }
    }
}

/// Whether the Hierarchy's row over kind `k` of the world's own things is folded (`Row::own`): the scenery pieces start
/// folded, the others open.
fn own_shut(ed: &Editor, k: usize) -> bool {
    ed.own_fold.get(k).copied().unwrap_or(false) != (k == 2)
}

/// A Hierarchy row held down (part 43): the pieces or the group it drags, where it was pressed, whether it has moved
/// far enough to be a drag, and the click that waits for the release (a row picked with others: a click without a
/// drag picks it alone).
pub(crate) struct RowDrag {
    ids: Vec<u32>,
    from: Vec2,
    moving: bool,
    click: Option<(usize, bool, bool)>,
}

/// The Layers (part 43): each kind of piece's word (`level_edit::layer_word`) and its name in the menu.
pub(crate) const LAYER_NAMES: &[(&str, &str)] = &[
    ("model", "Models"),
    ("scenery", "Scenery copies"),
    ("character", "Characters"),
    ("item", "Items"),
    ("solid", "Solids"),
    ("event", "Events"),
    ("talk", "Talks"),
    ("point", "Entry points"),
    ("path", "Walking paths"),
    ("savepoint", "Save points"),
    ("door", "Doors"),
    ("chest", "Chests"),
    ("dig", "Dig sites"),
    ("breakable", "Breakables"),
    ("boss", "Boss fights"),
    ("spawner", "Enemy spawners"),
    ("shop", "Shops"),
    ("hazard", "Hazards"),
    ("hill", "Hills and rocks"),
    ("paint", "Ground paint"),
    ("water", "Water"),
    ("cut", "Cuts"),
    ("plants", "Plants"),
    ("camera", "Cameras"),
    ("lamp", "Lamps"),
    ("hazezone", "Haze zones"),
    ("lightzone", "Light zones"),
    ("musiczone", "Music zones"),
    ("fall", "Falls"),
    ("effect", "Effects"),
];

/// The Layers menu's rows: the kinds the level has or the view hides, in `LAYER_NAMES`' order, with how many of each.
pub(crate) fn layer_list(ed: &Editor) -> Vec<(&'static str, &'static str, usize)> {
    LAYER_NAMES
        .iter()
        .map(|(w, n)| (*w, *n, ed.edits.pieces.values().filter(|p| neopets_sim::level_edit::layer_word(p) == *w).count()))
        .filter(|(w, _, n)| *n > 0 || ed.layers_hidden.contains(*w))
        .collect()
}

/// An Inspector number slid by dragging its label: from where, the place and edits it started from.
struct Scrub {
    field: Field,
    sel: Sel,
    x0: f32,
    start: Place,
    before: Edits,
    moved: bool,
}

/// The camera's drags, as Unity's scene view has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Pan,
    Orbit,
    Zoom,
}

#[derive(Resource, Default)]
pub struct EditorUi {
    /// The window's size and the cursor in it (logical pixels; NEOPETS_EDITOR_TEST's cursor in a test).
    pub(crate) size: Vec2,
    pub(crate) cursor: Option<Vec2>,
    /// The panel under the cursor, and the part of it.
    pub(crate) over: Option<Pane>,
    pub(crate) under: Option<Hit>,
    /// The camera has the mouse this frame (a pan, orbit or zoom, or the scene gizmo clicked).
    pub(crate) busy: bool,
    view: Option<(View, MouseButton, Vec2)>,
    /// The Hierarchy: its rows, the first shown and how many fit, its search, the start of a Shift+click run, the
    /// last click (for a double one) and the main pick last seen (kept in view when it changes).
    rows: Vec<Row>,
    top: usize,
    fit: usize,
    filter: String,
    anchor: Option<Sel>,
    last_click: Option<(f32, Sel)>,
    /// A search box's last click, for a double one (report 380).
    search_click: Option<f32>,
    /// The panel border being dragged (report 379).
    pub(crate) border: Option<usize>,
    seen: Option<Sel>,
    /// The + menu is open.
    menu: bool,
    /// Part 64: the File menu is open.
    file_menu: bool,
    scrub: Option<Scrub>,
    /// The Layers menu is open; a Hierarchy row held (to drag it onto a group); a group row's last click (for a
    /// double one, which renames it) (part 43).
    layers_menu: bool,
    row_drag: Option<RowDrag>,
    last_group: Option<(f32, u32)>,
    /// Bug report 407: the lists' scroll bars (where each list is, and the thumb held).
    pub(crate) bars: scroll_bar::Bars,
}

/// The Inspector's number i (0 to 8): Position, Rotation and Scale, each X, Y and Z. Unity's Rotation X is the turn
/// about X (the pitch, `Place::turn[1]`) and Y the turn about Y (the heading, `turn[0]`).
fn field_of(i: usize) -> Field {
    let k = i % 3;
    match i / 3 {
        0 => Field::At(k),
        1 => Field::Turn([1, 0, 2][k]),
        _ => Field::Size(k),
    }
}

/// A number as a field shows it: to three places, without the zeros after them.
pub(crate) fn number(v: f32) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_string() } else { s.to_string() }
}

/// A button of the panels.
fn button(ui: &mut ChildSpawnerCommands, label: &str, hit: Hit, txt: Option<Txt>) {
    ui.spawn((
        Node { padding: UiRect::axes(px(8), px(2)), margin: UiRect::right(px(3)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), align_items: AlignItems::Center, ..default() },
        BackgroundColor(BUTTON),
        BorderColor::all(EDGE),
        hit,
    ))
    .with_children(|b| {
        let mut t = b.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
        if let Some(txt) = txt {
            t.insert(txt);
        }
    });
}

/// A Hierarchy row's small box with a mark in it: its eye, lock or fold box (part 43).
fn row_mark(row: &mut ChildSpawnerCommands, hit: Hit, txt: Txt, w: f32) {
    row.spawn((Node { width: px(w), height: px(16), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(Color::NONE), hit)).with_children(|b| {
        b.spawn((Text::default(), font(11.0), TextColor(DIM), TextLayout::no_wrap(), txt));
    });
}

/// A panel's tab strip, with its one tab.
pub(crate) fn tab_strip(ui: &mut ChildSpawnerCommands, title: &str) {
    ui.spawn((Node { height: px(TAB_H), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, ..default() }, BackgroundColor(STRIP))).with_children(|s| {
        s.spawn((Node { height: px(TAB_H - 3.0), padding: UiRect::horizontal(px(12)), align_items: AlignItems::Center, ..default() }, BackgroundColor(TAB))).with_children(|t| {
            t.spawn((Text::new(title), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
        });
    });
}

/// A text field (a search box, or a number).
fn field(ui: &mut ChildSpawnerCommands, width: Option<f32>, hit: Hit, txt: Txt) {
    ui.spawn((
        Node {
            width: width.map_or(Val::Auto, px),
            flex_grow: if width.is_none() { 1.0 } else { 0.0 },
            height: px(18),
            min_width: px(0),
            padding: UiRect::horizontal(px(4)),
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        BackgroundColor(FIELD),
        BorderColor::all(EDGE),
        hit,
    ))
    .with_children(|f| {
        f.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), txt));
    });
}

/// The panels, made when the editor opens (the Project is `level_add`'s) and taken away when it closes
/// (`EditorPanel`).
pub(crate) fn spawn(commands: &mut Commands) {
    let pane = |p: Pane| (Hit::Pane(p), EditorPanel, GlobalZIndex(5005));
    let abs = |left: Option<f32>, right: Option<f32>, top: Option<f32>, bottom: Option<f32>| Node {
        position_type: PositionType::Absolute,
        left: left.map_or(Val::Auto, px),
        right: right.map_or(Val::Auto, px),
        top: top.map_or(Val::Auto, px),
        bottom: bottom.map_or(Val::Auto, px),
        ..default()
    };
    // The toolbar: the tools and their settings, Play and Step, and the help and Close.
    commands
        .spawn((
            Node { height: px(TOOLBAR_H), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect::horizontal(px(6)), ..abs(Some(0.0), Some(0.0), Some(0.0), None) },
            BackgroundColor(TOOLBAR),
            pane(Pane::Toolbar),
        ))
        .with_children(|bar| {
            let group = || Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() };
            bar.spawn(group()).with_children(|g| {
                button(g, "File", Hit::File, None);
                g.spawn(Node { width: px(12), ..default() });
                for (t, label) in [(Tool::Hand, "Hand Q"), (Tool::Move, "Move W"), (Tool::Rotate, "Rotate E"), (Tool::Scale, "Scale R")] {
                    button(g, label, Hit::Tool(t), None);
                }
                g.spawn(Node { width: px(12), ..default() });
                button(g, "", Hit::Pivot, Some(Txt::Pivot));
                button(g, "", Hit::Space, Some(Txt::Space));
                g.spawn(Node { width: px(12), ..default() });
                button(g, "Undo  Ctrl+Z", Hit::Undo, Some(Txt::Undo));
                button(g, "Redo  Ctrl+Y", Hit::Redo, Some(Txt::Redo));
            });
            bar.spawn(group()).with_children(|g| {
                button(g, "Play  Ctrl+P", Hit::Play, None);
                button(g, "Play here", Hit::PlayHere, None);
                button(g, "Step", Hit::Step, None);
            });
            bar.spawn(group()).with_children(|g| {
                button(g, "Help  F1", Hit::Help, None);
                button(g, "Close  Insert", Hit::Close, None);
            });
        });
    // The Scene tab over the level, with the hidden things' switch.
    commands
        .spawn((
            Node { height: px(TAB_H), flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, justify_content: JustifyContent::SpaceBetween, ..abs(Some(hier_w()), Some(insp_w()), Some(TOOLBAR_H), None) },
            Docked { left: Some(by_hier(0.0)), right: Some(by_insp(0.0)), ..default() },
            BackgroundColor(STRIP),
            pane(Pane::SceneBar),
        ))
        .with_children(|s| {
            s.spawn((Node { height: px(TAB_H - 3.0), padding: UiRect::horizontal(px(12)), align_items: AlignItems::Center, ..default() }, BackgroundColor(TAB))).with_children(|t| {
                t.spawn((Text::new("Scene"), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
            });
            s.spawn(Node { height: px(TAB_H), align_items: AlignItems::Center, padding: UiRect::right(px(2)), ..default() }).with_children(|r| {
                button(r, "Grid", Hit::GridShown, None);
                button(r, "", Hit::GridStep, Some(Txt::GridStep));
                button(r, "Snap", Hit::Snap, None);
                button(r, "", Hit::Angle, Some(Txt::Angle));
                button(r, "Measure  M", Hit::Measure, None);
                button(r, "Sculpt  T", Hit::Sculpt(SculptHit::On), None);
                button(r, "Plants  B", Hit::Plant(PlantHit::On), None);
                button(r, "Textures  L", Hit::Texture(TextureHit::On), None);
                button(r, "Nav", Hit::NavShown, None);
                r.spawn(Node { width: px(10), ..default() });
                button(r, "", Hit::Layers, Some(Txt::Layers));
                button(r, "Piece ids", Hit::Ids, None);
                button(r, "", Hit::Hidden, Some(Txt::Hidden));
            });
        });
    // The Hierarchy.
    commands
        .spawn((
            Node { width: px(hier_w()), flex_direction: FlexDirection::Column, border: UiRect::right(px(1)), ..abs(Some(0.0), None, Some(TOOLBAR_H), Some(STATUS_H + proj_h())) },
            Docked { width: Some(by_hier(0.0)), bottom: Some(by_proj(STATUS_H)), ..default() },
            BackgroundColor(BG),
            BorderColor::all(EDGE),
            pane(Pane::Hierarchy),
        ))
        .with_children(|p| {
            tab_strip(p, "Hierarchy");
            p.spawn(Node { height: px(26), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::horizontal(px(4)), ..default() }).with_children(|r| {
                button(r, "+", Hit::Create, None);
                field(r, None, Hit::HierSearch, Txt::Search);
            });
            // Report 407: the rows end at the scroll bar's edge.
            p.spawn((Node { flex_grow: 1.0, min_height: px(0), flex_direction: FlexDirection::Column, overflow: Overflow::clip(), padding: UiRect::right(px(scroll_bar::WIDTH)), ..default() }, HierList)).with_children(|list| {
                scroll_bar::spawn(list, scroll_bar::Bar::Hierarchy, 0.0);
                for k in 0..ROWS {
                    list.spawn((
                        Node { height: px(ROW_H), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::horizontal(px(4)), ..default() },
                        BackgroundColor(Color::NONE),
                        Hit::Row(k),
                        Bit::Row(k),
                    ))
                    .with_children(|row| {
                        // Part 43: the eye (hidden in the editor's view) and the lock (not picked in the Scene view), as
                        // Unity's Hierarchy has them at its left; then, set in by the groups, the fold box.
                        row_mark(row, Hit::Eye(k), Txt::Eye(k), 15.0);
                        row_mark(row, Hit::Lock(k), Txt::Lock(k), 15.0);
                        row.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, margin: UiRect::left(px(2)), ..default() }, Indent(k))).with_children(|row| {
                            row_mark(row, Hit::Fold(k), Txt::Fold(k), 12.0);
                            row.spawn((Node { width: px(10), height: px(10), margin: UiRect::right(px(6)), border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(DIM), Icon(k)));
                            row.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Txt::Row(k)));
                        });
                    });
                }
            });
        });
    // Part 64: the toolbar's File menu, under its button.
    commands
        .spawn((
            Node { width: px(250), flex_direction: FlexDirection::Column, padding: UiRect::all(px(2)), border: UiRect::all(px(1)), ..abs(Some(6.0), None, Some(TOOLBAR_H), None) },
            BackgroundColor(TAB),
            BorderColor::all(EDGE),
            Visibility::Hidden,
            Bit::FileMenu,
            Hit::Pane(Pane::Menu),
            EditorPanel,
            GlobalZIndex(5020),
        ))
        .with_children(|m| {
            for &(label, hit) in FILE_MENU {
                m.spawn((Node { height: px(ROW_H), padding: UiRect::horizontal(px(8)), align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::NONE), hit)).with_children(|r| {
                    let mut t = r.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
                    if hit == Hit::FileLiveLink {
                        t.insert(Txt::LiveLink);
                    }
                    if hit == Hit::FileTests {
                        t.insert(Txt::WorldTests);
                    }
                });
            }
        });
    // The Hierarchy's + menu.
    commands
        .spawn((
            Node { width: px(170), flex_direction: FlexDirection::Column, padding: UiRect::all(px(2)), border: UiRect::all(px(1)), ..abs(Some(4.0), None, Some(TOOLBAR_H + TAB_H + 24.0), None) },
            BackgroundColor(TAB),
            BorderColor::all(EDGE),
            Visibility::Hidden,
            Bit::Menu,
            Hit::Pane(Pane::Menu),
            EditorPanel,
            GlobalZIndex(5020),
        ))
        .with_children(|m| {
            for &(label, hit) in CREATE_MENU {
                m.spawn((Node { height: px(ROW_H), padding: UiRect::horizontal(px(8)), align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::NONE), hit)).with_children(|r| {
                    r.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
                });
            }
        });
    // The scene bar's Layers menu (part 43): each kind of piece the level has, ticked while the view shows it.
    commands
        .spawn((
            Node { width: px(210), flex_direction: FlexDirection::Column, padding: UiRect::all(px(2)), border: UiRect::all(px(1)), ..abs(None, Some(insp_w() + 4.0), Some(TOOLBAR_H + TAB_H), None) },
            Docked { right: Some(by_insp(4.0)), ..default() },
            BackgroundColor(TAB),
            BorderColor::all(EDGE),
            Visibility::Hidden,
            Bit::LayerMenu,
            Hit::Pane(Pane::Menu),
            EditorPanel,
            GlobalZIndex(5020),
        ))
        .with_children(|m| {
            m.spawn((Node { height: px(ROW_H), padding: UiRect::horizontal(px(8)), align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::NONE), Hit::LayersAll)).with_children(|r| {
                r.spawn((Text::new("Show every kind"), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
            });
            for k in 0..LAYER_NAMES.len() {
                m.spawn((Node { height: px(ROW_H), padding: UiRect::horizontal(px(8)), align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::NONE), Hit::Layer(k), Bit::LayerRow(k))).with_children(|r| {
                    r.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Txt::Layer(k)));
                });
            }
        });
    // The panels' borders, dragged to size them (report 379): over the panels' edges, a few pixels either side.
    for (k, node, dock) in [
        (0, Node { width: px(8), ..abs(Some(hier_w() - 4.0), None, Some(TOOLBAR_H), Some(STATUS_H + proj_h())) }, Docked { left: Some(by_hier(-4.0)), bottom: Some(by_proj(STATUS_H)), ..default() }),
        (1, Node { width: px(8), ..abs(None, Some(insp_w() - 4.0), Some(TOOLBAR_H), Some(STATUS_H)) }, Docked { right: Some(by_insp(-4.0)), ..default() }),
        (2, Node { height: px(8), ..abs(Some(0.0), Some(insp_w()), None, Some(STATUS_H + proj_h() - 4.0)) }, Docked { right: Some(by_insp(0.0)), bottom: Some(by_proj(STATUS_H - 4.0)), ..default() }),
    ] {
        commands.spawn((node, dock, BackgroundColor(Color::NONE), Hit::Border(k), EditorPanel, GlobalZIndex(5010)));
    }
    // The Inspector.
    commands
        .spawn((
            Node { width: px(insp_w()), flex_direction: FlexDirection::Column, border: UiRect::left(px(1)), ..abs(None, Some(0.0), Some(TOOLBAR_H), Some(STATUS_H)) },
            Docked { width: Some(by_insp(0.0)), ..default() },
            BackgroundColor(BG),
            BorderColor::all(EDGE),
            pane(Pane::Inspector),
        ))
        .with_children(|p| {
            tab_strip(p, "Inspector");
            // Report 407: its body scrolls (the wheel, and the bar at the panel's right edge under the tab).
            scroll_bar::spawn(p, scroll_bar::Bar::Inspector, TAB_H);
            p.spawn((
                Node { flex_grow: 1.0, min_height: px(0), overflow: Overflow::scroll_y(), flex_direction: FlexDirection::Column, padding: UiRect { left: px(8), right: px(8.0 + scroll_bar::WIDTH), top: px(8), bottom: px(8) }, row_gap: px(4), ..default() },
                ScrollPosition::default(),
                scroll_bar::InspectorBody,
            ))
            .with_children(|body| {
                body.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                    r.spawn((
                        Node { width: px(14), height: px(14), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(2)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                        BackgroundColor(FIELD),
                        BorderColor::all(EDGE),
                        Hit::Active,
                        Bit::Picked,
                    ))
                    .with_children(|c| {
                        c.spawn((Node { width: px(8), height: px(8), ..default() }, BackgroundColor(TEXT), Bit::Check));
                    });
                    field(r, None, Hit::Rename, Txt::Name);
                });
                body.spawn((Text::default(), font(11.0), TextColor(DIM), Txt::Kind));
                // The Transform, as Unity's.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(6)), ..default() }, Bit::Picked)).with_children(|t| {
                    t.spawn((
                        Node { height: px(22), flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() },
                        BackgroundColor(TAB),
                    ))
                    .with_children(|h| {
                        h.spawn((Text::new("Transform"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                        button(h, "Reset", Hit::Reset, None);
                    });
                    for (r, name) in ["Position", "Rotation", "Scale"].iter().enumerate() {
                        let mut line = t.spawn(Node { height: px(20), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() });
                        if r > 0 {
                            line.insert(Bit::TurnSize);
                        }
                        line.with_children(|row| {
                            row.spawn((Text::new(*name), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(62), ..default() }));
                            for (k, axis) in ["X", "Y", "Z"].iter().enumerate() {
                                let i = r * 3 + k;
                                row.spawn((Node { width: px(14), height: px(18), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::NONE), Hit::Label(i))).with_children(|l| {
                                    l.spawn((Text::new(*axis), font(12.0), TextColor(TEXT)));
                                });
                                row.spawn(Node { width: px(62), margin: UiRect::right(px(3)), ..default() }).with_children(|v| field(v, Some(62.0), Hit::Value(i), Txt::Value(i)));
                            }
                        });
                    }
                });
                // Arrange (docs/EDITOR-ROADMAP.md part 29): several picked lined up or spaced out along an axis; copies of
                // a piece in a row.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Arrange)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Arrange"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn((line(), Bit::Many)).with_children(|r| {
                        label(r, "Line up");
                        for (k, a) in ["X", "Y", "Z"].iter().enumerate() {
                            button(r, a, Hit::Align(k), None);
                        }
                    });
                    t.spawn((line(), Bit::Many)).with_children(|r| {
                        label(r, "Space out");
                        for (k, a) in ["X", "Y", "Z"].iter().enumerate() {
                            button(r, a, Hit::Spread(k), None);
                        }
                    });
                    t.spawn((line(), Bit::Copies)).with_children(|r| {
                        label(r, "Copies");
                        field(r, Some(190.0), Hit::Copies, Txt::Copies);
                    });
                    t.spawn((Text::new(""), font(11.0), TextColor(DIM), Txt::ArrangeHelp));
                });
                // A user's own world's settings, shown while nothing is picked (as Unity's scene settings).
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::World)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("World"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(62), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Name");
                        field(r, None, Hit::WorldName, Txt::WorldName);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Ground");
                        button(r, "", Hit::WorldGround, Some(Txt::WorldGround));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Sky");
                        button(r, "", Hit::WorldSky, Some(Txt::WorldSky));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Music");
                        button(r, "", Hit::WorldMusic, Some(Txt::WorldMusic));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Light");
                        button(r, "", Hit::WorldLight, Some(Txt::WorldLight));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Haze");
                        button(r, "", Hit::WorldHaze, Some(Txt::WorldHaze));
                    });
                    // Part 102: the land's own script, kept or not, and what it does.
                    t.spawn(line()).with_children(|r| {
                        label(r, "Script");
                        button(r, "", Hit::WorldScript, Some(Txt::WorldScript));
                    });
                    t.spawn((Text::new(""), font(11.0), TextColor(DIM), Txt::WorldScriptList));
                    t.spawn(line()).with_children(|r| {
                        label(r, "Sun");
                        field(r, None, Hit::WorldSun, Txt::WorldSun);
                    });
                    anim_rows(t, true);
                    t.spawn(line()).with_children(|r| {
                        button(r, "Start here", Hit::WorldStart, None);
                        button(r, "Export world", Hit::WorldExport, None);
                    });
                });
                // The ground's sculpting (part 32, as Unity's Terrain's Paint Terrain tools): on, the brush, its size and
                // strength, the points' spacing, and the sculpted ground taken away.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Terrain)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Terrain"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(62), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Sculpt");
                        button(r, "", Hit::Sculpt(SculptHit::On), Some(Txt::Sculpt(SculptHit::On)));
                    });
                    for row in [0..3, 3..5] {
                        t.spawn(line()).with_children(|r| {
                            label(r, if row.start == 0 { "Brush" } else { "" });
                            for (k, b) in neopets_sim::terrain::Brush::ALL.iter().enumerate().filter(|(k, _)| row.contains(k)) {
                                let name = b.name();
                                let word = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
                                button(r, &word, Hit::Sculpt(SculptHit::Brush(k)), None);
                            }
                        });
                    }
                    t.spawn(line()).with_children(|r| {
                        label(r, "Size");
                        button(r, "", Hit::Sculpt(SculptHit::Size), Some(Txt::Sculpt(SculptHit::Size)));
                        label(r, "Strength");
                        button(r, "", Hit::Sculpt(SculptHit::Strength), Some(Txt::Sculpt(SculptHit::Strength)));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Spacing");
                        button(r, "", Hit::Sculpt(SculptHit::Spacing), Some(Txt::Sculpt(SculptHit::Spacing)));
                        button(r, "Flatten all", Hit::Sculpt(SculptHit::Flat), None);
                    });
                    t.spawn((Text::new(""), font(11.0), TextColor(DIM), Txt::SculptHelp));
                });
                // The texture brush (part 40, as Unity's Paint Texture): on, the look it paints (a floor look, or a disc
                // world's ground texture picked in the Project's Ground textures folder), the floor's own look, the
                // repeat, the brush's size and strength.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Textures)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Textures"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(62), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Paint");
                        button(r, "", Hit::Texture(TextureHit::On), Some(Txt::Texture(TextureHit::On)));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Look");
                        button(r, "", Hit::Texture(TextureHit::Look), Some(Txt::Texture(TextureHit::Look)));
                        button(r, "Floor", Hit::Texture(TextureHit::Floor), None);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Repeat");
                        button(r, "", Hit::Texture(TextureHit::Repeat), Some(Txt::Texture(TextureHit::Repeat)));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Size");
                        button(r, "", Hit::Texture(TextureHit::Size), Some(Txt::Texture(TextureHit::Size)));
                        label(r, "Strength");
                        button(r, "", Hit::Texture(TextureHit::Strength), Some(Txt::Texture(TextureHit::Strength)));
                    });
                    t.spawn((Text::new(""), font(11.0), TextColor(DIM), Txt::TextureHelp));
                });
                // The plant brush (part 36, as Unity's Paint Trees): on, the plant (picked in the Project's Plants folder),
                // the brush's size, density, spacing and scales.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Plants)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Plants"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(62), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Paint");
                        button(r, "", Hit::Plant(PlantHit::On), Some(Txt::Plant(PlantHit::On)));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Plant");
                        button(r, "", Hit::Plant(PlantHit::Pick), Some(Txt::Plant(PlantHit::Pick)));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Size");
                        button(r, "", Hit::Plant(PlantHit::Size), Some(Txt::Plant(PlantHit::Size)));
                        label(r, "Density");
                        button(r, "", Hit::Plant(PlantHit::Density), Some(Txt::Plant(PlantHit::Density)));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Apart");
                        button(r, "", Hit::Plant(PlantHit::Apart), Some(Txt::Plant(PlantHit::Apart)));
                        label(r, "Scale");
                        button(r, "", Hit::Plant(PlantHit::Scale), Some(Txt::Plant(PlantHit::Scale)));
                    });
                    t.spawn((Text::new(""), font(11.0), TextColor(DIM), Txt::PlantHelp));
                });
                // A solid's settings: whether it is drawn in the game (as Unity's Mesh Renderer, which a collider keeps
                // working without).
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Solid)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Solid"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Drawn in the game"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(118), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::SolidSeen, Some(Txt::SolidSeen));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Shape"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(118), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::SolidShape, Some(Txt::SolidShape));
                    });
                });
                // A model's, scenery piece's, character's or item's facts and the Favourite (report 405: the level's own
                // too), and an added model's or scenery copy's settings: what stops the hero at it (as Unity's collider
                // on a mesh).
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Model)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Model"), font(13.0), TextColor(TEXT), TextLayout::no_wrap(), Txt::ModelHead));
                    });
                    for (label, txt) in [("Name", Txt::ModelName), ("From", Txt::ModelFrom), ("Size", Txt::ModelSize)] {
                        t.spawn(Node { min_height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                            r.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                            r.spawn((Text::new(""), font(12.0), TextColor(TEXT), Node { flex_shrink: 1.0, ..default() }, txt));
                        });
                    }
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Favourite"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::Favourite, Some(Txt::Favourite));
                    });
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }, Bit::ModelOwn)).with_children(|r| {
                        r.spawn((Text::new("Solid"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::ModelSolid, Some(Txt::ModelSolid));
                    });
                    // Part 56: a kit piece's kind, and whether kit pieces snap.
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }, Bit::ModelKit)).with_children(|r| {
                        r.spawn((Text::new("Kit"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::KitSnap, Some(Txt::KitSnap));
                    });
                    t.spawn((Text::new(""), font(11.0), TextColor(DIM), Txt::ModelHelp));
                });
                // A door's settings: where it goes and its prompt.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Door)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Door"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str, txt: Option<Txt>| {
                        let mut e = r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        if let Some(t) = txt {
                            e.insert(t);
                        }
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Goes to", None);
                        button(r, "", Hit::DoorBy, Some(Txt::DoorBy));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "World", None);
                        field(r, Some(80.0), Hit::DoorWorld, Txt::DoorWorld);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Point", Some(Txt::DoorWhereLabel));
                        field(r, Some(80.0), Hit::DoorWhere, Txt::DoorWhere);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Prompt", None);
                        button(r, "", Hit::DoorPrompt, Some(Txt::DoorPrompt));
                    });
                });
                // A chest's settings: which of the disc's chests it looks like and what it gives.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Chest)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Chest"), font(13.0), TextColor(TEXT), TextLayout::no_wrap(), Txt::ChestTitle));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str, txt: Option<Txt>| {
                        let mut e = r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        if let Some(t) = txt {
                            e.insert(t);
                        }
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Look", None);
                        button(r, "<", Hit::ChestBack, None);
                        r.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Txt::ChestLook));
                        button(r, ">", Hit::ChestOn, None);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Gives", None);
                        button(r, "", Hit::ChestGives, Some(Txt::ChestGives));
                    });
                    t.spawn((line(), Bit::ChestA)).with_children(|r| {
                        label(r, "Item", Some(Txt::ChestALabel));
                        field(r, Some(80.0), Hit::ChestA, Txt::ChestA);
                    });
                    t.spawn((line(), Bit::ChestB)).with_children(|r| {
                        label(r, "How many", None);
                        field(r, Some(80.0), Hit::ChestB, Txt::ChestB);
                    });
                    t.spawn((line(), Bit::BreakOnce)).with_children(|r| {
                        label(r, "Once", None);
                        button(r, "", Hit::BreakOnce, Some(Txt::BreakOnce));
                    });
                    // A chain's stage: shown when the breakable before it breaks (SPEC-0048 Switch groups).
                    t.spawn((line(), Bit::BreakAfter)).with_children(|r| {
                        label(r, "After", None);
                        button(r, "", Hit::BreakAfter, Some(Txt::BreakAfter));
                    });
                    // Part 47: an element gate (SPEC-0048 Break routes, step 2).
                    t.spawn((line(), Bit::BreakElement)).with_children(|r| {
                        label(r, "Element", None);
                        button(r, "", Hit::BreakElement, Some(Txt::BreakElement));
                    });
                    // The views its open cuts to (SPEC-0048 Lock chests, steps 5 and 7).
                    t.spawn((line(), Bit::ChestShot)).with_children(|r| {
                        label(r, "Camera", None);
                        button(r, "", Hit::ChestShot, Some(Txt::ChestShot));
                    });
                    t.spawn((line(), Bit::ChestShot2)).with_children(|r| {
                        label(r, "Then", None);
                        button(r, "", Hit::ChestShot2, Some(Txt::ChestShot2));
                    });
                });
                // A hill's shape (its size is the Transform's Scale), and a sheet of water's kind.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Hill)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Hill"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Shape"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::HillShape, Some(Txt::HillShape));
                    });
                    t.spawn((Text::new("Scale's x and z are its width, y its height (or depth). It stands on the floor."), font(11.0), TextColor(DIM)));
                });
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Water)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Water"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Kind");
                        button(r, "", Hit::WaterKind, Some(Txt::WaterKind));
                    });
                    t.spawn((line(), Bit::WaterBack)).with_children(|r| {
                        label(r, "Back at");
                        button(r, "", Hit::WaterBack, Some(Txt::WaterBack));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Looks like");
                        button(r, "", Hit::WaterLook, Some(Txt::WaterLook));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Flows");
                        button(r, "", Hit::WaterFlow, Some(Txt::WaterFlow));
                    });
                });
                // A cut's pit: where the hero comes back after falling into it.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Cut)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Cut"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Falls back to"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::CutBack, Some(Txt::CutBack));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Objects"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::CutObjects, Some(Txt::CutObjects));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Boxes"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::CutBoxes, Some(Txt::CutBoxes));
                    });
                });
                // Ground paint: its look and its edge (its size is the Transform's Scale).
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Paint)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Paint"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Looks like"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::PaintLook, Some(Txt::PaintLook));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Edge"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::PaintEdge, Some(Txt::PaintEdge));
                    });
                    t.spawn((Text::new("Scale's x and z are its size, y how far over it the ground it lies on can be. Later paint is drawn over earlier."), font(11.0), TextColor(DIM)));
                });
                // A boss fight's settings: its boss, how near the hero comes, where he comes back and with what.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Boss)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Boss fight"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(84), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Boss");
                        button(r, "", Hit::BossFight, Some(Txt::BossFight));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Starts within");
                        button(r, "", Hit::BossNear, Some(Txt::BossNear));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Comes back to");
                        button(r, "", Hit::BossBack, Some(Txt::BossBack));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Fights with");
                        button(r, "", Hit::BossKit, Some(Txt::BossKit));
                    });
                    t.spawn((Text::new("The game's own fight in the boss's own arena (the Cloud Beast's here, on points 101 to 106 or a ring). Events: Defeat and Won (this id) run when it is won, Lost when it isn't; the Fight action starts it."), font(11.0), TextColor(DIM)));
                });
                // A lamp's, a haze zone's or a fall's settings, typed as the file has them (as a light's, a volume's or a
                // particle system's component in Unity), and a fall's water look.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Looks)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new(""), font(13.0), TextColor(TEXT), TextLayout::no_wrap(), Txt::LookTitle));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    t.spawn(line()).with_children(|r| {
                        r.spawn((Text::new("Settings"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        field(r, Some(190.0), Hit::LookSettings, Txt::LookSettings);
                    });
                    t.spawn((line(), Bit::FallLook)).with_children(|r| {
                        r.spawn((Text::new("Looks like"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::WaterLook, Some(Txt::WaterLook));
                    });
                    t.spawn((Text::new(""), font(11.0), TextColor(DIM), Txt::LookHelp));
                });
                // A camera's settings (as Unity's Camera component).
                // A point's looping sound (as an Audio Source on an empty object in Unity).
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Point)).with_children(|t| {
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Sound"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(96), flex_shrink: 0.0, ..default() }));
                        field(r, Some(170.0), Hit::PointSound, Txt::PointSound);
                    });
                    t.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), ..default() }).with_children(|r| {
                        button(r, "Play from this point", Hit::PointPlay, None);
                    });
                });
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Camera)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Camera"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Field of view"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(96), flex_shrink: 0.0, ..default() }));
                        field(r, Some(62.0), Hit::CamFov, Txt::CamFov);
                    });
                    t.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: px(6), row_gap: px(4), ..default() }).with_children(|r| {
                        button(r, "Align with view  Ctrl+Shift+F", Hit::CamAlign, None);
                        button(r, "View through it", Hit::CamView, None);
                    });
                    t.spawn((Text::new("An event's Camera action cuts to it, Glide moves the view to it. The hero waits while a shot is up; it ends with the event's actions or Cam off."), font(11.0), TextColor(DIM)));
                });
                // A walking path's settings (as a Unity component), shown while it or one of its points is picked.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Path)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Walking path"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(62), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Look");
                        button(r, "", Hit::PathLook, Some(Txt::PathLook));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Width");
                        field(r, Some(62.0), Hit::PathWidth, Txt::PathWidth);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Ends");
                        button(r, "", Hit::PathLoop, Some(Txt::PathLoop));
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Points");
                        r.spawn((Text::default(), font(12.0), TextColor(DIM), TextLayout::no_wrap(), Txt::PathPoints));
                    });
                    t.spawn(line()).with_children(|r| {
                        button(r, "Add point", Hit::PathAdd, None);
                        button(r, "Remove point", Hit::PathDel, None);
                    });
                });
                // An added character's walking path.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Walks)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Character"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Walks along"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::Walks, Some(Txt::Walks));
                    });
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Comes up"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::Emerge, Some(Txt::Emerge));
                    });
                    // Part 62: its own talk and ways (`own`, `own stay [R]`).
                    t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
                        r.spawn((Text::new("Own ways"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                        button(r, "", Hit::OwnWays, Some(Txt::OwnWays));
                    });
                    anim_rows(t, false);
                });
                // The event area's settings and its list of actions, as a Unity component with an event list.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Event)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Event"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "Set off by");
                        button(r, "", Hit::EvShape, Some(Txt::EvShape));
                    });
                    t.spawn((line(), Bit::TargetRow)).with_children(|r| {
                        label(r, "Which");
                        field(r, Some(140.0), Hit::EvTarget, Txt::EvTarget);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Runs");
                        button(r, "", Hit::EvOnce, Some(Txt::EvOnce));
                    });
                    t.spawn((Text::new("Only if (all of these)"), font(12.0), TextColor(TEXT), Node { margin: UiRect::top(px(4)), ..default() }));
                    t.spawn((
                        Node { flex_direction: FlexDirection::Column, row_gap: px(2), padding: UiRect::all(px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), ..default() },
                        BackgroundColor(STRIP),
                        BorderColor::all(EDGE),
                    ))
                    .with_children(|list| {
                        list.spawn((Text::new("Always"), font(12.0), TextColor(DIM), Bit::TestEmpty));
                        for k in 0..TESTS {
                            list.spawn((Node { height: px(20), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(2), ..default() }, Bit::TestRow(k))).with_children(|r| {
                                r.spawn(Node { width: px(46), flex_shrink: 0.0, ..default() }).with_children(|b| button(b, "", Hit::TestKind(k), Some(Txt::TestKind(k))));
                                field(r, None, Hit::TestA(k), Txt::TestA(k));
                                r.spawn(Node { width: px(44), flex_shrink: 0.0, ..default() }).with_children(|b| button(b, "", Hit::TestOp(k), Some(Txt::TestOp(k))));
                                field(r, Some(96.0), Hit::TestB(k), Txt::TestB(k));
                                button(r, "-", Hit::TestDel(k), None);
                            });
                        }
                    });
                    t.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|r| {
                        button(r, "+", Hit::TestAdd, None);
                    });
                    t.spawn((Text::new("Then, in order"), font(12.0), TextColor(TEXT), Node { margin: UiRect::top(px(4)), ..default() }));
                    t.spawn((
                        Node { flex_direction: FlexDirection::Column, row_gap: px(2), padding: UiRect::all(px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), ..default() },
                        BackgroundColor(STRIP),
                        BorderColor::all(EDGE),
                    ))
                    .with_children(|list| {
                        list.spawn((Text::new("List is empty"), font(12.0), TextColor(DIM), Bit::ActEmpty));
                        for k in 0..ACTS {
                            list.spawn((Node { height: px(20), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(2), ..default() }, Bit::ActRow(k))).with_children(|r| {
                                r.spawn(Node { width: px(64), flex_shrink: 0.0, ..default() }).with_children(|b| button(b, "", Hit::ActKind(k), Some(Txt::ActKind(k))));
                                field(r, None, Hit::ActA(k), Txt::ActA(k));
                                r.spawn((Node { width: px(84), flex_shrink: 0.0, ..default() }, Bit::ActB(k))).with_children(|v| field(v, Some(84.0), Hit::ActB(k), Txt::ActB(k)));
                                button(r, "-", Hit::ActDel(k), None);
                            });
                        }
                    });
                    t.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|r| {
                        button(r, "+", Hit::ActAdd, None);
                    });
                });
                // A conversation: whom with, how often, and its lines (each typed as the file has it).
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Talk)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Talk"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    let line = || Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() };
                    let label = |r: &mut ChildSpawnerCommands, s: &str| {
                        r.spawn((Text::new(s.to_string()), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
                    };
                    t.spawn(line()).with_children(|r| {
                        label(r, "With");
                        field(r, Some(140.0), Hit::TalkWho, Txt::TalkWho);
                    });
                    t.spawn(line()).with_children(|r| {
                        label(r, "Runs");
                        button(r, "", Hit::TalkOnce, Some(Txt::TalkOnce));
                    });
                    t.spawn((Text::new("Lines (the first starts it)"), font(12.0), TextColor(TEXT), Node { margin: UiRect::top(px(4)), ..default() }));
                    t.spawn((
                        Node { flex_direction: FlexDirection::Column, row_gap: px(2), padding: UiRect::all(px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), ..default() },
                        BackgroundColor(STRIP),
                        BorderColor::all(EDGE),
                    ))
                    .with_children(|list| {
                        list.spawn((Text::new("No lines"), font(12.0), TextColor(DIM), Bit::NodeEmpty));
                        for k in 0..NODES {
                            list.spawn((Node { height: px(20), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(2), ..default() }, Bit::NodeRow(k))).with_children(|r| {
                                r.spawn((Text::default(), font(12.0), TextColor(DIM), TextLayout::no_wrap(), Node { width: px(18), flex_shrink: 0.0, ..default() }, Txt::NodeNum(k)));
                                field(r, None, Hit::NodeLine(k), Txt::NodeLine(k));
                                button(r, "-", Hit::NodeDel(k), None);
                            });
                        }
                    });
                    t.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|r| {
                        button(r, "+", Hit::NodeAdd, None);
                    });
                    t.spawn((
                        Text::new("A line: who says it (\"Name\", hero or none), the words in quotes, then: then N (the next line), or ask \"Yes\" N \"No\" N (two on the game's own question; three or four in a list; 0 ends), emote E, hero E, and do ACTIONS as an event's. Square on the character starts it."),
                        font(11.0),
                        TextColor(DIM),
                    ));
                });
                // A quest made of steps (part 49): its name, side, about and rewards are the Settings line above; its
                // steps, each typed as the file has it.
                body.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3), margin: UiRect::top(px(8)), ..default() }, Bit::Quest)).with_children(|t| {
                    t.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, BackgroundColor(TAB))).with_children(|h| {
                        h.spawn((Text::new("Quest steps"), font(13.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                    t.spawn((Text::new("Steps (done in order, the lowest first)"), font(12.0), TextColor(TEXT), Node { margin: UiRect::top(px(4)), ..default() }));
                    t.spawn((
                        Node { flex_direction: FlexDirection::Column, row_gap: px(2), padding: UiRect::all(px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), ..default() },
                        BackgroundColor(STRIP),
                        BorderColor::all(EDGE),
                    ))
                    .with_children(|list| {
                        list.spawn((Text::new("No steps"), font(12.0), TextColor(DIM), Bit::StepEmpty));
                        for k in 0..STEPS {
                            list.spawn((Node { height: px(20), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(2), ..default() }, Bit::StepRow(k))).with_children(|r| {
                                r.spawn((Text::default(), font(12.0), TextColor(DIM), TextLayout::no_wrap(), Node { width: px(18), flex_shrink: 0.0, ..default() }, Txt::StepNum(k)));
                                field(r, None, Hit::StepLine(k), Txt::StepLine(k));
                                button(r, "-", Hit::StepDel(k), None);
                            });
                        }
                    });
                    t.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|r| {
                        button(r, "+", Hit::StepAdd, None);
                    });
                    t.spawn((
                        Text::new("A step: its words in quotes, then marker ID (the piece it points to: its place is the step's marker on the map) and reward money N, reward item ID N or reward flag N. An event's step \"NAME\" 1 starts the quest, step \"NAME\" next moves it on; past the last step it is done. The journal (D-pad Right in play) lists it."),
                        font(11.0),
                        TextColor(DIM),
                    ));
                });
                body.spawn((Text::default(), font(12.0), TextColor(DIM), Node { margin: UiRect::top(px(8)), ..default() }, Txt::About));
                body.spawn((Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, row_gap: px(4), margin: UiRect::top(px(8)), ..default() }, Bit::Picked)).with_children(|r| {
                    button(r, "Drop to floor  G", Hit::Floor, None);
                    button(r, "Duplicate  Ctrl+D", Hit::Copy, None);
                    button(r, "Delete  Del", Hit::Delete, None);
                    button(r, "Copy  Ctrl+C", Hit::ClipCopy, None);
                    button(r, "Cut  Ctrl+X", Hit::ClipCut, None);
                    button(r, "Save as prefab", Hit::PrefabSave, None);
                });
            });
        });
    // The status bar: the last message, and what has been changed and where it is kept.
    commands
        .spawn((
            Node { height: px(STATUS_H), flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::horizontal(px(8)), column_gap: px(16), border: UiRect::top(px(1)), overflow: Overflow::clip(), ..abs(Some(0.0), Some(0.0), None, Some(0.0)) },
            BackgroundColor(STRIP),
            BorderColor::all(EDGE),
            pane(Pane::Status),
        ))
        .with_children(|s| {
            s.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Txt::Note));
            s.spawn((Text::default(), font(11.0), TextColor(DIM), TextLayout::no_wrap(), Txt::Counts));
        });
    // The controls' help (F1).
    commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, padding: UiRect::all(px(12)), row_gap: px(8), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(4)), ..abs(Some(hier_w() + 16.0), Some(insp_w() + 16.0), Some(TOOLBAR_H + TAB_H + 16.0), None) },
            Docked { left: Some(by_hier(16.0)), right: Some(by_insp(16.0)), ..default() },
            BackgroundColor(BG.with_alpha(0.97)),
            BorderColor::all(EDGE),
            Visibility::Hidden,
            Bit::Help,
            Hit::Pane(Pane::Help),
            EditorPanel,
            GlobalZIndex(5030),
        ))
        .with_children(|h| {
            h.spawn((Text::new("Level editor controls"), font(15.0), TextColor(TEXT)));
            h.spawn((Text::new(HELP), font(12.0), TextColor(TEXT)));
            h.spawn((Text::new("F1 or Esc closes this"), font(11.0), TextColor(DIM)));
        });
    // The box dragged out in the scene, and the scene gizmo's letters.
    commands.spawn((
        Node { border: UiRect::all(px(1)), ..abs(Some(0.0), None, Some(0.0), None) },
        BackgroundColor(Color::srgba(0.35, 0.55, 0.85, 0.15)),
        BorderColor::all(Color::srgba(0.60, 0.78, 1.0, 0.9)),
        Visibility::Hidden,
        Bit::Marquee,
        EditorPanel,
        GlobalZIndex(5004),
    ));
    for (k, name) in ["x", "y", "z"].iter().enumerate() {
        commands.spawn((Text::new(*name), font(13.0), TextColor(AXIS_COLOR[k]), abs(Some(0.0), None, Some(0.0), None), Bit::Axis(k), EditorPanel, GlobalZIndex(5004)));
    }
    commands.spawn((Text::new("Persp"), font(11.0), TextColor(TEXT), abs(Some(0.0), None, Some(0.0), None), Bit::Persp, EditorPanel, GlobalZIndex(5004)));
    timeline::spawn(commands);
    flags_panel::spawn(commands);
}

/// The rows for animations' names, trying one, and the numbers there are: a character's (`hero` false) or the
/// hero's.
fn anim_rows(t: &mut ChildSpawnerCommands, hero: bool) {
    let (names, try_box) = if hero { (AnimBox::HeroNames, AnimBox::HeroTry) } else { (AnimBox::Names, AnimBox::Try) };
    for (label, b) in [(if hero { "Hero anims" } else { "Animations" }, names), ("Try", try_box)] {
        t.spawn(Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|r| {
            r.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
            field(r, None, Hit::Anim(b), Txt::Anim(b));
        });
    }
    t.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), ..default() }).with_children(|r| {
        r.spawn((Text::new("Has"), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { width: px(72), flex_shrink: 0.0, ..default() }));
        r.spawn((Text::default(), font(11.0), TextColor(DIM), Node { flex_grow: 1.0, min_width: px(0), ..default() }, Txt::AnimHas(hero)));
    });
}

/// Whose animations an animation box is for: the hero (Some(None)), the picked added character (Some(Some(id))), or
/// nobody's (a character's box with none picked).
fn anim_who(ed: &Editor, b: AnimBox) -> Option<Option<u32>> {
    match b {
        AnimBox::HeroNames | AnimBox::HeroTry => Some(None),
        AnimBox::Names | AnimBox::Try => match ed.selected {
            Some(Sel::Piece(id)) if ed.added(id).is_some_and(|a| matches!(a.thing, Thing::Character { .. })) => Some(Some(id)),
            _ => None,
        },
    }
}

/// The names given to `who`'s animations, as their box shows them ("wave 12, bow 7").
fn anim_names_text(ed: &Editor, who: Option<u32>) -> String {
    ed.edits.anim_names.iter().filter(|((w, _), _)| *w == who).map(|((_, n), a)| format!("{n} {a}")).collect::<Vec<_>>().join(", ")
}

/// Names typed into a box ("wave 12, bow 7"): each a name an `animname` line takes and a number under 1000.
fn read_anim_names(text: &str) -> Result<Vec<(String, u32)>, String> {
    let mut out: Vec<(String, u32)> = Vec::new();
    for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let w: Vec<&str> = part.split_whitespace().collect();
        let [name, n] = w.as_slice() else { return Err(format!("\"{part}\": a name and a number, as wave 12")) };
        if !neopets_sim::level_edit::anim_name_ok(name) {
            return Err(format!("\"{name}\" can't name an animation: letters, digits and _, not starting with a digit, and not stop, loop, wait or hero"));
        }
        let n = match n.parse::<u32>() {
            Ok(n) if n < 1000 => n,
            _ => return Err(format!("\"{n}\" isn't an animation number (0 to 999)")),
        };
        if out.iter().any(|(x, _)| x == name) {
            return Err(format!("{name} is named twice"));
        }
        out.push((name.to_string(), n));
    }
    Ok(out)
}

/// Numbers as runs ("0-15, 40, 162").
fn runs(v: &[u32]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let mut j = i;
        while j + 1 < v.len() && v[j + 1] == v[j] + 1 {
            j += 1;
        }
        out.push(if j > i { format!("{}-{}", v[i], v[j]) } else { v[i].to_string() });
        i = j + 1;
    }
    out.join(", ")
}

/// An animation box's text when it isn't being typed in.
fn anim_shown(ed: &Editor, b: AnimBox) -> (String, Color) {
    let Some(who) = anim_who(ed, b) else { return (String::new(), DIM) };
    match b {
        AnimBox::Names | AnimBox::HeroNames => match anim_names_text(ed, who) {
            t if t.is_empty() => ("(none yet: type wave 12, bow 7)".to_string(), DIM),
            t => (t, TEXT),
        },
        AnimBox::Try | AnimBox::HeroTry => match ed.anim_try {
            Some((w, n, ..)) if w == who => (format!("{n} playing (empty the box to stop)"), TEXT),
            _ => ("(a name or a number: Enter plays it)".to_string(), DIM),
        },
    }
}

/// A typed animation box put in: the names (the `animname` lines for that character or the hero, all at once), or
/// the animation to try (played on the character or the hero in the view until the box is emptied or something
/// else is picked).
fn anim_commit(ed: &mut Editor, play: &mut crate::play::Play, b: AnimBox, text: &str) {
    let Some(who) = anim_who(ed, b) else { return };
    let whose = || who.map_or("The hero".to_string(), |w| format!("Character {w}"));
    match b {
        AnimBox::Names | AnimBox::HeroNames => match read_anim_names(text) {
            Ok(list) => {
                let had: Vec<(String, u32)> = ed.edits.anim_names.iter().filter(|((w, _), _)| *w == who).map(|((_, n), a)| (n.clone(), *a)).collect();
                let mut sorted = list.clone();
                sorted.sort();
                if sorted != had {
                    ed.change(play, |x| {
                        x.anim_names.retain(|(w, _), _| *w != who);
                        for (n, a) in list {
                            x.anim_names.insert((who, n), a);
                        }
                    });
                }
            }
            Err(e) => ed.say(e),
        },
        AnimBox::Try | AnimBox::HeroTry => {
            stop_try(ed, play);
            let t = text.trim();
            if t.is_empty() {
                return;
            }
            let n = t.parse::<u32>().ok().or_else(|| ed.edits.anim_names.get(&(who, t.to_string())).copied());
            match n {
                Some(n) if play.anim_numbers(who).contains(&n) => {
                    let before = play.player.hero.action();
                    ed.anim_try = Some((who, n, ed.selected, before));
                    let secs = play.clip_seconds(who, n).map_or(String::new(), |s| format!(" ({} s once through)", number((s * 100.0).round() / 100.0)));
                    ed.say(format!("{} plays animation {n}{secs}", whose()));
                }
                Some(n) => ed.say(format!("{} has no animation {n} (the Has line lists them)", whose())),
                None => ed.say(format!("No animation is named {t}: name it in the box above")),
            }
        }
    }
}

/// The animation being tried stopped: the character back in its idle, the hero in what he was in.
pub(crate) fn stop_try(ed: &mut Editor, play: &mut crate::play::Play) {
    match ed.anim_try.take() {
        Some((Some(id), ..)) => play.preview_anim(id, None),
        Some((None, _, _, before)) => play.preview_hero_anim(before),
        None => {}
    }
}

/// The note shown for a few seconds after Play leaves the editor.
pub(crate) fn spawn_play_hint(commands: &mut Commands) {
    commands
        .spawn((Node { position_type: PositionType::Absolute, top: px(6), left: px(0), right: px(0), justify_content: JustifyContent::Center, ..default() }, PlayHint, GlobalZIndex(5005)))
        .with_children(|r| {
            r.spawn((Node { padding: UiRect::axes(px(10), px(3)), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(SELECTED.with_alpha(0.9)))).with_children(|b| {
                b.spawn((Text::new("Playing from the level editor: Ctrl+P or Insert goes back, ` frees the mouse for the test panel"), font(13.0), TextColor(Color::WHITE), TextLayout::no_wrap()));
            });
        });
}

/// A piece's id and kind written over it in the view (the scene bar's Piece ids, a script's `ids on`), so a picture
/// shows which line of the file is which.
#[derive(Component)]
pub struct IdLabel(usize);

/// The id labels, one for each piece in front of the camera in the scene view, made as they are needed and hidden
/// when not.
pub fn sync_id_labels(
    mut commands: Commands,
    ed: Res<Editor>,
    ui: Res<EditorUi>,
    cameras: Query<(&Camera, &Transform), With<Orbit>>,
    mut labels: Query<(&IdLabel, &mut Node, &mut Text, &mut Visibility)>,
) {
    let mut want: Vec<(Vec2, String)> = Vec::new();
    // The camera as it is this frame (report 384; `level_editor::editor_draw`).
    let view = cameras.iter().next().map(|(c, t)| (c, GlobalTransform::from(*t)));
    if let Some((camera, ref cam)) = view.filter(|_| ed.open && ed.show_ids) {
        let (lo, hi) = (Vec2::new(hier_w(), TOOLBAR_H + TAB_H), Vec2::new(ui.size.x - insp_w() - 70.0, ui.size.y - STATUS_H - proj_h() - 16.0));
        let start = ed.edits.start.map(|s| (Vec3::from(s.at) + Vec3::Y * 3.8, "start".to_string()));
        let pieces = ed.edits.pieces.iter().filter(|(id, _)| !ed.unseen(**id)).filter_map(|(id, p)| {
            let place = p.place();
            let lift = match p {
                // An event with no area has no place.
                Piece::Event(e) if !e.trigger.has_area() => return None,
                Piece::Added(a) => match a.thing {
                    neopets_sim::level_edit::Thing::Character { .. } => 3.2,
                    neopets_sim::level_edit::Thing::Item { .. } => 1.2,
                    neopets_sim::level_edit::Thing::Model { .. } | neopets_sim::level_edit::Thing::Scenery { .. } | neopets_sim::level_edit::Thing::SceneryNear { .. } => 0.5,
                },
                Piece::Solid(_) | Piece::Door(_) | Piece::Event(_) => place.size[1],
                _ => 0.6,
            };
            Some((Vec3::from(place.at) + Vec3::Y * lift, format!("{id} {}", neopets_sim::level_edit::piece_word(p))))
        });
        for (at, s) in start.into_iter().chain(pieces) {
            if (at - cam.translation()).dot(cam.forward().as_vec3()) <= 0.1 {
                continue;
            }
            let Ok(mut v) = camera.world_to_viewport(cam, at) else { continue };
            // Labels that would cover each other are put one under the other.
            for _ in 0..12 {
                if !want.iter().any(|(w, _)| (w.x - v.x).abs() < 60.0 && (w.y - v.y).abs() < 14.0) {
                    break;
                }
                v.y += 15.0;
            }
            if v.cmpge(lo).all() && v.cmple(hi).all() {
                want.push((v, s));
            }
        }
    }
    let mut have: Vec<_> = labels.iter_mut().collect();
    have.sort_by_key(|(l, ..)| l.0);
    let made = have.len();
    for (k, (_, mut node, mut text, mut vis)) in have.into_iter().enumerate() {
        match want.get(k) {
            Some((v, s)) => {
                if node.left != px(v.x) || node.top != px(v.y) {
                    node.left = px(v.x);
                    node.top = px(v.y);
                }
                if text.0 != *s {
                    text.0 = s.clone();
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (k, (v, s)) in want.into_iter().enumerate().skip(made) {
        commands.spawn((
            IdLabel(k),
            EditorPanel,
            Text::new(s),
            font(11.0),
            TextColor(Color::WHITE),
            TextLayout::no_wrap(),
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.65)),
            Node { position_type: PositionType::Absolute, left: px(v.x), top: px(v.y), padding: UiRect::horizontal(px(3)), ..default() },
        ));
    }
}

/// The scene gizmo's middle on the screen: the top right of the scene view.
pub(crate) fn gizmo_corner(size: Vec2) -> Vec2 {
    Vec2::new(size.x - insp_w() - 56.0, TOOLBAR_H + TAB_H + 54.0)
}

/// The scene gizmo's arms: +X, +Y, +Z, then -X, -Y, -Z.
pub(crate) const AXES: [Vec3; 6] = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z];

/// The scene gizmo (Unity's): its middle in the world just ahead of the camera at `corner` of the screen, its arms'
/// length there (about 34 pixels), and where each arm's end is on the screen.
pub(crate) fn scene_gizmo(camera: &Camera, cam: &GlobalTransform, corner: Vec2) -> Option<(Vec3, f32, [Vec2; 6])> {
    let ray = camera.viewport_to_world(cam, corner).ok()?;
    let o = ray.origin + *ray.direction * 1.5;
    let a = camera.world_to_viewport(cam, o).ok()?;
    let b = camera.world_to_viewport(cam, o + cam.right().as_vec3() * 0.01).ok()?;
    let len = 34.0 / ((b - a).length() / 0.01).max(1e-3);
    let tips = AXES.map(|d| camera.world_to_viewport(cam, o + d * len).unwrap_or(a));
    Some((o, len, tips))
}

/// Where the mouse is, and the panel and part of it under it (worked out from the laid-out panels, so a test's cursor
/// clicks them as the mouse does); and the right button held off the camera when it went down on a panel.
pub fn ui_pointer(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    hits: Query<(&Hit, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, Option<&bevy::ui::CalculatedClip>)>,
    ed: Res<Editor>,
    mut ui: ResMut<EditorUi>,
    mut dev: ResMut<DevMenu>,
) {
    if !ed.open {
        if ui.over.is_some() || ui.view.is_some() || ui.scrub.is_some() || ui.menu || ui.file_menu {
            ui.over = None;
            ui.under = None;
            ui.view = None;
            ui.scrub = None;
            ui.menu = false;
            ui.file_menu = false;
        }
        return;
    }
    let Some(w) = windows.iter().next() else { return };
    ui.size = Vec2::new(w.width(), w.height());
    ui.cursor = match ed.test_cursor {
        Some(f) => Some(f * ui.size),
        None => w.cursor_position(),
    };
    let (mut pane, mut part): (Option<(f32, Pane)>, Option<(f32, Hit)>) = (None, None);
    if let Some(c) = ui.cursor {
        let p = c * w.scale_factor();
        for (hit, node, t, shown, clip) in &hits {
            // A part scrolled out of its list's view (the Inspector's, report 407) is not under the mouse.
            if !shown.get() || !node.contains_point(*t, p) || clip.is_some_and(|c| !c.clip.contains(p)) {
                continue;
            }
            // The smallest box under the mouse is the part clicked (a row of a panel, a button on a row).
            let area = node.size().x * node.size().y;
            match *hit {
                // A menu open over a border keeps its clicks.
                Hit::Border(_) if ui.menu || ui.layers_menu || ui.file_menu => {}
                Hit::Border(_) => {
                    part = Some((-1.0, *hit));
                    pane = Some((-1.0, Pane::Border));
                }
                Hit::Pane(k) => {
                    if pane.is_none_or(|(a, _)| area < a) {
                        pane = Some((area, k));
                    }
                }
                h => {
                    if part.is_none_or(|(a, _)| area < a) {
                        part = Some((area, h));
                    }
                }
            }
        }
    }
    ui.over = pane.map(|(_, k)| k);
    ui.under = part.map(|(_, h)| h).or(ui.over.map(Hit::Pane));
    if mouse.just_pressed(MouseButton::Right) {
        dev.editor_no_look = ui.over.is_some();
    }
    if !mouse.pressed(MouseButton::Right) {
        dev.editor_no_look = false;
    }
}

/// A thing's name (the Hierarchy's and the Inspector's), what it is, and whether it is hidden.
fn name_of(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, sel: Sel) -> (String, Kind, bool) {
    let (name, kind, hidden) = default_name(ed, play, win, sel);
    match sel {
        Sel::Piece(id) => (ed.edits.name(id).map_or(name, str::to_string), kind, hidden),
        _ => (name, kind, hidden),
    }
}

/// Part 69 (pictures for AIs, ai_pics.rs): piece `id`'s name as the Hierarchy shows it, whether the user named it,
/// and its kind's colour there (sRGB bytes).
pub(crate) fn piece_label(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, id: u32) -> (String, bool, [u8; 3]) {
    let (name, kind, _) = name_of(ed, play, win, Sel::Piece(id));
    let c = kind.color().to_srgba();
    (name, ed.edits.name(id).is_some(), [c.red, c.green, c.blue].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8))
}

/// A thing's name before the user names it.
fn default_name(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, sel: Sel) -> (String, Kind, bool) {
    match sel {
        Sel::PathPoint(id, k) => (format!("{}: point {}", name_of(ed, play, win, Sel::Piece(id)).0, k + 1), Kind::Path, false),
        Sel::Object(i) => (format!("Object {i}"), Kind::Object, ed.edits.objects.get(&i).is_some_and(|e| e.hidden)),
        Sel::Scenery(k) => (format!("Scenery {}.{}.{}", k.tree, k.leaf, k.piece), Kind::Scenery, ed.edits.scenery.get(&k).is_some_and(|e| e.hidden)),
        Sel::Piece(id) => match ed.edits.pieces.get(&id) {
            Some(Piece::Added(a)) => {
                let named = win.name_of(&a.thing).map(str::to_string);
                let (name, kind) = match a.thing {
                    Thing::Model { pack, object } => (named.unwrap_or_else(|| format!("Object {object} of world {pack}")), Kind::Model),
                    Thing::Character { region, .. } => (named.unwrap_or_else(|| format!("A character of region {region}")), Kind::Character),
                    Thing::Item { id: item } => (named.or_else(|| play.debug_item_name(item as u16)).unwrap_or_else(|| format!("Item {item}")), Kind::Item),
                    // A kit piece (part 56) by its kind while the Project hasn't named it.
                    Thing::Scenery { pack, .. } | Thing::SceneryNear { pack, .. } => (named.or_else(|| ed.kit_kind(a).map(|k| format!("Kit {} of world {pack}", k.word()))).unwrap_or_else(|| format!("Scenery of world {pack}")), Kind::Model),
                };
                (name, kind, a.hidden)
            }
            Some(Piece::Solid(s)) => (
                match (s.shape, s.invisible) {
                    (Shape::Ramp, false) => format!("Ramp {id}"),
                    (Shape::Ramp, true) => format!("Invisible ramp {id}"),
                    (Shape::Cylinder | Shape::Steps, false) => format!("{} {id}", crate::level_editor::solid_name(s.shape)),
                    (Shape::Cylinder | Shape::Steps, true) => format!("Invisible {} {id}", crate::level_editor::solid_name(s.shape).to_lowercase()),
                    (_, false) => format!("Box {id}"),
                    (_, true) => format!("Invisible wall {id}"),
                },
                Kind::Solid,
                false,
            ),
            Some(Piece::Event(e)) => (
                match &e.trigger {
                    Trigger::Area => format!("Event area {id}"),
                    // Short, so the row keeps its square.
                    Trigger::Leave => format!("Event area {id} (leave)"),
                    Trigger::Enters(t) => format!("Event area {id} ({t} enters)"),
                    Trigger::Hit => format!("Event area {id} (hit)"),
                    _ => format!("Event {id} ({})", TRIGGERS[trigger_index(e)].to_lowercase()),
                },
                Kind::Event,
                false,
            ),
            Some(Piece::Point(_)) => (format!("Entry point {id}"), Kind::Event, false),
            Some(Piece::Save(_)) => (format!("Save point {id}"), Kind::Game, false),
            Some(Piece::Door(d)) => (format!("Door {id} ({})", if d.touch { "walk-in" } else if d.exit { "Exit" } else { "Enter" }), Kind::Game, false),
            Some(Piece::MapIcon(m)) => (format!("Map icon {id} ({})", if m.label.is_empty() { neopets_sim::level_edit::MAP_ICON_WORDS[m.kind.min(2) as usize] } else { m.label.as_str() }), Kind::Game, false),
            Some(Piece::Chest(c)) => (format!("Chest {id} ({} {})", c.pack, c.group), Kind::Game, false),
            Some(Piece::Dig(d)) => (format!("Dig site {id} ({} {})", d.pack, d.group), Kind::Game, false),
            Some(Piece::Breakable(b)) => (format!("Breakable {id} ({} {})", b.pack, b.index), Kind::Game, false),
            Some(Piece::Hill(h)) if h.is_rock() => {
                let n = crate::level_editor::hill_shape_name(h.shape);
                (format!("{}{} {id}", n[..1].to_uppercase(), &n[1..]), Kind::Land, false)
            }
            Some(Piece::Hill(h)) => (format!("Hill {id} ({})", neopets_sim::level_edit::HILL_SHAPES.get(h.shape as usize).copied().unwrap_or("round")), Kind::Land, false),
            Some(Piece::Paint(p)) => (
                match p.texture {
                    Some(t) => format!("Paint {id} (world {} texture {})", t.pack, t.group),
                    None => format!("Paint {id} ({})", neopets_sim::level_edit::GROUNDS.get(p.look as usize).copied().unwrap_or("stone")),
                },
                Kind::Land,
                false,
            ),
            Some(Piece::Water(w)) => (format!("Water {id} ({})", if w.deep { "deep" } else { "wade" }), Kind::Land, false),
            Some(Piece::Cut(_)) => (format!("Cut {id}"), Kind::Land, false),
            Some(Piece::Boss(b)) => (format!("Boss fight {id} ({})", crate::play::quests::boss_name(b.fight)), Kind::Game, b.hidden),
            Some(Piece::Camera(_)) => (format!("Camera {id}"), Kind::Camera, false),
            Some(Piece::Lamp(l)) => (format!("Lamp {id}{}", if l.off { " (off)" } else { "" }), Kind::Land, false),
            Some(Piece::HazeZone(_)) => (format!("Haze zone {id}"), Kind::Land, false),
            Some(Piece::LightZone(_)) => (format!("Light zone {id}"), Kind::Land, false),
            Some(Piece::MusicZone(z)) => (format!("Music zone {id} ({})", neopets_sim::level_edit::tune_text(z.tune)), Kind::Land, false),
            Some(Piece::Fall(_)) => (format!("Falls {id}"), Kind::Land, false),
            Some(Piece::Talk(t)) => (format!("Talk {id} ({} lines)", t.nodes.len()), Kind::Event, false),
            Some(Piece::Quest(q)) => (format!("Quest {id} \"{}\" ({} steps)", q.name, q.steps.len()), Kind::Event, false),
            Some(Piece::Spawner(x)) => (format!("Enemy spawner {id} ({} x {})", x.waves, x.count), Kind::Game, false),
            Some(Piece::Shop(x)) => (format!("Shop {id}{}", if x.off { " (shut)" } else { "" }), Kind::Game, false),
            Some(Piece::Hazard(h)) => (format!("Hazard {id}{}", if h.off { " (off)" } else { "" }), Kind::Game, false),
            Some(Piece::Plants(x)) => (format!("Plants {id} ({})", neopets_sim::foliage::key_name(x.key)), Kind::Land, false),
            Some(Piece::Effect(x)) => (format!("Effect {id} ({}){}", x.fx, if x.off { " (off)" } else if x.once { " (once)" } else { "" }), Kind::Land, false),
            Some(Piece::Book(b)) => (format!("Book station {id} (book {})", b.book), Kind::Game, false),
            Some(Piece::Sign(s)) => (format!("Sign {id} ({})", s.text.lines().next().unwrap_or("").chars().take(24).collect::<String>()), Kind::Game, false),
            // Part 87: a mode, by its camera and controls.
            Some(Piece::Mode(m)) => (format!("Mode {id} ({})", crate::level_editor::mode_label(m)), Kind::Game, false),
            // Part 88: a list, by its pieces.
            Some(Piece::List(l)) => (format!("List {id} ({} piece{})", l.members.len(), if l.members.len() == 1 { "" } else { "s" }), Kind::Game, false),
            Some(Piece::Mover(m)) => (
                format!(
                    "Mover {id} ({}){}",
                    match m.motion {
                        neopets_sim::level_edit::MoverMotion::Slide(_) => "slide",
                        neopets_sim::level_edit::MoverMotion::Turn(_) => "turn",
                        neopets_sim::level_edit::MoverMotion::Swing(_) => "swing",
                    },
                    if m.off { " (still)" } else { "" }
                ),
                Kind::Solid,
                false,
            ),
            Some(Piece::Game(g)) => (
                format!(
                    "{} {id}{}",
                    match g.kind {
                        neopets_sim::level_edit::GameKind::Wheel { copy, .. } => format!("Prize wheel ({copy})"),
                        neopets_sim::level_edit::GameKind::Trial { .. } => "Time trial".to_string(),
                        neopets_sim::level_edit::GameKind::Find { .. } => "Find game".to_string(),
                        neopets_sim::level_edit::GameKind::Targets { .. } => "Targets".to_string(),
                        neopets_sim::level_edit::GameKind::Delivery { item, .. } => format!("Delivery (item {item})"),
                        neopets_sim::level_edit::GameKind::Shrine { need, .. } => format!("Petpet shrine ({need} Mortogs)"),
                    },
                    if g.off { " (off)" } else { "" }
                ),
                Kind::Game,
                false,
            ),
            Some(Piece::Path(x)) => {
                let look = neopets_sim::level_edit::PATH_LOOKS.get(x.look as usize).copied().unwrap_or("dirt");
                (format!("Path {id} ({look})"), Kind::Path, false)
            }
            Some(Piece::Climb(x)) => (format!("{} {id}{}", crate::level_editor::climb_name(x.kind), if x.solid { " (solid)" } else { "" }), Kind::Game, false),
            Some(Piece::Puzzle(x)) => (format!("{} {id}", crate::level_editor::puzzle_name(&x.kind)), Kind::Game, false),
            None => ("Nothing".to_string(), Kind::Solid, false),
        },
    }
}

/// The Hierarchy's rows: the world; the world's own things, each kind under a row that folds (its placed objects,
/// models or not; its own characters, which a click looks at; and its scenery pieces, folded at first as they are
/// many); then the user's pieces and groups as a tree (part 43: each group's things under it, the ids in order; a shut
/// group's left out). A search keeps the rows that have all its words (in the name, the kind's word, "group", "hidden"
/// or "locked"), the groups they are in, and all that a group found holds; it opens the world's own kinds.
fn hierarchy(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, filter: &str) -> Vec<Row> {
    let area = play.world.map_area.and_then(|m| play.area_name(m)).filter(|n| !n.trim().is_empty());
    // One of the user's own worlds goes by its name.
    let area = area.or_else(|| ed.edits.level.as_ref().map(|l| l.name.clone()).filter(|n| !n.trim().is_empty()));
    let mut rows = vec![Row { name: area.map_or(format!("World {}", ed.pack), |a| format!("World {}: {a}", ed.pack)), has: true, ..Row::head(Kind::World, 0) }];
    let words: Vec<String> = filter.split_whitespace().map(str::to_lowercase).collect();
    let fits = |text: &str| words.iter().all(|w| text.contains(w.as_str()));
    let searching = !words.is_empty();
    // A kind of the world's own things: its row ("Placed objects (12)") and, unless it is folded, its things'.
    let own = |rows: &mut Vec<Row>, k: u8, title: &str, kind: Kind, things: Vec<Row>| {
        let n = things.len();
        let things: Vec<Row> = things.into_iter().filter(|r| fits(&format!("{} {title}", r.name.to_lowercase()))).collect();
        if n == 0 || (searching && things.is_empty()) {
            return;
        }
        let shut = !searching && own_shut(ed, k as usize);
        rows.push(Row { name: format!("{title} ({n})"), own: Some(k), shut, has: true, ..Row::head(kind, 1) });
        if !shut {
            rows.extend(things);
        }
    };
    let thing = |sel: Sel, more: &str| {
        let (name, kind, hidden) = name_of(ed, play, win, sel);
        Row::thing(sel, format!("{name}{more}"), kind, hidden, 2)
    };
    let objects: Vec<Row> = play
        .world
        .objects
        .iter()
        .enumerate()
        .filter(|(i, o)| o.is_some() || ed.edits.objects.contains_key(&(*i as u32)))
        .map(|(i, o)| thing(Sel::Object(i as u32), if o.as_ref().is_some_and(|o| o.tree.is_none()) { " (no model)" } else { "" }))
        .collect();
    own(&mut rows, 0, "Placed objects", Kind::Object, objects);
    let folk: Vec<Row> = play
        .characters_here()
        .into_iter()
        .filter(|(_, _, added)| !added)
        .map(|(name, at, _)| Row { name: if name.trim().is_empty() { "A character".to_string() } else { name }, look: Some(at), ..Row::head(Kind::Character, 2) })
        .collect();
    own(&mut rows, 1, "Characters", Kind::Character, folk);
    let mut scenery: Vec<SceneryKey> = ed.scene.as_ref().map_or(Vec::new(), |s| s.pieces().0.iter().map(|q| q.key).collect());
    for k in ed.edits.scenery.keys().copied().chain(ed.picked().into_iter().filter_map(|s| if let Sel::Scenery(k) = s { Some(k) } else { None })) {
        if !scenery.contains(&k) {
            scenery.push(k);
        }
    }
    scenery.sort();
    scenery.dedup();
    own(&mut rows, 2, "Scenery pieces", Kind::Scenery, scenery.into_iter().map(|k| thing(Sel::Scenery(k), "")).collect());
    let e = &ed.edits;
    let mut under: std::collections::BTreeMap<Option<u32>, Vec<u32>> = std::collections::BTreeMap::new();
    for id in e.pieces.keys().chain(e.groups.keys()) {
        under.entry(e.in_group(*id)).or_default().push(*id);
    }
    for v in under.values_mut() {
        v.sort();
    }
    // What a search keeps: the rows found, the groups they are in, and what a group found holds.
    let mut kept = std::collections::BTreeSet::new();
    if searching {
        for id in e.pieces.keys().chain(e.groups.keys()).copied() {
            let mut text = match e.groups.get(&id) {
                Some(g) => format!("{} group", g.name),
                None => format!("{} {}", name_of(ed, play, win, Sel::Piece(id)).0, e.pieces.get(&id).map_or("", neopets_sim::level_edit::layer_word)),
            };
            if ed.unseen(id) || e.hidden_in_view(id) {
                text.push_str(" hidden");
            }
            if e.locked_in_view(id) {
                text.push_str(" locked");
            }
            if fits(&text.to_lowercase()) {
                kept.insert(id);
                kept.extend(e.ancestors(id));
                if e.groups.contains_key(&id) {
                    kept.extend(e.group_pieces(id));
                    kept.extend(e.groups_inside(id));
                }
            }
        }
    }
    let mut stack: Vec<(u32, usize)> = under.get(&None).map_or(Vec::new(), |v| v.iter().rev().map(|id| (*id, 1)).collect());
    while let Some((id, depth)) = stack.pop() {
        if (searching && !kept.contains(&id)) || depth > 64 {
            continue;
        }
        let m = e.mark(id);
        let hide = if m.hide { Some(true) } else if ed.unseen(id) || e.hidden_in_view(id) { Some(false) } else { None };
        let lock = if m.lock { Some(true) } else if e.locked_in_view(id) { Some(false) } else { None };
        match e.groups.get(&id) {
            Some(g) => {
                let shut = !searching && ed.shut.contains(&id);
                let inside = under.get(&Some(id));
                rows.push(Row { group: Some(id), name: g.name.clone(), hide, lock, shut, has: inside.is_some(), ..Row::head(Kind::Group, depth) });
                if !shut {
                    stack.extend(inside.into_iter().flatten().rev().map(|x| (*x, depth + 1)));
                }
            }
            None => {
                let (name, kind, hidden) = name_of(ed, play, win, Sel::Piece(id));
                rows.push(Row { hide, lock, ..Row::thing(Sel::Piece(id), name, kind, hidden, depth) });
            }
        }
    }
    rows
}

/// What a press on Hierarchy row `r` would drag (part 43): a group's row its group; a piece's row the pieces picked
/// with it (the picked group whole) when it is picked, else it alone. The level's own things aren't grouped.
fn row_drag_ids(ed: &Editor, r: &Row) -> Vec<u32> {
    if let Some(g) = r.group {
        return vec![g];
    }
    match r.sel {
        Some(s @ (Sel::Piece(id) | Sel::PathPoint(id, _))) => {
            if ed.is_picked(s) {
                crate::level_editor::picked_for_group(ed)
            } else {
                vec![id]
            }
        }
        _ => Vec::new(),
    }
}

/// Where a Hierarchy drag let go would put what it drags (part 43): on a group's row in that group, on a piece's row
/// beside it (in its group), on the world's row or under the rows at the top; None off the Hierarchy.
fn row_drop(ed: &Editor, ui: &EditorUi) -> Option<Option<u32>> {
    match ui.under? {
        Hit::Row(j) | Hit::Eye(j) | Hit::Lock(j) | Hit::Fold(j) => {
            let r = ui.rows.get(ui.top + j)?;
            Some(match (r.group, r.sel) {
                (Some(g), _) => Some(g),
                (None, Some(Sel::Piece(id) | Sel::PathPoint(id, _))) => ed.edits.in_group(id),
                _ => None,
            })
        }
        Hit::Pane(Pane::Hierarchy) => Some(None),
        _ => None,
    }
}

/// Group `g`'s row brought into the Hierarchy's view (its groups opened).
fn show_row(ed: &mut Editor, ui: &mut EditorUi, play: &crate::play::Play, win: &crate::level_add::AddWindow, id: u32) {
    for g in ed.edits.ancestors(id) {
        ed.shut.remove(&g);
    }
    ui.rows = hierarchy(ed, play, win, &ui.filter);
    let fit = ui.fit.max(1);
    if let Some(i) = ui.rows.iter().position(|r| r.group == Some(id) || r.sel == Some(Sel::Piece(id))) {
        if i < ui.top {
            ui.top = i;
        } else if i >= ui.top + fit {
            ui.top = i + 1 - fit;
        }
    }
}

/// A Hierarchy row's name typed in place (F2, or a group's row clicked twice; part 43).
fn rename_in_place(ed: &mut Editor, ui: &mut EditorUi, play: &mut crate::play::Play, win: &crate::level_add::AddWindow, id: u32) {
    commit_ev_typing(ed, play);
    let name = match ed.edits.groups.get(&id) {
        Some(g) => g.name.clone(),
        None => name_of(ed, play, win, Sel::Piece(id)).0,
    };
    show_row(ed, ui, play, win, id);
    ed.name_was = name.clone();
    ed.ev_typing = Some((EvField::RowName(id), name));
    ed.fresh = true;
    ed.say("Type the name; Enter keeps it, Escape leaves it as it was");
}

/// The Hierarchy's script words (docs/LEVEL-AI.md, part 43): `hierarchy` prints the rows, `search [WORDS]`, `group new
/// [NAME]`, `group put ID... GROUP|top`, `group pick G`, `ungroup G`, `rename ID NAME`, `hide ID [on|off]`, `lock ID
/// [on|off]`, `fold G [on|off]`, `layer hide|show WORD`, `layers` (the Layers menu's rows printed) and `layers menu
/// on|off`.
fn group_script(ed: &mut Editor, ui: &mut EditorUi, play: &mut crate::play::Play, win: &crate::level_add::AddWindow) {
    const WORDS: [&str; 11] = ["hierarchy", "search", "group", "ungroup", "rename", "hide", "lock", "fold", "layer", "layers", "filemenu"];
    let mut mine = Vec::new();
    ed.test_do.retain(|a| {
        let first = a.split_whitespace().next().unwrap_or("");
        let take = WORDS.contains(&first);
        if take {
            mine.push(a.clone());
        }
        !take
    });
    for act in mine {
        let w: Vec<&str> = act.split_whitespace().collect();
        let on = |rest: &[&str], was: bool| match rest.first() {
            Some(&"on") => true,
            Some(&"off") => false,
            _ => !was,
        };
        let id_of = |s: &str| s.parse::<u32>().ok();
        match w.as_slice() {
            ["hierarchy"] => {
                let rows = hierarchy(ed, play, win, &ui.filter);
                println!("script: hierarchy {} rows{}", rows.len(), if ui.filter.is_empty() { String::new() } else { format!(" (search \"{}\")", ui.filter) });
                for r in &rows {
                    let (what, id) = match (r.group, r.sel) {
                        (Some(g), _) => ("group".to_string(), g.to_string()),
                        (None, Some(Sel::Piece(id))) => (ed.edits.pieces.get(&id).map_or("piece", neopets_sim::level_edit::piece_word).to_string(), id.to_string()),
                        (None, Some(Sel::Object(i))) => ("object".to_string(), i.to_string()),
                        (None, Some(Sel::Scenery(k))) => ("scenery".to_string(), format!("{}.{}.{}", k.tree, k.leaf, k.piece)),
                        (None, Some(Sel::PathPoint(id, k))) => ("point".to_string(), format!("{id}.{k}")),
                        (None, None) => ("world".to_string(), ed.pack.to_string()),
                    };
                    let mut flags = String::new();
                    match r.hide {
                        Some(true) => flags.push_str(" hide"),
                        Some(false) => flags.push_str(" hidden"),
                        None => {}
                    }
                    match r.lock {
                        Some(true) => flags.push_str(" lock"),
                        Some(false) => flags.push_str(" locked"),
                        None => {}
                    }
                    if r.shut {
                        flags.push_str(" shut");
                    }
                    let picked = r.group.is_some_and(|g| ed.group == Some(g)) || r.sel.is_some_and(|s| ed.is_picked(s));
                    println!("script: row {} {what} {id} \"{}\"{flags}{}", r.depth, r.name, if picked { " picked" } else { "" });
                }
            }
            ["search", rest @ ..] => {
                ui.filter = rest.join(" ");
                ui.top = 0;
                println!("script: search \"{}\"", ui.filter);
            }
            ["group", "new", rest @ ..] => {
                let name = (!rest.is_empty()).then(|| rest.join(" "));
                match crate::level_editor::group_new(ed, play, name) {
                    Some(g) => println!("script: group {g} made with {} pieces", ed.edits.group_pieces(g).len()),
                    None => println!("script: no group made"),
                }
            }
            ["group", "put", ids @ .., to] if !ids.is_empty() => {
                let to = if *to == "top" { None } else { id_of(to) };
                let ids: Vec<u32> = ids.iter().filter_map(|s| id_of(s)).collect();
                let n = crate::level_editor::group_put(ed, play, &ids, to);
                println!("script: {n} put in {}", to.map_or("the top".to_string(), |g| format!("group {g}")));
            }
            ["group", "pick", g] => match id_of(g).filter(|g| ed.edits.groups.contains_key(g)) {
                Some(g) => {
                    crate::level_editor::pick_group(ed, g);
                    println!("script: group {g} picked with {} pieces", ed.picked().len());
                }
                None => println!("script: no group {g}"),
            },
            ["ungroup", g] => match id_of(g) {
                Some(g) if crate::level_editor::ungroup(ed, play, g) => println!("script: group {g} taken away"),
                _ => println!("script: no group {g}"),
            },
            ["rename", id, rest @ ..] => match id_of(id) {
                Some(id) if crate::level_editor::rename(ed, play, id, &rest.join(" ")) => println!("script: {id} renamed"),
                _ => println!("script: {id} not renamed"),
            },
            [what @ ("hide" | "lock"), id, rest @ ..] => match id_of(id) {
                Some(id) => {
                    let lock = *what == "lock";
                    let m = ed.edits.mark(id);
                    let v = on(rest, if lock { m.lock } else { m.hide });
                    crate::level_editor::set_view_mark(ed, play, id, lock, v);
                    let m = ed.edits.mark(id);
                    println!("script: {id} hide {} lock {}", m.hide, m.lock);
                }
                None => println!("script: {what} ID [on|off]"),
            },
            ["fold", g, rest @ ..] => match id_of(g).filter(|g| ed.edits.groups.contains_key(g)) {
                Some(g) => {
                    if on(rest, ed.shut.contains(&g)) {
                        ed.shut.insert(g);
                    } else {
                        ed.shut.remove(&g);
                    }
                    println!("script: group {g} {}", if ed.shut.contains(&g) { "shut" } else { "open" });
                }
                None => println!("script: no group {g}"),
            },
            ["layer", how @ ("hide" | "show"), word] => {
                if LAYER_NAMES.iter().any(|(w, _)| w == word) {
                    crate::level_editor::set_layer(ed, play, word, *how == "hide");
                    println!("script: layers hidden: {:?}", ed.layers_hidden);
                } else {
                    println!("script: no layer {word} (the words are {})", LAYER_NAMES.iter().map(|(w, _)| *w).collect::<Vec<_>>().join(" "));
                }
            }
            ["layers"] => {
                for (w, n, count) in layer_list(ed) {
                    println!("script: layer {w} \"{n}\" {count} {}", if ed.layers_hidden.contains(w) { "hidden" } else { "shown" });
                }
            }
            ["layers", "menu", rest @ ..] => ui.layers_menu = on(rest, ui.layers_menu),
            // Part 70: the File menu's AI live link, as a click on it (on or off, and kept for the next run).
            ["filemenu", "link"] => {
                super::live_link::switch(ed);
                println!("script: {}", super::live_link::script(&[]));
            }
            // Part 78: the File menu's Run this world's tests, as a click on it (they run in the background; the menu's
            // line says how they went once they end).
            ["filemenu", "tests"] => {
                let said = crate::world_tests::start(ed.pack);
                println!("script: {said}");
                ed.say(said);
            }
            // Part 64: the File menu shown or shut (for a picture of it).
            ["filemenu", rest @ ..] => ui.file_menu = on(rest, ui.file_menu),
            _ => println!("script: didn't understand \"{act}\""),
        }
    }
}

/// Whether a picked thing is shown (the Inspector's box): None for the solids, which can't be hidden.
fn active(ed: &Editor, sel: Sel) -> Option<bool> {
    match sel {
        Sel::Object(i) => Some(!ed.edits.objects.get(&i).is_some_and(|o| o.hidden)),
        Sel::Scenery(k) => Some(!ed.edits.scenery.get(&k).is_some_and(|o| o.hidden)),
        Sel::Piece(id) => ed.added(id).map(|a| !a.hidden),
        Sel::PathPoint(..) => None,
    }
}

/// A number typed into the Inspector put on the picked thing (as Unity does when Enter is pressed or its field
/// loses the keys).
fn commit_typing(ed: &mut Editor, play: &mut crate::play::Play) {
    let Some((field, text)) = ed.typing.take() else { return };
    ed.fresh = false;
    let Some(sel) = ed.selected else { return };
    match text.trim().parse::<f32>() {
        Ok(v) if v.is_finite() && !ed.also.is_empty() => set_field_all(ed, play, field, v),
        Ok(v) if v.is_finite() => {
            if let Some(mut p) = ed.place_of(play, sel) {
                if (field.get(&p) - v).abs() > 1e-6 {
                    field.set(&mut p, v);
                    ed.place_picked(play, sel, p);
                }
            }
        }
        _ if text.trim().is_empty() => {}
        _ => ed.say("That isn't a number"),
    }
}

/// A number set on every thing picked (Unity's editing of several at once, part 29): each keeps its other numbers.
pub(super) fn set_field_all(ed: &mut Editor, play: &mut crate::play::Play, field: Field, v: f32) {
    let places: Vec<(Sel, Place)> = ed
        .picked()
        .into_iter()
        .filter_map(|s| {
            let mut p = ed.place_of(play, s)?;
            field.set(&mut p, v);
            Some((s, p))
        })
        .collect();
    let n = places.len();
    ed.undo.push(ed.edits.clone());
    ed.redo.clear();
    for (s, p) in places {
        Editor::set_place(&mut ed.edits, s, p);
    }
    ed.apply(play);
    ed.save_now();
    ed.say(format!("Set on all {n} picked"));
}

/// The keys while a number is typed: digits, a point and a minus, Backspace; Enter sets it, Tab sets it and goes on
/// to the next (Shift+Tab back), Esc leaves it as it was.
fn typing_keys(ed: &mut Editor, play: &mut crate::play::Play, keys: &ButtonInput<KeyCode>) {
    let Some((field, mut text)) = ed.typing.take() else { return };
    for k in keys.get_just_pressed() {
        if let Some(c) = typed(*k) {
            if std::mem::take(&mut ed.fresh) {
                text.clear();
            }
            text.push(c);
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        if std::mem::take(&mut ed.fresh) {
            text.clear();
        } else {
            text.pop();
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        ed.fresh = false;
        return;
    }
    let tab = keys.just_pressed(KeyCode::Tab);
    ed.typing = Some((field, text));
    if tab || keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        commit_typing(ed, play);
        if tab {
            let back = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
            let i = (0..9).position(|i| field_of(i) == field).unwrap_or(0);
            let next = field_of((i + if back { 8 } else { 1 }) % 9);
            if let Some(p) = ed.selected.and_then(|s| ed.place_of(play, s)) {
                ed.typing = Some((next, number(next.get(&p))));
                ed.fresh = true;
            }
        }
    }
}

/// What a lamp's, a haze zone's or a fall's settings can say (the Inspector's Looks section).
fn look_help(p: &Piece) -> String {
    match p {
        Piece::Lamp(_) => "colour R G B (0 to 255), strength S (0 to 12), radius R (1 to 120), off (it starts off; an event's show turns it on). Left out: 255 255 255, 1 and 20.".into(),
        Piece::Book(_) => "BOOK: the game's book it holds, 1 to 88 (--level-catalog book lists their titles). Scale sizes its cylinder: x across, y high.".into(),
        Piece::Mode(_) => "camera fixed (where it stands, looking its way: Align with view, Ctrl+Shift+F), camera above D, side D or follow D (looking at the hero from D away, 15 left out: above straight down with its turn up the screen, side the way its turn faces, follow behind him with its pitch), fov F (10 to 120 degrees, 50 left out); controls move (the stick walks him, no button does the game's own thing), aim (the stick turns him where he stands, only the attack attacks) or none (nothing moves him); hide (he isn't drawn); hold (he can't walk or jump); lives NAME (value NAME is his lives while it is on: a death takes one and puts him back where the mode came on) and hit after it (a hit takes one instead of health); score NAME (value NAME is its score: its end screen shows it and keeps its best) and prize LEAST money N, item ITEM [N] or flag N (given at its end when the score is LEAST or more; as many as 16). Left out: the hero's own camera and controls. An event's mode ID on turns it on; mode ID win or lose ends it with its end screen.".into(),
        Piece::List(_) => "PIECE PIECE ...: the ids of the pieces it picks one of (1 to 64). An event's pick ID picks again; an action or test naming the list means its pick.".into(),
        Piece::Sign(_) => "\"WORDS\" (in quotes, \\n a new line), on ID (an added model or scenery copy: a signpost of the disc whose board takes the words; left out, this build's plain board), reach R (how near the hero must be to examine it, 3 left out). Scale sizes the plain board.".into(),
        Piece::MapIcon(_) => "main, side or treasure (the art of the game's main-quest, side-quest or treasure icon), then its label in double quotes (shown over it when the map page's cursor is on it). The world needs a map picture (the Create menu's Map picture).".into(),
        Piece::Puzzle(x) => crate::level_editor::puzzle_help(&x.kind),
        Piece::Mover(_) => "slide X Y Z SECONDS (along its own axes; the Rotation turns them), turn DEGREES SECONDS (about its own up, through its middle) or swing DEGREES SECONDS (each way about its own x, there and back); then loop (on and on the same way), once (to its end and still: a door), pause P (seconds at each end), smooth (easing in and out), things ID ID ... (added models or scenery, solids, effects), off (still until an event's mover ID start). Left out: back and forth, no pause.".into(),
        Piece::Effect(_) => "EFFECT (its number: the Project's Effects folder and --level-catalog effect list them), then scale S (0.1 to 10, 1 left out: its sprites' size and how far its particles go), once (played through once when the hero comes in and at each start, not over and over), off (it starts off; an event's effect ID start starts it). The Rotation turns it.".into(),
        Piece::HazeZone(_) => {
            "haze off, haze PACK (a disc world's) or haze R G B STRENGTH [depth D] [tint R G B STRENGTH]; then fade F (how far around it the haze comes in, 0 to 500, 50 left out) and hero (the hero's place, not the camera's, decides).".into()
        }
        Piece::Quest(_) => "\"NAME\" (what the step, quest and done actions call it), then side (a side quest: grey in the journal), about \"WORDS\" (shown over the step) and reward money N, reward item ID N or reward flag N (given when it is done). Its steps are below.".into(),
        Piece::LightZone(_) => "sun YAW PITCH [colour R G B] [strength S] (the way it shines: yaw about the up axis, pitch down from level, 90 straight down; 255 255 255 and 0.25 left out), ambient R G B (the light every side takes; 64 64 64 with a sun alone), light PACK (the characters lit as in disc world PACK), then fade F (how far around it the light comes in, 0 to 100, 5 left out). It needs a sun, an ambient or light sets.".into(),
        Piece::MusicZone(_) => "KEY (a disc world's music: --level-catalog music lists them; its area sounds come with it) or off (no music while the hero is in it). Scale sizes it; where zones overlap the smallest wins.".into(),
        Piece::Fall(_) => "look PACK (a disc world's water), speed S (units a second, 0 to 100, 8 left out), sound CUE radius R [inner R0] [volume V]. Scale's x is its width, y its height, z how far forward its foot is.".into(),
        Piece::Spawner(_) => "character REGION RECORD, count N (a wave, 3 left out), alive M (most standing at once), every S (seconds between, 2), waves W (1), rest S (seconds between waves, 3), off (only a spawn action starts it); then drop ITEM [CHANCE%], money N, alarm G, stays (once cleared, never again). Scale sizes its area; walking in starts it.".into(),
        Piece::Hazard(_) => "hurt N, knock K (a push, 0 to 10), status NAME [SECONDS] (stun, curse, poison, slow, strength, speed, fire, nocurse, nopoison, noslow, regen, magic); then kill [POINT], deadly hot|water|plain [POINT] or drop POINT; wait S (seconds between its runs, 0.5 left out) or once; cycle ON OFF [START]; swing DEGREES SECONDS; model ID (an added model it carries); cylinder; off (until a hazard action).".into(),
        Piece::Plants(_) => "world PACK (the disc world whose plants they are), key KEY (its foliage: the Project's Plants folder and --level-catalog foliage list them), shade R G B A (each 0 to 255; 64 64 64 128 left out: only grass shows it), fill N [apart D] (N more spread over its area, D apart, 2 left out). The brush (B) paints the rest.".into(),
        Piece::Game(g) => match g.kind {
            neopets_sim::level_edit::GameKind::Wheel { .. } => "copy 1023|758|1358 (the game's wheel whose fee, lines and pay-outs it has; 1023 left out), model ID (an added model it turns and lights: the 1023 wheel's object 0), off (shut until a game action). Scale sizes the box the Square prompt shows in.".into(),
            neopets_sim::level_edit::GameKind::Trial { .. } => "limit S (the clock's seconds, 600 left out), down (counting down from it instead of up), finish POINT (the finish gate on a point, this gate's size; left out, this gate again), off (only a game action starts it). Scale sizes the gate.".into(),
            neopets_sim::level_edit::GameKind::Find { .. } => "things ID ID ... (added items and characters to find), spots POINT POINT ... (each thing put at its own random one at the start), limit S (a clock counting down), off (only a game action starts it). Walking into its box starts it.".into(),
            neopets_sim::level_edit::GameKind::Targets { .. } => "things ID ID ... (added models or other added things), hits N (blows each takes, 1 left out), limit S (a clock counting down), off (only a game action starts it). Walking into its box starts it.".into(),
            neopets_sim::level_edit::GameKind::Delivery { .. } => "ITEM (what is carried), count N (1 left out), from ID (the character who gives it; left out, a game action), to ID (the character it goes to), off.".into(),
            neopets_sim::level_edit::GameKind::Shrine { .. } => "need N (the Mortogs that must hold in its zone at once, 1 to 20; 4 left out, as the game's), hold MIN MAX (the seconds a Mortog holds, drawn between them; 25 30 left out, widened by 5 at each odd-numbered rise of the count), off (only a game action starts it; else it starts as the world does). Its zone is a disc as wide as its box (Scale's x); the Mortogs are the Project's (character 539 0).".into(),
        },
        Piece::Climb(x) => format!(
            "{}model ID (an added model or scenery that is its look; left out, it is drawn plain).{}",
            match x.kind {
                neopets_sim::level_edit::ClimbKind::Ladder | neopets_sim::level_edit::ClimbKind::Ledge => "solid (its box is met and stood on as a solid box's), ",
                neopets_sim::level_edit::ClimbKind::Wall | neopets_sim::level_edit::ClimbKind::Ceiling => "ceiling (its bottom is hung from instead of its front climbed), solid (its box is met and stood on as a solid box's), ",
                _ => "",
            },
            match x.kind {
                neopets_sim::level_edit::ClimbKind::Ladder => " Scale: its width (1.6 puts the hero in its middle), height (4.75 or more; about 1.2 above the floor it leads onto) and depth; its front (its own +z) is climbed.",
                neopets_sim::level_edit::ClimbKind::Wall => " Scale: its width, height and depth; its front (its own +z) is climbed, and its top climbed onto.",
                neopets_sim::level_edit::ClimbKind::Ceiling => " Scale: its width, thickness and depth; its bottom is hung from.",
                neopets_sim::level_edit::ClimbKind::Ledge => " Scale: its width, height (4.5 or more to hang from it; lower, he climbs straight up) and depth; the top edge of its front (its own +z) is the ledge.",
                neopets_sim::level_edit::ClimbKind::Line => " Scale's z is its length (it runs along its own z from its place) and x its thickness.",
                neopets_sim::level_edit::ClimbKind::Anchor => " The Rope Gun (item 36) fires at it from up to 110 away.",
            }
        ),
        Piece::Paint(_) => "LOOK (stone, grass, sand, snow, dirt or dark) or texture PACK N (a disc world's ground: the Project's Ground textures folder and --level-catalog texture list them), then square, repeat S (units one copy of its picture covers, 0.25 to 256; 16 left out for a look, 8 for a texture), soft E (0 to 1: how far in from its edge it fades, 0 left out: cut).".into(),
        Piece::Dig(_) => "PACK GROUP (the disc's dig site: the Project's Dig sites and --level-catalog dig list them), then item ITEM COUNT or money N (what it gives), map ITEM (the level's Treasure Map, an added item 175, whose pickup gives its map; left out, only a Map action gives it).".into(),
        Piece::Shop(_) => "times F (its prices multiplied, 0.1 to 10), keeper ID (an added character: nothing is sold while it is down or hidden), off (shut until a shop action). Its stock: the items for sale in its box.".into(),
        Piece::Added(a) if matches!(a.thing, Thing::Item { .. }) => "price P (0 to 10000 NeoPoints) or price never, then stock N (how many can be bought in a saved game; left out, the game's rule). Empty: not for sale, picked up.".into(),
        Piece::Added(_) => "drop ITEM [CHANCE%] (again for more), money N (NeoPoints, as coins), alarm G (wakes the others of group G that see the hero), stays (once defeated it's gone for good in this saved game).".into(),
        _ => String::new(),
    }
}

/// The picked event's value `field` to type: its text, and how it's typed (None when it has none).
fn ev_field(ed: &Editor, field: EvField) -> Option<(String, Typed)> {
    if let EvField::Anim(b) = field {
        let who = anim_who(ed, b)?;
        return Some((if matches!(b, AnimBox::Names | AnimBox::HeroNames) { anim_names_text(ed, who) } else { String::new() }, Typed::Words));
    }
    if field == EvField::WorldName {
        return Some((ed.edits.level.as_ref().map_or(String::new(), |l| l.name.clone()), Typed::Words));
    }
    if field == EvField::WorldSun {
        return Some((ed.edits.level.as_ref().map_or(String::new(), |l| neopets_sim::level_edit::world_light_text(l.sun, l.ambient)), Typed::Words));
    }
    if field == EvField::PathWidth {
        return picked_path(ed).map(|(_, _, x)| (number(x.width), Typed::Seconds));
    }
    if field == EvField::PointSound {
        return match picked_piece(ed) {
            Some(Piece::Point(p)) => Some((p.sound.as_ref().map_or(String::new(), neopets_sim::level_edit::point_sound_text), Typed::Words)),
            _ => None,
        };
    }
    if field == EvField::LookSettings {
        return picked_piece(ed).and_then(neopets_sim::level_edit::look_settings).map(|t| (t, Typed::Words));
    }
    if field == EvField::Copies {
        return matches!(ed.selected, Some(Sel::Piece(_))).then(|| (String::new(), Typed::Words));
    }
    if field == EvField::CamFov {
        return match picked_piece(ed) {
            Some(Piece::Camera(k)) => Some((number(k.fov), Typed::Seconds)),
            _ => None,
        };
    }
    if let Some(v) = piece_number(ed, field) {
        return Some((v.to_string(), Typed::Count));
    }
    // Part 49: a quest's step, typed whole; a flag browser's note.
    if let (Some((_, q)), EvField::Step(k)) = (picked_quest(ed), field) {
        return q.steps.values().nth(k).map(|s| (neopets_sim::level_edit::step_text(s), Typed::Words));
    }
    if let EvField::FlagNote(f) = field {
        return Some((ed.fl.notes.flags.get(&f).cloned().unwrap_or_default(), Typed::Words));
    }
    if let EvField::ValueNote(k) = field {
        return ed.fl.values.get(k).map(|v| (ed.fl.notes.values.get(v).cloned().unwrap_or_default(), Typed::Words));
    }
    if let (Some((_, t)), EvField::TalkWho | EvField::Node(_)) = (picked_talk(ed), field) {
        return match field {
            EvField::TalkWho => Some(match &t.who {
                TalkWho::Added(c) => (c.to_string(), Typed::Count),
                TalkWho::Town(n) => (n.clone(), Typed::Words),
            }),
            EvField::Node(k) => t.nodes.values().nth(k).map(|n| (neopets_sim::level_edit::node_text(n), Typed::Words)),
            _ => None,
        };
    }
    let (_, e) = picked_event(ed)?;
    match field {
        EvField::WorldName | EvField::WorldSun | EvField::Name | EvField::PathWidth | EvField::CamFov | EvField::PointSound | EvField::LookSettings | EvField::Copies | EvField::DoorWorld | EvField::DoorWhere | EvField::ChestA | EvField::ChestB | EvField::TalkWho | EvField::Node(_) | EvField::Anim(_) | EvField::RowName(_) | EvField::Step(_) | EvField::FlagNote(_) | EvField::ValueNote(_) => None,
        EvField::Target => match &e.trigger {
            Trigger::Talk(t) | Trigger::Pickup(t) | Trigger::Defeat(t) | Trigger::Locked(t) | Trigger::Broken(t) | Trigger::Enters(t) | Trigger::Dug(t) | Trigger::Gone(t) => Some((t.to_string(), Typed::Count)),
            Trigger::Town(n) | Trigger::Timer(n) | Trigger::Out(n) => Some((n.clone(), Typed::Words)),
            Trigger::Cleared { id, wave } => Some((format!("{id}{}", wave.map_or(String::new(), |w| format!(" {w}"))), Typed::Words)),
            Trigger::Bought(t) => Some((t.map_or(String::new(), |t| t.to_string()), Typed::Count)),
            Trigger::Used { item, .. } => Some((item.map_or(String::new(), |t| t.to_string()), Typed::Count)),
            Trigger::Switched { id, on } => Some((format!("{id}{}", match on {
                None => "",
                Some(true) => " on",
                Some(false) => " off",
            }), Typed::Words)),
            Trigger::Petpet(k) => Some((k.map_or(String::new(), |t| t.to_string()), Typed::Count)),
            // Part 87: the button's words after `button`.
            t @ Trigger::Button { .. } => Some((neopets_sim::level_edit::trigger_text(t).trim_start_matches("button ").to_string(), Typed::Words)),
            // Part 90: a touch's two sides and within; a hit's piece and times.
            t @ Trigger::Touch { .. } => Some((neopets_sim::level_edit::trigger_text(t).trim_start_matches("touch ").to_string(), Typed::Words)),
            t @ Trigger::HitPiece { .. } => Some((neopets_sim::level_edit::trigger_text(t).trim_start_matches("hit ").to_string(), Typed::Words)),
            _ => None,
        },
        EvField::TestA(k) => test_field(e.tests.get(k)?, false),
        EvField::TestB(k) => test_field(e.tests.get(k)?, true),
        EvField::A(k) => action_field(e.actions.get(k)?, false),
        EvField::B(k) => action_field(e.actions.get(k)?, true),
    }
}

/// A value typed into the picked event put on it (Enter, Tab or a click elsewhere, as with the numbers).
fn commit_ev_typing(ed: &mut Editor, play: &mut crate::play::Play) {
    let Some((field, text)) = ed.ev_typing.take() else { return };
    ed.fresh = false;
    if let EvField::Anim(b) = field {
        anim_commit(ed, play, b, &text);
        return;
    }
    if field == EvField::WorldName {
        let name = text.trim().to_string();
        world_change(ed, play, |l, _| l.name = name);
        return;
    }
    if field == EvField::WorldSun {
        match neopets_sim::level_edit::world_light_from_text(&text) {
            Ok((sun, ambient)) => world_change(ed, play, |l, _| {
                l.sun = sun;
                l.ambient = ambient;
            }),
            Err(e) => ed.say(format!("Sun: {e} (sun YAW PITCH [colour R G B] [strength S], ambient R G B, or empty for the game's own light)")),
        }
        return;
    }
    // A Hierarchy row's name typed in place (part 43): left as it was shown, nothing changes.
    if let EvField::RowName(id) = field {
        let was = std::mem::take(&mut ed.name_was);
        if text.trim() != was.trim() {
            crate::level_editor::rename(ed, play, id, &text);
        }
        return;
    }
    // A name: the user's own (left as the Inspector showed it, nothing changes; emptied, it goes back to its own); the
    // picked group's (part 43).
    if field == EvField::Name {
        if let Some(g) = ed.group.filter(|g| ed.edits.groups.contains_key(g)) {
            ed.name_was.clear();
            crate::level_editor::rename(ed, play, g, &text);
            return;
        }
        let name = text.trim().to_string();
        let was = std::mem::take(&mut ed.name_was);
        let id = match ed.selected {
            Some(Sel::Piece(id) | Sel::PathPoint(id, _)) => id,
            _ => return,
        };
        if name == was.trim() || ed.edits.name(id) == Some(name.as_str()) {
            return;
        }
        ed.change(play, |e| {
            if name.is_empty() {
                e.names.remove(&id);
            } else {
                e.names.insert(id, name);
            }
        });
        return;
    }
    if field == EvField::PathWidth {
        match text.trim().parse::<f32>() {
            Ok(v) if v.is_finite() => {
                let (lo, hi) = neopets_sim::level_edit::PATH_WIDTH;
                let v = (v.clamp(lo, hi) * 100.0).round() / 100.0;
                if picked_path(ed).is_some_and(|(_, _, x)| x.width != v) {
                    path_change(ed, play, |x| x.width = v);
                }
            }
            _ if text.trim().is_empty() => {}
            _ => ed.say("That isn't a number"),
        }
        return;
    }
    if field == EvField::PointSound {
        match neopets_sim::level_edit::point_sound_from_text(&text) {
            Ok(s) => {
                if !matches!(picked_piece(ed), Some(Piece::Point(p)) if p.sound == s) {
                    piece_change(ed, play, |p| {
                        if let Piece::Point(pt) = p {
                            pt.sound = s;
                        }
                    });
                }
            }
            Err(e) => ed.say(format!("{e} (CUE radius R [inner R0] [volume V], or nothing for none)")),
        }
        return;
    }
    if field == EvField::TalkWho {
        let who = match text.trim().parse::<u32>() {
            Ok(v) => TalkWho::Added(v),
            Err(_) => TalkWho::Town(text.trim().to_string()),
        };
        talk_change(ed, play, |t| t.who = who);
        return;
    }
    if let EvField::Node(k) = field {
        if let Err(e) = talk_set_line(ed, play, k, &text) {
            ed.say(e);
        }
        return;
    }
    if let EvField::Step(k) = field {
        if let Err(e) = quest_set_step(ed, play, k, &text) {
            ed.say(e);
        }
        return;
    }
    if let EvField::FlagNote(f) = field {
        let said = flags_panel::note(ed, Some(f), None, &text);
        ed.say(said);
        return;
    }
    if let EvField::ValueNote(k) = field {
        if let Some(v) = ed.fl.values.get(k).cloned() {
            let said = flags_panel::note(ed, None, Some(&v), &text);
            ed.say(said);
        }
        return;
    }
    if field == EvField::Copies {
        if !text.trim().is_empty() {
            if let Err(e) = crate::level_editor::array_copies(ed, play, &text) {
                ed.say(e);
            }
        }
        return;
    }
    if field == EvField::LookSettings {
        let Some(p) = picked_piece(ed).cloned() else { return };
        match neopets_sim::level_edit::with_look_settings(&p, &text) {
            Ok(q) if q != p => match quest_name_taken(ed, &q) {
                Some(e) => ed.say(e),
                None => piece_change(ed, play, |x| *x = q),
            },
            Ok(_) => {}
            Err(e) => ed.say(format!("{e} ({})", look_help(&p))),
        }
        return;
    }
    if field == EvField::CamFov {
        match text.trim().parse::<f32>() {
            Ok(v) if v.is_finite() => {
                let (lo, hi) = neopets_sim::level_edit::CAMERA_FOVS;
                let v = (v.clamp(lo, hi) * 10.0).round() / 10.0;
                piece_change(ed, play, |p| {
                    if let Piece::Camera(k) = p {
                        k.fov = v;
                    }
                });
            }
            _ if text.trim().is_empty() => {}
            _ => ed.say("That isn't a number"),
        }
        return;
    }
    if matches!(field, EvField::DoorWorld | EvField::DoorWhere | EvField::ChestA | EvField::ChestB) {
        match text.trim().parse::<u32>() {
            Ok(v) => set_piece_number(ed, play, field, v),
            _ if text.trim().is_empty() => {}
            _ => ed.say("That isn't a whole number"),
        }
        return;
    }
    let mut err = None;
    event_change(ed, play, |e| {
        err = match field {
            EvField::WorldName | EvField::WorldSun | EvField::Name | EvField::PathWidth | EvField::CamFov | EvField::PointSound | EvField::LookSettings | EvField::Copies | EvField::DoorWorld | EvField::DoorWhere | EvField::ChestA | EvField::ChestB | EvField::TalkWho | EvField::Node(_) | EvField::Anim(_) | EvField::RowName(_) | EvField::Step(_) | EvField::FlagNote(_) | EvField::ValueNote(_) => None,
            EvField::Target => match (&mut e.trigger, text.trim().parse::<u32>()) {
                (Trigger::Timer(n) | Trigger::Out(n), _) => {
                    if neopets_sim::level_edit::value_name_ok(text.trim()) {
                        *n = text.trim().to_string();
                        None
                    } else {
                        Some("A timer's name: letters, digits and _, not starting with a digit")
                    }
                }
                (Trigger::Town(n), _) => {
                    *n = text.trim().to_string();
                    None
                }
                (Trigger::Cleared { id, wave }, _) => {
                    let w: Vec<&str> = text.split_whitespace().collect();
                    match (w.first().map(|x| x.parse::<u32>()), w.get(1).map(|x| x.parse::<u32>()), w.len()) {
                        (Some(Ok(i)), None, 1) => {
                            (*id, *wave) = (i, None);
                            None
                        }
                        (Some(Ok(i)), Some(Ok(k)), 2) if k > 0 => {
                            (*id, *wave) = (i, Some(k));
                            None
                        }
                        _ => Some("The spawner's id, then its wave (from 1) if only that one"),
                    }
                }
                // Bought: an item's or a shop's id, or nothing for anything.
                (Trigger::Bought(t), v) => {
                    *t = v.ok();
                    if text.trim().is_empty() || t.is_some() { None } else { Some("An item's or a shop's id, or nothing for anything bought") }
                }
                // Part 47: an item's id, or nothing for any item.
                (Trigger::Used { item, .. }, v) => {
                    *item = v.ok();
                    if text.trim().is_empty() || item.is_some() { None } else { Some("An item's id, or nothing for any item used") }
                }
                // Part 53: a puzzle piece's id, then on or off if only that way.
                (Trigger::Switched { id, on }, _) => {
                    let w: Vec<&str> = text.split_whitespace().collect();
                    match (w.first().and_then(|n| n.parse::<u32>().ok()), w.get(1).copied()) {
                        (Some(n), None) => {
                            (*id, *on) = (n, None);
                            None
                        }
                        (Some(n), Some(s @ ("on" | "off"))) => {
                            (*id, *on) = (n, Some(s == "on"));
                            None
                        }
                        _ => Some("The puzzle piece's id, then on or off if only that way: 4 on"),
                    }
                }
                // Part 87: a button by its action's word, then hold SECONDS and mode ID if wanted.
                (t @ Trigger::Button { .. }, _) => match neopets_sim::level_edit::button_trigger(&text) {
                    Ok(b) => {
                        *t = b;
                        None
                    }
                    Err(_) => Some("A button (jump, attack, talk, items, guard, run, l2, r2, l3, r3, up, down, left, right), then hold SECONDS and mode ID if wanted: jump hold 2 mode 5"),
                },
                // Part 90: the two sides (hero or a piece), then within R if wanted; the piece, then times N if wanted.
                (t @ Trigger::Touch { .. }, _) => match neopets_sim::level_edit::touch_trigger(&text) {
                    Ok(x) => {
                        *t = x;
                        None
                    }
                    Err(_) => Some("The two sides, each hero or a piece's id, then within R if wanted: hero 30 within 1"),
                },
                (t @ Trigger::HitPiece { .. }, _) => match neopets_sim::level_edit::hit_piece_trigger(&text) {
                    Ok(x) => {
                        *t = x;
                        None
                    }
                    Err(_) => Some("The piece's id, then times N (1 to 1000) if wanted: 20 times 3"),
                },
                // Part 54: a petpet's kind, or nothing for any petpet.
                (Trigger::Petpet(k), v) => {
                    *k = v.ok().and_then(|n| u8::try_from(n).ok()).filter(|n| *n <= 9);
                    if text.trim().is_empty() || k.is_some() { None } else { Some("A petpet's kind (a hero's is 0, 1, 3, 6 or 7), or nothing for any petpet") }
                }
                (Trigger::Talk(x) | Trigger::Pickup(x) | Trigger::Defeat(x) | Trigger::Locked(x) | Trigger::Broken(x) | Trigger::Enters(x) | Trigger::Dug(x) | Trigger::Gone(x), Ok(v)) => {
                    *x = v;
                    None
                }
                (_, Err(_)) => Some("That isn't a whole number"),
                _ => None,
            },
            EvField::TestA(k) => e.tests.get_mut(k).and_then(|t| set_test_field(t, false, &text).err()),
            EvField::TestB(k) => e.tests.get_mut(k).and_then(|t| set_test_field(t, true, &text).err()),
            EvField::A(k) => e.actions.get_mut(k).and_then(|a| set_action_field(a, false, &text).err()),
            EvField::B(k) => e.actions.get_mut(k).and_then(|a| set_action_field(a, true, &text).err()),
        };
    });
    if let Some(m) = err {
        ed.say(m);
    }
}

/// The picked chest's, breakable's or dig site's reward.
fn picked_reward(ed: &Editor) -> Option<neopets_sim::level_edit::Reward> {
    picked_chest(ed).map(|(_, c)| c.reward).or_else(|| picked_breakable(ed).map(|(_, b)| b.reward)).or_else(|| picked_dig(ed).map(|(_, d)| d.reward))
}

/// The picked hill or water.
fn picked_piece(ed: &Editor) -> Option<&Piece> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    ed.edits.pieces.get(&id)
}

/// The picked door's or chest's number `field` (None when it has none).
fn piece_number(ed: &Editor, field: EvField) -> Option<u32> {
    use neopets_sim::level_edit::{Action as A, Reward};
    match field {
        EvField::DoorWorld | EvField::DoorWhere => {
            let (_, d) = picked_door(ed)?;
            match (d.to.clone(), field) {
                (A::Go { pack, .. } | A::Warp { pack, .. }, EvField::DoorWorld) => Some(pack),
                (A::Go { point: n, .. } | A::Warp { entry: n, .. } | A::LandDoor { door: n }, _) => Some(n),
                _ => None,
            }
        }
        EvField::ChestA | EvField::ChestB => match (picked_reward(ed)?, field) {
            (Reward::Item { id, .. }, EvField::ChestA) => Some(id),
            (Reward::Item { count, .. }, _) => Some(count),
            (Reward::Money(n), EvField::ChestA) => Some(n),
            _ => None,
        },
        _ => None,
    }
}

/// A number typed into the picked door or chest put on it.
fn set_piece_number(ed: &mut Editor, play: &mut crate::play::Play, field: EvField, v: u32) {
    use neopets_sim::level_edit::{Action as A, Reward};
    if piece_number(ed, field) == Some(v) {
        return;
    }
    piece_change(ed, play, |p| match p {
        Piece::Door(d) => match (&mut d.to, field) {
            (A::Go { pack, .. } | A::Warp { pack, .. }, EvField::DoorWorld) => *pack = v,
            (A::Go { point: n, .. } | A::Warp { entry: n, .. } | A::LandDoor { door: n }, EvField::DoorWhere) => *n = v,
            _ => {}
        },
        Piece::Chest(neopets_sim::level_edit::Chest { reward, .. }) | Piece::Breakable(neopets_sim::level_edit::Breakable { reward, .. }) | Piece::Dig(neopets_sim::level_edit::Dig { reward, .. }) => match (reward, field) {
            (Reward::Item { id, .. }, EvField::ChestA) => *id = v,
            (Reward::Item { count, .. }, EvField::ChestB) => *count = v.clamp(1, 20),
            (Reward::Money(n), EvField::ChestA) => *n = v,
            _ => {}
        },
        _ => {}
    });
}

/// The keys while one of the event's values is typed: what the keyboard types (a number all chosen, so the first
/// key replaces it); Backspace, Enter or Tab (sets it) and Esc (leaves it as it was).
fn ev_typing_keys(ed: &mut Editor, play: &mut crate::play::Play, keys: &ButtonInput<KeyCode>, chars: &[char]) {
    let Some((field, mut text)) = ed.ev_typing.take() else { return };
    for &c in chars {
        if std::mem::take(&mut ed.fresh) {
            text.clear();
        }
        if text.chars().count() < if matches!(field, EvField::Node(_)) { 500 } else { 200 } {
            text.push(c);
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        if std::mem::take(&mut ed.fresh) {
            text.clear();
        } else {
            text.pop();
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        ed.fresh = false;
        return;
    }
    ed.ev_typing = Some((field, text));
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Tab]) {
        commit_ev_typing(ed, play);
    }
}

/// A click on one of the picked event's values: words or a number to type (a number all chosen, so the first key
/// replaces it), or a flag action's set-or-clear turned over.
fn ev_click(ed: &mut Editor, play: &mut crate::play::Play, field: EvField) {
    if ed.ev_typing.as_ref().is_some_and(|(f, _)| *f == field) {
        return;
    }
    commit_ev_typing(ed, play);
    if let EvField::B(k) = field {
        if picked_event(ed).is_some_and(|(_, e)| matches!(e.actions.get(k), Some(EvAction::Flag { .. } | EvAction::Spawn { .. } | EvAction::Shop { .. } | EvAction::Hazard { .. } | EvAction::Effect { .. } | EvAction::Loop { .. } | EvAction::Game { .. } | EvAction::Mode { .. } | EvAction::Finish { .. }))) {
            event_change(ed, play, |e| {
                if let Some(EvAction::Flag { on, .. } | EvAction::Spawn { on, .. } | EvAction::Shop { on, .. } | EvAction::Hazard { on, .. } | EvAction::Effect { on, .. } | EvAction::Loop { on, .. } | EvAction::Game { on, .. } | EvAction::Mode { on, .. } | EvAction::Finish { won: on, .. }) = e.actions.get_mut(k) {
                    *on = !*on;
                }
            });
            return;
        }
    }
    if let Some((text, how)) = ev_field(ed, field) {
        ed.ev_typing = Some((field, text));
        ed.fresh = how != Typed::Words;
    }
}

/// The name of an added thing by id, for the Inspector ("not found" when there's none).
fn thing_name(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, id: u32) -> String {
    match ed.edits.pieces.get(&id) {
        Some(Piece::Added(_) | Piece::Breakable(_) | Piece::Camera(_) | Piece::Spawner(_) | Piece::Mover(_) | Piece::Mode(_)) => name_of(ed, play, win, Sel::Piece(id)).0,
        _ => "not found".to_string(),
    }
}

/// An action's first and second values as the Inspector shows them (and whether dimmed).
fn action_text(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, a: &EvAction, second: bool) -> (String, bool) {
    let words = |t: &str, empty: &str| if t.is_empty() { (empty.to_string(), true) } else { (t.replace('\n', " / "), false) };
    match (a, second) {
        (EvAction::Text(t) | EvAction::Say { text: t, .. }, false) => words(t, "(click to type the words)"),
        (EvAction::Say { who, .. }, true) => words(who, "(who)"),
        (EvAction::Show(id) | EvAction::Hide(id), false) => (format!("thing {id}"), false),
        (EvAction::Show(id) | EvAction::Hide(id), true) => (thing_name(ed, play, win, *id), true),
        (EvAction::Flag { flag, .. }, false) => (format!("flag {flag}"), false),
        (EvAction::Flag { on, .. }, true) => ((if *on { "set" } else { "clear" }).to_string(), false),
        (EvAction::Set { name, .. } | EvAction::Add { name, .. }, false) => (name.clone(), false),
        (EvAction::Set { n, .. }, true) => (format!("= {n}"), false),
        (EvAction::Add { n, .. }, true) => (format!("{n:+}"), false),
        (EvAction::Give { item, .. } | EvAction::Take { item, .. }, false) => (format!("item {item}"), false),
        (EvAction::Give { n, .. } | EvAction::Take { n, .. }, true) => (format!("x {n}"), false),
        (EvAction::Money(n), false) => (format!("{n:+} Neopoints"), false),
        (EvAction::Heal, false) => ("health and magic full".to_string(), true),
        (EvAction::Save, false) => ("the save screen opens".to_string(), true),
        (EvAction::Quest { text, .. }, false) => words(text, "(click to type its step)"),
        (EvAction::Quest { name, .. }, true) | (EvAction::Done(name), false) | (EvAction::Step { name, .. }, true) => words(name, "(quest)"),
        (EvAction::Step { to: Some(n), .. }, false) => (format!("step {n}"), false),
        (EvAction::Step { to: None, .. }, false) => ("next step".to_string(), false),
        (EvAction::Wait(t), false) => (format!("{t} seconds"), false),
        (EvAction::Warp { pack, .. } | EvAction::Go { pack, .. } | EvAction::Exit { pack, .. }, false) => (format!("world {pack}"), false),
        (EvAction::Warp { entry, .. }, true) => (format!("entry {entry}"), false),
        (EvAction::Go { point, .. } | EvAction::Exit { point, .. }, true) => (format!("point {point}"), false),
        (EvAction::Credits, false) => ("the credits roll (then the title)".to_string(), true),
        (EvAction::LandDoor { door }, false) => (format!("the land's door {door}"), false),
        (EvAction::Line { pack, .. }, false) => match win.lines.get(pack) {
            Some((area, _)) => (format!("{area} ({pack})"), false),
            None => (format!("world {pack}"), false),
        },
        (EvAction::Line { pack, n }, true) => match win.lines.get(pack).map(|(_, l)| l) {
            Some(l) => match l.get(*n as usize) {
                Some(t) => (format!("{n}: {}", short(t, 70)), false),
                None => (format!("{n}: (it has lines 0 to {})", l.len().saturating_sub(1)), true),
            },
            None if win.lines.is_empty() => (format!("line {n}"), false),
            None => (format!("line {n} (that world has no text)"), true),
        },
        (EvAction::Camera { id, .. } | EvAction::Glide { id, .. }, false) => match ed.edits.pieces.get(id) {
            Some(Piece::Camera(_)) => (format!("camera {id}"), false),
            _ => (format!("camera {id} (not found)"), true),
        },
        (EvAction::Camera { look, at, .. }, true) => (look_name(ed, play, win, *look, *at).unwrap_or_else(|| "fixed".to_string()), false),
        (EvAction::Fade { out, seconds, colour, wait }, false) => (
            format!(
                "{} {}, over {seconds} s{}",
                if *out { "out to" } else { "in from" },
                match colour {
                    [0, 0, 0] => "black".to_string(),
                    [255, 255, 255] => "white".to_string(),
                    [r, g, b] => format!("red {r} green {g} blue {b}"),
                },
                if *wait { ", waiting" } else { "" }
            ),
            false,
        ),
        (EvAction::Letterbox { on, seconds, wait }, false) => (format!("bars {}, over {seconds} s{}", if *on { "in (held)" } else { "out" }, if *wait { ", waiting" } else { "" }), false),
        (EvAction::Shake { seconds, strength }, false) => (format!("for {seconds} s at {strength}"), false),
        (EvAction::Track { keys, look, at }, false) => (
            format!(
                "cameras {} over {} s{}",
                keys.iter().map(|k| k.1.to_string()).collect::<Vec<_>>().join(", "),
                keys.iter().map(|k| k.0).sum::<f32>(),
                look_name(ed, play, win, *look, *at).map_or(String::new(), |l| format!(", {l}"))
            ),
            false,
        ),
        (EvAction::Glide { seconds, .. }, true) => (format!("over {seconds} s"), false),
        (EvAction::Hurt { n, knock, from }, false) => (
            format!(
                "{n} HP{}{}",
                if *knock > 0.0 { format!(", pushed {knock}") } else { String::new() },
                from.map_or(String::new(), |f| format!(", away from {f}  {}", thing_name(ed, play, win, f)))
            ),
            false,
        ),
        (EvAction::HealBy(n), false) => (format!("+{n} HP"), false),
        (EvAction::Status { code, seconds }, false) => (
            format!(
                "{}{}",
                neopets_sim::level_edit::status_name(*code),
                match seconds {
                    -1 => " (its own length)".to_string(),
                    0 => " ended".to_string(),
                    s => format!(" for {s} s"),
                }
            ),
            false,
        ),
        // Part 47.
        (EvAction::Switch { hero, effects, fade }, false) => (
            format!("to {}{}{}", if *hero == 1 { "Roberta" } else { "Tor" }, if *effects { ", with its sound and sparkles" } else { "" }, if *fade { ", through white" } else { "" }),
            false,
        ),
        (EvAction::Swap(m), false) => (
            (match m {
                0 => "Tor only",
                1 => "Roberta only",
                2 => "either hero (free)",
                _ => "no switching (locked)",
            })
            .to_string(),
            false,
        ),
        (EvAction::Equip { mote, word, hero }, false) => (
            format!(
                "{} in the {} word{}",
                mote.map_or("nothing".to_string(), |m| format!("{m} {}", play.item_label(m as u16))),
                neopets_sim::level_edit::MOTE_WORDS[(*word as usize).min(2)],
                match hero {
                    Some(1) => " of Roberta",
                    Some(_) => " of Tor",
                    None => "",
                }
            ),
            false,
        ),
        (EvAction::Charge { mote, word, n }, false) => (
            format!(
                "{} {} {}",
                if *n > 0 { format!("+{n}") } else { n.to_string() },
                if *n > 0 { "to" } else { "used from" },
                mote.map_or_else(|| format!("the {} word's Mote", neopets_sim::level_edit::MOTE_WORDS[(*word as usize).min(2)]), |m| format!("{m} {}", play.item_label(m as u16)))
            ),
            false,
        ),
        (EvAction::Kill, false) => ("the hero dies (died events don't run)".to_string(), true),
        (EvAction::Control(on), false) => ((if *on { "the player moves the hero again" } else { "the player can't move the hero" }).to_string(), false),
        (EvAction::Checkpoint(p), false) => (format!("he starts again at point {p}"), false),
        (EvAction::Drop(p), false) => (format!("he falls from point {p}"), false),
        (EvAction::Hazard { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Hazard { on, .. }, true) => ((if *on { "on" } else { "off" }).to_string(), false),
        (EvAction::Effect { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Effect { on, .. }, true) => ((if *on { "start" } else { "stop" }).to_string(), false),
        (EvAction::Game { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Game { on, .. }, true) => ((if *on { "start" } else { "stop" }).to_string(), false),
        // Part 87: a mode on or off.
        (EvAction::Mode { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Mode { on, .. }, true) => ((if *on { "on" } else { "off" }).to_string(), false),
        // Part 91: a mode ended won or lost.
        (EvAction::Finish { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Finish { won, .. }, true) => ((if *won { "won (its end screen)" } else { "lost (its end screen)" }).to_string(), false),
        // Part 89: a copy of a piece, and the spawn's words; copies taken away.
        (EvAction::SpawnCopy(x), false) => (format!("{}  {}", x.id, thing_name(ed, play, win, x.id)), false),
        (EvAction::SpawnCopy(x), true) => {
            let w = neopets_sim::level_edit::spawn_copy_words(x);
            if w.is_empty() { ("where it stands, for good".to_string(), true) } else { (w.trim().to_string(), false) }
        }
        (EvAction::Despawn(None), false) => ("every thing spawned".to_string(), false),
        (EvAction::Despawn(Some(t)), false) => (format!("{t}  {}", thing_name(ed, play, win, *t)), false),
        // Part 45: a mover worked; a model's (or the level's object's) own clip.
        (EvAction::Mover { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Mover { go, wait, .. }, true) => (
            format!(
                "{}{}",
                match go {
                    neopets_sim::level_edit::MoverDo::Start => "start",
                    neopets_sim::level_edit::MoverDo::Stop => "stop",
                    neopets_sim::level_edit::MoverDo::Back => "back",
                },
                if *wait { ", waiting till it gets there" } else { "" }
            ),
            false,
        ),
        // Part 53: the puzzle pieces worked.
        (EvAction::Block { id, .. } | EvAction::Gate { id, .. } | EvAction::Flip { id, .. } | EvAction::Turn { id, .. } | EvAction::React { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Block { go, .. }, true) => (
            match go {
                neopets_sim::level_edit::BlockDo::Home => "put back where it was put".to_string(),
                neopets_sim::level_edit::BlockDo::To(p) => format!("put on point {p}"),
                neopets_sim::level_edit::BlockDo::Off => "taken out of play".to_string(),
                neopets_sim::level_edit::BlockDo::On => "put back in play".to_string(),
            },
            false,
        ),
        (EvAction::Gate { go, wait, .. }, true) => (
            format!(
                "{}{}",
                match go {
                    neopets_sim::level_edit::GateDo::Open => "opened",
                    neopets_sim::level_edit::GateDo::Shut => "shut",
                    neopets_sim::level_edit::GateDo::Toggle => "sent the other way",
                },
                if *wait { ", waiting till it gets there" } else { "" }
            ),
            false,
        ),
        (EvAction::Flip { on, .. }, true) => (
            match on {
                Some(true) => "set on",
                Some(false) => "set off",
                None => "flipped",
            }
            .to_string(),
            false,
        ),
        (EvAction::Turn { to, degrees, wait, .. }, true) => (
            format!(
                "{}{}",
                match (to, degrees) {
                    (true, Some(d)) => format!("round to face {d}"),
                    (false, Some(d)) => format!("turned {d} degrees"),
                    _ => "turned its step".to_string(),
                },
                if *wait { ", waiting" } else { "" }
            ),
            false,
        ),
        (EvAction::React { wait, .. }, true) => (format!("set off{}", if *wait { ", waiting till it is idle" } else { "" }), false),
        (EvAction::Animate { id, object: true, .. }, false) => (format!("the level's object {id}"), false),
        (EvAction::Animate { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Animate { how, wait, .. }, true) => (
            format!(
                "{}{}",
                match how {
                    neopets_sim::level_edit::AnimDo::Play(s) if *s == 1.0 => "its clip played once".to_string(),
                    neopets_sim::level_edit::AnimDo::Play(s) => format!("its clip played once at {s} times"),
                    neopets_sim::level_edit::AnimDo::Loop(s) if *s == 1.0 => "its clip looped".to_string(),
                    neopets_sim::level_edit::AnimDo::Loop(s) => format!("its clip looped at {s} times"),
                    neopets_sim::level_edit::AnimDo::Time(t) => format!("its clip held at {t} s"),
                    neopets_sim::level_edit::AnimDo::Stop => "its clip stopped".to_string(),
                    neopets_sim::level_edit::AnimDo::First => "its clip's first pose".to_string(),
                    neopets_sim::level_edit::AnimDo::Last => "its clip's last pose".to_string(),
                },
                if *wait { ", waiting" } else { "" }
            ),
            false,
        ),
        (EvAction::Clock(d), false) => (
            match d {
                neopets_sim::level_edit::ClockDo::Up(None) => "shown, counting up".to_string(),
                neopets_sim::level_edit::ClockDo::Up(Some(s)) => format!("shown, counting up to {s} s"),
                neopets_sim::level_edit::ClockDo::Down(s) => format!("shown, counting down from {s} s"),
                neopets_sim::level_edit::ClockDo::Stop => "held where it is".to_string(),
                neopets_sim::level_edit::ClockDo::Go => "running again".to_string(),
                neopets_sim::level_edit::ClockDo::Off => "hidden".to_string(),
                neopets_sim::level_edit::ClockDo::Colour([r, g, b]) => format!("its colour {r} {g} {b}"),
            },
            false,
        ),
        (EvAction::CameraOff, false) => ("back to the hero's camera".to_string(), true),
        // Part 35's blocks.
        (EvAction::If(tests), false) => (tests.iter().map(neopets_sim::level_edit::test_text).collect::<Vec<_>>().join(" and "), false),
        (EvAction::Else, false) => ("or else, when the if's tests fail".to_string(), true),
        (EvAction::End, false) => ("the block ends".to_string(), true),
        (EvAction::Repeat(n), false) => (format!("{n} times, to its end"), false),
        (EvAction::Meanwhile, false) => ("to its end, beside the rest".to_string(), true),
        // Part 88.
        (EvAction::Choose, false) => ("one part to its end, at random".to_string(), true),
        (EvAction::Or, false) => ("or the next part".to_string(), true),
        (EvAction::Random { name, .. } | EvAction::Best(name), false) => (name.clone(), false),
        (EvAction::Random { lo, hi, .. }, true) => (format!("from {lo} to {hi}, at random"), false),
        (EvAction::Pick(id), false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), true),
        (EvAction::Spawn { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Spawn { on, .. }, true) => ((if *on { "starts" } else { "stops" }).to_string(), false),
        (EvAction::Shop { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Shop { on, .. }, true) => ((if *on { "opens" } else { "shuts" }).to_string(), false),
        (EvAction::Fight(id), false) => match ed.edits.pieces.get(id) {
            Some(Piece::Boss(b)) => (format!("boss fight {id}: {}", crate::play::quests::boss_name(b.fight)), false),
            _ => (format!("boss fight {id} (not found)"), true),
        },
        (EvAction::Movie(n), false) => match win.movies.get(*n as usize) {
            Some(name) => (format!("movie {n}: {name}"), false),
            None => (format!("movie {n}"), false),
        },
        (EvAction::Walk { who: w, .. } | EvAction::Face { who: w, .. } | EvAction::Anim { who: w, .. }, false) | (EvAction::Face { at: w, .. }, true) => match w {
            None => ("the hero".to_string(), false),
            Some(id) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        },
        (EvAction::Place { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Home { who, wait }, false) => (format!("{who}  {}{}", thing_name(ed, play, win, *who), if *wait { ", waiting" } else { "" }), false),
        (EvAction::Walk { point, wait, .. }, true) => (format!("to point {point}{}", if *wait { ", waiting" } else { "" }), false),
        (EvAction::Place { point, .. }, true) => (format!("on point {point}"), false),
        (EvAction::Sound { cue, bank, .. }, false) => (crate::level_editor::sound_label(ed, *bank, *cue), false),
        (EvAction::Sound { at, .. }, true) => (at.map_or("heard everywhere".to_string(), |p| format!("from point {p}")), false),
        // Part 41: a looping sound (where it's heard), whether it starts or stops; the music; a stinger.
        (EvAction::Loop { cue, bank, at, .. }, false) => (format!("{}, {}", crate::level_editor::sound_label(ed, *bank, *cue), at.map_or("heard everywhere".to_string(), |p| format!("from point {p}"))), false),
        (EvAction::Loop { on, .. }, true) => ((if *on { "loop (on until a stop)" } else { "stop" }).to_string(), false),
        (EvAction::Music(t), false) => (
            match t {
                None => "back to the level's own music".to_string(),
                Some(neopets_sim::level_edit::Tune::Off) => "no music (it fades out)".to_string(),
                Some(neopets_sim::level_edit::Tune::Key(k)) => win.musics.iter().find(|(m, _)| m == k).map_or(format!("music {k}"), |(_, area)| format!("music {k}, like {area}")),
            },
            false,
        ),
        (EvAction::Sting(n), false) => (format!("stinger {n} (the game's short jingles, 0 to 18)"), false),
        (EvAction::Haze(h), false) => (match h {
            neopets_sim::level_edit::Haze::Off => "no haze".to_string(),
            neopets_sim::level_edit::Haze::From(p) => format!("{}'s haze", win.hazes.iter().find(|(w, _)| w == p).map_or(format!("world {p}"), |(_, a)| a.clone())),
            h => neopets_sim::level_edit::haze_text(h).trim_start_matches("haze ").to_string(),
        }, false),
        (EvAction::Move { id, .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Break(id), false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Timer { name, .. } | EvAction::Counter { name, .. }, false) => (name.clone(), false),
        (EvAction::Timer { seconds, repeat, .. }, true) => (
            match seconds {
                Some(s) => format!("{s} s{}", if *repeat { ", again and again" } else { "" }),
                None => "stopped".to_string(),
            },
            false,
        ),
        (EvAction::Counter { label, of, shown, .. }, true) => (
            match label {
                Some(l) => format!(
                    "shown as {l}{}{}",
                    of.map_or(String::new(), |n| format!(" of {n}")),
                    match shown {
                        neopets_sim::level_edit::Shown::List => "",
                        neopets_sim::level_edit::Shown::Score => ", the HUD's score",
                        neopets_sim::level_edit::Shown::Lives => ", the HUD's lives",
                    }
                ),
                None => "taken off the screen".to_string(),
            },
            false,
        ),
        (EvAction::Anim { who, anim, looped, wait }, true) => (
            match anim {
                neopets_sim::level_edit::Clip::Stop => "back to its own".to_string(),
                neopets_sim::level_edit::Clip::Number(a) => format!("animation {a}{}{}", if *looped { ", round and round" } else { "" }, if *wait { ", waiting" } else { "" }),
                neopets_sim::level_edit::Clip::Named(n) => format!(
                    "{n} ({}){}{}",
                    ed.edits.anim_names.get(&(*who, n.clone())).map_or("no such name".to_string(), |a| format!("animation {a}")),
                    if *looped { ", round and round" } else { "" },
                    if *wait { ", waiting" } else { "" }
                ),
            },
            false,
        ),
        (EvAction::Ride { path, .. }, false) => match ed.edits.pieces.get(path) {
            Some(Piece::Path(_)) => (format!("path {path}"), false),
            _ => (format!("path {path} (not found)"), true),
        },
        (EvAction::Ride { seconds, up, look, at, .. }, true) => (format!("over {seconds} s, {up} up{}", look_name(ed, play, win, *look, *at).map_or(String::new(), |l| format!(", {l}"))), false),
        (EvAction::Move { point, seconds, wait, .. }, true) => (format!("to point {point} over {seconds} s{}", if *wait { ", waiting" } else { "" }), false),
        // Part 50: the bar's character and name; a message's words and seconds; a prompt's words, button and seconds.
        (EvAction::Bar { id: Some(id), .. }, false) => (format!("{id}  {}", thing_name(ed, play, win, *id)), false),
        (EvAction::Bar { id: None, .. }, false) => ("off".to_string(), false),
        (EvAction::Bar { id: Some(_), name }, true) => name.as_ref().map_or(("its own name".to_string(), true), |n| (format!("named \"{n}\""), false)),
        (EvAction::Message { text: Some(t), .. } | EvAction::Prompt { text: Some(t), .. }, false) => words(t, "(click to type the words)"),
        (EvAction::Message { text: None, .. } | EvAction::Prompt { text: None, .. }, false) => ("off".to_string(), false),
        (EvAction::Message { text: Some(_), seconds }, true) => (format!("for {seconds} s"), false),
        (EvAction::Prompt { button, text, seconds }, true) => (
            format!(
                "{}{}",
                neopets_sim::level_edit::PROMPT_BUTTONS.get(*button as usize).copied().unwrap_or("l1").to_uppercase(),
                match (text, seconds) {
                    (None, _) => String::new(),
                    (Some(_), Some(s)) => format!(", for {s} s"),
                    (Some(_), None) => ", until taken off".to_string(),
                }
            ),
            false,
        ),
        _ => (String::new(), true),
    }
}

/// What a shot looks at, as the Inspector says it: the hero, an added thing by id and name, or None (fixed).
fn look_name(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, look: bool, at: Option<u32>) -> Option<String> {
    match (look, at) {
        (false, _) => None,
        (true, None) => Some("looking at the hero".to_string()),
        (true, Some(t)) => Some(format!("looking at {t} {}", thing_name(ed, play, win, t))),
    }
}

/// At most `n` characters of a text, with "..." when cut.
fn short(t: &str, n: usize) -> String {
    if t.chars().count() <= n { t.to_string() } else { format!("{}...", t.chars().take(n).collect::<String>()) }
}

/// Whether an action has a second value.
fn action_two(a: &EvAction) -> bool {
    !matches!(
        a,
        EvAction::Text(_)
            | EvAction::Money(_)
            | EvAction::Heal
            | EvAction::Save
            | EvAction::Done(_)
            | EvAction::Wait(_)
            | EvAction::CameraOff
            | EvAction::Movie(_)
            | EvAction::Fight(_)
            | EvAction::Break(_)
            | EvAction::Fade { .. }
            | EvAction::Letterbox { .. }
            | EvAction::Shake { .. }
            | EvAction::Track { .. }
            | EvAction::Hurt { .. }
            | EvAction::HealBy(_)
            | EvAction::Status { .. }
            | EvAction::Switch { .. }
            | EvAction::Swap(_)
            | EvAction::Equip { .. }
            | EvAction::Charge { .. }
            | EvAction::Kill
            | EvAction::Control(_)
            | EvAction::Checkpoint(_)
            | EvAction::Drop(_)
            | EvAction::If(_)
            | EvAction::Else
            | EvAction::End
            | EvAction::Repeat(_)
            | EvAction::Meanwhile
            | EvAction::Choose
            | EvAction::Or
            | EvAction::Best(_)
            | EvAction::Pick(_)
            | EvAction::Despawn(_)
    )
}

/// How deep in blocks an action stands, after `before` (an `else` or `end` stands at its block's own depth): the
/// Inspector marks it with as many `>`.
fn block_depth(before: &[EvAction], a: &EvAction) -> usize {
    let mut depth = 0usize;
    for b in before {
        if b.opens() {
            depth += 1;
        } else if *b == EvAction::End {
            depth = depth.saturating_sub(1);
        }
    }
    if matches!(a, EvAction::Else | EvAction::End) { depth.saturating_sub(1) } else { depth }
}

/// A test's first value, its switch and its second value as the Inspector shows them.
fn test_texts(t: &Test) -> [String; 3] {
    match t {
        Test::Flag { flag, on } => [format!("flag {flag}"), "is".into(), (if *on { "set" } else { "clear" }).into()],
        Test::Value { name, op, n } => [name.clone(), op.word().into(), n.to_string()],
        Test::Item { id, op, n } => [format!("item {id}"), op.word().into(), n.to_string()],
        Test::Money { op, n } => ["Neopoints".into(), op.word().into(), n.to_string()],
        Test::Quest { name, is } => [name.clone(), "is".into(), match is {
            QuestIs::New => "not started".into(),
            QuestIs::Active => "under way".into(),
            QuestIs::Done => "done".into(),
        }],
        Test::Alive { id, op, n } => [format!("of {id}"), op.word().into(), n.to_string()],
        Test::Hp { id, op, n } => [format!("of {id}"), op.word().into(), n.to_string()],
        Test::HeroHp { op, n } => ["the hero's HP".into(), op.word().into(), n.to_string()],
        Test::Near { id, r } => [format!("to {id}"), "within".into(), r.to_string()],
        Test::Hero(h) => ["playing".into(), "as".into(), (if *h == 1 { "Roberta" } else { "Tor" }).into()],
        Test::Chance(n) => ["a roll".into(), "of".into(), format!("{n} in 100")],
        Test::Time { op, s } => ["seconds here".into(), op.word().into(), s.to_string()],
        Test::Movie { n, seen } => [format!("movie {n}"), "is".into(), (if *seen { "seen" } else { "unseen" }).into()],
        Test::Clock { op, s } => ["the clock's seconds".into(), op.word().into(), s.to_string()],
        Test::Score { id, op, n } => [format!("score of {id}"), op.word().into(), n.to_string()],
        Test::Mote { word, element } => [
            format!("{} Mote", neopets_sim::level_edit::MOTE_WORDS[(*word as usize).min(2)]),
            "is".into(),
            (if *element == 0 { "none" } else { neopets_sim::level_edit::element_name(*element) }).into(),
        ],
        Test::Dig { id, is } => [format!("dig {id}"), "is".into(), match is {
            neopets_sim::level_edit::DigIs::New => "map not held".into(),
            neopets_sim::level_edit::DigIs::Held => "map held".into(),
            neopets_sim::level_edit::DigIs::Dug => "dug up".into(),
        }],
        Test::Step { name, op, n } => [format!("{name}'s step"), op.word().into(), n.to_string()],
        // Part 53.
        Test::Switch { id, on } => [format!("switch {id}"), "is".into(), (if *on { "on" } else { "off" }).into()],
        Test::Gate { id, open } => [format!("gate {id}"), "is".into(), (if *open { "open" } else { "shut" }).into()],
        Test::Facing { id, degrees } => [format!("statue {id}"), "faces".into(), format!("{degrees} degrees")],
        Test::Petpet(k) => ["the hero's petpet".into(), "is".into(), match k {
            None => "none".into(),
            Some(neopets_sim::level_edit::PET_ANY) => "any".into(),
            Some(k) => format!("kind {k}"),
        }],
        Test::Players { op, n } => ["players".into(), op.word().into(), n.to_string()],
        // Part 88.
        Test::Best { name, than: None } => [format!("{name} now"), "beats".into(), "its best".into()],
        Test::Best { name, than: Some((op, n)) } => [format!("{name}'s best"), op.word().into(), n.to_string()],
        // Part 89.
        Test::Spawned { id: None, op, n } => ["things spawned".into(), op.word().into(), n.to_string()],
        Test::Spawned { id: Some(t), op, n } => [format!("copies of {t}"), op.word().into(), n.to_string()],
        Test::Hits { id, op, n } => [format!("hits on {id}"), op.word().into(), n.to_string()],
    }
}

/// A click on a Hierarchy row: picks it alone (a double click frames it), Ctrl adds or lets it go, Shift picks the
/// run from the last row clicked; the world's row lets everything go.
#[allow(clippy::too_many_arguments)]
fn row_click(ed: &mut Editor, ui: &mut EditorUi, play: &crate::play::Play, dev: &mut DevMenu, k: usize, now: f32, ctrl: bool, shift: bool) {
    let at = ui.top + k;
    let Some(row) = ui.rows.get(at) else { return };
    if let Some(k) = row.own {
        if let Some(f) = ed.own_fold.get_mut(k as usize) {
            *f = !*f;
        }
        return;
    }
    if let Some(p) = row.look {
        if let Some(fc) = dev.free.as_mut() {
            fc.focus(Vec3::from(p) + Vec3::Y, 8.0);
            ed.view_dist = 8.0;
        }
        ed.say(format!("{} is the world's own character: \"New world on this land\" (the + menu) brings the world's characters in to edit", row.name));
        return;
    }
    let Some(s) = row.sel else {
        ed.selected = None;
        ed.also.clear();
        return;
    };
    if shift {
        if let Some(a) = ui.anchor.and_then(|a| ui.rows.iter().position(|r| r.sel == Some(a))) {
            let run: Vec<Sel> = ui.rows[a.min(at)..=a.max(at)].iter().filter_map(|r| r.sel).filter(|x| *x != s).collect();
            ed.selected = None;
            ed.also.clear();
            for x in run {
                ed.pick_more(x);
            }
            ed.pick_more(s);
            let n = ed.picked().len();
            ed.say(format!("{n} things picked; they move together"));
            ui.seen = ed.selected;
            return;
        }
    }
    if ctrl {
        ed.pick_toggle(s);
        ui.anchor = Some(s);
        ui.seen = ed.selected;
        return;
    }
    let double = ui.last_click.is_some_and(|(t, was)| was == s && now - t < 0.4);
    ui.last_click = if double { None } else { Some((now, s)) };
    ed.pick_only(s);
    ui.anchor = Some(s);
    ui.seen = ed.selected;
    if double {
        focus(ed, play, dev);
    }
}

/// The panels' clicks, the Hierarchy's wheel and search, the Inspector's numbers (typed, or slid by dragging their
/// X, Y and Z) and the toolbar. Runs after `ui_pointer`, before the camera's and the view's mouse.
#[allow(clippy::too_many_arguments)]
pub fn ui_input(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time<bevy::time::Real>>,
    mut ed: ResMut<Editor>,
    mut ui: ResMut<EditorUi>,
    play: Option<ResMut<PlayState>>,
    mut dev: ResMut<DevMenu>,
    cameras: Query<&Transform, With<Orbit>>,
    win: Res<crate::level_add::AddWindow>,
    mut keyboard: MessageReader<KeyboardInput>,
) {
    // What the keyboard typed this frame (an event's words take it).
    let chars: Vec<char> = keyboard
        .read()
        .filter(|k| k.state.is_pressed())
        .flat_map(|k| match &k.logical_key {
            Key::Character(c) => c.chars().collect::<Vec<char>>(),
            Key::Space => vec![' '],
            _ => Vec::new(),
        })
        .filter(|c| !c.is_control())
        .collect();
    if !ed.open {
        return;
    }
    // NEOPETS_EDITOR_TEST's `type WORDS` (diagnostic): the words typed, as the keyboard's text would be.
    let mut chars = chars;
    ed.test_do.retain(|a| match a.strip_prefix("type ") {
        Some(words) => {
            chars.extend(words.chars());
            false
        }
        None => true,
    });
    // A bug report's note being typed has the keyboard's text (report 380; `hush_keys` lets the keys go).
    if dev.debug.note_open {
        chars.clear();
    }
    if ed.search.is_none() {
        ed.search_all = false;
        ed.search_back = None;
    }
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let ui = &mut *ui;
    let now = time.elapsed_secs();
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = ed.test_shift || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    // Part 43: the Hierarchy's script words; the picked group let go when what is picked isn't its pieces.
    group_script(&mut ed, ui, play, &win);
    if let Some(g) = ed.group {
        let picked = ed.picked();
        let mut have: Vec<u32> = picked.iter().filter_map(|s| if let Sel::Piece(id) = s { Some(*id) } else { None }).collect();
        have.sort();
        if !ed.edits.groups.contains_key(&g) || have.len() != picked.len() || have != ed.edits.group_pieces(g) {
            ed.group = None;
        }
    }
    if ed.selected != ui.seen {
        match ed.selected {
            Some(Sel::Object(_)) if own_shut(&ed, 0) => ed.own_fold[0] = !ed.own_fold[0],
            Some(Sel::Scenery(_)) if own_shut(&ed, 2) => ed.own_fold[2] = !ed.own_fold[2],
            _ => {}
        }
    }
    ui.rows = hierarchy(&ed, play, &win, &ui.filter);
    let fit = ui.fit.max(1);
    // The main pick, picked anywhere else, is brought into the Hierarchy's view.
    if ed.selected != ui.seen {
        ui.seen = ed.selected;
        if let Some(i) = ed.selected.and_then(|s| ui.rows.iter().position(|r| r.sel == Some(s))) {
            if i < ui.top {
                ui.top = i;
            } else if i >= ui.top + fit {
                ui.top = i + 1 - fit;
            }
        }
    }
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / crate::PIXELS_PER_LINE,
    };
    if lines != 0.0 && ui.over == Some(Pane::Hierarchy) && ui.bars.held().is_none() {
        ui.top = (ui.top as i64 - lines.round() as i64 * 3).max(0) as usize;
    }
    // Report 407: its scroll bar dragged or clicked.
    if let Some(first) = ui.bars.take(scroll_bar::Bar::Hierarchy) {
        ui.top = first.round().max(0.0) as usize;
    }
    ui.top = ui.top.min(ui.rows.len().saturating_sub(fit));
    let span = scroll_bar::Span { first: ui.top as f32, shown: fit as f32, total: ui.rows.len() as f32 };
    ui.bars.set(scroll_bar::Bar::Hierarchy, span);
    if ed.typing.is_some() {
        typing_keys(&mut ed, play, &keys);
    }
    if ed.ev_typing.is_some() {
        ev_typing_keys(&mut ed, play, &keys, &chars);
    } else if keys.just_pressed(KeyCode::F2) && ed.typing.is_none() && ed.search.is_none() {
        // F2 renames the picked group's or piece's row in place, as Unity's (part 43).
        let id = ed.group.or(match ed.selected {
            Some(Sel::Piece(id) | Sel::PathPoint(id, _)) => Some(id),
            _ => None,
        });
        if let Some(id) = id {
            rename_in_place(&mut ed, ui, play, &win, id);
        }
    }
    if ed.search == Some(Search::Hierarchy) {
        let (mut all, mut back) = (ed.search_all, ed.search_back);
        if search_keys(&keys, now, &mut ui.filter, &mut all, &mut back) {
            ui.top = 0;
        }
        (ed.search_all, ed.search_back) = (all, back);
        if keys.any_just_pressed([KeyCode::Escape, KeyCode::Enter, KeyCode::NumpadEnter]) {
            ed.search = None;
        }
    }
    // A panel's border dragged (report 379): the panel follows the mouse while the button is held, and its size is
    // kept for the next run when it is let go.
    if let Some(k) = ui.border {
        if !mouse.pressed(MouseButton::Left) {
            ui.border = None;
            save_panels();
        } else if let Some(c) = ui.cursor {
            let v = border_to(k, c, ui.size, [hier_w(), insp_w(), proj_h()]);
            if v != panel(k) {
                set_panel(k, v);
            }
        }
    }
    // A number slid by its label: it follows the mouse across while the button is held, one undo step for it all.
    if ui.scrub.is_some() && !mouse.pressed(MouseButton::Left) {
        if let Some(s) = ui.scrub.take() {
            if ed.edits != s.before {
                ed.undo.push(s.before);
                ed.redo.clear();
                ed.apply(play);
                ed.save_now();
            }
        }
    }
    if let (Some(s), Some(c)) = (ui.scrub.as_mut(), ui.cursor) {
        {
            let dx = c.x - s.x0;
            if s.moved || dx.abs() >= 2.0 {
                s.moved = true;
                let (rate, step) = match s.field {
                    Field::At(_) => (0.05, 0.01),
                    Field::Turn(_) => (0.5, 0.1),
                    Field::Size(_) => (0.01, 0.01),
                };
                let rate = rate * if shift { 4.0 } else if alt { 0.1 } else { 1.0 };
                let v = ((s.field.get(&s.start) + dx * rate) / step).round() * step;
                let mut p = s.start;
                s.field.set(&mut p, v);
                ed.edits = s.before.clone();
                ed.place_quiet(play, s.sel, p);
                // A scenery piece's scene is made again each time it is put in the world: a few times a second.
                if !ed.picked().iter().any(|x| matches!(x, Sel::Scenery(_))) || now - ed.last_apply >= 0.2 {
                    ed.last_apply = now;
                    ed.apply(play);
                }
            }
        }
    }
    // A Hierarchy row dragged (part 43): let go on a group's row, what it drags goes in that group; on a piece's row,
    // beside it; on the world's row or under the rows, to the top. Held still, a row picked with others is picked alone.
    if let (Some(d), Some(c)) = (ui.row_drag.as_mut(), ui.cursor) {
        if !d.moving && c.distance(d.from) > 4.0 {
            d.moving = true;
        }
    }
    if ui.row_drag.is_some() && !mouse.pressed(MouseButton::Left) {
        if let Some(d) = ui.row_drag.take() {
            if d.moving {
                if let Some(to) = row_drop(&ed, ui) {
                    crate::level_editor::group_put(&mut ed, play, &d.ids, to);
                }
            } else if let Some((k, ctrl, shift)) = d.click {
                row_click(&mut ed, ui, play, &mut dev, k, now, ctrl, shift);
            }
        }
    }
    // A right click on an option's button steps it back (report 383; `steps_back`).
    let rev = mouse.just_pressed(MouseButton::Right) && !mouse.pressed(MouseButton::Left) && ui.under.is_some_and(steps_back);
    if !mouse.just_pressed(MouseButton::Left) && !rev {
        return;
    }
    let hit = ui.under;
    // A click anywhere sets a number being typed (as Unity does when its field loses the keys) and lets a search go.
    if ed.typing.is_some() && !matches!(hit, Some(Hit::Value(_))) {
        commit_typing(&mut ed, play);
    }
    if ed.ev_typing.is_some() && !matches!(hit, Some(Hit::WorldName | Hit::WorldSun | Hit::EvTarget | Hit::TestA(_) | Hit::TestB(_) | Hit::ActA(_) | Hit::ActB(_) | Hit::Rename | Hit::PathWidth | Hit::CamFov | Hit::PointSound | Hit::LookSettings | Hit::Copies | Hit::DoorWorld | Hit::DoorWhere | Hit::ChestA | Hit::ChestB | Hit::TalkWho | Hit::NodeLine(_) | Hit::StepLine(_) | Hit::Anim(_))) {
        commit_ev_typing(&mut ed, play);
    }
    if ed.search.is_some() && !matches!(hit, Some(Hit::HierSearch | Hit::ProjSearch)) {
        ed.search = None;
    }
    if !matches!(hit, Some(Hit::Create | Hit::Pane(Pane::Menu))) && !hit.is_some_and(in_create_menu) {
        ui.menu = false;
    }
    if !matches!(hit, Some(Hit::Layers | Hit::LayersAll | Hit::Layer(_) | Hit::Pane(Pane::Menu))) {
        ui.layers_menu = false;
    }
    // Part 64: an entry of the File menu, or anything else, shuts it.
    if !matches!(hit, Some(Hit::File | Hit::Pane(Pane::Menu))) {
        ui.file_menu = false;
    }
    let Some(hit) = hit else { return };
    // A row's fold box where it has no fold (a piece's), and its eye and lock boxes where it has none (the world's and
    // the level's own things), are the row itself (part 43).
    let hit = match hit {
        Hit::Fold(k) | Hit::Eye(k) | Hit::Lock(k) => match ui.rows.get(ui.top + k) {
            Some(r) if r.group.is_none() && (matches!(hit, Hit::Fold(_)) || !matches!(r.sel, Some(Sel::Piece(_)))) => Hit::Row(k),
            _ => hit,
        },
        h => h,
    };
    let camera = cameras.iter().next().copied().unwrap_or_default();
    match hit {
        Hit::Tool(t) => ed.tool = t,
        Hit::Pivot => pivot_toggle(&mut ed),
        Hit::Space => space(&mut ed),
        Hit::Play => ed.go_play = true,
        Hit::PlayHere => ed.test_do.push("play here".into()),
        Hit::PointPlay => {
            if let Some(Sel::Piece(id)) = ed.selected {
                ed.test_do.push(format!("play point {id}"));
            }
        }
        Hit::Step => {
            dev.step = true;
            ed.say("The game ran one step");
        }
        Hit::Help => ed.help = !ed.help,
        Hit::Close => ed.leave = true,
        Hit::Hidden => toggle_hidden(&mut ed, play),
        Hit::GridShown => {
            ed.grid.shown = !ed.grid.shown;
            crate::level_editor::save_grid(&ed);
        }
        Hit::NavShown => {
            ed.nav_shown = !ed.nav_shown;
            let on = ed.nav_shown;
            ed.say(if on { "The walking meshes are drawn: where townsfolk and enemies can walk, a colour for each" } else { "The walking meshes are hidden" });
        }
        Hit::GridStep => {
            ed.grid.step = if rev { crate::level_editor::GridSet::prev(&crate::level_editor::GRID_STEPS, ed.grid.step) } else { crate::level_editor::GridSet::next(&crate::level_editor::GRID_STEPS, ed.grid.step) };
            crate::level_editor::save_grid(&ed);
            let s = number(ed.grid.step);
            ed.say(format!("The grid's step is {s}"));
        }
        Hit::Snap => {
            ed.grid.snap = !ed.grid.snap;
            crate::level_editor::save_grid(&ed);
            let on = ed.grid.snap;
            ed.say(if on { "Moves snap to the grid and turns to their step (Ctrl lets them go free)" } else { "Moves and turns go free (Ctrl snaps them)" });
        }
        Hit::Angle => {
            ed.grid.angle = if rev { crate::level_editor::GridSet::prev(&crate::level_editor::ANGLE_STEPS, ed.grid.angle) } else { crate::level_editor::GridSet::next(&crate::level_editor::ANGLE_STEPS, ed.grid.angle) };
            crate::level_editor::save_grid(&ed);
            let s = number(ed.grid.angle);
            ed.say(format!("Turns snap to {s} degrees"));
        }
        Hit::Measure => crate::level_editor::measure_toggle(&mut ed),
        Hit::Align(k) => crate::level_editor::align_picked(&mut ed, play, k),
        Hit::Spread(k) => crate::level_editor::spread_picked(&mut ed, play, k),
        Hit::Copies => ev_click(&mut ed, play, EvField::Copies),
        Hit::Ids => {
            ed.show_ids = !ed.show_ids;
            let on = ed.show_ids;
            ed.say(if on { "Each piece's id is written over it" } else { "The ids are hidden" });
        }
        Hit::Create => ui.menu = !ui.menu,
        // Part 64: the File menu.
        Hit::File => ui.file_menu = !ui.file_menu,
        Hit::FileOpen => {
            ed.folder_ask = Some("Your worlds");
            ed.say("Open: the Project panel's Worlds folders list your worlds and the game's; double-click one to go there with the editor open");
        }
        Hit::FileSave => file_save(&mut ed),
        Hit::FileSaveAs => file_save_as(&mut ed, play),
        Hit::FileRevert => file_revert(&mut ed, play),
        Hit::FileVersions => {
            ed.folder_ask = Some("Saved versions");
            ed.say("The versions kept of this world, the newest first: double-click one to put it back (Ctrl+Z undoes it)");
        }
        Hit::FileExport => {
            world_export(&mut ed);
        }
        Hit::FileLiveLink => super::live_link::switch(&mut ed),
        Hit::FileTests => {
            let said = crate::world_tests::start(ed.pack);
            ed.say(said);
        }
        Hit::FileQuestMap => {
            super::quest_map_view::open(&mut ed);
            ui.file_menu = false;
        }
        Hit::FileImport => {
            ed.folder_ask = Some("World files");
            ed.say("The world files in the levels folder's worlds folder: double-click one to bring it in as a new world of yours");
        }
        Hit::CreateBox | Hit::CreateRamp => {
            new_solid(&mut ed, play, &camera, if hit == Hit::CreateRamp { Shape::Ramp } else { Shape::Box });
            ui.menu = false;
        }
        Hit::CreateEventBox | Hit::CreateEventCylinder => {
            new_event(&mut ed, play, &camera, if hit == Hit::CreateEventCylinder { Shape::Cylinder } else { Shape::Box }, Trigger::Area);
            ui.menu = false;
        }
        Hit::CreateEventWhen => {
            // A talk event when an added character is picked, a pickup event for an item, else one for the tests.
            let trigger = match ed.selected {
                Some(Sel::Piece(id)) => match ed.edits.pieces.get(&id) {
                    Some(Piece::Added(a)) if matches!(a.thing, Thing::Character { .. }) => Trigger::Talk(id),
                    Some(Piece::Added(a)) if matches!(a.thing, Thing::Item { .. }) => Trigger::Pickup(id),
                    _ => Trigger::When,
                },
                _ => Trigger::When,
            };
            new_event(&mut ed, play, &camera, Shape::Box, trigger);
            ui.menu = false;
        }
        Hit::CreatePoint => {
            new_point(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreatePath => {
            new_path(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateWall => {
            new_wall(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::SolidSeen => toggle_seen(&mut ed, play),
        Hit::CreateSave => {
            new_save(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateDoor => {
            new_door(&mut ed, play, &camera);
            ui.menu = false;
        }
        // Part 51: a walk-in door (an area exit) and a map icon.
        Hit::CreateExit => {
            crate::level_editor::new_exit(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateMapIcon => {
            crate::level_editor::new_map_icon(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CampaignStart | Hit::CampaignWorld => {
            crate::level_editor::campaign_here(&mut ed, hit == Hit::CampaignStart);
            ui.menu = false;
        }
        Hit::MapPicture => {
            crate::level_editor::map_picture(&mut ed);
            ui.menu = false;
        }
        Hit::CreateChest => {
            new_chest(&mut ed, play, &camera, &win.chests);
            ui.menu = false;
        }
        Hit::CreateDig => {
            new_dig(&mut ed, play, &camera, &win.digs);
            ui.menu = false;
        }
        Hit::CreateBreak => {
            new_breakable(&mut ed, play, &camera, &win.breakables);
            ui.menu = false;
        }
        Hit::CreateHill => {
            new_hill(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateWater => {
            new_water(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateCut => {
            crate::level_editor::new_cut(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateBoss => {
            crate::level_editor::new_boss(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::BossFight => piece_change(&mut ed, play, |p| {
            if let Piece::Boss(b) = p {
                b.fight = step_k(b.fight, neopets_sim::level_edit::BOSS_FIGHTS.len() as u32, rev);
            }
        }),
        // The reaches it steps through: 8 (as left out), 12, 20, 30, only an event's Fight, 4.
        Hit::BossNear => piece_change(&mut ed, play, |p| {
            if let Piece::Boss(b) = p {
                const NEARS: [f32; 6] = [neopets_sim::level_edit::BOSS_NEAR, 12.0, 20.0, 30.0, 0.0, 4.0];
                b.near = step_way(&NEARS, &b.near, rev);
            }
        }),
        Hit::BossBack => {
            // Where he stood, the world's start, then each entry point.
            let mut ways: Vec<Option<u32>> = vec![None, Some(0)];
            ways.extend(ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Point(_))).map(|(id, _)| Some(*id)));
            piece_change(&mut ed, play, |p| {
                if let Piece::Boss(b) = p {
                    b.back = step_way(&ways, &b.back, rev);
                }
            });
        }
        Hit::BossKit => piece_change(&mut ed, play, |p| {
            if let Piece::Boss(b) = p {
                b.kit = !b.kit;
            }
        }),
        Hit::CreateLamp => {
            crate::level_editor::new_lamp(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateHazeZone => {
            crate::level_editor::new_haze_zone(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateLightZone => {
            crate::level_editor::new_light_zone(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateMusicZone => {
            crate::level_editor::new_music_zone(&mut ed, play, &camera, &win);
            ui.menu = false;
        }
        Hit::CreateSpawner => {
            crate::level_editor::new_spawner(&mut ed, play, &camera, &win);
            ui.menu = false;
        }
        Hit::CreateShop => {
            crate::level_editor::new_shop(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateHazard => {
            crate::level_editor::new_hazard(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateEffect => {
            crate::level_editor::new_effect(&mut ed, play, &camera, None, None);
            ui.menu = false;
        }
        Hit::CreateMover => {
            crate::level_editor::new_mover(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateBook => {
            crate::level_editor::new_book(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateSign => {
            crate::level_editor::new_sign(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateMode => {
            crate::level_editor::new_mode(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreateGame(k) => {
            crate::level_editor::new_game(&mut ed, play, &camera, neopets_sim::level_edit::GAME_WORDS[k as usize % neopets_sim::level_edit::GAME_WORDS.len()]);
            ui.menu = false;
        }
        Hit::CreateClimb(k) => {
            crate::level_editor::new_climb(&mut ed, play, &camera, crate::level_editor::CLIMB_KINDS[k as usize % crate::level_editor::CLIMB_KINDS.len()]);
            ui.menu = false;
        }
        Hit::CreatePuzzle(k) => {
            let words = neopets_sim::level_edit::PUZZLE_WORDS;
            crate::level_editor::new_puzzle(&mut ed, play, &camera, words[k as usize % words.len()]);
            ui.menu = false;
        }
        Hit::CreateFall => {
            crate::level_editor::new_fall(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::LookSettings => ev_click(&mut ed, play, EvField::LookSettings),
        Hit::CreateCylinder | Hit::CreateSteps => {
            new_solid(&mut ed, play, &camera, if hit == Hit::CreateSteps { Shape::Steps } else { Shape::Cylinder });
            ui.menu = false;
        }
        Hit::CreateRock => {
            crate::level_editor::new_rock(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CreatePaint => {
            crate::level_editor::new_paint(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::SolidShape => {
            let shapes = crate::level_editor::SOLID_SHAPES;
            piece_change(&mut ed, play, |p| {
                if let Piece::Solid(s) = p {
                    s.shape = step_way(&shapes, &s.shape, rev);
                }
            });
        }
        Hit::CutObjects => piece_change(&mut ed, play, |p| {
            if let Piece::Cut(k) = p {
                k.objects = !k.objects;
            }
        }),
        Hit::CutBoxes => piece_change(&mut ed, play, |p| {
            if let Piece::Cut(k) = p {
                k.boxes = !k.boxes;
            }
        }),
        Hit::PaintLook => piece_change(&mut ed, play, |p| {
            if let Piece::Paint(x) = p {
                // A disc world's texture (part 40) gives way to the floor looks, from the first.
                if x.texture.take().is_some() {
                    x.look = 0;
                    x.repeat = neopets_sim::terrain::LOOK_REPEAT;
                } else {
                    x.look = step_k(x.look, neopets_sim::level_edit::GROUNDS.len() as u32, rev);
                }
            }
        }),
        Hit::PaintEdge => piece_change(&mut ed, play, |p| {
            if let Piece::Paint(x) = p {
                x.square = !x.square;
            }
        }),
        Hit::CreateCamera => {
            crate::level_editor::new_camera(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::CamAlign => crate::level_editor::camera_align(&mut ed, play, &camera),
        Hit::CamView => crate::level_editor::camera_view(&mut ed, &mut dev),
        Hit::CamFov => ev_click(&mut ed, play, EvField::CamFov),
        Hit::PointSound => ev_click(&mut ed, play, EvField::PointSound),
        Hit::BreakOnce => piece_change(&mut ed, play, |p| {
            if let Piece::Breakable(b) = p {
                b.once = !b.once;
            }
        }),
        // Nothing, then each other breakable of the level, then nothing again.
        Hit::BreakAfter => {
            let me = picked_breakable(&ed).map(|(id, _)| id);
            let mut ways: Vec<Option<u32>> = vec![None];
            ways.extend(ed.edits.pieces.iter().filter(|(id, p)| matches!(p, Piece::Breakable(_)) && Some(**id) != me).map(|(id, _)| Some(*id)));
            if ways.len() < 2 {
                ed.say("Add another breakable first: this one can then come after it, as the next stage of a chain");
            } else {
                let mut now = None;
                piece_change(&mut ed, play, |p| {
                    if let Piece::Breakable(b) = p {
                        b.after = step_way(&ways, &b.after, rev);
                        now = b.after;
                    }
                });
                match now {
                    Some(a) => ed.say(format!("Shown when breakable {a} breaks, and breakable 0.4 s later")),
                    None => ed.say("There from the start"),
                }
            }
        }
        // Part 47: the disc breakable's own element, any, then each Mote's (an element gate).
        Hit::BreakElement => {
            let mut now = None;
            piece_change(&mut ed, play, |p| {
                if let Piece::Breakable(b) = p {
                    let ways: Vec<Option<u8>> = std::iter::once(None).chain((0..=6).map(Some)).collect();
                    b.element = step_way(&ways, &b.element, rev);
                    now = Some(b.element);
                }
            });
            match now {
                Some(None) => ed.say("Its element is the disc breakable's own"),
                Some(Some(0)) => ed.say("Any attack breaks it"),
                Some(Some(k)) => ed.say(format!("An element gate: only an attack with a {} Mote breaks it", neopets_sim::level_edit::element_name(k))),
                None => {}
            }
        }
        // The disc chest's own, none, then each of the level's cameras (a second one kept).
        Hit::ChestShot => {
            use neopets_sim::level_edit::ChestShot;
            let mut ways = vec![ChestShot::Own, ChestShot::Off];
            ways.extend(ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Camera(_))).map(|(id, _)| ChestShot::Cameras(*id, None)));
            if ways.len() == 2 && matches!(picked_chest(&ed), Some((_, c)) if c.shot == ChestShot::Off) {
                ed.say("Add a camera (+ menu) to cut to your own view");
            }
            piece_change(&mut ed, play, |p| {
                if let Piece::Chest(c) = p {
                    let (now, then) = match c.shot {
                        ChestShot::Cameras(a, b) => (ChestShot::Cameras(a, None), b),
                        s => (s, None),
                    };
                    let k = ways.iter().position(|w| *w == now).map_or(0, |k| step_k(k as u32, ways.len() as u32, rev) as usize);
                    c.shot = match ways[k] {
                        ChestShot::Cameras(a, _) => ChestShot::Cameras(a, then),
                        s => s,
                    };
                }
            });
        }
        // After the first camera: none, then each of the level's cameras.
        Hit::ChestShot2 => {
            use neopets_sim::level_edit::ChestShot;
            let mut ways: Vec<Option<u32>> = vec![None];
            ways.extend(ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Camera(_))).map(|(id, _)| Some(*id)));
            piece_change(&mut ed, play, |p| {
                if let Piece::Chest(c) = p {
                    if let ChestShot::Cameras(a, b) = c.shot {
                        let k = ways.iter().position(|w| *w == b).map_or(0, |k| step_k(k as u32, ways.len() as u32, rev) as usize);
                        c.shot = ChestShot::Cameras(a, ways[k]);
                    }
                }
            });
        }
        Hit::HillShape => piece_change(&mut ed, play, |p| {
            if let Piece::Hill(h) = p {
                h.shape = step_k(h.shape, neopets_sim::level_edit::HILL_SHAPES.len() as u32, rev);
            }
        }),
        Hit::WaterKind => piece_change(&mut ed, play, |p| {
            if let Piece::Water(w) = p {
                w.deep = !w.deep;
            }
        }),
        // Its flow (part 52): still, then 2, 6 and 12 units a second along its forward (the Rotation aims it; the file
        // and the script take any speed and way), then still again.
        Hit::WaterFlow => piece_change(&mut ed, play, |p| {
            if let Piece::Water(w) = p {
                let next = match w.flow.map(|f| f.speed) {
                    None => Some(2.0),
                    Some(s) if s < 6.0 => Some(6.0),
                    Some(s) if s < 12.0 => Some(12.0),
                    Some(_) => None,
                };
                w.flow = next.map(|speed| neopets_sim::level_edit::Flow { speed, turn: w.flow.map_or(0.0, |f| f.turn) });
            }
        }),
        // This build's own water, then each disc world with water, then this build's own again.
        Hit::WaterLook => {
            let keys: Vec<u32> = win.waters.iter().map(|(k, _)| *k).collect();
            if keys.is_empty() {
                ed.say("The worlds' water is still being read from the disc");
            } else {
                let mut next = None;
                piece_change(&mut ed, play, |p| {
                    let look = match p {
                        Piece::Water(w) => &mut w.look,
                        Piece::Fall(f) => &mut f.look,
                        _ => return,
                    };
                    let ways: Vec<Option<u32>> = std::iter::once(None).chain(keys.iter().copied().map(Some)).collect();
                    *look = step_way(&ways, look, rev);
                    next = *look;
                });
                let name = next.and_then(|k| win.waters.iter().find(|(m, _)| *m == k)).map_or("this build's own".to_string(), |(_, a)| format!("like {a}"));
                ed.say(format!("Water: {name}"));
            }
        }
        Hit::WaterBack | Hit::CutBack => {
            // The world's start, then each entry point, then nowhere (the game is over).
            let mut ways: Vec<Option<u32>> = vec![Some(0)];
            ways.extend(ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Point(_))).map(|(id, _)| Some(*id)));
            ways.push(None);
            piece_change(&mut ed, play, |p| {
                let slot = match p {
                    Piece::Water(w) => &mut w.back,
                    Piece::Cut(k) => &mut k.back,
                    _ => return,
                };
                *slot = step_way(&ways, slot, rev);
            });
        }
        Hit::DoorBy => {
            let land = ed.edits.level.as_ref().is_some_and(|l| l.base.is_some());
            piece_change(&mut ed, play, |p| {
                if let Piece::Door(d) = p {
                    d.to = match d.to {
                        EvAction::Go { pack, point } => EvAction::Warp { pack, entry: point },
                        EvAction::Warp { entry, .. } if land => EvAction::LandDoor { door: entry },
                        EvAction::Warp { pack, entry } => EvAction::Go { pack, point: entry },
                        EvAction::LandDoor { door } => EvAction::Go { pack: 0, point: door },
                        _ => EvAction::Go { pack: 0, point: 0 },
                    };
                }
            })
        }
        // Enter, Exit, then a walk-in door (an area exit, part 51: no prompt), then Enter again.
        Hit::DoorPrompt => piece_change(&mut ed, play, |p| {
            if let Piece::Door(d) = p {
                (d.exit, d.touch) = match (d.exit, d.touch) {
                    (false, false) => (true, false),
                    (true, false) => (false, true),
                    _ => (false, false),
                };
            }
        }),
        Hit::DoorWorld => ev_click(&mut ed, play, EvField::DoorWorld),
        Hit::DoorWhere => ev_click(&mut ed, play, EvField::DoorWhere),
        Hit::ChestBack | Hit::ChestOn if picked_breakable(&ed).is_some() => breakable_look(&mut ed, play, &win.breakables, (hit == Hit::ChestBack) != rev),
        Hit::ChestBack | Hit::ChestOn if picked_dig(&ed).is_some() => dig_look(&mut ed, play, &win.digs, (hit == Hit::ChestBack) != rev),
        Hit::ChestBack | Hit::ChestOn => chest_look(&mut ed, play, &win.chests, (hit == Hit::ChestBack) != rev),
        Hit::ChestGives => piece_change(&mut ed, play, |p| {
            if let Piece::Chest(neopets_sim::level_edit::Chest { reward, .. }) | Piece::Breakable(neopets_sim::level_edit::Breakable { reward, .. }) | Piece::Dig(neopets_sim::level_edit::Dig { reward, .. }) = p {
                use neopets_sim::level_edit::Reward;
                *reward = match (*reward, rev) {
                    (Reward::Nothing, false) | (Reward::Money(_), true) => Reward::Item { id: 12, count: 1 },
                    (Reward::Item { .. }, false) | (Reward::Nothing, true) => Reward::Money(50),
                    (Reward::Money(_), false) | (Reward::Item { .. }, true) => Reward::Nothing,
                };
            }
        }),
        Hit::ChestA => ev_click(&mut ed, play, EvField::ChestA),
        Hit::ChestB => ev_click(&mut ed, play, EvField::ChestB),
        Hit::PathLook => path_change(&mut ed, play, |x| x.look = step_k(x.look, neopets_sim::level_edit::PATH_LOOKS.len() as u32, rev)),
        Hit::PathLoop => path_change(&mut ed, play, |x| x.closed = !x.closed),
        Hit::PathWidth => ev_click(&mut ed, play, EvField::PathWidth),
        Hit::PathAdd => path_add_point(&mut ed, play),
        Hit::PathDel => match ed.selected {
            Some(Sel::PathPoint(id, k)) => path_remove_point(&mut ed, play, id, k),
            _ => ed.say("Pick one of the path's points first (its white squares)"),
        },
        Hit::Walks => next_walk(&mut ed, play, rev),
        Hit::Anim(b) => ev_click(&mut ed, play, EvField::Anim(b)),
        Hit::Emerge => next_emerge(&mut ed, play, rev),
        Hit::OwnWays => next_own(&mut ed, play, rev),
        Hit::WorldMusic => next_music(&mut ed, play, &win, rev),
        Hit::WorldLight => next_light(&mut ed, play, &win, rev),
        Hit::WorldHaze => next_haze(&mut ed, play, &win, rev),
        Hit::WorldScript => match ed.edits.level.as_ref().and_then(|l| l.base) {
            Some(b) => {
                let keep = !ed.edits.level.as_ref().is_some_and(|l| l.keep_script);
                world_change(&mut ed, play, |l, _| l.keep_script = keep);
                ed.say(if keep {
                    format!("World {b}'s own script is kept: its characters, talk, doors and story events run as in the game, from the next time the world is entered (Play)")
                } else {
                    format!("World {b}'s script is left out: only its land, from the next time the world is entered")
                });
            }
            None => ed.say("Only a world on a land of the game has a script to keep: File, Editable copy of this world makes one"),
        },
        Hit::Rename => {
            if let Some(g) = ed.group.filter(|_| !matches!(ed.ev_typing, Some((EvField::Name, _)))) {
                commit_ev_typing(&mut ed, play);
                let shown = ed.edits.groups.get(&g).map_or(String::new(), |x| x.name.clone());
                ed.name_was = shown.clone();
                ed.ev_typing = Some((EvField::Name, shown));
                ed.fresh = true;
            } else if let Some(sel @ (Sel::Piece(_) | Sel::PathPoint(..))) = ed.selected {
                if !matches!(ed.ev_typing, Some((EvField::Name, _))) {
                    commit_ev_typing(&mut ed, play);
                    let id = match sel {
                        Sel::Piece(id) | Sel::PathPoint(id, _) => id,
                        _ => 0,
                    };
                    let shown = name_of(&ed, play, &win, Sel::Piece(id)).0;
                    ed.name_was = shown.clone();
                    ed.ev_typing = Some((EvField::Name, shown));
                    ed.fresh = true;
                }
            } else if ed.selected.is_some() {
                ed.say("Only the things you added can be renamed");
            }
        }
        Hit::CreateWorld => {
            new_world(&mut ed, play);
            ui.menu = false;
        }
        Hit::CreateLand => {
            super::new_land_world(&mut ed, play);
            ui.menu = false;
        }
        Hit::CreateCopy => {
            super::new_copy_world(&mut ed, play, None, true);
            ui.menu = false;
        }
        Hit::WorldName => ev_click(&mut ed, play, EvField::WorldName),
        Hit::WorldSun => ev_click(&mut ed, play, EvField::WorldSun),
        Hit::WorldGround if ed.edits.level.as_ref().is_some_and(|l| l.base.is_some()) => {
            ed.say("This world is built on a world of the game: its ground, sky and lights are that world's own");
        }
        Hit::WorldGround => world_change(&mut ed, play, |l, _| l.ground = step_k(l.ground, neopets_sim::level_edit::GROUNDS.len() as u32, rev)),
        Hit::WorldSky => next_sky(&mut ed, play, &win, rev),
        Hit::WorldStart => {
            let (at, yaw) = spot_ahead(&ed, play, &camera, None);
            world_change(&mut ed, play, |_, s| *s = Some(Place { at, turn: [wrap_degrees(yaw + 180.0), 0.0, 0.0], size: [1.0; 3] }));
            ed.say("The world's start is here: Play, or a warp to entry 0, begins here");
        }
        Hit::EvShape => {
            if let Some((_, e)) = picked_event(&ed) {
                let mut new = e.clone();
                let n = crate::level_editor::TRIGGERS.len();
                set_trigger(&ed, &mut new, if rev { trigger_index(e) + n - 1 } else { trigger_index(e) + 1 });
                event_change(&mut ed, play, |x| *x = new);
            }
        }
        Hit::EvOnce => {
            event_change(&mut ed, play, |e| {
                e.once = step_way(&[Once::Always, Once::Visit, Once::Ever], &e.once, rev)
            });
        }
        Hit::EvTarget => ev_click(&mut ed, play, EvField::Target),
        Hit::CreateTalk => {
            new_talk(&mut ed, play, &camera, &win);
            ui.menu = false;
        }
        Hit::TalkWho => ev_click(&mut ed, play, EvField::TalkWho),
        Hit::NodeLine(k) => ev_click(&mut ed, play, EvField::Node(k)),
        Hit::TalkOnce => {
            talk_change(&mut ed, play, |t| {
                t.once = step_way(&[Once::Always, Once::Visit, Once::Ever], &t.once, rev)
            });
        }
        Hit::NodeDel(k) => talk_del_line(&mut ed, play, k),
        Hit::CreateQuest => {
            new_quest(&mut ed, play, &camera);
            ui.menu = false;
        }
        Hit::StepLine(k) => ev_click(&mut ed, play, EvField::Step(k)),
        Hit::StepDel(k) => quest_del_step(&mut ed, play, k),
        Hit::StepAdd => {
            if picked_quest(&ed).is_some_and(|(_, q)| q.steps.len() >= STEPS) {
                ed.say(format!("The Inspector shows {STEPS} steps; more can be typed in the level file"));
            } else if let Some(k) = quest_add_step(&mut ed, play) {
                // Typed straight away.
                ev_click(&mut ed, play, EvField::Step(k));
            }
        }
        Hit::NodeAdd => {
            if picked_talk(&ed).is_some_and(|(_, t)| t.nodes.len() >= NODES) {
                ed.say(format!("The Inspector shows {NODES} lines; more can be typed in the level file"));
            } else if let Some(k) = talk_add_line(&mut ed, play) {
                // Typed straight away.
                ev_click(&mut ed, play, EvField::Node(k));
            }
        }
        Hit::TestKind(k) => test_next_kind(&mut ed, play, k, rev),
        Hit::TestA(k) => ev_click(&mut ed, play, EvField::TestA(k)),
        Hit::TestB(k) => {
            if picked_event(&ed).and_then(|(_, e)| e.tests.get(k)).is_some_and(|t| test_field(t, true).is_none()) {
                event_change(&mut ed, play, |e| {
                    if let Some(t) = e.tests.get_mut(k) {
                        test_switch(t, rev);
                    }
                });
            } else if !rev {
                ev_click(&mut ed, play, EvField::TestB(k));
            }
        }
        Hit::TestOp(k) => {
            event_change(&mut ed, play, |e| {
                if let Some(t @ (Test::Value { .. } | Test::Item { .. } | Test::Money { .. })) = e.tests.get_mut(k) {
                    test_switch(t, rev);
                }
            });
        }
        Hit::TestDel(k) => {
            event_change(&mut ed, play, |e| {
                if k < e.tests.len() {
                    e.tests.remove(k);
                }
            });
        }
        Hit::TestAdd => {
            if picked_event(&ed).is_some_and(|(_, e)| e.tests.len() >= TESTS) {
                ed.say(format!("The Inspector shows {TESTS} tests"));
            } else {
                let t = new_test(&ed, 0);
                event_change(&mut ed, play, |e| e.tests.push(t));
            }
        }
        Hit::ActA(k) => ev_click(&mut ed, play, EvField::A(k)),
        Hit::ActB(k) => ev_click(&mut ed, play, EvField::B(k)),
        Hit::ActKind(k) => event_next_kind(&mut ed, play, k, rev),
        Hit::ActDel(k) => {
            event_change(&mut ed, play, |e| {
                if k < e.actions.len() {
                    e.actions.remove(k);
                }
            });
        }
        Hit::ActAdd => {
            if picked_event(&ed).is_some_and(|(_, e)| e.actions.len() >= ACTS) {
                ed.say(format!("The Inspector shows {ACTS} actions; another event can do more (a Wait, then a When event)"));
            } else if let Some(k) = event_add(&mut ed, play, DoKind::Text) {
                // A text, with the keys in its words (the kind button turns it into something else).
                ed.ev_typing = Some((EvField::A(k), String::new()));
                ed.fresh = false;
            }
        }
        Hit::Border(k) => ui.border = Some(k),
        // A double click picks the search's whole text, which the next key takes (report 380).
        Hit::HierSearch | Hit::ProjSearch => {
            let (s, empty) = if matches!(hit, Hit::HierSearch) { (Search::Hierarchy, ui.filter.is_empty()) } else { (Search::Project, win.filter.is_empty()) };
            let double = ed.search == Some(s) && ui.search_click.is_some_and(|t| now - t < 0.4);
            ui.search_click = if double { None } else { Some(now) };
            ed.search = Some(s);
            ed.search_all = double && !empty;
        }
        Hit::Proj(_) => {}
        Hit::Row(k) => {
            // Part 43: a row held may be dragged onto a group; a group's row picks its pieces (twice, renames it).
            let Some(r) = ui.rows.get(ui.top + k) else { return };
            let ids = row_drag_ids(&ed, r);
            let group = r.group;
            let wait = !ctrl && !shift && r.sel.is_some_and(|s| ed.is_picked(s)) && ed.picked().len() > 1;
            if let Some(c) = ui.cursor.filter(|_| !ids.is_empty()) {
                ui.row_drag = Some(RowDrag { ids, from: c, moving: false, click: wait.then_some((k, ctrl, shift)) });
            }
            if let Some(g) = group {
                let double = ui.last_group.is_some_and(|(t, was)| was == g && now - t < 0.4);
                ui.last_group = if double { None } else { Some((now, g)) };
                crate::level_editor::pick_group(&mut ed, g);
                ui.seen = ed.selected;
                if double {
                    ui.row_drag = None;
                    rename_in_place(&mut ed, ui, play, &win, g);
                }
            } else if !wait {
                ed.group = None;
                row_click(&mut ed, ui, play, &mut dev, k, now, ctrl, shift);
            }
        }
        Hit::Eye(k) | Hit::Lock(k) => {
            let lock = matches!(hit, Hit::Lock(_));
            let row = ui.rows.get(ui.top + k);
            let id = row.and_then(|r| {
                r.group.or(match r.sel {
                    Some(Sel::Piece(id)) => Some(id),
                    _ => None,
                })
            });
            if let Some(id) = id {
                let m = ed.edits.mark(id);
                let on = !(if lock { m.lock } else { m.hide });
                crate::level_editor::set_view_mark(&mut ed, play, id, lock, on);
            }
        }
        Hit::Fold(k) => {
            if let Some(g) = ui.rows.get(ui.top + k).and_then(|r| r.group) {
                if !ed.shut.remove(&g) {
                    ed.shut.insert(g);
                }
            }
        }
        Hit::Layers => ui.layers_menu = !ui.layers_menu,
        Hit::LayersAll => {
            for w in ed.layers_hidden.clone() {
                crate::level_editor::set_layer(&mut ed, play, &w, false);
            }
        }
        Hit::Layer(k) => {
            if let Some((w, ..)) = layer_list(&ed).get(k).copied() {
                let hide = !ed.layers_hidden.contains(w);
                crate::level_editor::set_layer(&mut ed, play, w, hide);
            }
        }
        Hit::CreateGroup => {
            crate::level_editor::group_new(&mut ed, play, None);
            ui.menu = false;
        }
        Hit::Active => {
            if let Some(on) = ed.selected.and_then(|s| active(&ed, s)) {
                set_active(&mut ed, play, !on);
            } else if ed.selected.is_some() {
                ed.say("Solids and event areas can't be hidden; Delete takes one away");
            }
        }
        Hit::Reset => reset_to_level(&mut ed, play),
        Hit::Label(i) => {
            if let (Some(sel), Some(c)) = (ed.selected, ui.cursor) {
                if let Some(start) = ed.place_of(play, sel) {
                    ui.scrub = Some(Scrub { field: field_of(i), sel, x0: c.x, start, before: ed.edits.clone(), moved: false });
                }
            }
        }
        Hit::Value(i) => {
            let field = field_of(i);
            if let Some(p) = ed.selected.and_then(|s| ed.place_of(play, s)) {
                if !matches!(&ed.typing, Some((f, _)) if *f == field) {
                    commit_typing(&mut ed, play);
                    ed.typing = Some((field, number(field.get(&p))));
                    ed.fresh = true;
                }
            }
        }
        Hit::Floor => {
            if let Some(s) = ed.selected {
                to_floor(&mut ed, play, s);
            }
        }
        Hit::Copy => duplicate(&mut ed, play),
        Hit::Delete => remove(&mut ed, play),
        Hit::ClipCopy => clip_copy(&mut ed, play, false),
        Hit::ClipCut => clip_copy(&mut ed, play, true),
        Hit::ClipPaste => {
            clip_paste(&mut ed, play, None);
            ui.menu = false;
        }
        Hit::PrefabSave => {
            prefab_save(&mut ed, play, None);
        }
        // Report 405: the Project panel keeps the favourites; it takes the request up.
        Hit::Favourite => match ed.selected.and_then(|s| ed.thing_of(play, s)) {
            Some(t) => ed.favourite_ask = Some(t),
            None => ed.say("Pick a model, scenery piece, character or item to put in Favourites"),
        },
        Hit::WorldExport => {
            world_export(&mut ed);
        }
        Hit::Undo => {
            if !ed.undo_step(play) {
                ed.say("Nothing to undo");
            }
        }
        Hit::Redo => {
            if !ed.redo_step(play) {
                ed.say("Nothing to redo");
            }
        }
        Hit::ModelSolid => next_solid(&mut ed, play, rev),
        Hit::KitSnap => kit_snap_click(&mut ed),
        Hit::Sculpt(s) => sculpt_click(&mut ed, play, s, rev || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])),
        Hit::Plant(s) => plant_click(&mut ed, s, rev || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])),
        Hit::Texture(s) => texture_click(&mut ed, s, rev || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])),
        Hit::Pane(_) | Hit::Bar(_) | Hit::Folder(_) | Hit::Tile(_) | Hit::Star(_) | Hit::Tl(_) | Hit::Fl(_) => {}
    }
}

/// The way after `now` in `ways` (`back`: the one before), round from the last to the first (report 383: a click on an
/// option's button steps it on, a right click steps it back); one not in the list steps to the first (`back`: the last).
pub(crate) fn step_way<T: PartialEq + Clone>(ways: &[T], now: &T, back: bool) -> T {
    let n = ways.len();
    match ways.iter().position(|w| w == now) {
        Some(k) if back => ways[(k + n - 1) % n].clone(),
        Some(k) => ways[(k + 1) % n].clone(),
        None if back => ways[n - 1].clone(),
        None => ways[0].clone(),
    }
}

/// Position `k` of `n` stepped on (`back`: back), round (`step_way`).
pub(crate) fn step_k(k: u32, n: u32, back: bool) -> u32 {
    if back { (k + n.max(1) - 1) % n.max(1) } else { (k + 1) % n.max(1) }
}

/// The buttons that step through choices (report 383): a right click on one steps it back. The others (typed fields,
/// rows, menus, tools and the like) take the left button only.
fn steps_back(h: Hit) -> bool {
    matches!(
        h,
        Hit::GridStep
            | Hit::Angle
            | Hit::BossFight
            | Hit::BossNear
            | Hit::BossBack
            | Hit::BossKit
            | Hit::SolidShape
            | Hit::CutObjects
            | Hit::CutBoxes
            | Hit::PaintLook
            | Hit::PaintEdge
            | Hit::BreakOnce
            | Hit::BreakAfter
            | Hit::BreakElement
            | Hit::ChestShot
            | Hit::ChestShot2
            | Hit::HillShape
            | Hit::WaterKind
            | Hit::WaterLook
            | Hit::WaterBack
            | Hit::CutBack
            | Hit::DoorBy
            | Hit::DoorPrompt
            | Hit::ChestBack
            | Hit::ChestOn
            | Hit::ChestGives
            | Hit::PathLook
            | Hit::PathLoop
            | Hit::Walks
            | Hit::Emerge
            | Hit::OwnWays
            | Hit::WorldMusic
            | Hit::WorldLight
            | Hit::WorldHaze
            | Hit::WorldScript
            | Hit::WorldGround
            | Hit::WorldSky
            | Hit::EvShape
            | Hit::EvOnce
            | Hit::TalkOnce
            | Hit::TestKind(_)
            | Hit::TestB(_)
            | Hit::TestOp(_)
            | Hit::ActKind(_)
            | Hit::ModelSolid
            | Hit::KitSnap
            | Hit::Sculpt(SculptHit::Size | SculptHit::Strength | SculptHit::Spacing)
            | Hit::Plant(PlantHit::Size | PlantHit::Density | PlantHit::Apart | PlantHit::Scale)
            | Hit::Texture(TextureHit::Look | TextureHit::Repeat | TextureHit::Size | TextureHit::Strength)
    )
}

/// A sculpting button clicked (part 32): sculpting on or off, a brush picked, the size, strength or spacing the next
/// in turn (Shift: the one before), or the sculpted ground taken away.
fn sculpt_click(ed: &mut Editor, play: &mut crate::play::Play, s: SculptHit, back: bool) {
    let step = |list: &[f32], now: f32| -> f32 {
        let k = list.iter().position(|v| *v >= now - 1e-4).unwrap_or(list.len() - 1);
        if back { list[k.saturating_sub(1)] } else { list[(k + 1).min(list.len() - 1)] }
    };
    match s {
        SculptHit::On => crate::level_editor::sculpt_toggle(ed),
        SculptHit::Brush(k) => {
            ed.sculpt.brush = neopets_sim::terrain::Brush::ALL[k.min(4)];
            if !ed.sculpt.on {
                crate::level_editor::sculpt_toggle(ed);
            }
        }
        SculptHit::Size => {
            ed.sculpt.size = step(&crate::level_editor::SCULPT_SIZES, ed.sculpt.size);
            let v = number(ed.sculpt.size);
            ed.say(format!("The brush reaches {v} units from its middle"));
        }
        SculptHit::Strength => {
            ed.sculpt.strength = step(&crate::level_editor::SCULPT_STRENGTHS, ed.sculpt.strength);
            let v = number(ed.sculpt.strength);
            ed.say(format!("The brush's strength is {v}"));
        }
        SculptHit::Spacing => {
            let now = ed.edits.terrain.as_ref().map_or(ed.sculpt.cell, |t| t.cell);
            let c = step(&neopets_sim::terrain::CELLS, now);
            ed.respace(play, c);
        }
        SculptHit::Flat => ed.flatten_all(play),
    }
}

/// A texture brush button clicked (part 40): painting on or off, the next floor look (Shift: the one before; a disc
/// world's texture is picked in the Project's Ground textures folder), the floor's own look, or the repeat, size or
/// strength the next in turn (Shift: the one before).
fn texture_click(ed: &mut Editor, s: TextureHit, back: bool) {
    let step = |list: &[f32], now: f32| -> f32 {
        let k = list.iter().position(|v| *v >= now - 1e-4).unwrap_or(list.len() - 1);
        if back { list[k.saturating_sub(1)] } else { list[(k + 1).min(list.len() - 1)] }
    };
    let t = ed.texturing;
    match s {
        TextureHit::On => crate::level_editor::texture_toggle(ed),
        TextureHit::Look => {
            let n = neopets_sim::level_edit::GROUNDS.len() as u32;
            let look = match (t.texture.is_some() || t.floor, back) {
                (true, _) => t.look.min(n - 1),
                (false, false) => (t.look + 1) % n,
                (false, true) => (t.look + n - 1) % n,
            };
            let repeat = if t.texture.is_some() { neopets_sim::terrain::LOOK_REPEAT } else { t.repeat };
            crate::level_editor::texture_brush(ed, look, None, repeat);
        }
        TextureHit::Floor => {
            ed.texturing.floor = true;
            if !ed.texturing.on {
                crate::level_editor::texture_toggle(ed);
            }
            ed.say("Painting the floor's own look: drag in the view to take the painted layers away there (L stops)");
        }
        TextureHit::Repeat => {
            ed.texturing.repeat = step(&[1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0], t.repeat);
            let v = number(ed.texturing.repeat);
            ed.say(format!("One copy of the brush's picture every {v} units (a new layer: a layer in another repeat is another layer)"));
        }
        TextureHit::Size => {
            ed.texturing.size = step(&crate::level_editor::TEXTURE_SIZES, t.size);
            let v = number(ed.texturing.size);
            ed.say(format!("The texture brush reaches {v} units from its middle"));
        }
        TextureHit::Strength => {
            ed.texturing.strength = step(&crate::level_editor::TEXTURE_STRENGTHS, t.strength);
            let v = number(ed.texturing.strength);
            ed.say(format!("The texture brush's strength is {v}"));
        }
    }
}

/// A plant brush button clicked (part 36): painting on or off, or the size, density, spacing or scales the next in turn
/// (Shift: the one before); the plant's button says where to pick one.
fn plant_click(ed: &mut Editor, s: PlantHit, back: bool) {
    let step = |list: &[f32], now: f32| -> f32 {
        let k = list.iter().position(|v| *v >= now - 1e-4).unwrap_or(list.len() - 1);
        if back { list[k.saturating_sub(1)] } else { list[(k + 1).min(list.len() - 1)] }
    };
    match s {
        PlantHit::On => crate::level_editor::plant_toggle(ed),
        PlantHit::Pick => ed.say("Pick a plant in the Project panel's Plants folder (double-click its tile)"),
        PlantHit::Size => {
            ed.planting.brush.radius = step(&crate::level_editor::PLANT_SIZES, ed.planting.brush.radius);
            let v = number(ed.planting.brush.radius);
            ed.say(format!("The plant brush reaches {v} units from its middle"));
        }
        PlantHit::Density => {
            ed.planting.brush.density = step(&crate::level_editor::PLANT_DENSITIES, ed.planting.brush.density);
            let v = number(ed.planting.brush.density);
            ed.say(format!("The brush leaves {v} plants on each 100 square units"));
        }
        PlantHit::Apart => {
            ed.planting.brush.apart = step(&crate::level_editor::PLANT_APARTS, ed.planting.brush.apart);
            let v = number(ed.planting.brush.apart);
            ed.say(format!("The brush's plants stay {v} units apart at least"));
        }
        PlantHit::Scale => {
            let list = crate::level_editor::PLANT_SCALES;
            let now = ed.planting.brush.scale;
            let k = list.iter().position(|v| v[0] >= now[0] - 1e-4 && (v[0] > now[0] + 1e-4 || v[1] >= now[1] - 1e-4)).unwrap_or(list.len() - 1);
            let same = list.get(k) == Some(&now);
            let k = match (back, same) {
                (true, _) => k.saturating_sub(1),
                (false, true) => (k + 1).min(list.len() - 1),
                (false, false) => k,
            };
            ed.planting.brush.scale = list[k];
            ed.say(format!("The brush's plants are {} to {} times their size", number(list[k][0]), number(list[k][1])));
        }
    }
}

/// What a picked added model or scenery copy has of its own: whether it is a disc model with walls or floors of its
/// own (None while they are still being read from the disc), and its size on the disc (they are only there at it).
fn own_solid(play: &crate::play::Play, a: &neopets_sim::level_edit::Added) -> (Option<bool>, Option<[f32; 3]>) {
    match a.thing {
        Thing::Model { pack, object } => match play.model_solids.get(&(pack, object)) {
            Some(Some(s)) => (Some(s.any), Some(s.size)),
            Some(None) => (Some(false), None),
            None => (None, None),
        },
        _ => (Some(false), None),
    }
}

/// Report 405: where a picked thing is from, as the Model section's From row says it: a model's or scenery piece's
/// world (the level's own, or copied from it), a character's region and record, an item's number.
pub(super) fn thing_from(win: &crate::level_add::AddWindow, t: &Thing, s: Sel) -> String {
    let own = matches!(s, Sel::Object(_) | Sel::Scenery(_));
    match *t {
        Thing::Model { pack, object } if own => format!("{}, object {object}: the level's own", win.world_said(pack)),
        Thing::Model { pack, object } => format!("{}, object {object}: a copy", win.world_said(pack)),
        Thing::Scenery { pack, tree, leaf, piece } if own => format!("{}, scenery {tree}.{leaf}.{piece}: the level's own", win.world_said(pack)),
        Thing::Scenery { pack, tree, leaf, piece } => format!("{}, scenery {tree}.{leaf}.{piece}: a copy", win.world_said(pack)),
        Thing::SceneryNear { pack, at, radius, .. } => format!("{}, scenery within {} of {} {}: a copy", win.world_said(pack), number(radius), number(at[0]), number(at[1])),
        Thing::Character { region, ordinal } => format!("Character region {region}, record {ordinal}"),
        Thing::Item { id } => format!("Item {id}"),
    }
}

/// The picked added model or scenery copy, by id.
fn picked_model(ed: &Editor) -> Option<(u32, &neopets_sim::level_edit::Added)> {
    let Some(Sel::Piece(id)) = ed.selected else { return None };
    ed.added(id).filter(|a| matches!(a.thing, Thing::Model { .. } | Thing::Scenery { .. } | Thing::SceneryNear { .. })).map(|a| (id, a))
}

/// The Model section's Kit (part 56): kit snapping off, or on again (for every kit piece; the editor's own, not kept).
fn kit_snap_click(ed: &mut Editor) {
    ed.kit_free = !ed.kit_free;
    ed.say(if ed.kit_free { "Kit snapping off: kit pieces move freely" } else { "Kit snapping on: a kit piece moved near another snaps to it" });
}

/// The Model section's Solid set on the picked added model or scenery copy.
pub(crate) fn set_solid(ed: &mut Editor, play: &mut crate::play::Play, c: neopets_sim::level_edit::Collide) {
    let Some((id, a)) = picked_model(ed) else {
        ed.say("Pick a model or scenery you added first");
        return;
    };
    if a.solid == c {
        return;
    }
    ed.change(play, |e| {
        if let Some(Piece::Added(a)) = e.pieces.get_mut(&id) {
            a.solid = c;
        }
    });
    let (own, resized) = ed.added(id).map_or((false, false), |a| {
        let (own, size) = own_solid(play, a);
        (own == Some(true), size.is_some_and(|s| (0..3).any(|k| (a.place.size[k] - s[k]).abs() > 1e-3 * s[k].abs().max(1.0))))
    });
    ed.say(match c {
        neopets_sim::level_edit::Collide::Box => "Solid: a box round what it draws",
        neopets_sim::level_edit::Collide::Own if own && resized => "Its own walls and floors: none at this size (only at its own)",
        neopets_sim::level_edit::Collide::Own if own => "Solid: its own walls and floors",
        _ if own => "Not solid: its own walls and floors left out",
        _ => "Not solid: a look only",
    });
}

/// The Model section's Solid: its own walls and floors (a disc model that has some), a box round it, or nothing.
pub(crate) fn next_solid(ed: &mut Editor, play: &mut crate::play::Play, back: bool) {
    use neopets_sim::level_edit::Collide;
    let Some((_, a)) = picked_model(ed) else {
        ed.say("Pick a model or scenery you added first");
        return;
    };
    let own = own_solid(play, a).0 == Some(true);
    let ways = if own { vec![Collide::Own, Collide::Box, Collide::Off] } else { vec![Collide::Own, Collide::Box] };
    let next = step_way(&ways, &a.solid, back);
    set_solid(ed, play, next);
}

/// The Character section's Comes up: the picked added character stands, or (an enemy) waits hidden under the ground and
/// comes up as the hero comes within 5, 10, 15 or 20 units.
pub(crate) fn next_emerge(ed: &mut Editor, play: &mut crate::play::Play, back: bool) {
    const STEPS: [f32; 4] = [5.0, 10.0, 15.0, 20.0];
    let Some(Sel::Piece(id)) = ed.selected else { return };
    let Some(a) = ed.added(id) else { return };
    if a.walks.is_some() {
        ed.say("It walks a path: make it stand still (Walks along) before it can wait under the ground");
        return;
    }
    let ways: Vec<Option<f32>> = std::iter::once(None).chain(STEPS.iter().copied().map(Some)).collect();
    let next = step_way(&ways, &a.emerge, back);
    ed.change(play, |e| {
        if let Some(Piece::Added(a)) = e.pieces.get_mut(&id) {
            a.emerge = next;
        }
    });
    ed.say(match next {
        Some(d) => format!("An enemy waits hidden under the ground and comes up as the hero comes within {d} (the game's own); others stand"),
        None => "It stands where it is put".to_string(),
    });
}

/// The Character section's Own ways (part 62): the picked added character stands with no talk, alarm or drop of its
/// own; goes its record's own ways with its own talk (the game's, `own`: a villager may wander off); keeps its own talk
/// and looks but stands where it is put (`own stay`); or keeps within 5, 10 or 20 of its place (`own stay R`). One that
/// walks a path has no stays.
pub(crate) fn next_own(ed: &mut Editor, play: &mut crate::play::Play, back: bool) {
    let Some(Sel::Piece(id)) = ed.selected else { return };
    let Some(a) = ed.added(id) else { return };
    if !matches!(a.thing, Thing::Character { .. }) {
        ed.say("Only a character has talk and ways of its own");
        return;
    }
    let ways: Vec<(bool, Option<f32>)> = [(false, None), (true, None), (true, Some(0.0)), (true, Some(5.0)), (true, Some(10.0)), (true, Some(20.0))]
        .into_iter()
        .filter(|w| w.1.is_none() || a.walks.is_none())
        .collect();
    let next = step_way(&ways, &(a.own, a.stay), back);
    ed.change(play, |e| {
        if let Some(Piece::Added(a)) = e.pieces.get_mut(&id) {
            a.own = next.0;
            a.stay = next.1;
        }
    });
    ed.say(match next {
        (false, _) => "It stands where it is put, with no talk, alarm or drop of its own".to_string(),
        (true, None) => "It goes the game's own ways with its own talk (a villager may wander off)".to_string(),
        (true, Some(r)) if r > 0.0 => format!("Its own talk and looks; it keeps within {r} of its place and walks back when it strays"),
        (true, Some(_)) => "Its own talk and looks, standing where it is put".to_string(),
    });
}

/// The Character section's Walks along: the picked added character stands still, then walks each path of the world
/// in turn.
pub(crate) fn next_walk(ed: &mut Editor, play: &mut crate::play::Play, back: bool) {
    let Some(Sel::Piece(id)) = ed.selected else { return };
    let paths: Vec<u32> = ed.edits.pieces.iter().filter(|(_, p)| matches!(p, Piece::Path(_))).map(|(k, _)| *k).collect();
    let Some(a) = ed.added(id) else { return };
    if paths.is_empty() {
        ed.say("There is no walking path in this world yet (+, Walking path)");
        return;
    }
    let ways: Vec<Option<u32>> = std::iter::once(None).chain(paths.iter().copied().map(Some)).collect();
    let next = step_way(&ways, &a.walks, back);
    ed.change(play, |e| {
        if let Some(Piece::Added(a)) = e.pieces.get_mut(&id) {
            a.walks = next;
        }
    });
    ed.say(match next {
        Some(w) => format!("It walks along path {w} while the game runs (an enemy leaves it to fight, then goes back)"),
        None => "It stands still".to_string(),
    });
}

/// The World section's Music: the game's default, then each world's music the disc has been read for (the Project's
/// lists), in turn.
pub(crate) fn next_music(ed: &mut Editor, play: &mut crate::play::Play, win: &crate::level_add::AddWindow, back: bool) {
    let keys: Vec<i32> = win.musics.iter().map(|(k, _)| *k).collect();
    if keys.is_empty() {
        ed.say("The worlds' music is still being read from the disc");
        return;
    }
    let now = ed.edits.level.as_ref().and_then(|l| l.music);
    let ways: Vec<_> = std::iter::once(None).chain(keys.iter().copied().map(Some)).collect();
    let next = step_way(&ways, &now, back);
    world_change(ed, play, |l, _| l.music = next);
    let name = next.and_then(|k| win.musics.iter().find(|(m, _)| *m == k)).map_or("the game's default".to_string(), |(_, a)| format!("like {a}"));
    ed.say(format!("Music: {name}"));
}

/// The World section's Light: none, then each world with character lights the disc has been read for, in turn.
pub(crate) fn next_light(ed: &mut Editor, play: &mut crate::play::Play, win: &crate::level_add::AddWindow, back: bool) {
    let keys: Vec<u32> = win.lights.iter().map(|(k, _)| *k).collect();
    if keys.is_empty() {
        ed.say("The worlds' lights are still being read from the disc");
        return;
    }
    let now = ed.edits.level.as_ref().and_then(|l| l.light);
    let ways: Vec<_> = std::iter::once(None).chain(keys.iter().copied().map(Some)).collect();
    let next = step_way(&ways, &now, back);
    world_change(ed, play, |l, _| l.light = next);
    let name = next.and_then(|k| win.lights.iter().find(|(m, _)| *m == k)).map_or("none".to_string(), |(_, a)| format!("characters lit like {a}"));
    ed.say(format!("Light: {name}"));
}

/// The World section's Sky button (part 52): domes 1 to 3, then the sky of each disc world with a haze of its own (its
/// dome and the colour its haze lays over the sky), then dome 1 again; a right click steps the other way.
pub(crate) fn next_sky(ed: &mut Editor, play: &mut crate::play::Play, win: &crate::level_add::AddWindow, back: bool) {
    let keys: Vec<u32> = win.hazes.iter().map(|(k, _)| *k).filter(|k| neopets_sim::level_edit::sky_world(*k).is_some()).collect();
    let now = ed.edits.level.as_ref().map_or(1, |l| l.sky);
    // Every sky in the button's order: the domes, then the worlds' skies.
    let ways: Vec<u32> = (1..=neopets_sim::level_edit::SKIES).chain(keys.iter().copied()).collect();
    let at = match neopets_sim::level_edit::sky_world(now) {
        None => ways.iter().position(|k| *k == now),
        Some(m) => ways.iter().position(|k| *k == m),
    }
    .unwrap_or(0);
    let next = ways[step_k(at as u32, ways.len() as u32, back) as usize];
    world_change(ed, play, |l, _| l.sky = next);
    let name = match neopets_sim::level_edit::sky_world(next) {
        None => format!("dome {next}"),
        Some(k) => win.hazes.iter().find(|(m, _)| *m == k).map_or(format!("world {k}'s"), |(_, a)| format!("like {a}")),
    };
    ed.say(format!("Sky: {name}"));
}

/// The World section's Haze: none, then each world with a whole-world haze the disc has been read for, in turn (a
/// haze of the file's own colour is typed in the file).
pub(crate) fn next_haze(ed: &mut Editor, play: &mut crate::play::Play, win: &crate::level_add::AddWindow, back: bool) {
    use neopets_sim::level_edit::Haze;
    let keys: Vec<u32> = win.hazes.iter().map(|(k, _)| *k).collect();
    if keys.is_empty() {
        ed.say("The worlds' hazes are still being read from the disc");
        return;
    }
    let now = ed.edits.level.as_ref().and_then(|l| l.haze);
    let ways: Vec<Option<u32>> = std::iter::once(None).chain(keys.iter().copied().map(Some)).collect();
    // A haze of the file's own colour is none of them: it steps on to none (`back`: the last world's).
    let now = match now {
        Some(Haze::From(m)) => Some(m),
        Some(_) => Some(u32::MAX),
        None => None,
    };
    let next = step_way(&ways, &now, back);
    world_change(ed, play, |l, _| l.haze = next.map(Haze::From));
    let name = next.and_then(|k| win.hazes.iter().find(|(m, _)| *m == k)).map_or("none".to_string(), |(_, a)| format!("like {a}"));
    ed.say(format!("Haze: {name}"));
}

/// The camera moved by `by` along its view toward the point it turns about, which comes no nearer than half a unit.
fn zoom(fc: &mut FreeCam, dist: &mut f32, by: f32) {
    fc.dolly(by);
    *dist = (*dist - by).max(0.5);
}

/// The camera moved across its view so that the point under the cursor at the distance it turns about follows the
/// cursor from `from` to `to`.
fn pan(fc: &mut FreeCam, camera: &Camera, cam: &GlobalTransform, from: Vec2, to: Vec2, dist: f32) {
    let f = cam.forward().as_vec3();
    let (Ok(a), Ok(b)) = (camera.viewport_to_world(cam, from), camera.viewport_to_world(cam, to)) else { return };
    let at = |d: Vec3| d / d.dot(f).max(1e-3) * dist;
    fc.shift(at(*a.direction) - at(*b.direction));
}

/// The camera, as Unity's scene view moves it: the middle button pans, Alt and the left button orbit about the
/// point ahead (`Editor::view_dist`), Alt and the right button or the wheel zoom, the Hand tool's left button pans;
/// a click on an arm of the scene gizmo turns the view to look along it. While one of these has the mouse the view's
/// picking waits (`EditorUi::busy`).
#[allow(clippy::too_many_arguments)]
pub fn editor_view(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    cameras: Query<(&Camera, &Transform), With<Orbit>>,
    mut ed: ResMut<Editor>,
    mut ui: ResMut<EditorUi>,
    mut dev: ResMut<DevMenu>,
    play: Option<Res<PlayState>>,
) {
    ui.busy = false;
    if !ed.open {
        return;
    }
    // The camera as it is this frame (report 384; `level_editor::editor_draw`).
    let Some((camera, t)) = cameras.iter().next() else { return };
    let cam = &GlobalTransform::from(*t);
    let ui = &mut *ui;
    let mut notches = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / crate::PIXELS_PER_LINE,
    };
    // NEOPETS_EDITOR_TEST's camera actions (diagnostic): `wheel n`, `orbit dx dy` and `pan dx dy` (pixels), and
    // `gizmo k` (the scene gizmo's arm k, 0 to 5: +X, +Y, +Z, -X, -Y, -Z).
    let view_act = |a: &String| ["wheel ", "orbit ", "pan ", "gizmo "].iter().any(|w| a.starts_with(w));
    let acts: Vec<String> = ed.test_do.iter().filter(|a| view_act(a)).cloned().collect();
    ed.test_do.retain(|a| !view_act(a));
    for act in acts {
        let words: Vec<&str> = act.split_whitespace().collect();
        let num = |k: usize| words.get(k).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.0);
        let dist = ed.view_dist;
        if let Some(fc) = dev.free.as_mut() {
            match words[0] {
                "wheel" => notches += num(1),
                "orbit" => fc.orbit(dist, -num(1) * 0.005, -num(2) * 0.005),
                "pan" => {
                    let c = gizmo_corner(ui.size) - Vec2::new(200.0, -150.0);
                    pan(fc, camera, cam, c, c + Vec2::new(num(1), num(2)), dist);
                }
                _ => fc.look_along(dist, -AXES[(num(1) as usize).min(5)]),
            }
        }
        if let Some(play) = play.as_deref() {
            ed.test_log(&play.play, &act);
        }
    }
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let over_scene = ui.over.is_none();
    // The scene gizmo's arms.
    if mouse.just_pressed(MouseButton::Left) && over_scene && !alt && ed.drag.is_none() {
        if let (Some(c), Some((_, _, tips))) = (ui.cursor, scene_gizmo(camera, cam, gizmo_corner(ui.size))) {
            let near = (0..6).filter(|&k| tips[k].distance(c) < 11.0).min_by(|a, b| tips[*a].distance(c).total_cmp(&tips[*b].distance(c)));
            if let (Some(k), Some(fc)) = (near, dev.free.as_mut()) {
                fc.look_along(ed.view_dist, -AXES[k]);
                ui.busy = true;
                let name = ["right (along -X)", "the top (down -Y)", "the front (along -Z)", "the left (along +X)", "below (up +Y)", "the back (along +Z)"][k];
                ed.say(format!("Looking from {name}"));
                return;
            }
        }
    }
    // A pan, orbit or zoom starting over the scene.
    if over_scene && ui.view.is_none() {
        if let Some(c) = ui.cursor {
            let start = if mouse.just_pressed(MouseButton::Middle) {
                Some((View::Pan, MouseButton::Middle))
            } else if mouse.just_pressed(MouseButton::Left) && alt {
                Some((View::Orbit, MouseButton::Left))
            } else if mouse.just_pressed(MouseButton::Right) && alt {
                Some((View::Zoom, MouseButton::Right))
            } else if mouse.just_pressed(MouseButton::Left) && ed.tool == Tool::Hand {
                Some((View::Pan, MouseButton::Left))
            } else {
                None
            };
            if let Some((v, b)) = start {
                ui.view = Some((v, b, c));
            }
        }
    }
    if let Some((v, b, last)) = ui.view {
        ui.busy = true;
        if !mouse.pressed(b) {
            ui.view = None;
        } else if let (Some(c), Some(fc)) = (ui.cursor, dev.free.as_mut()) {
            let m = c - last;
            match v {
                View::Pan => pan(fc, camera, cam, last, c, ed.view_dist),
                View::Orbit => fc.orbit(ed.view_dist, -m.x * 0.005, -m.y * 0.005),
                View::Zoom => {
                    let by = (m.x + m.y) * 0.004 * ed.view_dist.max(1.0);
                    zoom(fc, &mut ed.view_dist, by);
                }
            }
            ui.view = Some((v, b, c));
        }
    }
    // The wheel over the scene zooms toward the point ahead, faster the farther it is (Shift faster still).
    if notches != 0.0 && (over_scene || ed.test_cursor.is_some()) && !mouse.pressed(MouseButton::Right) {
        let fast = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let by = notches * (ed.view_dist * 0.15).max(0.5) * if fast { 3.0 } else { 1.0 };
        if let Some(fc) = dev.free.as_mut() {
            zoom(fc, &mut ed.view_dist, by);
        }
    }
}

/// The panels' words, colours and the parts shown or moved.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn ui_show(
    mut ed: ResMut<Editor>,
    mut ui: ResMut<EditorUi>,
    play: Option<Res<PlayState>>,
    win: Res<crate::level_add::AddWindow>,
    cameras: Query<(&Camera, &Transform), With<Orbit>>,
    mut texts: Query<(&Txt, &mut Text, &mut TextColor)>,
    mut hits: Query<(&Hit, &mut BackgroundColor), Without<Icon>>,
    mut bits: Query<(&Bit, &mut Node, &mut Visibility), Without<Icon>>,
    mut icons: Query<(&Icon, &mut BackgroundColor), (Without<Hit>, Without<Bit>)>,
    mut indents: Query<(&Indent, &mut Node), (Without<Hit>, Without<Bit>, Without<Icon>)>,
    list: Query<&ComputedNode, With<HierList>>,
) {
    if !ed.open {
        return;
    }
    let Some(play) = play else { return };
    let play = &play.play;
    if let Ok(n) = list.single() {
        ui.fit = ((n.size().y * n.inverse_scale_factor()) / ROW_H).floor().max(1.0) as usize;
    }
    if ed.note_left <= 0.0 && !ed.note.is_empty() {
        ed.note.clear();
    }
    let ed = &*ed;
    let ui = &*ui;
    let place = ed.selected.and_then(|s| ed.place_of(play, s));
    let on = ed.selected.and_then(|s| active(ed, s));
    let event = picked_event(ed).map(|(_, e)| e);
    let typing_shown = |text: &String| if ed.fresh { text.clone() } else { format!("{text}_") };
    // Part 43: the Hierarchy row the mouse is on, the row typed in, and the Layers menu's rows.
    let on_row = |k: usize| matches!(ui.under, Some(Hit::Row(j) | Hit::Eye(j) | Hit::Lock(j) | Hit::Fold(j)) if j == k);
    let typed_row = |r: &Row| match &ed.ev_typing {
        Some((EvField::RowName(id), text)) if r.group == Some(*id) || r.sel == Some(Sel::Piece(*id)) => Some(text.clone()),
        _ => None,
    };
    let layers = layer_list(ed);
    let ev_value = |field: EvField, k: usize, second: bool| -> (String, Color) {
        match (&ed.ev_typing, event.and_then(|e| e.actions.get(k))) {
            (Some((f, text)), _) if *f == field => (typing_shown(text), Color::WHITE),
            (_, Some(a)) => {
                let (s, dim) = action_text(ed, play, &win, a, second);
                (s, if dim { DIM } else { TEXT })
            }
            _ => (String::new(), DIM),
        }
    };
    for (t, mut text, mut color) in &mut texts {
        let (s, c) = match *t {
            Txt::Pivot => ((if ed.pivot { "Pivot  Z" } else { "Center  Z" }).to_string(), TEXT),
            Txt::Space => ((if ed.local { "Local  X" } else { "Global  X" }).to_string(), TEXT),
            Txt::Hidden => (format!("Hidden things ({}): {}  H", ed.hidden_count(), if ed.show_hidden { "shown" } else { "hidden" }), TEXT),
            Txt::Search => match (ed.search == Some(Search::Hierarchy), ui.filter.is_empty()) {
                (true, _) if ed.search_all => (ui.filter.clone(), Color::WHITE),
                (true, _) => (format!("{}_", ui.filter), TEXT),
                (false, true) => ("Search".to_string(), DIM),
                (false, false) => (ui.filter.clone(), TEXT),
            },
            Txt::Row(k) => match ui.rows.get(ui.top + k) {
                Some(r) => match typed_row(r) {
                    Some(text) => (typing_shown(&text), Color::WHITE),
                    // Part 64: the world's row says when it has changed since the last save, as Unity's scene's does.
                    None if r.kind == Kind::World && ed.unsaved => (format!("{} *", r.name), TEXT),
                    None => (r.name.clone(), if r.hidden || r.hide.is_some() { DIM } else { TEXT }),
                },
                None => (String::new(), TEXT),
            },
            // The eye and the lock (part 43): bright when the row's own, dim when a group's (or the kind's layer), faint
            // under the mouse (what a click does).
            Txt::Eye(k) | Txt::Lock(k) => {
                let lock = matches!(*t, Txt::Lock(_));
                match ui.rows.get(ui.top + k).filter(|r| r.group.is_some() || matches!(r.sel, Some(Sel::Piece(_)))) {
                    Some(r) => {
                        let (mark, own) = if lock { ("L", Color::srgb(1.0, 0.78, 0.3)) } else { ("H", Color::srgb(1.0, 0.45, 0.35)) };
                        match if lock { r.lock } else { r.hide } {
                            Some(true) => (mark.to_string(), own),
                            Some(false) => (mark.to_string(), DIM),
                            None if on_row(k) => (mark.to_string(), Color::srgba(1.0, 1.0, 1.0, 0.22)),
                            None => (String::new(), DIM),
                        }
                    }
                    None => (String::new(), DIM),
                }
            }
            Txt::Fold(k) => match ui.rows.get(ui.top + k) {
                Some(r) if (r.group.is_some() || r.own.is_some()) && r.has => ((if r.shut { "+" } else { "-" }).to_string(), TEXT),
                _ => (String::new(), TEXT),
            },
            Txt::Layers => match ed.layers_hidden.len() {
                0 => ("Layers".to_string(), TEXT),
                n => (format!("Layers ({n} hidden)"), TEXT),
            },
            Txt::Layer(k) => match layers.get(k) {
                Some((w, name, count)) => {
                    let hidden = ed.layers_hidden.contains(*w);
                    (format!("[{}] {name} ({count})", if hidden { " " } else { "x" }), if hidden { DIM } else { TEXT })
                }
                None => (String::new(), TEXT),
            },
            Txt::Name => match (&ed.ev_typing, ed.selected) {
                (Some((EvField::Name, text)), _) => (typing_shown(text), Color::WHITE),
                (_, _) if ed.group.is_some_and(|g| ed.edits.groups.contains_key(&g)) => (ed.group.and_then(|g| ed.edits.groups.get(&g)).map_or(String::new(), |g| g.name.clone()), TEXT),
                (_, Some(s)) => (name_of(ed, play, &win, s).0, if on == Some(false) { DIM } else { TEXT }),
                (_, None) => ("Nothing picked".to_string(), DIM),
            },
            Txt::Kind if ed.group.is_some() => {
                let g = ed.group.unwrap_or_default();
                let (p, inside) = (ed.edits.group_pieces(g).len(), ed.edits.groups_inside(g).len());
                let more = if inside > 0 { format!(" ({inside} groups inside)") } else { String::new() };
                (format!("Group {g} of the Hierarchy: {p} {} in it{more}, picked and moved together", if p == 1 { "piece" } else { "pieces" }), DIM)
            }
            Txt::Kind => match ed.selected {
                Some(s) => {
                    let what = match s {
                        Sel::Object(_) => "Placed object of the level".to_string(),
                        Sel::Scenery(_) => "Piece of the level's scenery".to_string(),
                        Sel::Piece(id) => match ed.edits.pieces.get(&id) {
                            Some(Piece::Added(a)) => match a.thing {
                                Thing::Model { pack, .. } => format!("Model added from world {pack}"),
                                Thing::Character { region, ordinal } => format!("Character added (region {region}, record {ordinal})"),
                                Thing::Item { id } => match a.sale {
                                    Some(s) if s.price == neopets_sim::level_edit::SALE_NEVER => format!("Item for sale (item {id}, never affordable)"),
                                    Some(s) => format!("Item for sale (item {id}, {} NP)", s.price),
                                    None => format!("Item pickup added (item {id})"),
                                },
                                Thing::Scenery { pack, tree, leaf, piece } => format!("Scenery copied from world {pack} (piece {tree} {leaf} {piece})"),
                                Thing::SceneryNear { pack, at, radius, .. } => format!("Scenery copied from world {pack} (its pieces within {radius} of {} {})", at[0], at[1]),
                            },
                            Some(Piece::Solid(s)) if s.invisible => "Invisible solid (walked on and pushed against; not drawn in the game)".to_string(),
                            Some(Piece::Solid(_)) => "Solid (walked on and pushed against)".to_string(),
                            Some(Piece::Event(e)) => if e.trigger.has_area() { "Event area".to_string() } else { "Event (no area)".to_string() },
                            Some(Piece::Point(_)) => "Entry point (where a Go action puts the hero)".to_string(),
                            Some(Piece::Path(_)) => "Walking path (drawn on the ground; characters can walk it)".to_string(),
                            Some(Piece::Save(_)) => "Save point (the game's own)".to_string(),
                            Some(Piece::Door(_)) => "Door (the game's door prompt and travel)".to_string(),
                            Some(Piece::Chest(_)) => "Chest (a disc chest, opened as the game's)".to_string(),
                            Some(Piece::Dig(_)) => "Dig site (a disc dig site, dug up as the game's once its map is held)".to_string(),
                            Some(Piece::Breakable(_)) => "Breakable (a disc breakable, broken as the game's)".to_string(),
                            Some(Piece::Hill(h)) if h.is_rock() => "Rock (a cliff, cave, tunnel or steps of your world's ground)".to_string(),
                            Some(Piece::Hill(_)) => "Hill (raises or lowers your world's ground)".to_string(),
                            Some(Piece::Paint(_)) => "Ground paint (the ground's look, painted on)".to_string(),
                            Some(Piece::Water(w)) if w.deep => "Deep water (the game's deadly water)".to_string(),
                            Some(Piece::Water(_)) => "Wading water".to_string(),
                            Some(Piece::Cut(_)) => "Cut (the level's own floors and walls gone inside it)".to_string(),
                            Some(Piece::Boss(b)) if neopets_sim::level_edit::boss_fought_here(b.fight) => "Boss fight (the Cloud Beast, fought here)".to_string(),
                            Some(Piece::Boss(_)) => "Boss fight (the game's own, in the boss's arena)".to_string(),
                            Some(Piece::Camera(_)) => "Camera (a view for cutscenes)".to_string(),
                            Some(Piece::Lamp(_)) => "Lamp (lights the characters, the ground and the models)".to_string(),
                            Some(Piece::HazeZone(_)) => "Haze zone (the haze changes while the camera is in it)".to_string(),
                            Some(Piece::LightZone(_)) => "Light zone (the sun, the ambient and the characters' lights inside it)".to_string(),
                            Some(Piece::MusicZone(_)) => "Music zone (the music changes while the hero is in it)".to_string(),
                            Some(Piece::Fall(_)) => "Falls (water running down; a look only)".to_string(),
                            Some(Piece::Talk(_)) => "Talk (a conversation with a character: its lines and choices)".to_string(),
                            Some(Piece::Quest(q)) => format!("Quest{} (its steps in the journal, their markers on the map)", if q.side { ", a side one" } else { "" }),
                            Some(Piece::Spawner(_)) => "Enemy spawner (a disc character's copies come in waves, in its area)".to_string(),
                            Some(Piece::Shop(_)) => "Shop (the items for sale in its box are its stock)".to_string(),
                            Some(Piece::Hazard(_)) => "Hazard (hurts, poisons, burns, kills or drops the hero whose feet are in it)".to_string(),
                            Some(Piece::Plants(_)) => "Plants (a disc world's own foliage, painted in)".to_string(),
                            Some(Piece::Effect(_)) => "Effect (one of the game's effects: fire, smoke, sparkles, splashes)".to_string(),
                            Some(Piece::Mover(_)) => "Mover (moves things along a slide, a turn or a swing, carrying the hero; this build's own)".to_string(),
                            Some(Piece::Book(_)) => "Book station (the game's own: Read Book and its reader)".to_string(),
                            Some(Piece::Sign(_)) => "Sign (your own words on a board, examined as the game's signs; this build's own)".to_string(),
                            Some(Piece::Mode(_)) => "Mode (a minigame's camera and controls while an event has it on; this build's own)".to_string(),
                            Some(Piece::List(_)) => "List (pieces a pick picks one of at random; this build's own)".to_string(),
                            Some(Piece::MapIcon(_)) => "Map icon (on this world's map page, in the game's icon art; this build's own)".to_string(),
                            Some(Piece::Game(g)) => match g.kind {
                                neopets_sim::level_edit::GameKind::Wheel { .. } => "Prize wheel (the game's own wheel game)".to_string(),
                                neopets_sim::level_edit::GameKind::Trial { .. } => "Time trial (a gate that starts the game's clock)".to_string(),
                                neopets_sim::level_edit::GameKind::Find { .. } => "Find game (things to find in time; this build's own)".to_string(),
                                neopets_sim::level_edit::GameKind::Targets { .. } => "Targets (things to knock down; this build's own)".to_string(),
                                neopets_sim::level_edit::GameKind::Delivery { .. } => "Delivery (an item carried from one character to another; this build's own)".to_string(),
                                neopets_sim::level_edit::GameKind::Shrine { .. } => "Petpet shrine (the game's Mortog yard: Mortogs chased into its zone hold there)".to_string(),
                            },
                            Some(Piece::Climb(x)) => format!("{} (climbed by the game's own climbing; its look is this build's own)", crate::level_editor::climb_name(x.kind)),
                            Some(Piece::Puzzle(x)) if matches!(x.kind, neopets_sim::level_edit::PuzzleKind::Reaction { .. }) => "Reaction object (a puzzle piece: two added models, the game's reaction object)".to_string(),
                            Some(Piece::Puzzle(x)) => format!("{} (a puzzle piece; its plain look is this build's own)", crate::level_editor::puzzle_name(&x.kind)),
                            None => String::new(),
                        },
                        Sel::PathPoint(..) => "A point of a walking path".to_string(),
                    };
                    let more = if ed.also.is_empty() { String::new() } else { format!("; and {} more picked, moved with it", ed.also.len()) };
                    (format!("{what}{more}"), DIM)
                }
                None => (String::new(), DIM),
            },
            Txt::About if ed.group.is_some() => (
                "A group is the editor's own: the game plays the same whatever is in it. Drag rows onto its row to put them in it; F2 or a double click renames it; Delete removes it with what it holds.".to_string(),
                DIM,
            ),
            Txt::About => match ed.selected {
                Some(s) => (ed.describe(s), DIM),
                None => ("Click a thing in the scene or the Hierarchy, or drag a box around things. F1 shows all the controls.".to_string(), DIM),
            },
            Txt::Value(i) => {
                let field = field_of(i);
                match (&ed.typing, place) {
                    (Some((f, text)), _) if *f == field => (if ed.fresh { text.clone() } else { format!("{text}_") }, Color::WHITE),
                    (_, Some(p)) if ed.also.iter().filter_map(|s| ed.place_of(play, *s)).any(|q| (field.get(&q) - field.get(&p)).abs() > 1e-4) => ("--".to_string(), TEXT),
                    (_, Some(p)) => (number(field.get(&p)), TEXT),
                    _ => ("-".to_string(), DIM),
                }
            }
            Txt::Note => (ed.note.clone(), TEXT),
            Txt::LiveLink => (super::live_link::menu_label(), TEXT),
            Txt::WorldTests => (crate::world_tests::menu_label(), TEXT),
            Txt::GridStep => (format!("Step {}", number(ed.grid.step)), TEXT),
            Txt::Sculpt(s) => (
                match s {
                    SculptHit::On => (if ed.sculpt.on { "On (drag in the view)" } else { "Off" }).to_string(),
                    SculptHit::Size => number(ed.sculpt.size),
                    SculptHit::Strength => number(ed.sculpt.strength),
                    SculptHit::Spacing => format!("{} apart", number(ed.edits.terrain.as_ref().map_or(ed.sculpt.cell, |t| t.cell))),
                    _ => String::new(),
                },
                TEXT,
            ),
            Txt::Plant(s) => (
                match s {
                    PlantHit::On => (if ed.planting.on { "On (drag in the view)" } else { "Off" }).to_string(),
                    PlantHit::Pick => format!("{} of {}", neopets_sim::foliage::key_name(ed.planting.key), ed.planting.world),
                    PlantHit::Size => number(ed.planting.brush.radius),
                    PlantHit::Density => number(ed.planting.brush.density),
                    PlantHit::Apart => number(ed.planting.brush.apart),
                    PlantHit::Scale => format!("{} to {}", number(ed.planting.brush.scale[0]), number(ed.planting.brush.scale[1])),
                },
                TEXT,
            ),
            Txt::Texture(s) => (
                match s {
                    TextureHit::On => (if ed.texturing.on { "On (drag in the view)" } else { "Off" }).to_string(),
                    TextureHit::Look if ed.texturing.floor => "The floor's own".to_string(),
                    TextureHit::Look => match ed.texturing.texture {
                        Some(t) => format!("World {} texture {}", t.pack, t.group),
                        None => {
                            let n = neopets_sim::level_edit::GROUNDS.get(ed.texturing.look as usize).copied().unwrap_or("stone");
                            format!("{}{}", n[..1].to_uppercase(), &n[1..])
                        }
                    },
                    TextureHit::Repeat => format!("Every {} units", number(ed.texturing.repeat)),
                    TextureHit::Size => number(ed.texturing.size),
                    TextureHit::Strength => number(ed.texturing.strength),
                    TextureHit::Floor => String::new(),
                },
                TEXT,
            ),
            Txt::TextureHelp => (
                format!(
                    "{} Each look is a layer over the floor's (8 at most), drawn over the ones under it as softly as the brush painted it. Shift+drag takes the brush's look away; Floor takes every layer away. The Project's Ground textures folder has every world's ground.",
                    match &ed.edits.terrain {
                        Some(t) if !t.layers.is_empty() => format!("{} layers, {} painted blocks.", t.layers.len(), t.painted().count()),
                        _ => "No layers yet: the first stroke makes one.".to_string(),
                    }
                ),
                DIM,
            ),
            Txt::PlantHelp => (
                format!(
                    "Key {} of world {}. Shift+drag takes the brush's plants away. Density: plants on each 100 square units; Apart: the least space between two. The Project's Plants folder has every world's plants. {} painted here.",
                    ed.planting.key,
                    ed.planting.world,
                    ed.edits.pieces.values().map(|p| if let Piece::Plants(x) = p { x.spots.len() } else { 0 }).sum::<usize>()
                ),
                DIM,
            ),
            Txt::SculptHelp => (
                format!(
                    "{} Shift: Raise lowers and Lower raises. Flatten draws to the height where the stroke began; Noise roughens. Size and Strength: click for more, right-click less.",
                    match &ed.edits.terrain {
                        Some(t) if !t.is_flat() => "Sculpted ground.",
                        Some(_) => "Flat (sculpted back to the floor).",
                        None => "Not sculpted yet: the first stroke starts it.",
                    }
                ),
                DIM,
            ),
            Txt::Angle => (format!("Turns {}", number(ed.grid.angle)), TEXT),
            Txt::Copies => match &ed.ev_typing {
                Some((EvField::Copies, text)) => (typing_shown(text), Color::WHITE),
                _ => ("N  X Y Z".to_string(), DIM),
            },
            Txt::ArrangeHelp => (
                if ed.also.is_empty() {
                    "Copies: N copies in a row, each X Y Z on from the one before (5 2 0 0: five, 2 apart along x).".to_string()
                } else {
                    "Line up: each to the first picked's x, y or z. Space out: evenly between the two at the ends (three or more).".to_string()
                },
                DIM,
            ),
            Txt::Counts => {
                let solids = ed.edits.pieces.values().filter(|p| matches!(p, Piece::Solid(_))).count();
                let events = ed.edits.pieces.values().filter(|p| matches!(p, Piece::Event(_))).count();
                let paths = ed.edits.pieces.values().filter(|p| matches!(p, Piece::Path(_))).count();
                let cameras = ed.edits.pieces.values().filter(|p| matches!(p, Piece::Camera(_))).count();
                let added = ed.edits.pieces.len() - solids - events - paths - cameras;
                let skipped = if ed.skipped > 0 { format!("; {} unreadable lines left out", ed.skipped) } else { String::new() };
                // Part 64: whether it has changed since the last save (File > Save, Ctrl+S).
                let saved = if ed.unsaved { "     * changed since the last save (Ctrl+S)" } else { "" };
                (format!("Changed: {} objects, {} scenery pieces.  Solids: {solids}.  Paths: {paths}.  Events: {events}.  Cameras: {cameras}.  Added: {added}{skipped}{saved}     {}", ed.edits.objects.len(), ed.edits.scenery.len(), path(ed.pack).display()), DIM)
            }
            Txt::WorldName => match &ed.ev_typing {
                Some((EvField::WorldName, text)) => (typing_shown(text), Color::WHITE),
                _ => (ed.edits.level.as_ref().map_or(String::new(), |l| l.name.clone()), TEXT),
            },
            Txt::WorldGround if ed.edits.level.as_ref().is_some_and(|l| l.base.is_some()) => {
                (format!("World {}'s land", ed.edits.level.as_ref().and_then(|l| l.base).unwrap_or(0)), TEXT)
            }
            Txt::WorldGround => {
                let g = ed.edits.level.as_ref().map_or(1, |l| l.ground) as usize;
                let name = neopets_sim::level_edit::GROUNDS.get(g).copied().unwrap_or("stone");
                (format!("{}{}", name[..1].to_uppercase(), &name[1..]), TEXT)
            }
            Txt::WorldSky => match ed.edits.level.as_ref().map_or(1, |l| l.sky) {
                k if neopets_sim::level_edit::sky_world(k).is_none() => (format!("Sky {k}"), TEXT),
                k => (win.hazes.iter().find(|(m, _)| *m == k).map_or(format!("World {k}'s"), |(_, area)| format!("Like {area}")), TEXT),
            },
            Txt::WorldSun => match &ed.ev_typing {
                Some((EvField::WorldSun, text)) => (typing_shown(text), Color::WHITE),
                _ => match ed.edits.level.as_ref().map(|l| neopets_sim::level_edit::world_light_text(l.sun, l.ambient)).filter(|t| !t.is_empty()) {
                    Some(t) => (t, TEXT),
                    None => ("The game's own".to_string(), DIM),
                },
            },
            Txt::WorldMusic => match ed.edits.level.as_ref().and_then(|l| l.music) {
                None => ("The game's default".to_string(), TEXT),
                Some(k) => (win.musics.iter().find(|(m, _)| *m == k).map_or(format!("Music {k}"), |(_, area)| format!("Like {area}")), TEXT),
            },
            Txt::WorldLight => match ed.edits.level.as_ref().and_then(|l| l.light) {
                None => ("None".to_string(), TEXT),
                Some(k) => (win.lights.iter().find(|(m, _)| *m == k).map_or(format!("World {k}"), |(_, area)| format!("Like {area}")), TEXT),
            },
            Txt::WorldScript => match ed.edits.level.as_ref().and_then(|l| l.base.map(|b| (b, l.keep_script))) {
                Some((b, true)) => (format!("World {b}'s own, kept"), TEXT),
                Some((b, false)) => (format!("Left out (world {b}'s land only)"), TEXT),
                None => ("None (a world of your own)".to_string(), DIM),
            },
            Txt::WorldScriptList => match ed.edits.level.as_ref().filter(|l| l.keep_script).and_then(|l| l.base) {
                Some(b) => match crate::script_info::read_soon(b) {
                    Some(Ok(s)) => (crate::script_info::editor_lines(&s, ed.pack, &ed.edits).join("\n"), DIM),
                    Some(Err(e)) => (format!("Its script couldn't be read: {e}"), DIM),
                    None => ("Reading its script...".to_string(), DIM),
                },
                None => (String::new(), DIM),
            },
            Txt::WorldHaze => match ed.edits.level.as_ref().and_then(|l| l.haze) {
                None | Some(neopets_sim::level_edit::Haze::Off) => ("None".to_string(), TEXT),
                Some(neopets_sim::level_edit::Haze::From(k)) => (win.hazes.iter().find(|(m, _)| *m == k).map_or(format!("World {k}"), |(_, area)| format!("Like {area}")), TEXT),
                Some(_) => ("Its own (in the file)".to_string(), TEXT),
            },
            Txt::DoorBy => (
                match picked_door(ed).map(|(_, d)| d.to.clone()) {
                    Some(EvAction::Warp { .. }) => "An entry record (the game's)".to_string(),
                    Some(EvAction::LandDoor { .. }) => "The land's own door (the game's)".to_string(),
                    Some(_) => "An entry point (the editor's)".to_string(),
                    None => String::new(),
                },
                TEXT,
            ),
            Txt::DoorWhereLabel => (
                match picked_door(ed).map(|(_, d)| d.to.clone()) {
                    Some(EvAction::Warp { .. }) => "Entry",
                    Some(EvAction::LandDoor { .. }) => "Door",
                    _ => "Point",
                }
                .to_string(),
                TEXT,
            ),
            Txt::DoorPrompt => (picked_door(ed).map_or("", |(_, d)| if d.touch { "Walk in (no prompt)" } else if d.exit { "Exit" } else { "Enter" }).to_string(), TEXT),
            Txt::DoorWorld | Txt::DoorWhere | Txt::ChestA | Txt::ChestB => {
                let field = match *t {
                    Txt::DoorWorld => EvField::DoorWorld,
                    Txt::DoorWhere => EvField::DoorWhere,
                    Txt::ChestA => EvField::ChestA,
                    _ => EvField::ChestB,
                };
                match (&ed.ev_typing, piece_number(ed, field)) {
                    (Some((f, text)), _) if *f == field => (typing_shown(text), Color::WHITE),
                    (_, Some(v)) => (v.to_string(), TEXT),
                    _ => (String::new(), DIM),
                }
            }
            Txt::ChestLook if picked_breakable(ed).is_some() => (
                match picked_breakable(ed) {
                    Some((_, b)) => match win.breakables.iter().find(|&&(p, i, _)| (p, i) == (b.pack, b.index)) {
                        Some((_, i, area)) => {
                            let short: String = area.chars().take(16).collect();
                            format!("{short}{} {i}", if short.len() < area.len() { ".." } else { "" })
                        }
                        None => format!("World {} {}", b.pack, b.index),
                    },
                    None => String::new(),
                },
                TEXT,
            ),
            Txt::ChestLook if picked_dig(ed).is_some() => (
                match picked_dig(ed) {
                    Some((_, d)) => match win.digs.iter().find(|&&(p, g, _)| (p, g) == (d.pack, d.group)) {
                        Some((_, g, area)) => {
                            let short: String = area.chars().take(16).collect();
                            format!("{short}{} {g}", if short.len() < area.len() { ".." } else { "" })
                        }
                        None => format!("World {} {}", d.pack, d.group),
                    },
                    None => String::new(),
                },
                TEXT,
            ),
            Txt::ChestTitle => ((if picked_breakable(ed).is_some() {
                "Breakable"
            } else if picked_dig(ed).is_some() {
                "Dig site"
            } else {
                "Chest"
            })
            .to_string(), TEXT),
            Txt::BreakOnce => ((if picked_breakable(ed).is_some_and(|(_, b)| b.once) { "Yes: stays broken (saved)" } else { "No: whole again next visit" }).to_string(), TEXT),
            Txt::BreakAfter => match picked_breakable(ed) {
                Some((_, b)) => match b.after {
                    Some(a) => (format!("{a}  {}", thing_name(ed, play, &win, a)), TEXT),
                    None => ("Nothing: there from the start".to_string(), TEXT),
                },
                None => (String::new(), DIM),
            },
            Txt::BreakElement => match picked_breakable(ed).map(|(_, b)| b.element) {
                Some(None) => ("The disc's own".to_string(), TEXT),
                Some(Some(0)) => ("Any attack".to_string(), TEXT),
                Some(Some(k)) => (format!("Only a {} Mote", neopets_sim::level_edit::element_name(k)), TEXT),
                None => (String::new(), DIM),
            },
            Txt::ChestShot => match picked_chest(ed).map(|(_, c)| c.shot) {
                Some(neopets_sim::level_edit::ChestShot::Own) => ("The chest's own".to_string(), TEXT),
                Some(neopets_sim::level_edit::ChestShot::Off) => ("None: the hero's view".to_string(), TEXT),
                Some(neopets_sim::level_edit::ChestShot::Cameras(a, _)) => (format!("{a}  {}", thing_name(ed, play, &win, a)), TEXT),
                None => (String::new(), DIM),
            },
            Txt::ChestShot2 => match picked_chest(ed).map(|(_, c)| c.shot) {
                Some(neopets_sim::level_edit::ChestShot::Cameras(_, Some(b))) => (format!("{b}  {}", thing_name(ed, play, &win, b)), TEXT),
                Some(_) => ("Nothing: the first stays".to_string(), TEXT),
                None => (String::new(), DIM),
            },
            Txt::HillShape => match picked_piece(ed) {
                Some(Piece::Hill(h)) => {
                    let n = crate::level_editor::hill_shape_name(h.shape);
                    (format!("{}{}", n[..1].to_uppercase(), &n[1..]), TEXT)
                }
                _ => (String::new(), DIM),
            },
            Txt::WaterKind => match picked_piece(ed) {
                Some(Piece::Water(w)) => ((if w.deep { "Deep (deadly)" } else { "Wade (shallow)" }).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::LookTitle => (
                match picked_piece(ed) {
                    Some(Piece::Lamp(_)) => "Lamp",
                    Some(Piece::HazeZone(_)) => "Haze zone",
                    Some(Piece::LightZone(_)) => "Light zone",
                    Some(Piece::MusicZone(_)) => "Music zone",
                    Some(Piece::Fall(_)) => "Falls",
                    Some(Piece::Spawner(_)) => "Enemy spawner",
                    Some(Piece::Shop(_)) => "Shop",
                    Some(Piece::Hazard(_)) => "Hazard",
                    Some(Piece::Plants(_)) => "Plants",
                    Some(Piece::Effect(_)) => "Effect",
                    Some(Piece::Mover(_)) => "Mover",
                    Some(Piece::MapIcon(_)) => "Map icon",
                    Some(Piece::Game(_)) => "Minigame",
                    Some(Piece::Climb(_)) => "Climbing",
                    Some(Piece::Book(_)) => "Book",
                    Some(Piece::Sign(_)) => "Sign",
                    Some(Piece::Mode(_)) => "Mode",
                    Some(Piece::List(_)) => "Pieces",
                    Some(Piece::Puzzle(_)) => "Puzzle",
                    Some(Piece::Paint(_)) => "Ground paint",
                    Some(Piece::Added(a)) if matches!(a.thing, Thing::Item { .. }) => "For sale",
                    Some(Piece::Added(_)) => "When it's defeated",
                    _ => "",
                }
                .to_string(),
                TEXT,
            ),
            Txt::LookSettings => match (&ed.ev_typing, picked_piece(ed)) {
                (Some((EvField::LookSettings, text)), _) => (typing_shown(text), Color::WHITE),
                (_, Some(p)) => match neopets_sim::level_edit::look_settings(p) {
                    Some(t) if !t.is_empty() => (t, TEXT),
                    Some(_) => ("(the defaults: click to type)".to_string(), DIM),
                    None => (String::new(), DIM),
                },
                _ => (String::new(), DIM),
            },
            Txt::LookHelp => (picked_piece(ed).map_or(String::new(), look_help), DIM),
            Txt::WaterFlow => match picked_piece(ed) {
                Some(Piece::Water(w)) => (
                    match w.flow {
                        None => "Still (its look's own drift)".to_string(),
                        Some(f) if f.turn == 0.0 => format!("{} a second, forward", f.speed),
                        Some(f) => format!("{} a second, {} degrees from forward", f.speed, f.turn),
                    },
                    TEXT,
                ),
                _ => (String::new(), DIM),
            },
            Txt::WaterLook => match picked_piece(ed) {
                Some(Piece::Water(neopets_sim::level_edit::Water { look, .. }) | Piece::Fall(neopets_sim::level_edit::Fall { look, .. })) => (
                    match *look {
                        Some(p) => win.waters.iter().find(|(m, _)| *m == p).map_or(format!("World {p}"), |(_, a)| format!("{a} ({p})")),
                        None => "This build's own".to_string(),
                    },
                    TEXT,
                ),
                _ => (String::new(), DIM),
            },
            Txt::BossFight => match picked_piece(ed) {
                Some(Piece::Boss(b)) => (crate::play::quests::boss_name(b.fight).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::BossNear => match picked_piece(ed) {
                Some(Piece::Boss(b)) if b.near > 0.0 => (format!("{} units", number(b.near)), TEXT),
                Some(Piece::Boss(_)) => ("Only a Fight action".to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::BossBack => match picked_piece(ed) {
                Some(Piece::Boss(b)) => (
                    match b.back {
                        Some(0) => "The world's start".to_string(),
                        Some(n) => format!("Entry point {n}"),
                        None => "Where he stood".to_string(),
                    },
                    TEXT,
                ),
                _ => (String::new(), DIM),
            },
            Txt::BossKit => match picked_piece(ed) {
                Some(Piece::Boss(b)) if neopets_sim::level_edit::boss_fought_here(b.fight) => ("His own things (fought here)".to_string(), DIM),
                Some(Piece::Boss(b)) => ((if b.kit { "The game's kit for it" } else { "His own things" }).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::SolidShape => match picked_piece(ed) {
                Some(Piece::Solid(s)) => (crate::level_editor::solid_name(s.shape).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::CutObjects => match picked_piece(ed) {
                Some(Piece::Cut(k)) => ((if k.objects { "Their floors and walls go" } else { "Keep theirs" }).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::CutBoxes => match picked_piece(ed) {
                Some(Piece::Cut(k)) => ((if k.boxes { "Go (boxes, flat walls, posts)" } else { "Kept" }).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::PaintLook => match picked_piece(ed) {
                Some(Piece::Paint(x)) if x.texture.is_some() => (x.texture.map_or(String::new(), |t| format!("World {} texture {}", t.pack, t.group)), TEXT),
                Some(Piece::Paint(x)) => {
                    let n = neopets_sim::level_edit::GROUNDS.get(x.look as usize).copied().unwrap_or("stone");
                    (format!("{}{}", n[..1].to_uppercase(), &n[1..]), TEXT)
                }
                _ => (String::new(), DIM),
            },
            Txt::PaintEdge => match picked_piece(ed) {
                Some(Piece::Paint(x)) => ((if x.square { "Rectangle" } else { "Oval" }).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::CutBack => match picked_piece(ed) {
                Some(Piece::Cut(k)) => (
                    match k.back {
                        Some(0) => "The world's start".to_string(),
                        Some(n) => format!("Entry point {n}"),
                        None => "Nowhere: game over".to_string(),
                    },
                    TEXT,
                ),
                _ => (String::new(), DIM),
            },
            Txt::WaterBack => match picked_piece(ed) {
                Some(Piece::Water(w)) => (
                    match w.back {
                        Some(0) => "The world's start".to_string(),
                        Some(n) => format!("Entry point {n}"),
                        None => "Nowhere: game over".to_string(),
                    },
                    TEXT,
                ),
                _ => (String::new(), DIM),
            },
            Txt::ChestLook => (
                match picked_chest(ed) {
                    Some((_, c)) => match win.chests.iter().find(|&&(p, g, _)| (p, g) == (c.pack, c.group)) {
                        Some((_, g, area)) => {
                            let short: String = area.chars().take(16).collect();
                            format!("{short}{} {g}", if short.len() < area.len() { ".." } else { "" })
                        }
                        None => format!("World {} {}", c.pack, c.group),
                    },
                    None => String::new(),
                },
                TEXT,
            ),
            Txt::ChestGives => (
                match picked_reward(ed) {
                    Some(neopets_sim::level_edit::Reward::Item { .. }) => "An item",
                    Some(neopets_sim::level_edit::Reward::Money(_)) => "NeoPoints",
                    Some(_) => "Nothing",
                    None => "",
                }
                .to_string(),
                TEXT,
            ),
            Txt::ChestALabel => (if matches!(picked_reward(ed), Some(neopets_sim::level_edit::Reward::Money(_))) { "NeoPoints" } else { "Item" }.to_string(), TEXT),
            Txt::SolidSeen => match ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.edits.pieces.get(&id) } else { None }) {
                Some(Piece::Solid(s)) => ((if s.invisible { "No (invisible)" } else { "Yes" }).to_string(), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::PathLook => {
                let look = picked_path(ed).map_or("", |(_, _, x)| neopets_sim::level_edit::PATH_LOOKS.get(x.look as usize).copied().unwrap_or("dirt"));
                (if look.is_empty() { String::new() } else { format!("{}{}", look[..1].to_uppercase(), &look[1..]) }, TEXT)
            }
            Txt::PathWidth => match (&ed.ev_typing, picked_path(ed)) {
                (Some((EvField::PathWidth, text)), _) => (typing_shown(text), Color::WHITE),
                (_, Some((_, _, x))) => (number(x.width), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::CamFov => match (&ed.ev_typing, picked_piece(ed)) {
                (Some((EvField::CamFov, text)), _) => (typing_shown(text), Color::WHITE),
                (_, Some(Piece::Camera(k))) => (number(k.fov), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::PointSound => match (&ed.ev_typing, picked_piece(ed)) {
                (Some((EvField::PointSound, text)), _) => (typing_shown(text), Color::WHITE),
                (_, Some(Piece::Point(p))) => match &p.sound {
                    // With the user's name for it (part 41).
                    Some(s) => (format!("{}{}", neopets_sim::level_edit::point_sound_text(s), s.bank.and_then(|b| ed.sound_names.get(&(b, s.cue))).map_or(String::new(), |n| format!("  \"{n}\""))), TEXT),
                    None => ("None (type: CUE [bank B] radius R)".to_string(), DIM),
                },
                _ => (String::new(), DIM),
            },
            Txt::PathLoop => (picked_path(ed).map_or("", |(_, _, x)| if x.closed { "Joined (a loop)" } else { "Open" }).to_string(), TEXT),
            Txt::PathPoints => (
                match picked_path(ed) {
                    Some((_, Some(k), x)) => format!("{}; point {} picked", x.points.len(), k + 1),
                    Some((_, None, x)) => format!("{} (click a white square)", x.points.len()),
                    None => String::new(),
                },
                DIM,
            ),
            Txt::Emerge => match ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.added(id) } else { None }).and_then(|a| a.emerge) {
                Some(d) => (format!("When the hero is {d} away"), TEXT),
                None => ("No".to_string(), TEXT),
            },
            Txt::OwnWays => match ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.added(id) } else { None }) {
                Some(a) if !a.own => ("No: it stands, with no talk of its own".to_string(), TEXT),
                Some(a) => match a.stay {
                    None => ("The game's: its own talk and ways".to_string(), TEXT),
                    Some(r) if r > 0.0 => (format!("Its own talk, within {r} of here"), TEXT),
                    Some(_) => ("Its own talk, standing here".to_string(), TEXT),
                },
                None => (String::new(), TEXT),
            },
            Txt::Anim(b) => match &ed.ev_typing {
                Some((EvField::Anim(x), text)) if *x == b => (typing_shown(text), Color::WHITE),
                _ => anim_shown(ed, b),
            },
            Txt::AnimHas(hero) => match anim_who(ed, if hero { AnimBox::HeroNames } else { AnimBox::Names }) {
                Some(who) => match play.anim_numbers(who) {
                    v if v.is_empty() => ("(none loaded)".to_string(), DIM),
                    v => (runs(&v), DIM),
                },
                None => (String::new(), DIM),
            },
            Txt::Walks => match ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.added(id) } else { None }).and_then(|a| a.walks) {
                Some(w) if ed.edits.pieces.contains_key(&w) => (name_of(ed, play, &win, Sel::Piece(w)).0, TEXT),
                Some(w) => (format!("Path {w} (gone)"), DIM),
                None => ("Stands still".to_string(), TEXT),
            },
            Txt::EvShape => (event.map_or("", |e| TRIGGERS[trigger_index(e)]).to_string(), TEXT),
            Txt::TalkOnce => (
                picked_talk(ed)
                    .map_or("", |(_, t)| match t.once {
                        Once::Always => "Every time",
                        Once::Visit => "Once a visit",
                        Once::Ever => "Once in the game",
                    })
                    .to_string(),
                TEXT,
            ),
            Txt::TalkWho => match (&ed.ev_typing, picked_talk(ed)) {
                (Some((EvField::TalkWho, text)), _) => (typing_shown(text), Color::WHITE),
                (_, Some((_, t))) => match &t.who {
                    TalkWho::Added(c) => (format!("{c}  {}", thing_name(ed, play, &win, *c)), TEXT),
                    TalkWho::Town(n) => (format!("townsfolk \"{n}\""), TEXT),
                },
                _ => (String::new(), DIM),
            },
            Txt::NodeNum(k) => (picked_talk(ed).and_then(|(_, t)| t.nodes.keys().nth(k)).map_or(String::new(), |n| n.to_string()), DIM),
            Txt::StepNum(k) => (picked_quest(ed).and_then(|(_, q)| q.steps.keys().nth(k)).map_or(String::new(), |n| n.to_string()), DIM),
            Txt::StepLine(k) => match (&ed.ev_typing, picked_quest(ed).and_then(|(_, q)| q.steps.values().nth(k))) {
                (Some((EvField::Step(j), text)), _) if *j == k => (typing_shown(text), Color::WHITE),
                (_, Some(s)) => (neopets_sim::level_edit::step_text(s), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::NodeLine(k) => match (&ed.ev_typing, picked_talk(ed).and_then(|(_, t)| t.nodes.values().nth(k))) {
                (Some((EvField::Node(j), text)), _) if *j == k => (typing_shown(text), Color::WHITE),
                (_, Some(n)) => (neopets_sim::level_edit::node_text(n), TEXT),
                _ => (String::new(), DIM),
            },
            Txt::EvOnce => (event.map_or("", |e| match e.once {
                Once::Always => "Every time",
                Once::Visit => "Once a visit",
                Once::Ever => "Once in the game",
            }).to_string(), TEXT),
            Txt::EvTarget => match (&ed.ev_typing, event.map(|e| e.trigger.clone())) {
                (Some((EvField::Target, text)), _) => (typing_shown(text), Color::WHITE),
                (_, Some(Trigger::Talk(t) | Trigger::Pickup(t) | Trigger::Defeat(t) | Trigger::Locked(t) | Trigger::Broken(t) | Trigger::Enters(t) | Trigger::Dug(t) | Trigger::Gone(t))) => (format!("{t}  {}", thing_name(ed, play, &win, t)), TEXT),
                (_, Some(Trigger::Town(n))) if n.is_empty() => ("(type the townsfolk's name)".to_string(), DIM),
                (_, Some(Trigger::Town(n))) => (n, TEXT),
                (_, Some(Trigger::Timer(n))) => (format!("timer {n}"), TEXT),
                (_, Some(Trigger::Out(n))) => (format!("value {n}"), TEXT),
                (_, Some(Trigger::Bought(None))) => ("anything (type an item's or a shop's id)".to_string(), DIM),
                (_, Some(Trigger::Bought(Some(t)))) => (format!("{t}  {}", thing_name(ed, play, &win, t)), TEXT),
                (_, Some(Trigger::Used { item: None, .. })) => ("any item (type an item's id)".to_string(), DIM),
                (_, Some(Trigger::Used { item: Some(t), .. })) => (format!("item {t}  {}", play.item_label(u16::try_from(t).unwrap_or(u16::MAX))), TEXT),
                (_, Some(Trigger::Switched { id, on })) => (
                    format!("{id}  {}{}", thing_name(ed, play, &win, id), match on {
                        None => ", either way",
                        Some(true) => ", on",
                        Some(false) => ", off",
                    }),
                    TEXT,
                ),
                (_, Some(Trigger::Petpet(None))) => ("any petpet (type a kind: 0, 1, 3, 6 or 7)".to_string(), DIM),
                (_, Some(Trigger::Petpet(Some(k)))) => (format!("kind {k}"), TEXT),
                // Part 87: the button, its hold and its mode, as typed (jump hold 2 mode 5).
                (_, Some(t @ Trigger::Button { .. })) => (neopets_sim::level_edit::trigger_text(&t).trim_start_matches("button ").to_string(), TEXT),
                (_, Some(t @ Trigger::Touch { .. })) => (neopets_sim::level_edit::trigger_text(&t).trim_start_matches("touch ").to_string(), TEXT),
                (_, Some(t @ Trigger::HitPiece { .. })) => (neopets_sim::level_edit::trigger_text(&t).trim_start_matches("hit ").to_string(), TEXT),
                // Part 63: which wave, said plainly against the spawner's own waves.
                (_, Some(Trigger::Cleared { id, wave })) => {
                    let waves = match ed.edits.pieces.get(&id) {
                        Some(Piece::Spawner(x)) => Some(x.waves),
                        _ => None,
                    };
                    let which = match (wave, waves) {
                        (None, Some(n)) if n > 1 => format!(", each of its {n} waves"),
                        (None, _) => ", each wave".to_string(),
                        (Some(w), Some(n)) if w == n => format!(", wave {w}, its last"),
                        (Some(w), Some(n)) if w > n => format!(", wave {w}, but it has {n}"),
                        (Some(w), Some(n)) => format!(", wave {w} of {n}"),
                        (Some(w), None) => format!(", wave {w}"),
                    };
                    (format!("{id}{which}  {}", thing_name(ed, play, &win, id)), TEXT)
                }
                _ => (String::new(), DIM),
            },
            Txt::TestKind(k) => (event.and_then(|e| e.tests.get(k)).map_or("", |t| TEST_KINDS[test_kind(t)]).to_string(), TEXT),
            Txt::TestA(k) | Txt::TestOp(k) | Txt::TestB(k) => {
                let i = match *t {
                    Txt::TestA(_) => 0,
                    Txt::TestOp(_) => 1,
                    _ => 2,
                };
                let typed = match (&ed.ev_typing, i) {
                    (Some((EvField::TestA(j), text)), 0) | (Some((EvField::TestB(j), text)), 2) if *j == k => Some(typing_shown(text)),
                    _ => None,
                };
                match typed {
                    Some(text) => (text, Color::WHITE),
                    None => (event.and_then(|e| e.tests.get(k)).map_or(String::new(), |x| test_texts(x)[i].clone()), TEXT),
                }
            }
            Txt::ActKind(k) => (event.and_then(|e| e.actions.get(k)).map_or(String::new(), |a| format!("{}{}", ">".repeat(block_depth(&event.map_or(&[][..], |e| &e.actions[..k]), a)), DoKind::of(a).name())), TEXT),
            Txt::Undo => ("Undo  Ctrl+Z".to_string(), if ed.can_undo().0 { TEXT } else { DISABLED_TEXT }),
            Txt::Redo => ("Redo  Ctrl+Y".to_string(), if ed.can_undo().1 { TEXT } else { DISABLED_TEXT }),
            Txt::ModelSolid | Txt::ModelHelp => match picked_model(ed) {
                Some((_, a)) => {
                    use neopets_sim::level_edit::Collide;
                    let (own, size) = own_solid(play, a);
                    let resized = size.is_some_and(|s| (0..3).any(|k| (a.place.size[k] - s[k]).abs() > 1e-3 * s[k].abs().max(1.0)));
                    let scale = size.map_or(String::new(), |s| format!("{} {} {}", number(s[0]), number(s[1]), number(s[2])));
                    let (button, help) = match (a.solid, own) {
                        (Collide::Box, _) => ("A box round it".to_string(), "The hero walks into a box round what it draws and stands on its top, at any size and turn.".to_string()),
                        (Collide::Own, None) => ("Its own (reading the disc)".to_string(), String::new()),
                        (Collide::Own, Some(true)) if resized => (
                            "Its own: none at this size".to_string(),
                            format!("Its own walls and floors are only there at its own size (Scale {scale}); a box round it works at any size."),
                        ),
                        (Collide::Own, Some(true)) => ("Its own walls and floors".to_string(), "As in its own level: the hero walks into it and stands on it. Click for a box round it, or for none.".to_string()),
                        (Collide::Off, Some(true)) => ("No: walked through".to_string(), "Its own walls and floors are left out: the hero walks through it.".to_string()),
                        _ => ("No: a look only".to_string(), "The hero walks through it. Click for a box round it that stops him.".to_string()),
                    };
                    // Part 56: a kit piece says so (report 395: a rock lies where it is put).
                    let help = match ed.kit_kind(a) {
                        Some(k) if !k.snaps() => format!("{help} A kit {} (this build's own grouping, by its shape and picture): it doesn't snap.", k.word()),
                        Some(k) => format!("{help} A kit {} (this build's own grouping, by its shape): moved near another kit piece it snaps to it; [ and ] turn it a quarter.", k.word()),
                        None => help,
                    };
                    (if *t == Txt::ModelSolid { button } else { help }, if *t == Txt::ModelSolid { TEXT } else { DIM })
                }
                // Report 405: the level's own model or scenery piece is kept by copying it.
                None if *t == Txt::ModelHelp => match ed.selected {
                    Some(s @ (Sel::Object(_) | Sel::Scenery(_))) if ed.thing_of(play, s).is_some() => (
                        "The level's own: Duplicate, Copy and Save as prefab make copies of its look as your own pieces (with whatever else is picked); Favourite puts it in the Project panel's Favourites to place anywhere.".to_string(),
                        DIM,
                    ),
                    _ => (String::new(), DIM),
                },
                None => (String::new(), DIM),
            },
            Txt::KitSnap => match ed.selected.and_then(|s| ed.thing_of(play, s)).map(|t| ed.kit_kind_of(&t)) {
                // Report 395: a rock doesn't snap.
                Some(Some(k)) if !k.snaps() => (format!("{}: doesn't snap", k.name()), TEXT),
                Some(Some(k)) => (format!("{}: {}", k.name(), if ed.kit_free { "snapping off" } else { "snaps" }), TEXT),
                Some(None) => ("Not a kit piece".to_string(), DIM),
                None => (String::new(), DIM),
            },
            // Report 405: what the picked thing is, where it is from, its size and whether it is a favourite.
            Txt::ModelHead | Txt::ModelName | Txt::ModelFrom | Txt::ModelSize | Txt::Favourite => match ed.selected.and_then(|s| ed.thing_of(play, s).map(|th| (s, th))) {
                Some((s, th)) => match *t {
                    Txt::ModelHead => (match th {
                        Thing::Character { .. } => "Character",
                        Thing::Item { .. } => "Item",
                        Thing::Scenery { .. } | Thing::SceneryNear { .. } => "Scenery",
                        Thing::Model { .. } => "Model",
                    }.to_string(), TEXT),
                    Txt::ModelName => (win.thing_name(&th), TEXT),
                    Txt::ModelFrom => (thing_from(&win, &th, s), TEXT),
                    Txt::ModelSize => match ed.size_of(play, s) {
                        Some(v) if matches!(th, Thing::Model { .. } | Thing::Scenery { .. } | Thing::SceneryNear { .. }) => (format!("about {} x {} x {}", number(v.x), number(v.y), number(v.z)), TEXT),
                        _ => ("-".to_string(), DIM),
                    },
                    _ if win.is_favourite(&th) => ("In Favourites: take out".to_string(), TEXT),
                    _ => ("Add to Favourites".to_string(), TEXT),
                },
                None => (String::new(), DIM),
            },
            Txt::ActA(k) => ev_value(EvField::A(k), k, false),
            Txt::ActB(k) => ev_value(EvField::B(k), k, true),
        };
        if text.0 != s {
            text.0 = s;
        }
        if color.0 != c {
            color.0 = c;
        }
    }
    for (h, mut bg) in &mut hits {
        let hover = ui.under == Some(*h);
        let pressed = |on: bool| if on { BUTTON_ON } else if hover { BUTTON_HOVER } else { BUTTON };
        let c = match *h {
            Hit::Pane(_) | Hit::Folder(_) | Hit::Tile(_) | Hit::Tl(_) | Hit::Fl(_) => continue,
            Hit::Sculpt(SculptHit::On) => pressed(ed.sculpt.on),
            Hit::Sculpt(SculptHit::Brush(k)) => pressed(ed.sculpt.on && ed.sculpt.brush as usize == k),
            Hit::Sculpt(_) => pressed(false),
            Hit::Plant(PlantHit::On) => pressed(ed.planting.on),
            Hit::Plant(_) => pressed(false),
            Hit::Texture(TextureHit::On) => pressed(ed.texturing.on),
            Hit::Texture(TextureHit::Floor) => pressed(ed.texturing.on && ed.texturing.floor),
            Hit::Texture(_) => pressed(false),
            Hit::Tool(t) => pressed(ed.tool == t),
            Hit::Help => pressed(ed.help),
            Hit::Hidden => pressed(ed.show_hidden),
            Hit::Ids => pressed(ed.show_ids),
            Hit::GridShown => pressed(ed.grid.shown),
            Hit::NavShown => pressed(ed.nav_shown),
            Hit::Snap => pressed(ed.grid.snap),
            Hit::Measure => pressed(ed.measuring),
            Hit::GridStep | Hit::Angle | Hit::Align(_) | Hit::Spread(_) => pressed(false),
            Hit::Create => pressed(ui.menu),
            Hit::File => pressed(ui.file_menu),
            Hit::Layers => pressed(ui.layers_menu),
            // A row's eye, lock and fold boxes (part 43), lit under the mouse where the row has them.
            Hit::Eye(k) | Hit::Lock(k) | Hit::Fold(k) => match ui.rows.get(ui.top + k) {
                Some(r) if hover && (r.group.is_some() || r.own.is_some() || (!matches!(*h, Hit::Fold(_)) && matches!(r.sel, Some(Sel::Piece(_))))) => BUTTON_HOVER,
                _ => Color::NONE,
            },
            Hit::Pivot | Hit::Space | Hit::Play | Hit::PlayHere | Hit::PointPlay | Hit::Step | Hit::Close | Hit::Reset | Hit::Floor | Hit::Copy | Hit::Delete => pressed(false),
            Hit::ClipCopy | Hit::ClipCut | Hit::ClipPaste | Hit::PrefabSave | Hit::WorldExport => pressed(false),
            Hit::EvShape | Hit::EvOnce | Hit::ActKind(_) | Hit::ActDel(_) | Hit::ActAdd | Hit::TestKind(_) | Hit::TestOp(_) | Hit::TestDel(_) | Hit::TestAdd | Hit::CreateEventWhen | Hit::CreatePoint | Hit::CreateWorld | Hit::WorldGround | Hit::WorldSky | Hit::WorldStart => pressed(false),
            Hit::PathLook | Hit::PathLoop | Hit::PathAdd | Hit::PathDel | Hit::Walks | Hit::Emerge | Hit::OwnWays | Hit::WorldMusic | Hit::WorldLight | Hit::WorldHaze | Hit::WorldScript | Hit::SolidSeen => pressed(false),
            Hit::DoorBy | Hit::DoorPrompt | Hit::ChestBack | Hit::ChestOn | Hit::ChestGives | Hit::BreakOnce | Hit::HillShape | Hit::WaterKind | Hit::WaterBack | Hit::WaterLook | Hit::WaterFlow | Hit::CutBack | Hit::CamAlign | Hit::CamView | Hit::BossFight | Hit::BossNear | Hit::BossBack | Hit::BossKit | Hit::ChestShot | Hit::ChestShot2 | Hit::BreakAfter | Hit::BreakElement => pressed(false),
            Hit::SolidShape | Hit::CutObjects | Hit::CutBoxes | Hit::PaintLook | Hit::PaintEdge | Hit::ModelSolid | Hit::KitSnap | Hit::Favourite => pressed(false),
            // Greyed out with nothing to undo or redo.
            Hit::Undo | Hit::Redo => {
                let (undo, redo) = ed.can_undo();
                if (*h == Hit::Undo && !undo) || (*h == Hit::Redo && !redo) { DISABLED } else { pressed(false) }
            }
            Hit::Star(_) => continue,
            Hit::Proj(_) => continue,
            Hit::WorldName | Hit::WorldSun | Hit::EvTarget | Hit::TestA(_) | Hit::TestB(_) | Hit::ActA(_) | Hit::ActB(_) | Hit::Rename | Hit::PathWidth | Hit::CamFov | Hit::PointSound | Hit::LookSettings | Hit::Copies | Hit::DoorWorld | Hit::DoorWhere | Hit::ChestA | Hit::ChestB | Hit::TalkWho | Hit::NodeLine(_) | Hit::StepLine(_) | Hit::Anim(_) => {
                let field = match *h {
                    Hit::Anim(b) => EvField::Anim(b),
                    Hit::TalkWho => EvField::TalkWho,
                    Hit::NodeLine(k) => EvField::Node(k),
                    Hit::StepLine(k) => EvField::Step(k),
                    Hit::WorldName => EvField::WorldName,
                    Hit::WorldSun => EvField::WorldSun,
                    Hit::Rename => EvField::Name,
                    Hit::PathWidth => EvField::PathWidth,
                    Hit::CamFov => EvField::CamFov,
                    Hit::PointSound => EvField::PointSound,
                    Hit::LookSettings => EvField::LookSettings,
                    Hit::Copies => EvField::Copies,
                    Hit::DoorWorld => EvField::DoorWorld,
                    Hit::DoorWhere => EvField::DoorWhere,
                    Hit::ChestA => EvField::ChestA,
                    Hit::ChestB => EvField::ChestB,
                    Hit::TestA(k) => EvField::TestA(k),
                    Hit::TestB(k) => EvField::TestB(k),
                    Hit::ActA(k) => EvField::A(k),
                    Hit::ActB(k) => EvField::B(k),
                    _ => EvField::Target,
                };
                if ed.ev_typing.as_ref().is_some_and(|(f, _)| *f == field) {
                    TYPING
                } else if hover {
                    Color::srgb(0.2, 0.2, 0.2)
                } else {
                    FIELD
                }
            }
            // A panel's border: a line while the mouse is on it or drags it (report 379).
            Hit::Border(k) => {
                if hover || ui.border == Some(k) {
                    SELECTED
                } else {
                    Color::NONE
                }
            }
            // The whole text picked shows as a selection (report 380).
            Hit::HierSearch | Hit::ProjSearch => {
                let s = if matches!(*h, Hit::HierSearch) { Search::Hierarchy } else { Search::Project };
                match (ed.search == Some(s), ed.search_all) {
                    (true, true) => SELECTED,
                    (true, false) => TYPING,
                    _ => FIELD,
                }
            }
            Hit::Row(k) => match ui.rows.get(ui.top + k) {
                // Part 43: the row a drag would let go on, the row typed in, a group picked.
                Some(_) if ui.row_drag.as_ref().is_some_and(|d| d.moving) && on_row(k) => BUTTON_ON,
                Some(r) if typed_row(r).is_some() => TYPING,
                Some(r) if r.sel.is_some_and(|s| ed.is_picked(s)) || (r.group.is_some() && r.group == ed.group) => SELECTED,
                Some(_) if hover => ROW_HOVER,
                _ => Color::NONE,
            },
            Hit::Active => FIELD,
            Hit::Label(_) => {
                if hover || ui.scrub.as_ref().is_some_and(|s| matches!(*h, Hit::Label(i) if field_of(i) == s.field)) {
                    ROW_HOVER
                } else {
                    Color::NONE
                }
            }
            Hit::Value(i) => {
                if matches!(&ed.typing, Some((f, _)) if *f == field_of(i)) {
                    TYPING
                } else if hover {
                    Color::srgb(0.2, 0.2, 0.2)
                } else {
                    FIELD
                }
            }
            // The + menu's entries (`CREATE_MENU`; the ones that are also buttons elsewhere are above).
            _ => {
                if hover {
                    SELECTED
                } else {
                    Color::NONE
                }
            }
        };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    let corner = gizmo_corner(ui.size);
    // From the camera as it is this frame (report 384; `level_editor::editor_draw`).
    let gizmo = cameras.iter().next().and_then(|(c, t)| scene_gizmo(c, &GlobalTransform::from(*t), corner));
    let place_at = |node: &mut Node, at: Vec2| {
        if node.left != px(at.x) {
            node.left = px(at.x);
        }
        if node.top != px(at.y) {
            node.top = px(at.y);
        }
    };
    for (b, mut node, mut vis) in &mut bits {
        let shown = match *b {
            Bit::Row(k) => k < ui.fit && ui.top + k < ui.rows.len(),
            Bit::Menu => ui.menu,
            Bit::FileMenu => ui.file_menu,
            Bit::LayerMenu => ui.layers_menu,
            Bit::LayerRow(k) => k < layers.len(),
            Bit::Help => ed.help,
            Bit::Picked => ed.selected.is_some(),
            Bit::Check => on == Some(true),
            Bit::Event => event.is_some(),
            Bit::World => ed.selected.is_none() && crate::play::quests::is_user_world(ed.pack),
            Bit::Terrain => ed.selected.is_none() && ed.can_sculpt(),
            Bit::Plants => ed.selected.is_none() || matches!(picked_piece(ed), Some(Piece::Plants(_))),
            Bit::Textures => ed.selected.is_none() && ed.can_sculpt(),
            Bit::TargetRow => event.is_some_and(|e| matches!(e.trigger, Trigger::Talk(_) | Trigger::Pickup(_) | Trigger::Defeat(_) | Trigger::Broken(_) | Trigger::Cleared { .. } | Trigger::Bought(_) | Trigger::Enters(_) | Trigger::Used { .. } | Trigger::Switched { .. } | Trigger::Dug(_) | Trigger::Petpet(_) | Trigger::Button { .. } | Trigger::Out(_) | Trigger::Gone(_) | Trigger::Touch { .. } | Trigger::HitPiece { .. })),
            Bit::TestRow(k) => event.is_some_and(|e| k < e.tests.len()),
            Bit::TestEmpty => event.is_some_and(|e| e.tests.is_empty()),
            Bit::ActRow(k) => event.is_some_and(|e| k < e.actions.len()),
            Bit::ActB(k) => event.and_then(|e| e.actions.get(k)).is_some_and(action_two),
            Bit::ActEmpty => event.is_some_and(|e| e.actions.is_empty()),
            Bit::Path => picked_path(ed).is_some(),
            Bit::TurnSize => !matches!(ed.selected, Some(Sel::PathPoint(..))),
            Bit::Solid => ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.edits.pieces.get(&id) } else { None }).is_some_and(|p| matches!(p, Piece::Solid(_))),
            Bit::Door => picked_door(ed).is_some(),
            Bit::Chest => picked_chest(ed).is_some() || picked_breakable(ed).is_some() || picked_dig(ed).is_some(),
            Bit::ChestA => picked_reward(ed).is_some_and(|r| r != neopets_sim::level_edit::Reward::Nothing),
            Bit::ChestB => matches!(picked_reward(ed), Some(neopets_sim::level_edit::Reward::Item { .. })),
            Bit::BreakOnce => picked_breakable(ed).is_some(),
            Bit::BreakAfter => picked_breakable(ed).is_some(),
            Bit::BreakElement => picked_breakable(ed).is_some(),
            Bit::ChestShot => picked_chest(ed).is_some(),
            Bit::ChestShot2 => matches!(picked_chest(ed), Some((_, c)) if matches!(c.shot, neopets_sim::level_edit::ChestShot::Cameras(..))),
            Bit::Hill => matches!(picked_piece(ed), Some(Piece::Hill(_))),
            Bit::Water => matches!(picked_piece(ed), Some(Piece::Water(_))),
            Bit::Cut => matches!(picked_piece(ed), Some(Piece::Cut(_))),
            Bit::Boss => matches!(picked_piece(ed), Some(Piece::Boss(_))),
            Bit::WaterBack => matches!(picked_piece(ed), Some(Piece::Water(w)) if w.deep),
            Bit::Camera => matches!(picked_piece(ed), Some(Piece::Camera(_))),
            Bit::Point => matches!(picked_piece(ed), Some(Piece::Point(_))),
            Bit::Looks => {
                matches!(picked_piece(ed), Some(Piece::Lamp(_) | Piece::HazeZone(_) | Piece::LightZone(_) | Piece::Fall(_) | Piece::Spawner(_) | Piece::Shop(_) | Piece::Hazard(_) | Piece::Plants(_) | Piece::Effect(_) | Piece::Paint(_) | Piece::MusicZone(_) | Piece::Game(_) | Piece::Climb(_) | Piece::Mover(_) | Piece::Puzzle(_) | Piece::Dig(_) | Piece::Quest(_) | Piece::Book(_) | Piece::Sign(_) | Piece::MapIcon(_) | Piece::Mode(_) | Piece::List(_)))
                    || matches!(picked_piece(ed), Some(Piece::Added(a)) if matches!(a.thing, Thing::Character { .. } | Thing::Item { .. }))
            }
            Bit::FallLook => matches!(picked_piece(ed), Some(Piece::Fall(_))),
            Bit::Many => !ed.also.is_empty(),
            Bit::Copies => ed.also.is_empty() && matches!(ed.selected, Some(Sel::Piece(_))),
            Bit::Arrange => !ed.also.is_empty() || matches!(ed.selected, Some(Sel::Piece(_))),
            Bit::Paint => matches!(picked_piece(ed), Some(Piece::Paint(_))),
            Bit::Model => ed.selected.and_then(|s| ed.thing_of(play, s)).is_some(),
            Bit::ModelOwn => picked_model(ed).is_some(),
            Bit::ModelKit => matches!(ed.selected.and_then(|s| ed.thing_of(play, s)), Some(Thing::Model { .. } | Thing::Scenery { .. } | Thing::SceneryNear { .. })),
            Bit::Talk => picked_talk(ed).is_some(),
            Bit::NodeRow(k) => picked_talk(ed).is_some_and(|(_, t)| k < t.nodes.len()),
            Bit::NodeEmpty => picked_talk(ed).is_some_and(|(_, t)| t.nodes.is_empty()),
            Bit::Quest => picked_quest(ed).is_some(),
            Bit::StepRow(k) => picked_quest(ed).is_some_and(|(_, q)| k < q.steps.len()),
            Bit::StepEmpty => picked_quest(ed).is_some_and(|(_, q)| q.steps.is_empty()),
            Bit::Walks => ed.selected.and_then(|s| if let Sel::Piece(id) = s { ed.added(id) } else { None }).is_some_and(|a| matches!(a.thing, Thing::Character { .. })),
            Bit::Marquee => match ed.marquee {
                Some((a, b)) => {
                    place_at(&mut *node, a.min(b));
                    let size = (a - b).abs();
                    if node.width != px(size.x) || node.height != px(size.y) {
                        node.width = px(size.x);
                        node.height = px(size.y);
                    }
                    true
                }
                None => false,
            },
            Bit::Axis(k) => match gizmo {
                Some((_, _, tips)) => {
                    let out = (tips[k] - corner).normalize_or_zero();
                    place_at(&mut *node, tips[k] + out * 9.0 - Vec2::new(4.0, 8.0));
                    true
                }
                None => false,
            },
            Bit::Persp => {
                place_at(&mut *node, corner + Vec2::new(-16.0, 42.0));
                gizmo.is_some()
            }
        };
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let v = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
    for (icon, mut bg) in &mut icons {
        if let Some(r) = ui.rows.get(ui.top + icon.0) {
            let c = r.kind.color();
            if bg.0 != c {
                bg.0 = c;
            }
        }
    }
    // Each row set in by how deep in the groups it is (part 43).
    for (indent, mut node) in &mut indents {
        if let Some(r) = ui.rows.get(ui.top + indent.0) {
            let left = px(2.0 + 12.0 * r.depth as f32);
            if node.margin.left != left {
                node.margin.left = left;
            }
        }
    }
}

/// A search box's keys (report 380): letters, digits and spaces typed; Backspace deletes the last (held, it goes on
/// deleting), Ctrl+Backspace the last word; Ctrl+A (or a double click on the box) picks the whole text, which Backspace
/// or Delete then clears and a letter replaces. True when the text changed.
pub(crate) fn search_keys(keys: &ButtonInput<KeyCode>, now: f32, text: &mut String, all: &mut bool, back: &mut Option<f32>) -> bool {
    if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        if keys.just_pressed(KeyCode::KeyA) {
            *all = !text.is_empty();
        }
        if keys.just_pressed(KeyCode::Backspace) && !text.is_empty() {
            let keep = if std::mem::take(all) { 0 } else { text.trim_end().rfind(' ').map_or(0, |i| i + 1) };
            text.truncate(keep);
            return true;
        }
        return false;
    }
    let mut changed = false;
    for key in keys.get_just_pressed() {
        if let Some(c) = crate::dev_spawn::typed(*key) {
            if std::mem::take(all) {
                text.clear();
            }
            text.push(c);
            changed = true;
        }
    }
    if keys.any_just_pressed([KeyCode::Backspace, KeyCode::Delete]) && std::mem::take(all) {
        text.clear();
        *back = None;
        return true;
    }
    if keys.just_pressed(KeyCode::Backspace) {
        changed |= text.pop().is_some();
        *back = Some(now + 0.45);
    } else if keys.pressed(KeyCode::Backspace) {
        if back.is_some_and(|t| now >= t) {
            changed |= text.pop().is_some();
            *back = Some(now + 0.035);
        }
    } else {
        *back = None;
    }
    if keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::ArrowUp, KeyCode::ArrowDown]) {
        *all = false;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_border_follows_the_mouse_and_keeps_the_scene_some_room() {
        let size = Vec2::new(1600.0, 900.0);
        let sizes = PANELS;
        // The Hierarchy's right border, the Inspector's left one and the Project's top one, where the mouse is.
        assert_eq!(border_to(0, Vec2::new(400.0, 300.0), size, sizes), 400.0);
        assert_eq!(border_to(1, Vec2::new(1200.0, 300.0), size, sizes), 400.0);
        assert_eq!(border_to(2, Vec2::new(500.0, 500.0), size, sizes), 900.0 - STATUS_H - 500.0);
        // Never smaller than the panel's smallest, nor so big the scene goes.
        assert_eq!(border_to(0, Vec2::new(10.0, 300.0), size, sizes), PANELS_MIN[0]);
        assert_eq!(border_to(0, Vec2::new(1590.0, 300.0), size, sizes), 1600.0 - sizes[1] - SCENE_MIN);
        assert_eq!(border_to(1, Vec2::new(10.0, 300.0), size, sizes), 1600.0 - sizes[0] - SCENE_MIN);
        assert_eq!(border_to(2, Vec2::new(500.0, 0.0), size, sizes), 900.0 - STATUS_H - TOOLBAR_H - TAB_H - SCENE_MIN / 2.0);
        assert_eq!(border_to(2, Vec2::new(500.0, 899.0), size, sizes), PANELS_MIN[2]);
    }

    #[test]
    fn a_search_box_picks_its_whole_text_and_a_held_backspace_goes_on() {
        let mut keys = ButtonInput::<KeyCode>::default();
        let (mut text, mut all, mut back) = ("trees".to_string(), true, None);
        // The whole text picked: Backspace takes it all.
        keys.press(KeyCode::Backspace);
        assert!(search_keys(&keys, 0.0, &mut text, &mut all, &mut back));
        assert_eq!((text.as_str(), all), ("", false));
        // A letter typed over the whole text picked replaces it.
        keys.release_all();
        keys.clear();
        (text, all) = ("trees".to_string(), true);
        keys.press(KeyCode::KeyR);
        assert!(search_keys(&keys, 0.0, &mut text, &mut all, &mut back));
        assert_eq!(text, "r");
        // Ctrl+A picks it; Ctrl+Backspace takes the last word.
        keys.release_all();
        keys.clear();
        keys.press(KeyCode::ControlLeft);
        keys.press(KeyCode::KeyA);
        text = "big oak tree".to_string();
        assert!(!search_keys(&keys, 0.0, &mut text, &mut all, &mut back));
        assert!(all);
        all = false;
        keys.clear();
        keys.press(KeyCode::Backspace);
        assert!(search_keys(&keys, 0.0, &mut text, &mut all, &mut back));
        assert_eq!(text, "big oak ");
        // Backspace held: one at once, then again after a moment, and on.
        keys.release_all();
        keys.clear();
        text = "abcd".to_string();
        keys.press(KeyCode::Backspace);
        assert!(search_keys(&keys, 1.0, &mut text, &mut all, &mut back));
        assert_eq!(text, "abc");
        keys.clear();
        assert!(!search_keys(&keys, 1.2, &mut text, &mut all, &mut back));
        assert!(search_keys(&keys, 1.5, &mut text, &mut all, &mut back));
        assert!(search_keys(&keys, 1.54, &mut text, &mut all, &mut back));
        assert_eq!(text, "a");
        keys.release_all();
        assert!(!search_keys(&keys, 2.0, &mut text, &mut all, &mut back));
        assert_eq!(back, None);
    }

    #[test]
    fn the_inspector_numbers_follow_unity() {
        // Position X, Y, Z; Rotation X is the pitch, Y the heading; Scale.
        assert_eq!(field_of(0), Field::At(0));
        assert_eq!(field_of(3), Field::Turn(1));
        assert_eq!(field_of(4), Field::Turn(0));
        assert_eq!(field_of(5), Field::Turn(2));
        assert_eq!(field_of(8), Field::Size(2));
        assert_eq!(number(1.5), "1.5");
        assert_eq!(number(-0.0001), "0");
        assert_eq!(number(12.0), "12");
    }
}
