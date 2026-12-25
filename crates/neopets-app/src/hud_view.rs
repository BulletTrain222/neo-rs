//! The in-play HUD drawn from the front-end database (SPEC-0023 HUD screen and art; SPEC-0035
//! Section J node transform, Sprite drawing, Predicate table): the bars group 0x31 of the HUD
//! page, laid out on the 512 x 448 canvas scaled to the window, with the bar widths, the right
//! caps, the fade alpha and the health frame's tint from `neopets_sim::hud`.
//! Drawn: the bars group (predicate slots 42 to 48), the monster bar, the button prompts, the
//! quick-item panels and the petpet panel (slot 38 and the meter fill; SPEC-0023 section 7).

use crate::PlayState;
use bevy::prelude::*;
use neopets_data::frontend::Frontend;
use neopets_data::gsmem::GsMemory;
use std::collections::HashMap;

/// Section C keys of the HUD (SPEC-0023 HUD elements).
const BARS: u32 = 0x31;
const TINT: u32 = 0x3B;
const HEALTH_FILL: u32 = 0x01;
const POOL_FILL: u32 = 0x02;
const HEALTH_MIDDLE: u32 = 0x07;
const POOL_MIDDLE: u32 = 0x09;
const HEALTH_CAP: u32 = 0x06;
const POOL_CAP: u32 = 0x08;
/// The monster bar group and its pieces (SPEC-0023 section 10.5).
const MONSTER: u32 = 0x24;
const MONSTER_MIDDLE: u32 = 0x1F;
const MONSTER_CAP: u32 = 0x20;
const PLATE_CENTRE: u32 = 0x21;
const PLATE_RIGHT: u32 = 0x22;
const MONSTER_FILL: u32 = 0x23;
const MONSTER_NAME: u32 = 0x32;
/// SPEC-0023 section 11: the selected quick item panel, the equipment panels (weapon slot 2,
/// armour slot 0, shield slot 1), the right quick-item cross icon (its group is the cross), and
/// the item-icon elements, whose art is the child of the item-icon node (key 0x9F) at the item's
/// id (R-0020): the four cross icons show the quick-item list's entries 0 to 3 (right, up, left,
/// down) and 0xA0 and 0xA1 the selected item (the marker), each while its count is above 0.
const ITEM_PANEL: u32 = 0x30;
const EQUIP: [u32; 3] = [0x1C, 0x1D, 0x1E];
const CROSS_RIGHT: u32 = 0x9C;
const ITEM_ICONS: [u32; 6] = [0x9C, 0x9B, 0x9E, 0x9D, 0xA0, 0xA1];
/// SPEC-0023 sections 2 and 7: the petpet panel (the predicate-38 group above the portrait
/// 0x3C's group) and its meter fill 0x12.
const PET_PORTRAIT: u32 = 0x3C;
const JOURNAL_ICON: u32 = 0xDF;
const PIVOT: u32 = 0x29;
const PORTRAITS: [u32; 2] = [0x2A, 0x2B];
const DPAD_HINT: u32 = 0xBB;
const PET_FILL: u32 = 0x12;

#[derive(Resource)]
pub struct HudArt {
    pub f: Frontend,
    mem: GsMemory,
    images: HashMap<(usize, u32, u32), Handle<Image>>,
    /// The button pictures of the players on controllers (players 2 to 4 in local co-op, who
    /// always hold one): with Auto or Keys chosen, the Xbox-style icons, whatever player 1 used
    /// last (user report 345: player 2's HUD showed the keys while player 1 played on the
    /// keyboard). Their HUDs and their item screens draw with these, cached apart.
    pub pad_overrides: HashMap<u32, neopets_data::texture::Image>,
    pad_images: HashMap<(usize, u32, u32), Handle<Image>>,
    /// The monster name's text image (name, image, baseline).
    name: Option<(String, Handle<Image>, u32, u32, i32)>,
    /// The stacked monster bars' name images, by name (user report 399).
    stack_names: HashMap<String, (Handle<Image>, u32, u32, i32)>,
    /// Counts the button-picture changes, so the dialogue box and the menus rebuild their icons.
    pub style: u32,
    /// SPEC-0035 sections M and N: each running animation slot's start clock and remaining
    /// repeats, by node; whether play's screen record has been entered (its bit-0 slots
    /// started); and the clock's zero.
    anim: HashMap<usize, (f64, i32)>,
    anim_entered: bool,
    epoch: std::time::Instant,
}

/// Shared read access to the front-end database and its texture memory.
pub struct HudArtParts<'a> {
    pub f: &'a Frontend,
    pub mem: &'a GsMemory,
}

impl HudArt {
    pub fn parts(&self) -> HudArtParts<'_> {
        HudArtParts { f: &self.f, mem: &self.mem }
    }

    pub fn new(f: Frontend) -> Option<Self> {
        let mem = f.memory()?;
        Some(Self { f, mem, images: HashMap::new(), pad_overrides: HashMap::new(), pad_images: HashMap::new(), name: None, stack_names: HashMap::new(), style: 0, anim: HashMap::new(), anim_entered: false, epoch: std::time::Instant::now() })
    }

    /// Put art in place of sheet assets (the button pictures; `pad` those of the players on
    /// controllers) and drop the cached sprites.
    pub fn set_overrides(&mut self, overrides: HashMap<u32, neopets_data::texture::Image>, pad: HashMap<u32, neopets_data::texture::Image>) {
        self.f.sprite_overrides = overrides;
        self.pad_overrides = pad;
        self.images.clear();
        self.pad_images.clear();
        self.style += 1;
    }
}

#[derive(Component)]
pub struct HudText;

#[derive(Component)]
pub struct HudCaption;

/// A line of the price caption (SPEC-0035 section 15.2): 0 the price or coin gain, 1 the
/// balance.
#[derive(Component)]
pub struct HudPrice(usize);

#[derive(Component)]
pub struct HudCanvas;

#[derive(Component)]
pub struct HudSprite(usize);

/// A stacked monster bar's piece (user report 399): its place above the current bar, 1 or 2.
#[derive(Component)]
pub struct HudStack(u8);

/// A value-text node (kind 6) of the panels, its number drawn in its record's font, or a label
/// node (kind 2), its binding's text.
#[derive(Component)]
pub struct HudValue(usize);

fn subtree(f: &Frontend, n: usize, out: &mut Vec<usize>) {
    out.push(n);
    for c in f.children(n) {
        subtree(f, c, out);
    }
}

/// Whether node `n` is node `root` or lies under it.
fn under_node(f: &Frontend, n: usize, root: usize) -> bool {
    let mut at = Some(n);
    while let Some(i) = at {
        if i == root {
            return true;
        }
        at = f.nodes[i].parent;
    }
    false
}

/// The panel root a node belongs to, if any.
fn panel_root(f: &Frontend, n: usize, roots: &[usize]) -> Option<usize> {
    let mut at = Some(n);
    while let Some(i) = at {
        if roots.contains(&i) {
            return Some(i);
        }
        at = f.nodes[i].parent;
    }
    None
}

/// The alpha last pushed to the fade group a node is under (0x30, 0x1C, 0x1D, 0x1E); the
/// cross has no fade group and stays at 128.
fn group_alpha(f: &Frontend, n: usize, pushed: &[u8; 4]) -> u8 {
    let groups = [ITEM_PANEL, EQUIP[0], EQUIP[1], EQUIP[2]].map(|k| f.key(k));
    let mut at = Some(n);
    while let Some(i) = at {
        if let Some(k) = groups.iter().position(|&g| g == Some(i)) {
            return pushed[k];
        }
        at = f.nodes[i].parent;
    }
    128
}

/// The node's condition (mode 0 draws; 2 while the predicate is nonzero; 3 while it is zero).
/// SPEC-0035 9c predicate 15: the Mote selection equals the argument (255 none); an argument of
/// 100 or more compares modulo 100 and passes only while the selected Mote's owned count is above
/// 0 (the cells' count texts, arguments 100 to 113).
fn mote_selected(arg: u8, selection: u8, counts: &[i32]) -> bool {
    match arg {
        255 => selection == 255,
        100..=254 => selection == arg % 100 && counts.get(selection as usize).is_some_and(|&c| c > 0),
        a => selection == a,
    }
}

fn condition(f: &Frontend, n: usize, p: &Inputs) -> bool {
    let node = f.nodes[n];
    let value = match node.handler {
        44 => p.c != 0,
        47 => p.c != 0 && p.mp_max > 0,
        48 => p.g0 != 0,
        42 => (node.arg as i32) < p.health_dividers,
        45 => (node.arg as i32) < p.pool_dividers,
        41 => p.monster,
        // Slot 38 with the petpet panel's arguments 255, 6, 3, 1, 0 and 7: SPEC-0023 section 7
        // shows the group whose argument is the active petpet's kind (255 any kind); SPEC-0035
        // names the slot's value a music index instead (R-0094).
        38 => p.pet.is_some_and(|k| node.arg == 255 || node.arg == k),
        25 => p.square,
        // SPEC-0035 9c: 21 to 24 are prompt slots 1 to 4, shown while their text is set and no quick panel is open; on
        // the disc their icons (the prompt group's nodes 324 to 327, NEOPETS_TRACE_HUD_HANDLERS) are L1 and R1 on the
        // top row (295, 380) and L2 and R2 on the bottom row (295, 400), in that order; 26 the Cross slot (SPEC-0023
        // section 33: its count word is the journal's and the map's Cross hint flag). The game never sets them in
        // play; a user's level's `prompt` does (part 50).
        21..=24 => p.prompts[(node.handler - 21) as usize],
        26 => p.prompts[4],
        // SPEC-0035 9c and SPEC-0023 section 4: the quick-item cross and the panels.
        32 => p.quick_open,
        11 => p.counts.get(p.selection).is_some_and(|&c| c > 0),
        28 => p.selection == node.arg as usize,
        29 => p.counts[match node.arg {
            0 => 1,
            1 => 0,
            2 => 3,
            _ => 2,
        }] > 0,
        30 => p.counts[0] > 0,
        33 => p.counts[1] > 0,
        34 => p.counts[2] > 0,
        36 => p.counts[3] > 0,
        49 => p.marker >= 0,
        51 => p.g1 != 0,
        53 => p.g[0] != 0 && p.weapon,
        54 => p.g[1] != 0,
        55 => p.g[2] != 0 && p.shield,
        56 => true,
        // SPEC-0035 9c: the active hero is Tor (14) or Roberta (52); the count of the item in
        // equipment word 2 (17), word 0 (19) or word 1 (20) is above 0.
        14 => p.hero == 0,
        52 => p.hero == 1,
        // 60: the swing's HUD word is set and game-state word +0x08 (the swap mode) is 2.
        60 => p.swing,
        // SPEC-0035 9c: 37 the Mote panel is open (the camera word is not modelled); 15 the
        // selection equals the argument (255 none); 16 the owned count of Mote 160 + argument.
        37 => p.mote_open,
        // An argument of 100 or more (not 255) compares modulo 100 and passes only while the
        // selected Mote's owned count is above 0 (the cells' count texts, arguments 100 to 113).
        15 => mote_selected(node.arg, p.mote_selection, &p.mote_counts),
        16 => p.mote_counts.get(node.arg as usize).is_some_and(|&c| c > 0),
        // SPEC-0035 9c slot 18 (R3): a live tween belongs to the spare third node of the slot of
        // the argument (0 the weapon slot, word 2; 1 armour, word 0; 2 shield, word 1).
        18 => p.spare_live.get(node.arg as usize).copied().unwrap_or(false),
        62 => p.hint,
        65 => p.journal,
        57 => p.available[0],
        59 => p.available[1],
        58 => p.dead.get(node.arg as usize).copied().unwrap_or(false),
        17 => p.words[2] > 0,
        19 => p.words[0] > 0,
        20 => p.words[1] > 0,
        _ => false,
    };
    match node.mode {
        0 => true,
        2 => value,
        3 => !value,
        _ => false,
    }
}

/// Canvas position and scale of a node (SPEC-0035 Node transform; row spacing over all
/// siblings, alignment by the node's width), with x and width overrides.
/// The window-edge shift for a HUD piece at canvas coordinate `c` along an axis of canvas
/// length `len`: the first third keeps its distance from the window's near edge, the last third
/// from the far edge, and the middle stays centred (`margin` is the canvas's margin in the
/// window on that axis).
fn edge_shift(c: f32, len: f32, margin: f32) -> f32 {
    if c < len / 3.0 {
        -margin
    } else if c > 2.0 * len / 3.0 {
        margin
    } else {
        0.0
    }
}

/// `anim` holds the track value of each node whose animation slot is running.
fn place(f: &Frontend, n: usize, xs: &HashMap<usize, i32>, ws: &HashMap<usize, i32>, ov: &HashMap<usize, (i32, i32, f32)>, anim: &HashMap<usize, f32>) -> (f32, f32, f32, f32) {
    let node = f.nodes[n];
    let (px, py, psx, psy) = match node.parent {
        Some(p) if !node.absolute => place(f, p, xs, ws, ov, anim),
        _ => (0.0, 0.0, 1.0, 1.0),
    };
    let x = *xs.get(&n).unwrap_or(&(node.x as i32)) as f32;
    let mut y = node.y as f32;
    if let Some(p) = node.parent {
        let sib = f.children(p);
        let i = sib.iter().position(|&s| s == n).unwrap_or(0);
        y += f.nodes[p].spacing as f32 * i as f32;
    }
    let (mut sx, mut sy) = (psx * node.scale_x as f32 / 4096.0, psy * node.scale_y as f32 / 4096.0);
    // A position and scale written at run time (the portrait swing; SPEC-0023 section 12).
    let (x, y) = match ov.get(&n) {
        Some(&(ox, oy, k)) => {
            (sx, sy) = (psx * k, psy * k);
            (ox as f32, oy as f32)
        }
        None => (x, y),
    };
    let w = *ws.get(&n).unwrap_or(&(node.width as i32)) as f32;
    let shift = match node.align {
        1 => w * sx / 2.0,
        2 => w * sx,
        _ => 0.0,
    };
    // SPEC-0035 Node transform (refined 2026-11-11, High): while one of the node's animation
    // slots runs, its track value multiplies the scale, and the node also translates by minus
    // half of its width (and height) times (s - 1), s the accumulated x scale, so it scales
    // about its centre.
    let (mut ax, mut ay) = (0.0, 0.0);
    if let Some(&k) = anim.get(&n) {
        (sx, sy) = (sx * k, sy * k);
        ax = -0.5 * w * (sx - 1.0);
        ay = -0.5 * node.height as f32 * (sx - 1.0);
    }
    (px + x * psx - shift + ax, py + y * psy + ay, sx, sy)
}

/// The values the HUD's predicates read this frame.
struct Inputs {
    /// Predicate slot 62 (SPEC-0035 9c): no quick panel open, slot 41 false and the busy test
    /// false (the D-pad hint); slot 65: slot 62 and the journal-notification word.
    hint: bool,
    journal: bool,
    c: i32,
    g0: i32,
    mp_max: i32,
    health_dividers: i32,
    pool_dividers: i32,
    /// The monster bar's draw rule (T not 0 and the quick panel closed; SPEC-0023 10.2).
    monster: bool,
    /// The Square prompt slot is shown this pass (predicate slot 25).
    square: bool,
    /// The other prompt slots a user's level gives words (part 50), by their icons: L1, R1, L2, R2 and Cross (predicate
    /// slots 21 to 24 and 26).
    prompts: [bool; 5],
    /// The quick panel: open, its selection, its four entries' owned counts, the effective
    /// marker and its count; G1 and G2 to G4; whether Tor's weapon (category 1) and shield
    /// (category 2) entries are filled.
    quick_open: bool,
    selection: usize,
    counts: [i32; 4],
    marker: i32,
    marker_count: i32,
    g1: i32,
    g: [i32; 3],
    weapon: bool,
    shield: bool,
    /// The live petpet's kind while present (T at least 1).
    pet: Option<u8>,
    /// The active hero index (predicate slots 14 and 52).
    hero: usize,
    /// The owned counts of the Motes in the active hero's equipment words 0, 1 and 2
    /// (predicate slots 19, 20 and 17; SPEC-0023 section 5).
    words: [i32; 3],
    /// The portrait swing is active and the swap mode is 2 (predicate slot 60), each hero's
    /// available word (57 Tor, 59 Roberta: 0 draws the dimmed overlay) and dead test (58 with
    /// the hero as argument: the dead icon).
    swing: bool,
    available: [bool; 2],
    dead: [bool; 2],
    /// The Mote panel: open (slot 37), its selection (slot 15) and the owned counts of Motes 160
    /// to 173 (slot 16).
    mote_open: bool,
    mote_selection: u8,
    mote_counts: [i32; 14],
    /// Predicate slot 18 by argument: a fly-out tween is live on the spare node of the weapon,
    /// armour or shield slot (keys 183, 184 and 185).
    spare_live: [bool; 3],
}

/// Which player a HUD piece belongs to (0: player 1's HUD; 1: player 2's, local co-op).
#[derive(Component)]
pub struct HudOf<const V: u8>;

type HudQ<'w, 's, D, F, const V: u8> = Query<'w, 's, D, (F, With<HudOf<V>>)>;

/// The in-play HUD of one player (VIEW 0: player 1, the whole HUD; VIEW 1: player 2 in local
/// co-op, its bars group only: the portrait and the health and magic bars from its own `Hud`
/// record, at the top left of the bottom half). For VIEW 1, player 2's hero, `Hud` and hero
/// index are swapped in for the pass and back after it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_hud<const VIEW: u8>(
    mut commands: Commands,
    mut state: Option<ResMut<PlayState>>,
    art: Option<ResMut<HudArt>>,
    images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
    mut canvas: HudQ<(Entity, &mut Node, &mut GlobalZIndex), With<HudCanvas>, VIEW>,
    menu: Option<Res<crate::menu_view::Menu>>,
    sprites: HudQ<(&HudSprite, Option<&HudStack>, &mut Node, &mut ImageNode, &mut Visibility), (Without<HudCanvas>, Without<HudText>), VIEW>,
    texts: HudQ<(&mut Node, &mut ImageNode, &mut Visibility), (With<HudText>, Without<HudCanvas>, Without<HudSprite>, Without<HudCaption>), VIEW>,
    captions: HudQ<(&mut Node, &mut ImageNode, &mut Visibility), (With<HudCaption>, Without<HudCanvas>, Without<HudSprite>, Without<HudText>), VIEW>,
    values: HudQ<(&HudValue, &mut Node, &mut ImageNode, &mut Visibility), (Without<HudCaption>, Without<HudCanvas>, Without<HudSprite>, Without<HudText>), VIEW>,
    caption_image: Local<Option<(Vec<u8>, Handle<Image>, u32, u32, i32)>>,
    value_images: Local<HashMap<(usize, String), (Handle<Image>, u32, u32, i32)>>,
    settings: Res<crate::display::DisplaySettings>,
    prices: HudQ<(&HudPrice, &mut Node, &mut ImageNode, &mut Visibility), (Without<HudCanvas>, Without<HudSprite>, Without<HudText>, Without<HudCaption>, Without<HudValue>), VIEW>,
) {
    let _span = crate::perf::span("sync_hud");
    // Online (net.rs): one HUD per computer. The joiner's view 0 shows player 2 (its own hero).
    let online = state.as_deref().is_some_and(|s| s.play.net_follow || s.play.coop_remote);
    let swap0 = VIEW == 0 && state.as_deref().is_some_and(|s| s.play.net_follow && !s.play.others.is_empty());
    let seat = (VIEW as usize).wrapping_sub(1);
    if VIEW >= 1 {
        // (None either while a story scene takes the whole screen: Cutscenes on Full screen.)
        let Some(st) = state.as_deref_mut().filter(|s| s.play.others.len() > seat && !online && !s.play.scene_full_screen()) else {
            for (e, ..) in &mut canvas {
                commands.entity(e).despawn();
            }
            return;
        };
        st.play.swap_coop_hud(seat, true);
    }
    if swap0 {
        if let Some(st) = state.as_deref_mut() {
            st.play.swap_coop_hud(0, true);
        }
    }
    hud_pass::<VIEW>(commands, state.as_deref_mut(), art, images, windows, canvas, menu, sprites, texts, captions, values, caption_image, value_images, settings, prices);
    if VIEW >= 1 {
        if let Some(st) = state.as_deref_mut() {
            st.play.swap_coop_hud(seat, false);
        }
    }
    if swap0 {
        if let Some(st) = state.as_deref_mut() {
            st.play.swap_coop_hud(0, false);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn hud_pass<const VIEW: u8>(
    mut commands: Commands,
    state: Option<&mut PlayState>,
    art: Option<ResMut<HudArt>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
    mut canvas: HudQ<(Entity, &mut Node, &mut GlobalZIndex), With<HudCanvas>, VIEW>,
    menu: Option<Res<crate::menu_view::Menu>>,
    mut sprites: HudQ<(&HudSprite, Option<&HudStack>, &mut Node, &mut ImageNode, &mut Visibility), (Without<HudCanvas>, Without<HudText>), VIEW>,
    mut texts: HudQ<(&mut Node, &mut ImageNode, &mut Visibility), (With<HudText>, Without<HudCanvas>, Without<HudSprite>, Without<HudCaption>), VIEW>,
    mut captions: HudQ<(&mut Node, &mut ImageNode, &mut Visibility), (With<HudCaption>, Without<HudCanvas>, Without<HudSprite>, Without<HudText>), VIEW>,
    mut values: HudQ<(&HudValue, &mut Node, &mut ImageNode, &mut Visibility), (Without<HudCaption>, Without<HudCanvas>, Without<HudSprite>, Without<HudText>), VIEW>,
    mut caption_image: Local<Option<(Vec<u8>, Handle<Image>, u32, u32, i32)>>,
    mut value_images: Local<HashMap<(usize, String), (Handle<Image>, u32, u32, i32)>>,
    settings: Res<crate::display::DisplaySettings>,
    mut prices: HudQ<(&HudPrice, &mut Node, &mut ImageNode, &mut Visibility), (Without<HudCanvas>, Without<HudSprite>, Without<HudText>, Without<HudCaption>, Without<HudValue>), VIEW>,
) {
    let (Some(state), Some(mut art)) = (state, art) else { return };
    let HudArt { f, mem, images: main_images, pad_images, pad_overrides, name: name_image, stack_names, anim: anim_start, anim_entered, epoch, .. } = &mut *art;
    let f: &Frontend = f;
    // Another local player's HUD: the controller pictures (user report 345).
    let (cache, overrides) = if VIEW >= 1 { (pad_images, &*pad_overrides) } else { (main_images, &f.sprite_overrides) };
    // NEOPETS_TRACE_HUDNODES=1: once, the equipment Mote icon nodes (keys 164, 166, 162) and the
    // Mote panel cells under node 392 with their subtrees (diagnostic).
    static DUMPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if crate::envs::var_os("NEOPETS_TRACE_HUDNODES").is_some() && !DUMPED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let show = |n: usize| { let d = f.nodes[n]; format!("node {n} key {} kind {} handler {} mode {} arg {} data {} at ({},{}) {}x{} sprite {:?}", d.key, d.kind, d.handler, d.mode, d.arg, d.data, d.x, d.y, d.width, d.height, f.sprite(n).map(|s| (s.asset, s.frames, s.frame, s.columns, s.rows))) };
        // (The UI animation tracks and slots, and every node with a slot, with its ancestors.)
        for (k, t) in f.tracks.iter().enumerate() {
            println!("HUDNODE track {k}: {t:?}");
        }
        for (k, s) in f.slots.iter().enumerate() {
            println!("HUDNODE slot {k}: {s:?} plays {:?}", f.slot_tracks(k));
        }
        for n in (0..f.nodes.len()).filter(|&n| f.nodes[n].slot.is_some()) {
            let chain: Vec<String> = std::iter::successors(f.nodes[n].parent, |&a| f.nodes[a].parent).map(|a| format!("{a}(key {} kind {})", f.nodes[a].key, f.nodes[a].kind)).collect();
            println!("HUDNODE animated {} slot {:?} ancestors {}", show(n), f.nodes[n].slot, chain.join(" < "));
        }
        // (Also the equipment panels 0x1C to 0x1E, the Mote icon list 0xBA, and every node with
        // the words' handlers 17, 19 and 20.)
        for n in (0..f.nodes.len()).filter(|&n| matches!(f.nodes[n].handler, 17 | 19 | 20)) {
            println!("HUDNODE handler {}: {} parent {:?}", f.nodes[n].handler, show(n), f.nodes[n].parent.map(&show));
        }
        // (And the placement fields of the Mote panel's chain to its prompt column.)
        for n in [322usize, 330, 392, 548, 549, 550, 555, 556, 557, 706, 707] {
            if let Some(d) = f.nodes.get(n) {
                println!("HUDNODE place {n}: at ({},{}) scale ({},{}) align {} absolute {} pivot ({},{}) spacing {} {}x{}", d.x, d.y, d.scale_x, d.scale_y, d.align, d.absolute, d.pivot_x, d.pivot_y, f.nodes[d.parent.unwrap_or(n)].spacing, d.width, d.height);
            }
        }
        // (And every face-button picture, assets 30, 32, 33 and 36, with its parent's subtree.)
        for n in (0..f.nodes.len()).filter(|&n| f.sprite(n).is_some_and(|s| matches!(s.asset, 30 | 32 | 33 | 36))) {
            println!("HUDNODE face: {} parent {:?}", show(n), f.nodes[n].parent.map(&show));
            let chain: Vec<String> = std::iter::successors(f.nodes[n].parent, |&a| f.nodes[a].parent).map(|a| format!("{a}(key {} h {} at {},{})", f.nodes[a].key, f.nodes[a].handler, f.nodes[a].x, f.nodes[a].y)).collect();
            println!("HUDNODE face chain {n}: {}", chain.join(" < "));
            if let Some(par) = f.nodes[n].parent {
                for c in f.children(par) { println!("HUDNODE face sibling: {}", show(c)); }
            }
        }
        // (And the button-prompt group: the parent of the HUD page's predicate-25 node.)
        let mut page = Vec::new();
        if let Some(root) = f.screens.get(9).and_then(|s| s.node) {
            subtree(f, root, &mut page);
        }
        if let Some(g) = page.iter().copied().find(|&n| f.nodes[n].handler == 25).and_then(|n| f.nodes[n].parent) {
            let mut sub = Vec::new();
            subtree(f, g, &mut sub);
            for m in sub { println!("HUDNODE prompts: {} label {:?}", show(m), f.label(m).map(|l| String::from_utf8_lossy(&l.text).into_owned())); }
        }
        for k in [164u32, 166, 162, 0x1C, 0x1D, 0x1E, 0xBA] {
            if let Some(n) = f.key(k) {
                let mut sub = Vec::new();
                subtree(f, n, &mut sub);
                for m in sub { println!("HUDNODE key{k}: {}", show(m)); }
                if let Some(p) = f.nodes[n].parent { println!("HUDNODE key{k} parent: {}", show(p)); }
            }
        }
        if f.nodes.len() > 392 {
            let mut sub = Vec::new();
            subtree(f, 392, &mut sub);
            for m in sub { println!("HUDNODE panel: {} value {:?}", show(m), f.values.get(&f.nodes[m].data)); }
        }
    }
    // SPEC-0023 section 11.1: the host's tween requests become tweens between two nodes' canvas
    // points: the quick fly-in moves 0xA1 from cross icon k, fading in; a Mote fly-in moves the
    // word's equipment icon (keys 164, 166 and 162 for words 0, 1 and 2) from the panel cell of
    // the selection (the handler-15 node with that argument under group 392).
    if !state.play.hud.tween_requests.is_empty() {
        let zero: HashMap<usize, i32> = HashMap::new();
        let none: HashMap<usize, (i32, i32, f32)> = HashMap::new();
        let canvas = |n: usize| {
            let (x, y, _, _) = place(f, n, &zero, &zero, &none, &HashMap::new());
            [x, y]
        };
        let requests = std::mem::take(&mut state.play.hud.tween_requests);
        for r in requests {
            let made = match r {
                neopets_sim::hud::TweenRequest::Quick { entry } => {
                    let from = [0x9C, 0x9B, 0x9E, 0x9D].get(entry).and_then(|&k| f.key(k));
                    from.zip(f.key(0xA1)).map(|(a, b)| neopets_sim::hud::Tween::new(b, canvas(a), canvas(b), neopets_sim::hud::FLY_IN, [128, 128, 128, 0], [128; 4]))
                }
                neopets_sim::hud::TweenRequest::Mote { selection, word } => {
                    let mut cells = Vec::new();
                    if f.nodes.len() > 392 {
                        subtree(f, 392, &mut cells);
                    }
                    let cell = cells.into_iter().find(|&n| f.nodes[n].handler == 15 && f.nodes[n].arg == selection);
                    let icon = [164u32, 166, 162].get(word).and_then(|&k| f.key(k));
                    cell.zip(icon).map(|(a, b)| neopets_sim::hud::Tween::new(b, canvas(a), canvas(b), neopets_sim::hud::FLY_IN, [128; 4], [128; 4]))
                }
                // The fly-out moves the slot's spare third node (keys 184, 185 and 183 for words 0,
                // 1 and 2), which takes the old Mote's picture, from the anchor (165, 167, 163) up
                // 30 at 100, alpha 200 to 0 (held at 128 by the limit for the first 0.108 s).
                neopets_sim::hud::TweenRequest::MoteOut { word, old } => {
                    let anchor = [165u32, 167, 163].get(word).and_then(|&k| f.key(k));
                    let spare = [184u32, 185, 183].get(word).and_then(|&k| f.key(k));
                    if spare.is_some() {
                        state.play.hud.spare[word] = Some(old);
                    }
                    anchor.zip(spare).map(|(a, b)| {
                        let at = canvas(a);
                        neopets_sim::hud::Tween::new(b, at, [at[0], at[1] - 30.0], neopets_sim::hud::FLY_OUT, [128, 128, 128, 200], [128, 128, 128, 0])
                    })
                }
            };
            if let Some(t) = made {
                state.play.hud.start_tween(t);
            }
        }
    }
    let Some(window) = windows.iter().next() else { return };
    let mut fill_points = [None; 2];
    let p = &state.play;
    // In split screen (local co-op) each player's HUD fits its own part of the window
    // (coop::view_rect: halves for two players, quarters for more).
    let r = crate::coop::view_rect(crate::coop::on_screen(p), settings.coop_split == 1, VIEW as usize).unwrap_or([0, 0, 2, 2]);
    let (area_w, area) = (window.width() * r[2] as f32 / 2.0, window.height() * r[3] as f32 / 2.0);
    let s = (area_w / 512.0).min(area / 448.0);
    let (ox, oy) = ((area_w - 512.0 * s) / 2.0, (area - 448.0 * s) / 2.0);
    // Another player's canvas root is moved into its part; its pieces are placed in it as
    // player 1's.
    let (root_dx, root_dy) = (window.width() * r[0] as f32 / 2.0, window.height() * r[1] as f32 / 2.0);
    let Some(bars) = f.key(BARS) else { return };
    let monster = f.key(MONSTER);
    // The button-prompt group: the parent of the HUD page's node gated by predicate slot 25.
    let mut page = Vec::new();
    if let Some(root) = f.screens.get(9).and_then(|s| s.node) {
        subtree(f, root, &mut page);
    }
    let prompts = page.iter().copied().find(|&n| f.nodes[n].handler == 25).and_then(|n| f.nodes[n].parent);
    // The panel roots: the cross (the topmost predicate-32 group above the right cross icon),
    // the item panel 0x30 and the equipment panels' group.
    let cross = f.key(CROSS_RIGHT).map(|n| {
        let (mut at, mut top) = (Some(n), n);
        while let Some(i) = at {
            if f.nodes[i].handler == 32 {
                top = i;
            }
            at = f.nodes[i].parent;
        }
        top
    });
    let item_panel = f.key(ITEM_PANEL);
    let equip = f.key(EQUIP[0]).and_then(|n| f.nodes[n].parent);
    let panels: Vec<usize> = [cross, item_panel, equip].into_iter().flatten().collect();
    let pet_panel = f.key(PET_PORTRAIT).and_then(|n| f.nodes[n].parent).and_then(|n| f.nodes[n].parent);
    // SPEC-0023 sections 8 and 9: the journal-notification icon (0xDF) and the D-pad hint (0xBB).
    let (journal_icon, dpad_icon) = (f.key(JOURNAL_ICON), f.key(DPAD_HINT));
    let mut nodes = Vec::new();
    for g in [journal_icon, dpad_icon].into_iter().flatten() {
        subtree(f, g, &mut nodes);
    }
    // SPEC-0021 / SPEC-0023 section 24: the Mote panel, group node 392.
    let mote_root = (f.nodes.len() > 392).then_some(392usize);
    if let Some(g) = mote_root {
        subtree(f, g, &mut nodes);
    }
    // SPEC-0023 section 12: the portrait swing's group (the pivot's parent).
    let swing_root = f.key(PIVOT).and_then(|n| f.nodes[n].parent);
    if let Some(g) = swing_root {
        subtree(f, g, &mut nodes);
    }
    subtree(f, bars, &mut nodes);
    if let Some(m) = monster {
        subtree(f, m, &mut nodes);
    }
    if let Some(g) = prompts {
        subtree(f, g, &mut nodes);
    }
    if let Some(g) = pet_panel {
        subtree(f, g, &mut nodes);
    }
    if crate::envs::var_os("NEOPETS_TRACE_HUD_HANDLERS").is_some() {
        let mut all = Vec::new();
        subtree(f, 322, &mut all);
        let mut hs: Vec<(i16, u8, u32)> = all.iter().map(|&n| (f.nodes[n].handler, f.nodes[n].mode, f.nodes[n].key as u32)).filter(|h| h.0 >= 0).collect();
        hs.sort();
        hs.dedup();
        println!("hud handlers {hs:?}");
        // The button-prompt group's nodes (part 50).
        let mut ns = Vec::new();
        if let Some(g) = prompts {
            subtree(f, g, &mut ns);
        }
        for n in ns {
            let d = f.nodes[n];
            println!("hud prompt node {n} parent {:?} key {} handler {} mode {} arg {} at ({},{}) {}x{} sprite {:?}", d.parent, d.key, d.handler, d.mode, d.arg, d.x, d.y, d.width, d.height, f.sprite(n).map(|s| (s.asset, s.frame)));
        }
    }
    let mut panel_nodes = Vec::new();
    for &r in &panels {
        subtree(f, r, &mut panel_nodes);
    }
    nodes.extend(panel_nodes.iter().copied());
    let Ok((root, mut root_node, mut root_z)) = canvas.single_mut() else {
        let root = commands
            .spawn((Node { position_type: PositionType::Absolute, ..default() }, HudCanvas, GlobalZIndex(10), HudOf::<VIEW>))
            .id();
        for &n in nodes.iter().filter(|&&n| f.sprite(n).is_some()) {
            let child = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudSprite(n), HudOf::<VIEW>)).id();
            commands.entity(root).add_child(child);
        }
        // Another player's HUD is its bars group, its Square caption (its own Talk and door
        // prompts) and the Neopoints gain line of what it picked up (price caption line 0; the
        // shop's line and the countdown are player 1's): no texts or values.
        if VIEW >= 1 {
            let price = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudPrice(0), HudOf::<VIEW>)).id();
            commands.entity(root).add_child(price);
            let caption = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudCaption, HudOf::<VIEW>)).id();
            commands.entity(root).add_child(caption);
            // Its monster bar's name (the bar is its own, `Player::monster_bar`).
            let text = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudText, HudOf::<VIEW>)).id();
            commands.entity(root).add_child(text);
            return;
        }
        let text = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudText, HudOf::<VIEW>)).id();
        commands.entity(root).add_child(text);
        let caption = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudCaption, HudOf::<VIEW>)).id();
        commands.entity(root).add_child(caption);
        // Stacked monster bars (user report 399): the monster bar group's pieces and its name twice more.
        if let Some(m) = monster {
            let mut group = Vec::new();
            subtree(f, m, &mut group);
            group.retain(|&n| f.sprite(n).is_some());
            group.extend(f.key(MONSTER_NAME).filter(|&nn| f.sprite(nn).is_none()));
            for k in 1..neopets_sim::hud::MAX_BARS as u8 {
                for &n in &group {
                    let child = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudSprite(n), HudStack(k), HudOf::<VIEW>)).id();
                    commands.entity(root).add_child(child);
                }
            }
        }
        // Lines 0 and 1 are the price caption; 2 is the countdown timer text (element 0xD8); 3 and
        // 4 the quick-item panel's name and description of the selected entry's item; 5 the Mote
        // panel's description of the selected Mote; 6 a user's level's screen message and 7 to 11
        // its words in the L1, L2, R1, R2 and Cross prompt slots (part 50).
        for line in 0..12 {
            let price = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudPrice(line), HudOf::<VIEW>)).id();
            commands.entity(root).add_child(price);
        }
        // The Mote panel's label (node 393 under group 392, variable 11) is a value text too, and
        // so are the labels of its button column ("Close" beside Triangle; the user's report 187:
        // it was not drawn).
        let mut mote_texts = Vec::new();
        if f.nodes.len() > 392 {
            subtree(f, 392, &mut mote_texts);
        }
        // (And the cells' count texts, variable 3, SPEC-0023 section 11.2.)
        for &n in panel_nodes.iter().chain(mote_texts.iter().filter(|&&n| f.nodes[n].kind == 2 || f.nodes[n].kind == 6 && f.values.get(&f.nodes[n].data).is_some_and(|v| matches!(v.variable, 3 | 11)))).filter(|&&n| matches!(f.nodes[n].kind, 2 | 6)) {
            let child = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, HudValue(n), HudOf::<VIEW>)).id();
            commands.entity(root).add_child(child);
        }
        return;
    };
    let _ = root;
    // Written only on change: a changed node makes Bevy lay out the whole UI again.
    let root_place = (Val::Px(ox + root_dx), Val::Px(oy + root_dy), Val::Px(512.0 * s), Val::Px(448.0 * s));
    if (root_node.left, root_node.top, root_node.width, root_node.height) != root_place {
        (root_node.left, root_node.top, root_node.width, root_node.height) = root_place;
    }
    let hud = &p.hud;
    let mb = &p.monster_bar;
    // The owned count of an item id (0 for -1 or an item not held).
    let count = |id: i32| u16::try_from(id).ok().and_then(|id| p.state.items.get(&id)).map_or(0, |&n| n as i32);
    // SPEC-0035 section 14 HUD lines: the item screen's tab states draw the HUD bars group too,
    // with a draw offset of (60, 23) on its top node, fully visible (they hold the timers at
    // 240); the HUD then draws over the item page.
    // (Split screen: only on the view of the player whose item screen it is.)
    let menu_view = if p.net_follow { 0 } else { p.menu_player };
    let items_open = p.spawned && VIEW as usize == menu_view && menu.as_ref().is_some_and(|m| (m.flow.items()..m.flow.items() + 3).contains(&m.flow.current));
    *root_z = GlobalZIndex(if items_open { 100_000 } else { 10 });
    let in_bars = |n: usize| {
        let mut at = Some(n);
        while let Some(i) = at {
            if i == bars {
                return true;
            }
            at = f.nodes[i].parent;
        }
        false
    };
    // SPEC-0035 9c slot 62 (the busy test of SPEC-0023 section 4.1: the letterbox or a screen
    // fade is up).
    let busy = p.bars_drawn() > 0.0 || p.fade.moving() || p.fade.opacity() > 0.0;
    let hint_ok = !p.quick.open && !p.mote_panel.open && mb.t == 0 && !busy;
    // On the item screens the bars are laid out from the live values (user reports 201 and
    // 212: a new game's item screen showed empty bars until a health change).
    let (health, pool) = if items_open {
        let v = neopets_sim::hud::Values { hp: p.player.hero_hp, hp_max: p.player.hero_max, mp: p.player.hero_mp, mp_max: p.player.hero_mp_max, poisoned: false };
        hud.layout(&v, &p.hud_words)
    } else {
        (hud.health, hud.pool)
    };
    let inputs = Inputs {
        c: if items_open { 240 } else { hud.c },
        g0: if items_open { 240 } else { hud.g0 },
        mp_max: p.player.hero_mp_max,
        health_dividers: health.dividers,
        pool_dividers: pool.dividers,
        // Each view's own (co-op on one PC: the bar is its player's, `Player::monster_bar`).
        monster: mb.t != 0 && !p.quick.open,
        square: p.square_caption().is_some(),
        prompts: [0, 2, 1, 3, 5].map(|k| VIEW == 0 && !p.quick.open && !p.mote_panel.open && !p.dialogue_open && p.shown_prompt(k).is_some()),
        quick_open: p.quick.open,
        selection: p.quick.selection,
        counts: p.quick.entries.map(|id| count(id)),
        marker: p.quick.effective(&|id| count(id) > 0),
        marker_count: count(p.quick.effective(&|id| count(id) > 0)),
        g1: hud.g1,
        g: hud.g,
        weapon: p.weapon.is_some(),
        shield: p.shield.is_some(),
        pet: p.pet_kind(),
        hero: p.hero_index,
        swing: hud.swing.active && p.swap_mode == 2,
        mote_open: p.mote_panel.open,
        mote_selection: p.mote_panel.selection,
        mote_counts: std::array::from_fn(|k| count(160 + k as i32)),
        spare_live: [183u32, 184, 185].map(|k| f.key(k).is_some_and(|n| hud.tweens.iter().any(|t| t.live && t.node == n))),
        available: hud.swing.available,
        dead: p.state.hero.dead,
        words: std::array::from_fn(|w| p.equipment.motes[p.hero_index.min(1)][w].map_or(-1, i32::from)).map(count),
        hint: VIEW == 0 && hint_ok,
        journal: VIEW == 0 && hint_ok && hud.journal,
    };
    let key = |k: u32| f.key(k).unwrap_or(usize::MAX);
    let node_x = |k: u32| f.key(k).map_or(0, |n| f.nodes[n].x as i32);
    let ws: HashMap<usize, i32> = [
        (key(HEALTH_FILL), health.fill),
        (key(POOL_FILL), pool.fill),
        (key(HEALTH_MIDDLE), health.middle),
        (key(POOL_MIDDLE), pool.middle),
        (key(MONSTER_MIDDLE), mb.frame),
        (key(PLATE_CENTRE), mb.name_width),
        (key(MONSTER_FILL), mb.fill),
        // SPEC-0023 section 7: W = round(A x 60 / B); below 1 the fill is hidden.
        (key(PET_FILL), p.petpet.as_ref().map_or(0, |pp| pp.meter())),
    ]
    .into_iter()
    .collect();
    // A live tween writes its moved node's canvas position (as an offset from the parent's
    // placement) and its colour on that node's subtree.
    let tweened: Vec<neopets_sim::hud::Tween> = hud.tweens.iter().filter(|t| t.live).copied().collect();
    // The swing's placements of the two portrait groups.
    let mut ov: HashMap<usize, (i32, i32, f32)> = HashMap::new();
    if let Some(pv) = f.key(PIVOT) {
        let q = PORTRAITS.map(|k| f.key(k).map_or((0, 0), |n| (f.nodes[n].pivot_x as i32, f.nodes[n].pivot_y as i32)));
        let placed = hud.swing.placement(f.nodes[pv].width as i32, (f.nodes[pv].pivot_x as i32, f.nodes[pv].pivot_y as i32), q);
        for (k, &key) in PORTRAITS.iter().enumerate() {
            if let Some(n) = f.key(key) {
                ov.insert(n, placed[k]);
            }
        }
    }
    for t in &tweened {
        let node = f.nodes[t.node];
        let (px, py, psx, psy) = match node.parent {
            Some(par) if !node.absolute => place(f, par, &HashMap::new(), &HashMap::new(), &ov, &HashMap::new()),
            _ => (0.0, 0.0, 1.0, 1.0),
        };
        let lx = ((t.pos[0] as f32 - px) / psx.max(1e-6)).round() as i32;
        let ly = ((t.pos[1] as f32 - py) / psy.max(1e-6)).round() as i32;
        ov.insert(t.node, (lx, ly, node.scale_x as f32 / 4096.0));
    }
    // SPEC-0023 section 3.1, the item-keyed centred scale of the quick-item effect emblems: rule
    // A (the item's pool-A percentage) or B (pool-B), 0 for type codes 1 to 6 and 17; a value
    // above 0, clamped to 8 to 100, gives s = 0.8 + (v - 8) / 92 (4.12 fixed point on both axes)
    // and the element is centred on its unscaled centre. Every pass: A on 0x16 and 0x27 and B on
    // 0x28 with the selection marker's item; with the quick panel open: A on 0x26 (entry 1), B
    // on 0x25 (entry 2), and on the left cell A on 0xBC and B on 0xBD (entry 3), whose arts make
    // the two sizes swapped there, as in the original. A value of 0 or below leaves the element
    // as authored here (the original keeps the last written values).
    {
        let pct = |id: i32, b: bool| -> i32 {
            let Some(it) = u16::try_from(id).ok().and_then(|i| p.items.get(i)) else { return 0 };
            if (1..=6).contains(&it.kind) || it.kind == 17 { 0 } else { it.stats[if b { 5 } else { 4 }] as i32 }
        };
        let mut emblem = |k: u32, id: i32, b: bool| {
            let v = pct(id, b);
            let Some(n) = f.key(k).filter(|_| id >= 0 && v > 0) else { return };
            let sc = 0.8 + (v.clamp(8, 100) as f32 - 8.0) * (1.8 - 0.8) / (100.0 - 8.0);
            let fixed = (sc * 4096.0) as i32 as f32 / 4096.0;
            let (w, h) = (f.nodes[n].width as f32, f.nodes[n].height as f32);
            let (ox, oy) = ((w * 0.5 - (sc * w) * 0.5) as i32, (h * 0.5 - (sc * h) * 0.5) as i32);
            ov.insert(n, (ox, oy, fixed));
        };
        let marker = p.quick.effective(&|id| count(id) > 0);
        emblem(0x16, marker, false);
        emblem(0x27, marker, false);
        emblem(0x28, marker, true);
        if p.quick.open {
            let e = p.quick.entries;
            emblem(0x26, e[1], false);
            emblem(0x25, e[2], true);
            emblem(0xBC, e[3], false);
            emblem(0xBD, e[3], true);
        }
    }
    let xs: HashMap<usize, i32> = [
        (key(HEALTH_CAP), health.cap_x),
        (key(POOL_CAP), pool.cap_x),
        (key(MONSTER_CAP), node_x(MONSTER_MIDDLE) + mb.frame - 5),
        (key(PLATE_RIGHT), node_x(PLATE_CENTRE) + mb.name_width - 5),
    ]
    .into_iter()
    .collect();
    // The name plate group (the parent of the name text) has no draw gate: with an empty name
    // its pieces are drawn with the 10-pixel centre piece and no text (SPEC-0023 section 10.1,
    // corrected 2026-11-28; it was hidden).
    let in_monster = |n: usize| {
        let mut at = Some(n);
        while let Some(i) = at {
            if Some(i) == monster {
                return true;
            }
            at = f.nodes[i].parent;
        }
        false
    };
    let mut tinted = Vec::new();
    if let Some(t) = f.key(TINT) {
        subtree(f, t, &mut tinted);
    }
    let shown = p.spawned && !p.dialogue_open && p.death.page.is_none() && !p.menu_open;
    // SPEC-0035 sections M and N (the UI animation tracks and slots): play's screen record becomes
    // current when play is entered or a front-end page over it closes, and its key mask with bit 0
    // then starts every bit-0 slot at the clock (seconds): the 18 looping slots, the quick panel's
    // four highlights on track 0 and the Mote panel's 14 cells on track 8, 4 s a run, forever. A
    // running slot's track value scales its node about its centre (place()). Its run is tested
    // only on passes that draw the node (the sprite loop below). Only a node's first slot is read
    // (every node on disc has one), and the bit-4 slots (nodes 560 and 566) are not started (no
    // key mask with bit 4 is built).
    let clock = epoch.elapsed().as_secs_f64();
    if !p.spawned || p.menu_open {
        *anim_entered = false;
        anim_start.clear();
    } else if !*anim_entered {
        *anim_entered = true;
        for n in (0..f.nodes.len()).filter(|&n| f.nodes[n].slot.is_some_and(|s| f.slots[s].bit == 0)) {
            let slot = f.nodes[n].slot.unwrap_or(0);
            anim_start.insert(n, (clock, f.slots[slot].repeats));
        }
    }
    let anim: HashMap<usize, f32> = anim_start
        .iter()
        .filter_map(|(&n, &(t0, _))| Some((n, f.slot_scale(f.nodes[n].slot?, (clock - t0) as f32).unwrap_or(1.0))))
        .collect();
    if crate::envs::var_os("NEOPETS_TRACE_HUDNODES").is_some() && p.ticks % 15 == 0 {
        for (n, k) in anim.iter().filter(|e| *e.1 != 1.0) {
            println!("HUDANIM tick {} node {n} scale {k:.3}", p.ticks);
        }
    }
    // SPEC-0023 section 11: the item id each icon element shows, and its art node (the child of
    // key 0x9F at that id; none past the last child).
    let icon_children: Vec<usize> = f.key(0x9F).map(|g| f.children(g)).unwrap_or_default();
    let held = |id: i32| u16::try_from(id).ok().and_then(|id| p.state.items.get(&id)).is_some_and(|&n| n > 0);
    let mut icon_art: HashMap<usize, Option<usize>> = ITEM_ICONS
        .iter()
        .enumerate()
        .filter_map(|(k, &key)| {
            let id = if k < 4 { p.quick.entries[k] } else { p.quick.marker };
            let art = usize::try_from(id).ok().filter(|_| held(id)).and_then(|i| icon_children.get(i).copied());
            Some((f.key(key)?, art))
        })
        .collect();
    // SPEC-0023 section 38: an equipment panel's Mote icon draws the equipped Mote's own icon,
    // the k-th child of the Mote icon list (key 0xBA, k = id - 160). The icons are the sprite
    // nodes gated by the words' handlers 19, 20 and 17 (words 0, 1 and 2: keys 164, 166 and 162
    // in the panels, and the item screen's copies), with the tween copies (keys 165, 167 and 163);
    // the disc's nodes hold a fixed Fire Mote, which the original overwrites at run time and
    // never shows (the user's reports 185 and 186: every slot showed Fire). The list's own
    // children (handler 17 too) are left as they are.
    {
        let list_root = f.key(0xBA);
        let list: Vec<usize> = list_root.map(|g| f.children(g)).unwrap_or_default();
        let art_of = |word: usize| {
            let k = p.equipment.motes[p.hero_index.min(1)][word].and_then(|id| (id as usize).checked_sub(160));
            k.and_then(|k| list.get(k).copied()).filter(|&n| f.sprite(n).is_some())
        };
        // The handler is tested first: only handlers 17 to 20 do anything below, and the walk up
        // the tree for each of the HUD's nodes was most of this pass (2026-12-13, perf_bench.py).
        for n in (0..f.nodes.len()).filter(|&n| matches!(f.nodes[n].handler, 17..=20) && f.sprite(n).is_some() && !list_root.is_some_and(|r| under_node(f, n, r))) {
            let word = match f.nodes[n].handler {
                19 => 0,
                20 => 1,
                17 => 2,
                // A spare fly-out node (slot 18) carries the old Mote's picture.
                18 => {
                    let word = [2usize, 0, 1].get(f.nodes[n].arg as usize).copied();
                    let k = word.and_then(|w| hud.spare[w]).and_then(|id| (id as usize).checked_sub(160));
                    icon_art.insert(n, k.and_then(|k| list.get(k).copied()).filter(|&m| f.sprite(m).is_some()));
                    continue;
                }
                _ => continue,
            };
            icon_art.insert(n, art_of(word));
        }
        for (key, word) in [(165u32, 0usize), (167, 1), (163, 2)] {
            if let Some(n) = f.key(key) {
                icon_art.insert(n, art_of(word));
            }
        }
    }
    // SPEC-0021 5b / SPEC-0023 section 24: Mote k's icon shows while the hero owns it. The disc's
    // HUD tree gives the 32 x 32 icons (the sprites of the panel's icon group) no predicate, so
    // each icon takes the Mote of the nearest selection cell (handler 15, argument 0 to 13) by
    // canvas position, within 12 units (this build's link; user's report 117).
    let mote_icon_of: HashMap<usize, u8> = mote_root.map_or_else(HashMap::new, |root| {
        let mut sub = Vec::new();
        subtree(f, root, &mut sub);
        let cells: Vec<(i32, i32, u8)> = sub.iter().map(|&k| f.nodes[k]).filter(|d| d.kind == 5 && d.handler == 15 && d.arg < 14).map(|d| (d.x as i32, d.y as i32, d.arg)).collect();
        sub.iter()
            .filter(|&&k| {
                let d = f.nodes[k];
                d.kind == 1 && d.handler < 0 && d.width == 32 && d.height == 32 && f.sprite(k).is_some() && d.parent.and_then(|g| f.nodes[g].parent) == Some(root)
            })
            .filter_map(|&k| {
                let d = f.nodes[k];
                let (x, y) = (d.x as i32, d.y as i32);
                cells.iter().map(|&(cx, cy, a)| ((cx - x).pow(2) + (cy - y).pow(2), a)).filter(|&(d2, _)| d2 <= 144).min().map(|(_, a)| (k, a))
            })
            .collect()
    });
    let mut wanted: Vec<(usize, u32, u32)> = Vec::new();
    // NEOPETS_TRACE_HUDVIEW: per view, about once a second, the sprites and how many are shown (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_HUDVIEW").is_some() && p.ticks % 60 == 0 {
        println!("HUDVIEW {VIEW} tick {}: {} sprites, {} shown, c {} g0 {} hero {}", p.ticks, sprites.iter().count(), sprites.iter().filter(|(_, _, _, _, v)| **v != Visibility::Hidden).count(), hud.c, hud.g0, p.hero_index);
    }
    // The stacked bars' pieces, placed after the current bar's (user report 399), and where the current bar's drawn
    // pieces went: left and top in pixels, width, height, scales, colour and art.
    let mut stacked = Vec::new();
    let mut monster_drawn: HashMap<usize, (f32, f32, i32, i32, f32, f32, [u8; 3], usize)> = HashMap::new();
    for (sprite, stack, mut node, mut image, mut vis) in &mut sprites {
        let n = sprite.0;
        if let Some(k) = stack {
            stacked.push((k.0, n, node, image, vis));
            continue;
        }
        // Visible when every node from the sprite up to the bars group passes its condition.
        let mut ok = shown || (items_open && in_bars(n));
        let in_prompts = |n: usize| {
            let mut at = Some(n);
            while let Some(i) = at {
                if Some(i) == prompts {
                    return true;
                }
                at = f.nodes[i].parent;
            }
            false
        };
        let panel = panel_root(f, n, &panels);
        let in_pet = |n: usize| {
            let mut at = Some(n);
            while let Some(i) = at {
                if Some(i) == pet_panel {
                    return true;
                }
                at = f.nodes[i].parent;
            }
            false
        };
        let under = |root: Option<usize>| {
            let mut at = Some(n);
            while let Some(i) = at {
                if Some(i) == root {
                    return true;
                }
                at = f.nodes[i].parent;
            }
            false
        };
        let (in_journal, in_dpad) = (under(journal_icon), under(dpad_icon));
        let in_swing = under(swing_root);
        let in_mote = under(mote_root);
        // Section 12: drawn while the swing is active and the swap mode is 2.
        if in_swing {
            ok &= hud.swing.active && p.swap_mode == 2;
        }
        // Both icons are hidden while the quick panel is open or the letterbox or a screen fade
        // is up (the busy test of SPEC-0023 section 4.1); the journal icon only shows while its
        // flag is set. The Gameplay page's D-pad HUD Off hides both (this build's option; the
        // user's report: the quest symbol kept flashing with the D-pad picture off).
        if in_journal || in_dpad {
            let busy = p.bars_drawn() > 0.0 || p.fade.moving() || p.fade.opacity() > 0.0;
            ok &= !p.quick.open && !p.mote_panel.open && !busy && (!in_journal || hud.journal) && settings.dpad_hud;
        }
        let top = if in_mote {
            mote_root.unwrap_or(bars)
        } else if in_swing {
            swing_root.unwrap_or(bars)
        } else if in_journal {
            journal_icon.unwrap_or(bars)
        } else if in_dpad {
            dpad_icon.unwrap_or(bars)
        } else if in_monster(n) {
            monster.unwrap_or(bars)
        } else if in_pet(n) {
            pet_panel.unwrap_or(bars)
        } else if in_prompts(n) {
            prompts.unwrap_or(bars)
        } else {
            panel.unwrap_or(bars)
        };
        let mut at = Some(n);
        while let Some(i) = at {
            ok &= condition(f, i, &inputs);
            if i == top {
                break;
            }
            at = f.nodes[i].parent;
        }
        let w = *ws.get(&n).unwrap_or(&(f.nodes[n].width as i32));
        let h = f.nodes[n].height as i32;
        // An item icon element draws its item's art, or nothing.
        let art = icon_art.get(&n).copied().unwrap_or(Some(n));
        if let Some(&k) = mote_icon_of.get(&n) {
            ok &= inputs.mote_counts.get(k as usize).is_some_and(|&c| c > 0);
        }
        if !ok || w <= 0 || h <= 0 || art.is_none() {
            *vis = Visibility::Hidden;
            continue;
        }
        let art = art.unwrap_or(n);
        // Drawn this pass: its animation slot's run is tested. When the run is over, the slot
        // stops if remaining - 1 is below 1 and remaining is not -1, else it restarts at the
        // clock with remaining lowered by 1 when above 0 (SPEC-0035 Section N).
        let ended = anim_start.get(&n).filter(|&&(t0, _)| f.nodes[n].slot.is_some_and(|s| clock - t0 >= f.slot_length(s) as f64)).map(|&(_, left)| left);
        match ended {
            Some(left) if left - 1 < 1 && left != -1 => {
                anim_start.remove(&n);
            }
            Some(left) => {
                anim_start.insert(n, (clock, if left > 0 { left - 1 } else { left }));
            }
            None => {}
        }
        let (mut x, mut y, mut sx, sy) = place(f, n, &xs, &ws, &ov, &anim);
        if items_open {
            x += 60.0;
            y += 23.0;
        }
        if Some(n) == f.key(MONSTER_FILL) {
            // The fill is drawn with its x scale reset to 1.0.
            sx = 1.0;
        }
        // Each HUD group keeps its distance from its own window edge rather than from the
        // centred 4:3 canvas, so it stays at that side at any aspect ratio (this build's choice;
        // the canvas is the PS2's whole screen): the Mote panel and the button prompts stay
        // centred, the hero-swap portraits go right, the other named groups left, and anything
        // else (the bars group) by the third of the canvas its left edge lies in, so a long fill
        // stays with its frame.
        // Vertically the same way: the Mote panel stays centred, the button prompts, the D-pad
        // hint, the journal icon and the monster bar go to the bottom edge, the other named
        // groups to the top.
        // On the item screens the bars belong to the centred page and do not move.
        // A piece under the bars group moves with the child of that group it belongs to, placed
        // by where that child starts: each piece placed by its own x split the health bar once
        // its maximum passed 155 (the right cap and the dividers crossed the canvas third at
        // x 170 and went toward the middle; user's report 20).
        let (gx, gy) = {
            let mut a = n;
            while let Some(par) = f.nodes[a].parent.filter(|&par| par != bars) {
                a = par;
            }
            let (ax, ay, ..) = place(f, a, &xs, &ws, &ov, &anim);
            if a == n || !in_bars(n) { (x, y) } else { (ax, ay) }
        };
        // The equipment panels belong with the Mote panel (they sit just right of its button
        // column, as on the PS2's screen; the user's report 187: kept by the left edge, they
        // stood left of the buttons on a wide window).
        let centred = in_mote || Some(top) == equip;
        let shift = if items_open || centred || top == prompts.unwrap_or(usize::MAX) {
            0.0
        } else if in_swing {
            ox
        } else if top != bars {
            -ox
        } else {
            edge_shift(gx, 512.0, ox)
        };
        let shift_y = if items_open || centred {
            0.0
        } else if in_dpad || in_journal || in_monster(n) || top == prompts.unwrap_or(usize::MAX) {
            oy
        } else if top != bars {
            -oy
        } else {
            edge_shift(gy, 448.0, oy)
        };
        // The health and pool fills' right edge and vertical centre, for the loss effects
        // (SPEC-0023 section 3), as fractions of the window.
        if let Some(k) = [HEALTH_FILL, POOL_FILL].iter().position(|&key| f.key(key) == Some(n)) {
            let (ww, wh) = (window.width().max(1.0), window.height().max(1.0));
            let ex = ox + shift + (x + w as f32 * sx) * s;
            let ey = oy + shift_y + (y + h as f32 * sy / 2.0) * s;
            fill_points[k] = Some(([ex / ww, ey / wh], ww / wh));
        }
        node.left = Val::Px(x * s + shift);
        node.top = Val::Px(y * s + shift_y);
        node.width = Val::Px(w as f32 * sx * s);
        node.height = Val::Px(h as f32 * sy * s);
        let base = f.sprite(n).map_or([128; 4], |sp| sp.colour);
        let rgb = if tinted.contains(&n) { [hud.tint[0], hud.tint[1], hud.tint[2]] } else { [base[0], base[1], base[2]] };
        let c = |v: u8| v as f32 / 128.0;
        let tween_alpha = tweened.iter().find(|t| under(Some(t.node))).map(|t| t.colour[3]);
        let a = if let Some(ta) = tween_alpha {
            ta
        } else if in_swing || in_mote {
            128
        } else if in_journal {
            hud.journal_alpha()
        } else if in_dpad {
            hud.dpad_alpha()
        } else if in_monster(n) {
            neopets_sim::hud::alpha(mb.t)
        } else if in_prompts(n) || in_pet(n) {
            128
        } else if panel.is_some() {
            group_alpha(f, n, &hud.panel_alpha)
        } else {
            if items_open { 128 } else { hud.bars_alpha }
        };
        image.color = Color::srgba(c(rgb[0]), c(rgb[1]), c(rgb[2]), c(a).min(1.0));
        if in_monster(n) {
            monster_drawn.insert(n, (x * s + shift, y * s + shift_y, w, h, sx, sy, rgb, art));
        }
        match cache.get(&(art, w as u32, h as u32)) {
            Some(handle) => image.image = handle.clone(),
            None => wanted.push((art, w as u32, h as u32)),
        }
        *vis = Visibility::Inherited;
    }
    // The monster's name: the value text of key 0x32 in its record's font and colour, placed
    // with its baseline at the node's y.
    if let (Ok((mut node, mut image, mut vis)), Some(nn)) = (texts.single_mut(), f.key(MONSTER_NAME)) {
        let visible = shown && inputs.monster && !mb.name.is_empty();
        *vis = if visible { Visibility::Inherited } else { Visibility::Hidden };
        if visible {
            if name_image.as_ref().is_none_or(|n| n.0 != mb.name) {
                let v = f.values.get(&f.nodes[nn].data).copied().unwrap_or_default();
                if let Some((img, base)) = f.text_image(mem, v.font as usize, mb.name.as_bytes(), v.spacing as i32, [v.colour[0], v.colour[1], v.colour[2], 128]) {
                    let (w, h) = (img.width, img.height);
                    *name_image = Some((mb.name.clone(), images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
                }
            }
            if let Some((_, handle, w, h, base)) = name_image.as_ref() {
                let (x, y, sx, sy) = place(f, nn, &xs, &ws, &ov, &anim);
                // With the monster bar at the window's left edge.
                node.left = Val::Px(x * s - ox);
                node.top = Val::Px((y - *base as f32 * sy) * s + oy);
                node.width = Val::Px(*w as f32 * sx * s);
                node.height = Val::Px(*h as f32 * sy * s);
                image.image = handle.clone();
                image.color = Color::srgba(1.0, 1.0, 1.0, (neopets_sim::hud::alpha(mb.t) as f32 / 128.0).min(1.0));
            }
        }
    }
    // Stacked monster bars (this build's own, user report 399): up to two more bars above the current one, for the
    // monsters hit before it while their bars were still up (play.rs `bar_stack`). Each stacked piece is the current
    // bar's, a bar group's height higher per place, with that bar's own frame, fill and name widths, fade and name.
    let stack: &[neopets_sim::hud::MonsterBar] = if VIEW == 0 && !p.net_follow { &p.bar_stack.bars } else { &[] };
    let (top_y, bottom_y) = monster_drawn.values().fold((f32::MAX, f32::MIN), |(a, b), d| (a.min(d.1), b.max(d.1 + d.3 as f32 * d.5 * s)));
    let rise = if top_y < bottom_y { bottom_y - top_y + 3.0 * s } else { 0.0 };
    for (k, n, mut node, mut image, mut vis) in stacked {
        let Some(sb) = stack.get(k as usize - 1).filter(|_| shown && inputs.monster && rise > 0.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let dy = rise * k as f32;
        let alpha = (neopets_sim::hud::alpha(sb.t) as f32 / 128.0).min(1.0);
        if f.sprite(n).is_none() {
            // Its monster's name, in the current name's font and colour.
            if sb.name.is_empty() {
                *vis = Visibility::Hidden;
                continue;
            }
            if !stack_names.contains_key(&sb.name) {
                if stack_names.len() > 16 {
                    stack_names.clear();
                }
                let v = f.values.get(&f.nodes[n].data).copied().unwrap_or_default();
                if let Some((img, base)) = f.text_image(mem, v.font as usize, sb.name.as_bytes(), v.spacing as i32, [v.colour[0], v.colour[1], v.colour[2], 128]) {
                    let (w, h) = (img.width, img.height);
                    stack_names.insert(sb.name.clone(), (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
                }
            }
            let Some((handle, w, h, base)) = stack_names.get(&sb.name) else {
                *vis = Visibility::Hidden;
                continue;
            };
            let (x, y, sx, sy) = place(f, n, &xs, &ws, &ov, &anim);
            node.left = Val::Px(x * s - ox);
            node.top = Val::Px((y - *base as f32 * sy) * s + oy - dy);
            node.width = Val::Px(*w as f32 * sx * s);
            node.height = Val::Px(*h as f32 * sy * s);
            image.image = handle.clone();
            image.color = Color::srgba(1.0, 1.0, 1.0, alpha);
            *vis = Visibility::Inherited;
            continue;
        }
        let Some(&(left, top, w0, h, sx, sy, rgb, art)) = monster_drawn.get(&n) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let is = |key: u32| f.key(key) == Some(n);
        let (w, left) = if is(MONSTER_MIDDLE) {
            (sb.frame, left)
        } else if is(MONSTER_FILL) {
            (sb.fill, left)
        } else if is(PLATE_CENTRE) {
            (sb.name_width, left)
        } else if is(MONSTER_CAP) {
            (w0, left + (sb.frame - mb.frame) as f32 * s)
        } else if is(PLATE_RIGHT) {
            (w0, left + (sb.name_width - mb.name_width) as f32 * s)
        } else {
            (w0, left)
        };
        if w <= 0 {
            *vis = Visibility::Hidden;
            continue;
        }
        node.left = Val::Px(left);
        node.top = Val::Px(top - dy);
        node.width = Val::Px(w as f32 * sx * s);
        node.height = Val::Px(h as f32 * sy * s);
        image.color = Color::srgba(rgb[0] as f32 / 128.0, rgb[1] as f32 / 128.0, rgb[2] as f32 / 128.0, alpha);
        match cache.get(&(art, w as u32, h as u32)) {
            Some(handle) => image.image = handle.clone(),
            None => wanted.push((art, w as u32, h as u32)),
        }
        *vis = Visibility::Inherited;
    }
    // SPEC-0023 section 30: the Square caption at its slot cell (327, 395), in the default
    // caption colour (boot 0x315A38) and font 1 (the prompt font; R-0018), baseline at the cell.
    if let Ok((mut node, mut image, mut vis)) = captions.single_mut() {
        match p.square_caption().filter(|_| shown) {
            Some(text) => {
                if caption_image.as_ref().is_none_or(|c| c.0 != text) {
                    if let Some((img, base)) = f.text_image(mem, 1, text, CAPTION_SPACING[4], p.box_words.prompt_colour) {
                        let (w, h) = (img.width, img.height);
                        *caption_image = Some((text.to_vec(), images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
                    }
                }
                if let Some((_, handle, w, h, base)) = caption_image.as_ref() {
                    node.left = Val::Px(CAPTION_CELLS[4].0 as f32 * s);
                    // With the button prompts at the window's bottom edge.
                    node.top = Val::Px((CAPTION_CELLS[4].1 - base) as f32 * s + oy);
                    node.width = Val::Px(*w as f32 * s);
                    node.height = Val::Px(*h as f32 * s);
                    image.image = handle.clone();
                    *vis = Visibility::Inherited;
                }
            }
            None => *vis = Visibility::Hidden,
        }
    }
    // SPEC-0035 section 15.2: the price caption, font 0, right edge at x 410, baselines 115 and
    // 140, while its counter runs and the quick panel is closed. Line 1: "Exorbitant!" for 32767,
    // else the nine-cell number in (160, 160, 90) or (128, 60, 90) above the balance; line 2 the
    // balance in (128, 128, 128).
    for (line, mut node, mut image, mut vis) in &mut prices {
        // Part 50: a user's level's screen message (line 6) in the screen-message font and colour (SPEC-0030 row 97:
        // font 0, (160, 160, 90, 127)), at most three lines wrapped at 448 pixels, left-aligned as the game's are, the
        // block centred at x 256 with its first baseline at y 112 (the place is this build's own); and its words in
        // the L1, L2, R1, R2 and Cross prompt slots (lines 7 to 11; SPEC-0023 section 30: cells (207, 395),
        // (207, 418), (327, 395), (327, 418) and (327, 418), font 1, left-aligned with the baseline at the cell,
        // spacing -1, the default caption colour), at the window's bottom edge as the Square caption; one a row
        // (`Play::shown_prompt`).
        if line.0 >= 6 {
            let (text, colour) = if line.0 == 6 {
                (p.story.message.as_ref().map(|m| m.1.clone()), [160, 160, 90, 127])
            } else {
                let k = [0, 1, 2, 3, 5][(line.0 - 7).min(4)];
                (p.shown_prompt(k).filter(|_| !p.quick.open && !p.mote_panel.open && !p.dialogue_open).map(<[u8]>::to_vec), p.box_words.prompt_colour)
            };
            let Some(text) = text.filter(|t| shown && !t.is_empty()) else {
                *vis = Visibility::Hidden;
                continue;
            };
            let key = (9000 + line.0, format!("{}{colour:?}", String::from_utf8_lossy(&text)));
            if !value_images.contains_key(&key) {
                let drawn = if line.0 == 6 {
                    let lines: Vec<(usize, usize)> = message_lines(f, &text).into_iter().take(MESSAGE_LINES).collect();
                    let step = f.fonts.first().map_or(16, |g| g.line_height());
                    f.draw_lines(mem, 0, &text, &lines, step, usize::MAX, 0, colour)
                } else {
                    f.text_image(mem, 1, &text, CAPTION_SPACING[0], colour)
                };
                if let Some((img, base)) = drawn {
                    let (w, h) = (img.width, img.height);
                    value_images.insert(key.clone(), (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
                }
            }
            match value_images.get(&key) {
                Some((handle, w, h, base)) => {
                    let (x, y, edge) = match line.0 {
                        6 => (256.0 - *w as f32 / 2.0, 112, 0.0),
                        _ => {
                            let (x, y) = CAPTION_CELLS[[0, 1, 2, 3, 5][(line.0 - 7).min(4)]];
                            (x as f32, y, oy)
                        }
                    };
                    node.left = Val::Px(x * s);
                    node.top = Val::Px((y - base) as f32 * s + edge);
                    node.width = Val::Px(*w as f32 * s);
                    node.height = Val::Px(*h as f32 * s);
                    image.image = handle.clone();
                    *vis = Visibility::Inherited;
                }
                None => *vis = Visibility::Hidden,
            }
            continue;
        }
        // SPEC-0023 section 11.2: while the quick-item panel is drawn and the selected entry's
        // count is above 0, its item's name (font 0, baseline (30, 405)) and description (font 1,
        // (30, 424)), left-aligned, from the front-end database (the colour is not given: neutral).
        // Line 5: the Mote panel's description of the selected Mote (font 1, baseline (30, 423)),
        // blank while it is not owned (SPEC-0023 section 11.2; R-0317).
        if line.0 >= 3 {
            let (item, open, y) = if line.0 == 5 {
                (Some(160 + u16::from(p.mote_panel.selection)).filter(|_| p.mote_panel.selection < 14), p.mote_panel.open, 423)
            } else {
                (p.quick.entries.get(p.quick.selection).copied().and_then(|id| u16::try_from(id).ok()), p.quick.open, if line.0 == 3 { 405 } else { 424 })
            };
            let held = item.map_or(0, |id| p.state.items.get(&id).copied().unwrap_or(0));
            let text = item.filter(|_| open && held > 0).and_then(|id| p.item_text(id, line.0 != 3));
            let Some(text) = text.filter(|t| !t.is_empty()) else {
                *vis = Visibility::Hidden;
                continue;
            };
            let font = if line.0 == 3 { 0 } else { 1 };
            let colour = [128, 128, 128, 128];
            let key = (9000 + line.0, String::from_utf8_lossy(&text).into_owned());
            if !value_images.contains_key(&key) {
                // With the text's control codes (a colour change, SPEC-0022 Text layout rule 11):
                // the Motes' descriptions name their magic in colour, and the plain draw showed
                // the code bytes as letters.
                if let Some((img, base)) = f.draw_lines(mem, font, &text, &[(0, text.len())], 0, usize::MAX, 0, colour) {
                    let (w, h) = (img.width, img.height);
                    value_images.insert(key.clone(), (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
                }
            }
            match value_images.get(&key) {
                Some((handle, w, h, base)) => {
                    node.left = Val::Px(30.0 * s - ox);
                    node.top = Val::Px((y - base) as f32 * s - oy);
                    node.width = Val::Px(*w as f32 * s);
                    node.height = Val::Px(*h as f32 * s);
                    image.image = handle.clone();
                    *vis = Visibility::Inherited;
                }
                None => *vis = Visibility::Hidden,
            }
            continue;
        }
        // SPEC-0023 section 13: element 0xD8 shows the countdown timer as M:SS:CC while it is
        // visible, right-aligned at x 436 with its baseline at y 77, in the element's value-text
        // font (font 0 when it has none) and the timer's colour word.
        if line.0 == 2 {
            if !p.state.timer.visible {
                *vis = Visibility::Hidden;
                continue;
            }
            let text = neopets_sim::timer::text(p.state.timer.value).into_bytes();
            let rec = f.key(0xD8).and_then(|n| f.values.get(&f.nodes[n].data).copied());
            let (font, spacing) = rec.map_or((0, 0), |v| (v.font.max(0) as usize, v.spacing as i32));
            let colour = p.state.timer.colour;
            let key = (9002, format!("{}{colour:?}", String::from_utf8_lossy(&text)));
            if !value_images.contains_key(&key) {
                if let Some((img, base)) = f.text_image(mem, font, &text, spacing, colour) {
                    let (w, h) = (img.width, img.height);
                    value_images.insert(key.clone(), (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
                }
            }
            match value_images.get(&key) {
                Some((handle, w, h, base)) => {
                    // At the window's right edge, like the hero-swap portraits beside it.
                    node.left = Val::Px((436.0 - *w as f32) * s + ox);
                    node.top = Val::Px((77 - base) as f32 * s - oy);
                    node.width = Val::Px(*w as f32 * s);
                    node.height = Val::Px(*h as f32 * s);
                    image.image = handle.clone();
                    *vis = Visibility::Inherited;
                }
                None => *vis = Visibility::Hidden,
            }
            continue;
        }
        let (value, counter) = p.price_lines[line.0];
        if counter == 0 || p.quick.open {
            *vis = Visibility::Hidden;
            continue;
        }
        let (text, colour) = if line.0 == 1 {
            (neopets_sim::shop::number_field(value, 9), [128, 128, 128, 127])
        } else if value == 32767 {
            (p.exorbitant.clone(), [128, 60, 90, 127])
        } else if value > p.state.neopoints {
            (neopets_sim::shop::number_field(value, 9), [128, 60, 90, 127])
        } else {
            (neopets_sim::shop::number_field(value, 9), [160, 160, 90, 127])
        };
        let key = (9000 + line.0, format!("{}{colour:?}", String::from_utf8_lossy(&text)));
        if !value_images.contains_key(&key) {
            if let Some((img, base)) = f.text_image(mem, 0, &text, 0, colour) {
                let (w, h) = (img.width, img.height);
                value_images.insert(key.clone(), (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
            }
        }
        match value_images.get(&key) {
            Some((handle, w, h, base)) => {
                let y = if line.0 == 0 { 115 } else { 140 };
                node.left = Val::Px((410.0 - *w as f32) * s + ox);
                node.top = Val::Px((y - base) as f32 * s - oy);
                node.width = Val::Px(*w as f32 * s);
                node.height = Val::Px(*h as f32 * s);
                image.image = handle.clone();
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
    // SPEC-0023 sections 5 and 11, SPEC-0035 section K: the panels' counts, as plain decimal in
    // the record's font, spacing and colour, aligned by the node's width, baseline at its y.
    // Which number each shows follows its predicate (the cross entries' counts, the equipment
    // words' counts) or, ungated, the selected item's count; the variable table at 0x2DD200
    // holds run-time pointers and is not read.
    for (value, mut node, mut image, mut vis) in &mut values {
        let n = value.0;
        // A label draws its binding's text (SPEC-0035 section 12, Text node draw); a value text
        // its number (section K).
        let (text, font, spacing, colour, ok0) = if f.nodes[n].kind == 2 {
            match f.label(n).filter(|l| l.font >= 0) {
                Some(l) => (String::from_utf8_lossy(&l.text).into_owned(), l.font as usize, l.spacing as i32, l.colour, true),
                None => continue,
            }
        } else if under_node(f, n, 392) && f.values.get(&f.nodes[n].data).is_some_and(|v| v.variable == 11) {
            // SPEC-0023 section 11.2 (R-0317): node 393 shows the selected Mote's name while its
            // owned count is above 0, and is blank for a Mote not owned and for "No Mote" (it
            // showed the owned count before the answer). The count is the selected cell's own text
            // (below).
            let Some(v) = f.values.get(&f.nodes[n].data).copied() else { continue };
            let sel = inputs.mote_selection;
            let owned = inputs.mote_counts.get(sel as usize).is_some_and(|&c| c > 0);
            let text = p.item_text(160 + u16::from(sel), false).filter(|_| owned).map(|t| String::from_utf8_lossy(&t).into_owned()).unwrap_or_default();
            (text, v.font as usize, v.spacing as i32, v.colour, inputs.mote_open && owned)
        } else if under_node(f, n, 392) && f.values.get(&f.nodes[n].data).is_some_and(|v| v.variable == 3) {
            // SPEC-0023 section 11.2: each cell's count text (font 1, centred) shows the selected
            // Mote's owned count, drawn only while its cell is selected and the count is above 0
            // (its group's slot 15 with argument 100 + k). Before, not drawn.
            let Some(v) = f.values.get(&f.nodes[n].data).copied() else { continue };
            let owned = inputs.mote_counts.get(inputs.mote_selection as usize).copied().unwrap_or(0);
            (owned.to_string(), v.font as usize, v.spacing as i32, v.colour, inputs.mote_open && owned > 0)
        } else {
            let Some(v) = f.values.get(&f.nodes[n].data).copied() else { continue };
            let number = match f.nodes[n].handler {
                30 => inputs.counts[0],
                33 => inputs.counts[1],
                34 => inputs.counts[2],
                36 => inputs.counts[3],
                17 => inputs.words[2],
                19 => inputs.words[0],
                20 => inputs.words[1],
                _ => inputs.marker_count,
            };
            (number.to_string(), v.font as usize, v.spacing as i32, v.colour, v.gate != 0 && v.format == 1)
        };
        let mut ok = shown && ok0;
        let top = if under_node(f, n, 392) { 392 } else { panel_root(f, n, &panels).unwrap_or(n) };
        let mut at = Some(n);
        while let Some(i) = at {
            ok &= condition(f, i, &inputs);
            if i == top {
                break;
            }
            at = f.nodes[i].parent;
        }
        if !ok {
            *vis = Visibility::Hidden;
            continue;
        }
        let key = (n, text.clone());
        if !value_images.contains_key(&key) {
            if let Some((img, base)) = f.text_image(mem, font, text.as_bytes(), spacing, colour) {
                let (w, h) = (img.width, img.height);
                value_images.insert(key.clone(), (images.add(crate::rgba_image(w, h, img.rgba)), w, h, base));
            }
        }
        let Some((handle, w, h, base)) = value_images.get(&key) else { continue };
        let (x, y, sx, sy) = place(f, n, &xs, &ws, &ov, &anim);
        // With its panel: the Mote panel's and the equipment panels' stay centred (report 187),
        // another panel's goes to the left edge, and one outside a panel by the third of the
        // canvas it lies in.
        let (shift, shift_y) = if top == 392 || Some(top) == equip {
            (0.0, 0.0)
        } else if top != n {
            (-ox, -oy)
        } else {
            (edge_shift(x, 512.0, ox), edge_shift(y, 448.0, oy))
        };
        node.left = Val::Px(x * s + shift);
        node.top = Val::Px((y - *base as f32 * sy) * s + shift_y);
        node.width = Val::Px(*w as f32 * sx * s);
        node.height = Val::Px(*h as f32 * sy * s);
        image.image = handle.clone();
        image.color = Color::srgba(1.0, 1.0, 1.0, (group_alpha(f, n, &hud.panel_alpha) as f32 / 128.0).min(1.0));
        *vis = Visibility::Inherited;
    }
    for (n, w, h) in wanted {
        if let Some(img) = f.sprite(n).and_then(|s| f.sprite_image_at_with(mem, n, w, h, s.frame, overrides)) {
            let handle = images.add(crate::rgba_image(img.width, img.height, img.rgba));
            cache.insert((n, w, h), handle);
        }
    }
    state.play.hud_fill_points = fill_points;
}

/// SPEC-0023 section 35: the loading spinner, the one sprite of the HUD page's predicate-61 group, drawn over the
/// screen fade (SPEC-0046 step 12) while `Play::spinner_shown` holds.
#[derive(Component)]
pub struct HudSpinner;

/// The spinner's node: the first sprite under the HUD page's group gated by predicate slot 61.
fn spinner_node(f: &Frontend) -> Option<usize> {
    let mut page = Vec::new();
    subtree(f, f.screens.get(9)?.node?, &mut page);
    let group = page.into_iter().find(|&n| f.nodes[n].handler == 61)?;
    let mut under = Vec::new();
    subtree(f, group, &mut under);
    under.into_iter().find(|&n| f.sprite(n).is_some())
}

/// The spinner's frame after the draws of passes `drawn` (SPEC-0035 section 11 auto-animator, `st` its state): the
/// sprite steps once after each pass it is drawn on, and not while hidden.
fn spinner_steps(st: &mut [i32; 4], anim: [u8; 6], drawn: u64) {
    for _ in 0..drawn.min(64) {
        crate::menus::sprite_step(st, anim);
    }
}

/// Draws the loading spinner (SPEC-0023 section 35): its sheet's frames cut once; placed at its node's canvas
/// position on the window-filling canvas (by the third of the canvas it lies in, as the HUD's other pieces); shown
/// while in play with no menu up and something loading under the fade (`Play::spinner_shown`). Its animator starts
/// from frame 0 with each game (the HUD page entered) and steps once per game pass it was drawn on.
#[allow(clippy::type_complexity)]
pub fn sync_spinner(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    art: Option<Res<HudArt>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
    mut spinner: Query<(&mut Node, &mut ImageNode, &mut Visibility), With<HudSpinner>>,
    mut frames: Local<Option<(usize, Vec<Handle<Image>>)>>,
    mut anim: Local<([i32; 4], Option<u64>, u32)>,
) {
    let (Some(state), Some(art)) = (state, art) else {
        *anim = ([0, 0, 0, 1], None, u32::MAX);
        return;
    };
    let f = &art.f;
    if frames.is_none() {
        let Some(n) = spinner_node(f) else { return };
        let (w, h) = (f.nodes[n].width.max(1) as u32, f.nodes[n].height.max(1) as u32);
        let count = f.sprite(n).map_or(1, |s| s.frames.max(1));
        let list = (0..count).filter_map(|k| f.sprite_image_at_with(&art.mem, n, w, h, k, &f.sprite_overrides)).map(|img| images.add(crate::rgba_image(img.width, img.height, img.rgba))).collect();
        *frames = Some((n, list));
    }
    let Some((n, list)) = frames.as_ref() else { return };
    let Ok((mut node, mut image, mut vis)) = spinner.single_mut() else {
        commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, GlobalZIndex(10), HudSpinner));
        return;
    };
    let p = &state.play;
    let Some(sprite) = f.sprite(*n).copied() else { return };
    // A new game enters the HUD page: frame, counter and repeat count back to 0.
    if anim.2 != p.generation {
        *anim = ([0, 0, 0, 1], None, p.generation);
    }
    let shown = p.spawned && !p.menu_open && p.spinner_shown();
    let (st, drawn, _) = &mut *anim;
    // The draws since the last update step the frame (each pass it stayed up was drawn).
    if let Some(d) = *drawn {
        let passes = if shown { p.ticks.saturating_sub(d) } else { u64::from(p.ticks > d) };
        spinner_steps(st, sprite.anim, passes);
    }
    *drawn = shown.then_some(p.ticks).or(drawn.filter(|&d| d >= p.ticks));
    if !shown {
        set_vis(&mut vis, Visibility::Hidden);
        return;
    }
    let Some(handle) = list.get(st[0].max(0) as usize % list.len().max(1)) else { return };
    let Some(window) = windows.iter().next() else { return };
    let s = (window.width() / 512.0).min(window.height() / 448.0);
    let (ox, oy) = ((window.width() - 512.0 * s) / 2.0, (window.height() - 448.0 * s) / 2.0);
    let none = HashMap::new();
    let (x, y, sx, sy) = place(f, *n, &none, &none, &HashMap::new(), &HashMap::new());
    let at = (
        Val::Px(ox + x * s + edge_shift(x, 512.0, ox)),
        Val::Px(oy + y * s + edge_shift(y, 448.0, oy)),
        Val::Px(f.nodes[*n].width as f32 * sx * s),
        Val::Px(f.nodes[*n].height as f32 * sy * s),
    );
    // Written only on change: a changed node makes Bevy lay out the whole UI again.
    if (node.left, node.top, node.width, node.height) != at {
        (node.left, node.top, node.width, node.height) = at;
    }
    if image.image != *handle {
        image.image = handle.clone();
    }
    let c = sprite.colour.map(|v| (v as f32 / 128.0).min(1.0));
    let colour = Color::srgba(c[0], c[1], c[2], c[3]);
    if image.color != colour {
        image.color = colour;
    }
    set_vis(&mut vis, Visibility::Inherited);
}

fn set_vis(vis: &mut Visibility, want: Visibility) {
    if *vis != want {
        *vis = want;
    }
}

/// The parts of the dialogue box.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoxPart {
    Frame,
    Name,
    Body,
    /// The right prompt group (Square with "Next" or "Finish", or Circle with the first choice
    /// label) and the left one (Triangle with the second choice label).
    Icon,
    Label,
    Icon2,
    Label2,
}

/// The box's prompt row (SPEC-0022 Text window draw layout).
enum Prompt<'a> {
    None,
    Continue(&'a [u8]),
    Choice(&'a [u8], &'a [u8]),
}

/// The images the box shows, rebuilt when what they show changes.
#[derive(Default)]
pub struct BoxCache {
    key: Vec<(BoxPart, u64)>,
    images: HashMap<BoxPart, (Handle<Image>, u32, u32, i32)>,
}

fn hash<T: std::hash::Hash>(v: T) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// The canvas the HUD and the box are laid out on (SPEC-0022 Dialogue box layout: 512 x 448).
pub const CANVAS: [i32; 2] = [512, 448];
/// The prompt row's icons are drawn this many pixels square, centred on their group's x and the row's baseline.
pub const PROMPT_ICON: i32 = 32;

/// The dialogue box's places for `l` wrapped lines of line height `h` (SPEC-0022 Dialogue box layout): the first
/// baseline, the frame (left, top, width, height) and the prompt row's baseline. `sync_textbox` draws by it, and
/// text_fit.rs measures against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxLayout {
    pub yb: i32,
    pub frame: [i32; 4],
    pub prompt_y: i32,
}

pub fn box_layout(w: &crate::play::BoxWords, h: i32, l: i32) -> BoxLayout {
    let yb = 345 - 10 * l;
    BoxLayout { yb, frame: [w.anchor - w.margin, yb - w.margin - h, w.wrap + w.margin + w.width_term, l * h + w.height_terms.1 + h + w.height_terms.0], prompt_y: yb + h * l + 1 }
}

/// A page's lines as the box wraps them (font 0 at the box's wrap width; SPEC-0022 Text layout rules 3 and 4): byte
/// ranges of `page`, each with the break it consumed.
pub fn box_lines(f: &Frontend, w: &crate::play::BoxWords, page: &[u8]) -> Vec<(usize, usize)> {
    f.wrap(0, page, w.wrap, 0)
}

/// A prompt group's left x for its label `tw` pixels wide, the group about `x` (SPEC-0022 Dialogue box layout: gx = x -
/// (tw + E/2) / 2): its icon is centred on it, its label starts E/2 to its right.
pub fn prompt_group(x: i32, tw: i32) -> i32 {
    x - (tw + PROMPT_ICON / 2) / 2
}

/// Part 50's screen message: its lines (font 0, wrapped at `MESSAGE_WRAP`), each without its trailing spaces and
/// breaks, blank ones left out; the screen shows the first `MESSAGE_LINES`.
pub const MESSAGE_WRAP: i32 = 448;
pub const MESSAGE_LINES: usize = 3;

pub fn message_lines(f: &Frontend, text: &[u8]) -> Vec<(usize, usize)> {
    f.wrap(0, text, MESSAGE_WRAP, 0)
        .into_iter()
        .map(|(a, mut b)| {
            b = b.min(text.len());
            while b > a && matches!(text[b - 1], b' ' | b'\n') {
                b -= 1;
            }
            (a, b)
        })
        .filter(|(a, b)| b > a)
        .collect()
}

/// The six button prompts' caption cells by slot (l1, l2, r1, r2, square, cross; SPEC-0023 section 30: left-aligned
/// at the cell's x, its baseline at the cell's y), and the column their icons are stacked about (section 33).
pub const CAPTION_CELLS: [(i32, i32); 6] = [(207, 395), (207, 418), (327, 395), (327, 418), (327, 395), (327, 418)];
pub const PROMPT_ICONS_X: i32 = 295;
/// The captions' letter spacing as drawn by slot: -1 (section 30), and 0 for the Square caption, which this build
/// draws as a plain label.
pub const CAPTION_SPACING: [i32; 6] = [-1, -1, -1, -1, 0, -1];

/// SPEC-0022 Dialogue box layout on the 512 x 448 canvas: with L wrapped lines of the page
/// (font 0, wrap 410), the base line yb = 345 - 10 L; the frame (a nine-slice of the 64 x 64 box
/// sprite, key 0x19, borders 15, 28, 14, 26) at (30, yb - 41), 446 wide and 21 L + 45 high, in
/// the speaker colour at alpha 45; the name (font 0, spacing -1) at x 70 on baseline yb - 30;
/// the body (font 0) at x 50 from baseline yb, 21 per line, revealed up to the visible index;
/// the prompt row once the page is complete: the Square icon (key 0x1B) and "Next" or "Finish"
/// (font 1, spacing -1) grouped about x 384 on baseline yb + 21 L + 1.
#[allow(clippy::too_many_arguments)]
pub fn sync_textbox(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    menu: Option<Res<crate::menu_view::Menu>>,
    art: Option<ResMut<HudArt>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
    // Player 1's canvas (each player has one in split screen; with them all `single` failed and
    // no box was ever drawn there: the quit box, talks and items were open but unseen, the user's
    // report of a freeze at Quit).
    canvas: Query<(Entity, &Node), (With<HudCanvas>, With<HudOf<0>>)>,
    mut parts: Query<(&BoxPart, &mut Node, &mut ImageNode, &mut Visibility), (Without<HudCanvas>, Without<HudSprite>, Without<HudText>, Without<HudCaption>)>,
    mut cache: Local<BoxCache>,
    mut box_hits: ResMut<crate::menu_view::BoxHits>,
) {
    let _span = crate::perf::span("sync_textbox");
    box_hits.0.clear();
    let (Some(state), Some(mut art)) = (state, art) else { return };
    let Some(window) = windows.iter().next() else { return };
    let Ok((root, root_node)) = canvas.single() else { return };
    let root_at = (root_node.left, root_node.top);
    if parts.is_empty() {
        // Above the front-end pages: a card message shows over the save and load screens.
        // Each part on its own layer, the frame lowest: parts sharing one global z-index have no
        // fixed order, and the frame was sometimes drawn over the name and the prompt icon.
        for (k, part) in [BoxPart::Frame, BoxPart::Name, BoxPart::Body, BoxPart::Icon, BoxPart::Label, BoxPart::Icon2, BoxPart::Label2].into_iter().enumerate() {
            let e = commands.spawn((Node { position_type: PositionType::Absolute, ..default() }, ImageNode::default(), Visibility::Hidden, part, GlobalZIndex(1000 + k as i32))).id();
            commands.entity(root).add_child(e);
        }
        return;
    }
    let p = &state.play;
    // SPEC-0025 Card message records: a card box of the front end, else the dialogue box.
    let card = menu.as_deref().and_then(|m| m.flow.card.as_ref()).filter(|c| c.text.open);
    let (text, name, colour, prompt) = match card {
        Some(c) => {
            let prompt = if c.busy {
                Prompt::None
            } else if c.text.more() {
                Prompt::Continue(&p.box_labels.0)
            } else {
                Prompt::Choice(&c.labels[0], &c.labels[1])
            };
            (&c.text, &[][..], c.colour, prompt)
        }
        // Talk boxes set to Only the talker (report 448): another window's talk is not drawn here.
        None if p.dialogue_open && p.textbox.open && !p.menu_open && !p.talk_elsewhere() => {
            let (name, colour) = p.box_speaker();
            // SPEC-0022 Prompt row: a LevelPrompt's last page shows no "Finish" but the two
            // choices, Circle and Triangle, with the table-13 labels 0x21 "Yes" and 0x22 "No"
            // (every live call passes -1 for its labels, SPEC-0030 row 100).
            let prompt = if p.textbox.more() {
                Prompt::Continue(&p.box_labels.0)
            } else if p.textbox.choice {
                let label = |i: usize| p.labels.get(i).map_or(&[][..], |l| &l[..]);
                // A level conversation's question has its own two labels (docs/EDITOR-ROADMAP.md part 27).
                match &p.choice_labels {
                    Some((circle, triangle)) => Prompt::Choice(circle, triangle),
                    None => Prompt::Choice(label(0x21), label(0x22)),
                }
            } else {
                Prompt::Continue(&p.box_labels.1)
            };
            (&p.textbox, name, colour, prompt)
        }
        None => {
            for (_, _, _, mut vis) in &mut parts {
                *vis = Visibility::Hidden;
            }
            return;
        }
    };
    let s = (window.width() / 512.0).min(window.height() / 448.0);
    // The box is laid out on the whole window's canvas; player 1's canvas, which holds it, is
    // fitted to its own part in split screen, so the parts move by the difference.
    let px = |v: Val| if let Val::Px(p) = v { p } else { 0.0 };
    let shift = ((window.width() - 512.0 * s) / 2.0 - px(root_at.0), (window.height() - 448.0 * s) / 2.0 - px(root_at.1));
    let art_style = art.style;
    let HudArt { f, mem, .. } = &mut *art;
    let f: &Frontend = f;
    let w = p.box_words;
    let page = text.page();
    let lines = box_lines(f, &w, page);
    let l = lines.len().max(1) as i32;
    let h = f.fonts.first().map_or(21, |ft| ft.line_height());
    let layout = box_layout(&w, h, l);
    let yb = layout.yb;
    let complete = text.complete();
    let visible = text.visible();
    let frame_h = layout.frame[3] as u32;
    let frame_w = layout.frame[2] as u32;
    // A card box's prompts take the mouse (menu_view.rs `menu_mouse`): the right group is its
    // icon's button (Square for Next, Circle for the first answer), the left group Triangle.
    let right_button = match prompt {
        Prompt::Continue(_) => crate::menus::SQUARE,
        _ => crate::menus::CIRCLE,
    };
    let on_card = card.is_some();
    // The prompt groups: (icon key, label, x) for the right and the left group.
    let (right, left): (Option<(u32, &[u8], i32)>, Option<(u32, &[u8], i32)>) = match prompt {
        Prompt::None => (None, None),
        Prompt::Continue(label) => (Some((0x1B, label, w.prompt_x.1)), None),
        Prompt::Choice(first, second) => (Some((0x79, first, w.prompt_x.1)), Some((0x78, second, w.prompt_x.0))),
    };
    // Rebuild the images whose content changed.
    let wanted = vec![
        (BoxPart::Frame, hash(frame_h)),
        (BoxPart::Name, hash(name)),
        (BoxPart::Body, hash((page, visible))),
        (BoxPart::Icon, hash((right.map(|r| r.0), art_style))),
        (BoxPart::Label, hash(right.map(|r| r.1))),
        (BoxPart::Icon2, hash((left.map(|r| r.0), art_style))),
        (BoxPart::Label2, hash(left.map(|r| r.1))),
    ];
    for (part, k) in &wanted {
        if cache.key.contains(&(*part, *k)) && cache.images.contains_key(part) {
            continue;
        }
        let icon = |g: Option<(u32, &[u8], i32)>| g.and_then(|(key, _, _)| f.key(key)).and_then(|n| f.sprite_image(mem, n, 32, 32)).map(|i| (i, 0));
        let label = |g: Option<(u32, &[u8], i32)>| g.and_then(|(_, t, _)| f.text_image(mem, 1, t, -1, w.prompt_colour));
        let made = match part {
            BoxPart::Frame => f.key(0x19).and_then(|n| f.nine_slice(mem, n, frame_w, frame_h, [15, 28, 14, 26])).map(|i| (i, 0)),
            BoxPart::Name => f.text_image(mem, 0, name, -1, w.name_colour),
            BoxPart::Body => f.draw_lines(mem, 0, page, &lines, h, visible, 0, w.body_colour),
            BoxPart::Icon => icon(right),
            BoxPart::Label => label(right),
            BoxPart::Icon2 => icon(left),
            BoxPart::Label2 => label(left),
        };
        match made {
            Some((img, base)) => {
                let (iw, ih) = (img.width, img.height);
                cache.images.insert(*part, (images.add(crate::rgba_image(iw, ih, img.rgba)), iw, ih, base));
            }
            None => {
                cache.images.remove(part);
            }
        }
        cache.key.retain(|(q, _)| q != part);
        cache.key.push((*part, *k));
    }
    let py = layout.prompt_y;
    // A group's left gx = x - (tw + E/2) / 2 with E = 32; the icon is centred on (gx, y) (its
    // anchor is Medium in the spec; R-0018) and the text sits at gx + E/2.
    let group = |g: Option<(u32, &[u8], i32)>| {
        g.map(|(_, label, x)| {
            let tw = f.fonts.get(1).map_or(0, |ft| ft.measure(label, -1));
            let th = f.fonts.get(1).and_then(|ft| label.iter().rev().find_map(|&c| ft.glyph(c))).map_or(0, |g| g.height as i32);
            (prompt_group(x, tw), th, !label.is_empty())
        })
    };
    let (gr, gl) = (group(right), group(left));

    for (part, mut node, mut image, mut vis) in &mut parts {
        let Some((handle, iw, ih, base)) = cache.images.get(part) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let half = PROMPT_ICON / 2;
        let (x, y, show) = match (part, gr, gl) {
            (BoxPart::Frame, _, _) => (layout.frame[0], layout.frame[1], true),
            (BoxPart::Name, _, _) => (w.anchor + w.margin, yb - w.margin - h / 2 - base, !name.is_empty()),
            (BoxPart::Body, _, _) => (w.anchor, yb - base, true),
            (BoxPart::Icon, Some((gx, _, _)), _) | (BoxPart::Icon2, _, Some((gx, _, _))) => (gx - half, py - half, complete),
            (BoxPart::Label, Some((gx, th, any)), _) | (BoxPart::Label2, _, Some((gx, th, any))) => (gx + half, py + half - th / 2 - base, complete && any),
            _ => (0, 0, false),
        };
        *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
        if show && on_card {
            match part {
                BoxPart::Icon | BoxPart::Label => box_hits.0.push(([x as f32, y as f32, *iw as f32, *ih as f32], right_button)),
                BoxPart::Icon2 | BoxPart::Label2 => box_hits.0.push(([x as f32, y as f32, *iw as f32, *ih as f32], crate::menus::TRIANGLE)),
                _ => {}
            }
        }
        node.left = Val::Px(x as f32 * s + shift.0);
        node.top = Val::Px(y as f32 * s + shift.1);
        node.width = Val::Px(*iw as f32 * s);
        node.height = Val::Px(*ih as f32 * s);
        image.image = handle.clone();
        image.color = match part {
            BoxPart::Frame => Color::srgba(colour[0] as f32 / 128.0, colour[1] as f32 / 128.0, colour[2] as f32 / 128.0, if on_card { 1.0 } else { 45.0 / 128.0 }),
            _ => Color::WHITE,
        };
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_spinner_turns_every_second_pass() {
        // SPEC-0023 section 35 test vector: frame 0 on passes 0 and 1, frame 1 on 2 and 3, frame 9 on 18 and 19,
        // frame 0 again on pass 20 (S 0, N 10, restart, D 2); a hidden spinner stays where it stopped.
        let anim = [0, 10, 0, 1, 0, 2];
        let mut st = [0, 0, 0, 1];
        let mut shown = Vec::new();
        for _ in 0..21 {
            shown.push(st[0]);
            super::spinner_steps(&mut st, anim, 1);
        }
        assert_eq!((shown[0], shown[1], shown[2], shown[3], shown[18], shown[19], shown[20]), (0, 0, 1, 1, 9, 9, 0));
        let at = st;
        super::spinner_steps(&mut st, anim, 0);
        assert_eq!(st, at);
    }

    use super::*;

    #[test]
    fn a_mote_cells_count_text_shows_only_for_an_owned_selection() {
        let mut counts = [0i32; 14];
        counts[3] = 2;
        // The cell highlight (argument 3) follows the selection alone.
        assert!(mote_selected(3, 3, &counts));
        assert!(mote_selected(4, 4, &counts));
        // The count text (argument 103) needs the selected Mote owned.
        assert!(mote_selected(103, 3, &counts));
        assert!(!mote_selected(104, 4, &counts));
        assert!(!mote_selected(103, 4, &counts));
        assert!(mote_selected(255, 255, &counts));
        assert!(!mote_selected(255, 3, &counts));
    }
}
