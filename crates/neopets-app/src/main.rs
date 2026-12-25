// A release (docs/RELEASE.md, scripts/package.py builds with the `gui` feature) is a windowed
// program: no console window opens beside the game. Builds without it keep the console for
// the scripts and traces.
#![cfg_attr(all(windows, feature = "gui"), windows_subsystem = "windows")]

mod archive_view;
mod bindings;
mod chat;
mod coop;
mod lock_arrow;
mod hero_colour;
mod net;
mod button_style;
mod controls_page;
mod character;
mod controls;
mod debug_tools;
mod item_gallery;
mod dev_menu;
mod dev_spawn;
mod emulator;
mod stage_view;
mod story_run;
mod states_menu;
mod ui_fit;
mod display;
mod input_display;
mod speedrun;
mod report_send;
mod mod_manager;
mod draw_order;
mod envs;
mod perf;
mod ground_shade;
mod prepass_normals;
mod scene_merge;
mod debris_view;
mod effect_view;
mod foliage_view;
mod ground_tex;
mod fast_lit;
mod godrays;
mod water_reflect;
mod gpu_skin;
mod ui_lazy;
mod graphics;
mod haze;
mod pass1;
mod fade_view;
mod shadow_view;
mod orbit;
mod pattern;
mod audio_view;
mod hud_view;
mod export_save;
mod import_save;
mod book_view;
mod menu_view;
mod pick_view;
mod menus;
mod cloud_fx;
mod cloud_view;
mod storm_arena;
mod movie_view;
mod placeholder;
mod sign_text;
mod setup;
mod win_shell;
mod play;
mod level_editor;
mod level_add;
mod asset_pics;
mod added_view;
mod sign_view;
mod quest_view;
mod race_view;
mod score_view;
mod level_tools;
mod script_info;
mod level_balance;
mod mcp;
mod thing_names;
mod level_op;
mod text_fit;
mod map_shot;
mod ai_pics;
mod quest_outline;
mod level_report;
mod world_tests;
mod templates;
mod level_interior;
mod story_notes;
mod talk_outline;
mod proposal;
mod quest_map;
mod game_quests;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use controls::{Browser, movement};
use neopets_data::archive::ArchiveIndex;
use neopets_data::{Disc, iso_path};
use neopets_sim::{FixedStep, PlayerInput, Simulation};
use orbit::Orbit;

/// Play mode's world and hero: the new-game exterior (SPEC-0006 Default start) and Tor's first
/// outfit.
const PLAY_PACK: u32 = 909;
const PLAY_OUTFIT: u32 = 504;

/// The clean side's own save file (SPEC-0025 Summary and Clean-side mapping of the card jobs):
/// one file of eight 0x3100-byte slots (the original has four; a four-slot 0xC400-byte file
/// still loads), kept under private/ (never committed).
const SAVE_FILE: &str = "private/saves/savegame.bin";

/// The save scan's read: the file when it exists and is the eight- or four-slot size.
/// SPEC-0034 test vectors 70 to 72: one node of a definition run alone with every draw at its
/// midpoint, at the origin with an identity frame.
fn check_effects(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    use neopets_sim::effect::*;
    let bytes = index.read(disc, neopets_data::effect::RESOURCE)?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
    let range = neopets_data::effect::table_in_chain(&bytes, &chain.chunks).ok_or("no effect table")?;
    let table = EffectTable::parse(&bytes[range.clone()])?;
    // SPEC-0034 2.1: the 50 child chunks; the save point's ray models (children 8 and 9) against
    // resource-9 models 8 and 9, by part count and height.
    let size = |m: &neopets_data::model::ModelData| {
        let ys = m.parts.iter().flat_map(|p| p.positions.iter().map(|q| q[1]));
        let (lo, hi) = ys.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
        format!("{} parts, y {lo:.2} to {hi:.2}", m.parts.len())
    };
    println!("Effect child chunks: {}", table.child_chunks.len());
    // SPEC-0004 Which models carry animated materials: 4 of the 38 container models scroll
    // (roles 2, 30, 31 and 33) and 9 of the 50 children use scrolled or flipbook materials.
    let animated = |m: &neopets_data::model::ModelData| m.parts.iter().any(|p| p.scroll.is_some() || p.flipbook.is_some());
    let roles: Vec<u16> = (0..38u16).filter(|&r| neopets_data::model::build_roles(&bytes, &chain.chunks, None, Some(&[r])).is_ok_and(|m| animated(&m))).collect();
    let kids: Vec<usize> = (0..table.child_chunks.len()).filter(|&k| neopets_data::model::build_child(&bytes, &chain.chunks, range.start + table.child_chunks[k]).is_ok_and(|m| animated(&m))).collect();
    println!("Animated effect models: container roles {roles:?}; child chunks {kids:?}");
    for k in [8usize, 9] {
        let child = table.child_chunks.get(k).map(|&o| neopets_data::model::build_child(&bytes, &chain.chunks, range.start + o).map(|m| size(&m)));
        let role = neopets_data::model::build_roles(&bytes, &chain.chunks, None, Some(&[k as u16])).map(|m| size(&m));
        println!("  model {k}: child chunk {child:?}; resource-9 model {role:?}");
    }
    println!("Effect table: {} definitions, {} nodes; id 101 -> {:?}, 159 -> {:?}, 1201 -> {:?}, 938 -> {:?}, 4007 -> {:?}, 162 -> {:?}", table.definitions.len(), table.nodes.len(), table.find(101), table.find(159), table.find(1201), table.find(938), table.find(4007), table.find(162));
    // SPEC-0034 4.5 / SPEC-0046: light-emitter records, the definitions using one, and the
    // point lights effect 1300 publishes after 60 ticks.
    let lit = table.definitions.iter().filter(|d| d.nodes.iter().any(|&n| table.a[table.nodes[n].a].light)).count();
    let with_material = table.nodes.iter().filter(|n| table.a[n.a].light && n.material.is_some()).count();
    let light_nodes = table.nodes.iter().filter(|n| table.a[n.a].light).count();
    println!("Light emitters: {} A records, {lit} definitions, {light_nodes} nodes ({with_material} with a material)", table.a.iter().filter(|a| a.light).count());
    for id in [1300, 2202, 4012] {
        let mut fx = Effects::new();
        let h = fx.add_object(EffectObject::new(&table, id, [0.0; 3], IDENTITY));
        fx.update(&table, h, None, &mut Midpoint);
        for _ in 0..60 {
            fx.tick(&table, &mut Midpoint);
        }
        let l = fx.lights(&table);
        let first = l.first().map(|e| format!("colour ({:.1}, {:.1}, {:.1}) strength {:.3} radius {:.3}", e.colour[0], e.colour[1], e.colour[2], e.strength, e.radius));
        println!("  effect {id} after 60 ticks: {} listed lights, first {first:?}", l.len());
    }
    // The bars' loss effects (SPEC-0023 section 3): started as the loss step starts them, the
    // spawners and particles live after each tick count.
    // NEOPETS_FX_IDS="a,b,...": more effect ids to run the same way (diagnostic).
    let extra: Vec<i32> = crate::envs::var("NEOPETS_FX_IDS").map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect()).unwrap_or_default();
    // NEOPETS_FX_IDS also dumps each extra definition's gates and emitters (diagnostic).
    for &id in &extra {
        let Some(d) = table.find(id) else { continue };
        let def = &table.definitions[d];
        println!("  definition {id}: threshold {} cull {} cone {} multi {} scale {}", def.threshold, def.cull, def.cone, def.multi, def.scale);
        for &n in &def.nodes {
            let node = &table.nodes[n];
            let a = &table.a[node.a];
            println!("    node {n}: rates {:?} thresholds {:?} B {:?} gate {} size {:?} per_burst {} period {} cycles {} life {} looped {} material {:?} child {} (byte {:#x}) factors {:?} ring {} fill {} preset {} birth {} transform {:?} c {:?}", a.size_rates, a.thresholds, table.b[node.b], a.gate, a.size, a.per_burst, a.period, a.cycles, a.life, a.looped, node.material, node.child, node.child_gate, node.factors, node.ring, node.ring_fill, node.preset, a.birth_mode, node.transform, table.c[node.c]);
        }
    }
    for id in [0xFA2, 0xFA3].into_iter().chain(extra) {
        let mut fx = Effects::new();
        let h = fx.add_object(EffectObject::new(&table, id, [0.0; 3], IDENTITY));
        fx.update(&table, h, None, &mut Midpoint);
        let mut seen = Vec::new();
        for t in 1..=1200 {
            fx.tick(&table, &mut Midpoint);
            if matches!(t, 1 | 10 | 30 | 60 | 120 | 300 | 600 | 1200) {
                let size = fx.particles.iter().flatten().map(|p| p.size[0]).fold(0.0f32, f32::max);
                seen.push(format!("t{t}: {} spawners {} particles, largest size {size:.2}", fx.live_spawners(), fx.live_particles()));
            }
        }
        println!("  loss effect {id:#x} (definition {:?}): {}", table.find(id), seen.join(", "));
    }
    for (id, node, ticks) in [(1201, 414usize, 300u32), (159, 1371, 370), (400, 446, 70)] {
        let mut t = table.clone();
        let Some(d) = t.find(id) else { continue };
        t.definitions[d].nodes = vec![node];
        let n = &t.nodes[node];
        println!("Vector: id {id} node {node} (A {}, B {}, C {})", n.a, n.b, n.c);
        if crate::envs::var_os("NEOPETS_EFFECT_DUMP").is_some() {
            println!("  B {:?}
  A rates {:?} thresholds {:?} size {:?}", t.b[n.b], t.a[n.a].size_rates, t.a[n.a].thresholds, t.a[n.a].size);
        }
        let mut fx = Effects::new();
        let h = fx.add_object(EffectObject::new(&t, id, [0.0; 3], IDENTITY));
        fx.update(&t, h, None, &mut Midpoint);
        let first = |fx: &Effects| fx.particles.iter().flatten().next().cloned();
        let mut bursts = Vec::new();
        let mut last = 0;
        for tick in 1..=ticks {
            let before = fx.spawners.iter().flatten().map(|s| s.bursts).sum::<u32>();
            fx.tick(&t, &mut Midpoint);
            let after = fx.spawners.iter().flatten().map(|s| s.bursts).sum::<u32>();
            if after > before && bursts.len() < 5 {
                bursts.push(tick);
            }
            if [1, 30, 31, 32, 60, 61, 240].contains(&tick) {
                if let Some(p) = first(&fx) {
                    println!("  tick {tick}: P ({:.4}, {:.4}, {:.4}) v ({:.4}, {:.4}, {:.4}) colour {:?} bytes {:?} size {:.4} half {:?} elapsed {:.4}", p.position[0], p.position[1], p.position[2], p.velocity[0], p.velocity[1], p.velocity[2], p.colour.map(|c| (c * 10000.0).round() / 10000.0), p.bytes(), p.size[0], p.half.map(|h| (h * 10000.0).round() / 10000.0), p.elapsed);
                }
            }
            if fx.live_particles() > 0 {
                last = tick;
            }
            if tick == ticks {
                println!("  bursts on ticks {bursts:?}; live {} particles, {} spawners at tick {tick}; last live tick {last}", fx.live_particles(), fx.live_spawners());
            }
        }
    }
    Ok(())
}

/// A level script's `load N` (docs/EDITOR-ROADMAP.md part 91; level_editor.rs): slot N of the test save file, loaded
/// on the next play frame as the Load page loads it.
pub(crate) static SCRIPT_LOAD: std::sync::Mutex<Option<usize>> = std::sync::Mutex::new(None);

fn read_save(path: &str) -> Option<neopets_sim::save::SaveFile> {
    std::fs::read(path).ok().and_then(|b| neopets_sim::save::SaveFile::parse(&b).ok())
}

/// The save file's path: SAVE_FILE, or NEOPETS_SAVE_FILE (diagnostic, so a test file can be
/// used without touching the player's saves).
fn save_file() -> String {
    crate::envs::var("NEOPETS_SAVE_FILE").unwrap_or_else(|_| SAVE_FILE.to_string())
}

/// Where a joiner's save screen reads and writes while it follows the host's game online: a
/// file of its own (the host's game saved over the joiner's own slots before; the user's
/// request to protect them). NEOPETS_COOP_SAVE_FILE (diagnostic) in its place.
const COOP_SAVE_FILE: &str = "private/saves/coop-savegame.bin";

/// The save screen's file: the co-op one while following a host, else the player's own.
fn save_file_for(following: bool) -> String {
    if following { crate::envs::var("NEOPETS_COOP_SAVE_FILE").unwrap_or_else(|_| COOP_SAVE_FILE.to_string()) } else { save_file() }
}

fn write_save(path: &str, file: &neopets_sim::save::SaveFile) -> Result<(), String> {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, file.to_bytes()).map_err(|e| e.to_string())
}

/// The save's date text from the system clock, in UTC: the console's time-zone and
/// daylight-saving offset have no counterpart here (a deviation; the original converts its
/// real-time clock to local time).
fn save_date() -> Vec<u8> {
    let (year, month, day, hour, minute, _) = clock(0);
    neopets_sim::save::date_text(month, day, year, hour, minute).into_bytes()
}

/// The system clock's year, month, day, hour, minute and second, `ahead` seconds east of UTC.
fn clock(ahead: i64) -> (u32, u32, u32, u32, u32, u32) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64 + ahead;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (proleptic Gregorian).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + (month <= 2) as i64;
    (year as u32, month as u32, day as u32, (rem / 3600) as u32, (rem % 3600 / 60) as u32, (rem % 60) as u32)
}

/// A 16-bit PCM WAV file image.
fn wav(pcm: &[i16], channels: u16, rate: u32) -> Vec<u8> {
    let data = pcm.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + data as usize);
    w.extend(b"RIFF");
    w.extend((36 + data).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(channels.to_le_bytes());
    w.extend(rate.to_le_bytes());
    w.extend((rate * 2 * channels as u32).to_le_bytes());
    w.extend((2 * channels).to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(data.to_le_bytes());
    for v in pcm {
        w.extend(v.to_le_bytes());
    }
    w
}

/// SPEC-0025 Loading: the game rebuilt in the slot's worlds and the slot applied. Key B (the
/// exterior) becomes the current world and key A (the transition) is put in T; with neither
/// found the current world is kept. The original posts the two loads and applies the slot over
/// the live objects instead of rebuilding them (a simplification here); key C is not read.
fn load_game(archive: &mut Archive, old: &play::Play, slot: &neopets_sim::save::Slot) -> Result<play::Play, String> {
    let Archive { disc, index } = archive;
    load_game_from(disc, index, old, slot)
}

fn load_game_from(disc: &mut Disc, index: &ArchiveIndex, old: &play::Play, slot: &neopets_sim::save::Slot) -> Result<play::Play, String> {
    load_game_with(disc, index, old, slot, None)
}

/// `load_game_from` with the level progress to play by: a joiner's, the host's (docs/EDITOR-ROADMAP.md part 57: sent
/// with its welcome), else the one kept with the save.
fn load_game_with(disc: &mut Disc, index: &ArchiveIndex, old: &play::Play, slot: &neopets_sim::save::Slot, progress: Option<neopets_sim::level_edit::Progress>) -> Result<play::Play, String> {
    let (keys, ids) = &old.world_keys;
    let pack_of = |k: usize| {
        let key = slot.key(k);
        if key < 0 {
            return None;
        }
        keys.get(neopets_sim::save::reverse(ids, key as u32)).copied()
    };
    let (t, e) = (pack_of(0), pack_of(1));
    // A load made in one of the user's worlds (it isn't on the disc; part 104: a save in a user's interior loaded
    // there) starts from the game's first world: the progress below takes the hero back into the user's world.
    let here = if (old.world.pack as usize) < index.len() { old.world.pack } else { PLAY_PACK };
    let current = e.or(t).unwrap_or(here);
    if crate::envs::var_os("NEOPETS_TRACE_BIND").is_some() {
        println!("      save load: keys {} and {}, T {t:?}, E {e:?}", slot.key(0), slot.key(1));
    }
    // SPEC-0026 Load game and SPEC-0025 Loading: the slot's progress flags are restored first,
    // then T and E load and each runs its Init at load completion, so both Inits see the saved
    // flags (before, E's Init ran with a new game's flags and T's never ran, so the road
    // module of 691 never loaded its bandits).
    let saved: Vec<u16> = (0..neopets_sim::save::FLAGS).filter(|&n| slot.flag(n)).collect();
    // The slot's items are restored before the Inits as well (SPEC-0025 Loading steps 7 and 8
    // come before the posted loads complete; report 290).
    let mut play = play::Play::load_saved(disc, index, current, PLAY_OUTFIT, &saved, Some(slot))?;
    if let Some(t) = t.filter(|&t| t != current && play.other.as_ref().is_none_or(|o| o.pack != t)) {
        play.load_other(disc, index, t)?;
    }
    // Flags the Inits set themselves (not the new-game marker 707) outlive the slot's restore.
    let by_init: Vec<u16> = play.state.flags.iter().copied().filter(|&f| f != 707 && !slot.flag(f)).collect();
    // The hero and the characters are drawn again from the new game (its hero may be the
    // other one, and its character ids start again).
    play.generation = old.generation + 1;
    play.cheats = old.cheats;
    play.snapshot = Some(slot.clone());
    play.apply_slot(slot);
    for f in by_init {
        play.state.flags.insert(f);
    }
    // The level editor's quests kept with this save (play/quests.rs), and the user's world it was saved in (a joiner's
    // welcome brings the host's: only a welcome passes it).
    let welcome = progress.is_some();
    play.progress = match progress {
        Some(p) => p,
        None => {
            let p = play::quests::progress_for(&save_file(), slot);
            if p.is_empty() { play::quests::progress_for(&save_file_for(true), slot) } else { p }
        }
    };
    // The once-per-area items gained in the user's worlds, kept with the progress (part 48).
    play.once_from_progress();
    play.return_to_user_world(welcome);
    if let Some(trip) = play.land_trip.take() {
        play = land(disc, index, &play, trip)?;
    }
    Ok(play)
}

/// The world teardown of Quit (SPEC-0026 Quit teardown; SPEC-0035 Behavior 2, state 7): both
/// world slots, both heroes, the sound and the world state are replaced by a new game's (909
/// in E with its Init; SPEC-0006 a new game), so a later New Game starts fresh and no session
/// snapshot (pending flag) is kept. The options block belongs to the front end and stays.
/// The developer menu's warp: a new game state in world pack `pack`, whose Init runs with the
/// current story flags, keeping the session (items, Neopoints, maps and collected treasures,
/// the transition map, books, both heroes' pools, the equipment, the active hero, the options
/// and the cheats). A test tool of this build; the original has no such travel.
fn warp(disc: &mut Disc, index: &ArchiveIndex, old: &play::Play, pack: u32) -> Result<play::Play, String> {
    let flags: Vec<u16> = old.state.flags.iter().copied().collect();
    let mut play = play::Play::load_with_flags(disc, index, pack, PLAY_OUTFIT, &flags)?;
    carry_over(old, &mut play);
    Ok(play)
}

/// A trip into one of the user's worlds built on a disc world's land (`base PACK`, docs/EDITOR-ROADMAP.md part 26):
/// the land loaded as a warp loads a world (the game carried over), but with no script of its own
/// (`Play::load_land`), then the user's world put on it (`enter_land`).
fn land(disc: &mut Disc, index: &ArchiveIndex, old: &play::Play, trip: play::quests::LandTrip) -> Result<play::Play, String> {
    let flags: Vec<u16> = old.state.flags.iter().copied().collect();
    let mut play = play::Play::load_land(disc, index, trip.base, PLAY_OUTFIT, &flags, trip.user)?;
    carry_over(old, &mut play);
    play.enter_land(trip.user, trip.point, trip.at);
    Ok(play)
}

/// The game carried from one world's Play to the next one's (a warp or a land trip).
fn carry_over(old: &play::Play, play: &mut play::Play) {
    let s = &old.state;
    play.state.items = s.items.clone();
    play.state.neopoints = s.neopoints;
    play.state.maps = s.maps.clone();
    play.state.collected = s.collected.clone();
    play.state.transition_map = s.transition_map;
    play.equipment = old.equipment.clone();
    play.books = old.books;
    if old.hero_index != play.hero_index {
        play.trace_select_hero(old.hero_index);
    }
    play.player.hero_max = old.player.hero_max;
    play.player.hero_hp = old.player.hero_hp;
    play.player.hero_mp_max = old.player.hero_mp_max;
    play.player.hero_mp = old.player.hero_mp;
    play.generation = old.generation + 1;
    play.options = old.options;
    play.cheats = old.cheats;
    play.progress = old.progress.clone();
    play.carry_once(old);
    play.carry_house(old);
}

/// Developer menu boss fight: a new game in the boss's world with its start flags (the stage
/// rows of its start index and its walkthrough flags), then the stage grants, gear and placement.
fn boss_fight(disc: &mut Disc, index: &ArchiveIndex, old: &play::Play, b: &play::BossStart) -> Result<play::Play, String> {
    let flags = old.boss_flags(b);
    let mut play = play::Play::load_with_flags(disc, index, b.pack, PLAY_OUTFIT, &flags)?;
    play.generation = old.generation + 1;
    play.options = old.options;
    play.cheats = old.cheats;
    play.boss_setup(b);
    Ok(play)
}

fn new_game(disc: &mut Disc, index: &ArchiveIndex, old: &play::Play) -> Result<play::Play, String> {
    let mut play = play::Play::load(disc, index, PLAY_PACK, PLAY_OUTFIT)?;
    play.generation = old.generation + 1;
    play.options = old.options;
    play.cheats = old.cheats;
    Ok(play)
}

/// Play mode was asked for, in this world pack (`--pack`, default 909).
#[derive(Resource)]
struct PlayRequest(u32, Option<[f32; 2]>, Vec<u16>, bool, Vec<u16>, Option<[f32; 3]>);

/// Diagnostic: hold the stick forward at walk tilt in play mode (`--autowalk`), so screenshots
/// can show travel without a person at the controls; `--autojump` also presses Cross every 2 s.
#[derive(Resource)]
struct AutoWalk {
    jump: bool,
}

/// The play-mode hero entity; its children are the outfit's meshes.
#[derive(Component)]
pub(crate) struct HeroRoot;

#[derive(Resource)]
pub(crate) struct PlayState {
    pub(crate) play: play::Play,
    skinned: Vec<(Handle<Mesh>, usize)>,
    /// Player 1's model as drawn when recoloured (multiplayer colours, hero_colour.rs): its
    /// skinned parts are relit from it each tick (relit from the game's model, Roberta's
    /// recoloured skin, a vertex tint, went back to blue).
    coloured: Option<neopets_data::model::ModelData>,
}

/// Game logic runs a fixed 1/60 s step, one input snapshot per tick (SPEC-0007).
const GAME_TICK_HZ: u32 = 60;
/// Ticks run per rendered frame at most; the rest are dropped. The original never catches up
/// (an overlong pass slows the game), which `--original-pacing` reproduces with a cap of 1.
const MAX_CATCH_UP: u32 = 4;
/// Pixel-unit scroll (touchpads) per line-unit scroll step.
const PIXELS_PER_LINE: f32 = 40.0;

#[derive(Resource)]
struct DiscStatus(String);

/// Background loads for overworld streaming (SPEC-0006 Stream loads are asynchronous): a
/// thread with its own disc handle reads a requested pack, learns its kind, and builds its
/// scene when the buffer rule will stream it.
#[derive(Resource)]
struct Streamer {
    requests: std::sync::mpsc::Sender<(u32, bool, bool, bool)>,
    #[allow(clippy::type_complexity)]
    results: std::sync::Mutex<std::sync::mpsc::Receiver<(u32, bool, Result<(play::World, Option<neopets_data::model::ModelData>), String>)>>,
    in_flight: std::collections::HashSet<u32>,
    /// The door job's world, read and waiting for the job's fade-out.
    job_world: Option<play::World>,
    scenes: std::collections::HashMap<u32, neopets_data::model::ModelData>,
    regions: std::sync::mpsc::Sender<(u32, u8, u32, bool)>,
    #[allow(clippy::type_complexity)]
    region_results: std::sync::Mutex<std::sync::mpsc::Receiver<(u32, u8, u32, Result<RegionLoad, String>)>>,
    /// Region loads sent and not yet received.
    regions_out: usize,
}

type RegionCharacter = (
    neopets_data::region::Placement,
    neopets_data::model::ModelData,
    character::HeroAnim,
    Option<neopets_data::monster::Row>,
    Option<neopets_data::monster::Tuning>,
);

/// A loaded region: its characters and its kind-8 item points.
type RegionLoad = (Vec<RegionCharacter>, Vec<neopets_data::region::ItemPoint>);

/// Read a region resource and build each placed character, and each summon-reserved record (its
/// summon byte set; kept by the host for spawn by key). Records with no position that are not
/// reserved are left out.
fn load_region(disc: &mut Disc, index: &ArchiveIndex, table: &neopets_data::monster::MonsterTable, region: u32, skin_override: bool) -> Result<RegionLoad, String> {
    let file = index.read(disc, region)?;
    let chain = neopets_data::resource::walk_chunks(&file, None)?;
    // A world pack's own characters are its embedded region: the chain inside its type-32
    // chunk, with offsets relative to that chunk's payload.
    let (bytes, chunks) = match chain.chunks.iter().find(|c| c.kind == neopets_data::region::EMBEDDED) {
        Some(c) if chain.chunks.first().is_some_and(|f| f.kind == 31) => {
            let payload = file[c.payload.clone()].to_vec();
            let nested = neopets_data::resource::walk_chunks(&payload, None)?;
            (payload, nested.chunks)
        }
        _ if chain.chunks.first().is_some_and(|f| f.kind == 31) => return Ok((Vec::new(), Vec::new())),
        _ => (file, chain.chunks),
    };
    let r = neopets_data::region::Region::of(&bytes, &chunks);
    let lists = std::sync::Arc::new(r.records.effect_lists.clone());
    let mut out = Vec::new();
    for pl in r.records.placements.iter().filter(|p| p.summon || p.position != [0.0; 3]) {
        match archive_view::region_character(disc, index, &bytes, &r, pl, skin_override) {
            Ok((model, mut anim)) => {
                anim.set_effect_lists(lists.clone());
                out.push((pl.clone(), model, anim, table.row(pl.monster_type, pl.variant), table.tuning(pl.monster_type, pl.variant)))
            }
            Err(e) => eprintln!("Region {region}, {:?}: {e}", pl.name),
        }
    }
    Ok((out, r.records.items))
}

impl Streamer {
    fn start(mut disc: Disc, index: neopets_data::archive::ArchiveIndex, boot: neopets_data::travel::BootTravel) -> Self {
        // A second handle for the region loader.
        let second = disc.reopen();
        let region_index = index.clone();
        let (requests, jobs) = std::sync::mpsc::channel::<(u32, bool, bool, bool)>();
        let (done, results) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // Each request: the pack, whether transitions (true) or other kinds (false) stream
            // now, whether streaming is possible at all, and whether a door job asked for it
            // (its scene is always built).
            for (pack, transitions_stream, any, job) in jobs {
                let result = play::World::load(&mut disc, &index, &boot, pack).and_then(|(world, bytes)| {
                    let streams = any && ((world.kind == neopets_data::travel::Kind::Transition) == transitions_stream)
                        && world.kind != neopets_data::travel::Kind::Interior;
                    let scene = if streams || job {
                        let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
                        archive_view::world_scene(&mut disc, &index, pack, &bytes, &chain.chunks, false, 0)?
                    } else {
                        None
                    };
                    Ok((world, scene))
                });
                if done.send((pack, job, result)).is_err() {
                    break;
                }
            }
        });
        // Each job: pack, block slot, region and the block's colour override (its draw mask).
        let (regions, region_jobs) = std::sync::mpsc::channel::<(u32, u8, u32, bool)>();
        let (region_done, region_results) = std::sync::mpsc::channel();
        if let Ok(mut disc) = second {
            std::thread::spawn(move || {
                // The monster table (SPEC-0029 section 4), read once.
                let table = match (region_index.read(&mut disc, 530), region_index.read(&mut disc, 531)) {
                    (Ok(a), Ok(b)) => neopets_data::monster::MonsterTable::parse(&a, &b).unwrap_or_default(),
                    _ => Default::default(),
                };
                for (pack, slot, region, skin_override) in region_jobs {
                    let result = load_region(&mut disc, &region_index, &table, region, skin_override);
                    if region_done.send((pack, slot, region, result)).is_err() {
                        break;
                    }
                }
            });
        }
        Self {
            requests,
            results: std::sync::Mutex::new(results),
            in_flight: Default::default(),
            scenes: Default::default(),
            job_world: None,
            regions,
            region_results: std::sync::Mutex::new(region_results),
            regions_out: 0,
        }
    }

    /// Send the pending step's and the door job's requests, install finished loads; returns a
    /// line per finished load.
    fn pump(&mut self, p: &mut play::Play) -> Vec<String> {
        let buffer = p.world.buffer;
        let transitions = buffer == neopets_sim::travel::Buffer::Exterior;
        let any = buffer != neopets_sim::travel::Buffer::Interior;
        if let Some(pack) = p.wanted.take() {
            if self.in_flight.insert(pack) {
                let _ = self.requests.send((pack, transitions, any, false));
            }
        }
        if let Some(pack) = p.job_pack().filter(|&k| self.job_world.as_ref().is_none_or(|w| w.pack != k)) {
            if self.in_flight.insert(pack) {
                let _ = self.requests.send((pack, transitions, any, true));
            }
        }
        let wanted: Vec<_> = p.region_wanted.drain(..).collect();
        for (pack, slot, region) in wanted {
            if self.regions.send((pack, slot, region, p.skin_override_for(pack, slot))).is_ok() {
                self.regions_out += 1;
            }
        }
        let mut log = Vec::new();
        let regions: Vec<_> = self.region_results.lock().map(|r| r.try_iter().collect()).unwrap_or_default();
        for (pack, slot, region, result) in regions {
            self.regions_out = self.regions_out.saturating_sub(1);
            match result {
                Ok((list, items)) => {
                    let names: Vec<String> = list.iter().map(|c| c.0.name.clone()).collect();
                    log.push(format!("region {region} for slot {slot} of {pack} on tick {}: {names:?}, {} item points", p.ticks, items.len()));
                    p.add_characters(pack, slot, region, list, items);
                    // The script entity number each one took (None: not a placement the world's
                    // entity table names).
                    let ents: Vec<(String, Option<usize>)> = p.characters.iter().filter(|c| c.pack == pack && c.slot == slot).map(|c| (c.name.clone(), c.entity)).collect();
                    log.push(format!("  entities of region {region} in slot {slot}: {ents:?}"));
                }
                Err(e) => log.push(format!("region {region} failed: {e}")),
            }
        }
        p.loads_out = self.regions_out;
        let finished: Vec<_> = self.results.lock().map(|r| r.try_iter().collect()).unwrap_or_default();
        for (pack, job, result) in finished {
            self.in_flight.remove(&pack);
            match result {
                Ok((world, scene)) => {
                    log.push(format!("loaded {pack} on tick {} ({:?}, scene {}, door request {job})", p.ticks, world.kind, scene.is_some()));
                    if let Some(scene) = scene {
                        self.scenes.insert(pack, scene);
                    }
                    // A load of the job's pack finishes the job, whichever request read it.
                    if p.job_pack() == Some(pack) {
                        self.job_world = Some(world);
                    } else {
                        p.install(world);
                    }
                }
                Err(e) => log.push(format!("load of {pack} failed: {e}")),
            }
        }
        // The job's world comes in once the job's fade-out is over.
        if let Some(world) = self.job_world.take() {
            if p.job_pack() != Some(world.pack) {
                p.install(world);
            } else if p.job_ready() {
                log.push(format!("made current on tick {}", p.ticks));
                p.finish_job(world);
            } else {
                self.job_world = Some(world);
            }
        }
        log
    }
}

/// Send the pending step's request to the loader and install finished loads.
fn stream_worlds(play: Option<ResMut<PlayState>>, streamer: Option<ResMut<Streamer>>, menu: Option<Res<menu_view::Menu>>) {
    let _span = crate::perf::span("stream_worlds");
    let (Some(mut state), Some(mut streamer)) = (play, streamer) else { return };
    // The main menu with nothing behind it (the user's request of 2026-12-07: "I even see that
    // it loads in the characters too"): the start world's characters and its neighbours wait
    // until a game is under the pages (`menus::Flow::game_on`); their requests stay queued.
    if menu.as_deref().is_some_and(|m| !m.flow.game_on) {
        return;
    }
    for line in streamer.pump(&mut state.play) {
        info!("{line}");
    }
}

/// The opened disc and its archive index, present only when the ISO validated.
#[derive(Resource)]
pub(crate) struct Archive {
    pub(crate) disc: Disc,
    pub(crate) index: ArchiveIndex,
}

/// World height of the texture quad; its width follows the texture's aspect ratio.
const QUAD_HEIGHT: f32 = 4.0;

#[derive(Component)]
struct TextureQuad;

/// The diagnostic grid and axes, hidden while a model is shown.
#[derive(Component)]
struct DiagnosticGrid;

/// Every entity spawned for the current model, despawned when the selection changes.
#[derive(Component)]
struct ModelPart;

/// The selected resource's model, and whether the viewer shows it or the texture quad.
#[derive(Resource, Default)]
struct ModelView {
    data: Option<neopets_data::model::ModelData>,
    show_model: bool,
    dirty: bool,
    /// Meshes of skinned parts (layout A) and their part index, for per-frame skinning.
    skinned: Vec<(Handle<Mesh>, usize)>,
    hero: Option<character::HeroAnim>,
}

impl ModelView {
    fn showing(&self) -> bool {
        self.show_model && self.data.is_some()
    }
}

/// Decoded textures of the selected resource, and which one the quad shows.
#[derive(Resource, Default)]
struct TextureView {
    images: Vec<(String, neopets_data::texture::Image)>,
    current: usize,
    dirty: bool,
}

pub(crate) fn rgba_image(width: u32, height: u32, rgba: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// Summary text for the last resource described, so the disc is read once per selection.
#[derive(Resource, Default)]
struct BrowserView {
    shown: Option<u32>,
    text: String,
}

/// Host side of the input -> sim -> render loop. All game logic stays in neopets-sim.
#[derive(Resource)]
struct SimDriver {
    sim: Simulation,
    clock: FixedStep,
    input: PlayerInput,
    last_ticks: u32,
}

#[derive(Component)]
struct Hud;

/// Whether the HUD starts hidden (`--hide-hud`); Tab toggles it afterwards.
#[derive(Resource)]
struct HudHidden(bool);

#[derive(Component)]
struct SimText;

#[derive(Component)]
struct BrowserText;

/// The graphics API on Windows: Vulkan, with DX12 as the fallback, unless WGPU_BACKEND names one.
/// Measured on the user's laptop (RX 6700S; performance passes of 2026-11-12, views 24, 25, 27
/// and 29 at 1920 x 1080, vsync off):
/// - With the display on the RX 6700S (Armoury Crate GPU mode Ultimate): Vulkan 4.6 to 5.9 ms a
///   frame (World shadows 5.2 to 6.5), DX12 9.5 to 13.7 (World shadows 17.7 to 22.1).
/// - With the display on the integrated GPU (Standard or Optimized), Vulkan's present copies
///   every frame across (about 6.5 ms at 1920 x 1080), and DX12 was 1 to 3 ms faster there
///   with World shadows off, slower with them on.
/// On DX12 wgpu lacks buffer binding arrays, so Bevy cannot draw the standard material
/// bindless: each of the world's 300 to 400 materials is its own batch with its own buffer
/// writes in every view. Vulkan is the better choice everywhere but that one case, so it is the
/// default; the Display page's Graphics API row (saved settings, read here at start) chooses DX12
/// instead, with Vulkan then the fallback.
fn render_settings() -> bevy::render::settings::WgpuSettings {
    use bevy::render::settings::Backends;
    let mut s = bevy::render::settings::WgpuSettings::default();
    if cfg!(target_os = "windows") && crate::envs::var_os("WGPU_BACKEND").is_none() {
        let dx12 = display::GRAPHICS_APIS[display::DisplaySettings::load().graphics_api] == "DX12";
        s.backends = Some(if dx12 { Backends::DX12 } else { Backends::VULKAN | Backends::DX12 });
    }
    s
}

fn main() {
    // A crash's message, place and backtrace are also appended to private/crash.log (with the
    // time), so a crash in a window started without a console can be read afterwards.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let trace = std::backtrace::Backtrace::force_capture();
        let text = format!("--- crash at unix time {when}, thread {thread}
{info}
{trace}
");
        if std::fs::create_dir_all("private").is_ok() {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("private/crash.log") {
                let _ = f.write_all(text.as_bytes());
            }
        }
        default_hook(info);
    }));
    // Releases (docs/RELEASE.md): the game works in its own folder whatever folder it was
    // started from, and started with no arguments (a double-click, a shortcut) it opens the game
    // at its title screen.
    setup::find_game_folder();
    // The level tools (level_tools.rs, docs/LEVEL-AI.md): --level-help, --level-new, --level-check, --level-catalog,
    // --level-script, --level-shot, --level-schema and --mcp (the MCP server, mcp.rs), each run and the program ended.
    if let Some(code) = level_tools::run() {
        std::process::exit(code);
    }
    let bare = std::env::args().len() <= 1;
    // `--setup`: the Setup screen (choose the ISO, make the shortcuts) even with a usable ISO.
    let mut setup_wanted = false;
    let mut args = std::env::args().skip(1).peekable();
    let mut explicit = None;
    let mut smoke_test = false;
    let mut screenshot = None;
    let mut hide_hud = false;
    // `--no-mods`: every mod off for this run (mod_manager.rs; the choices are kept).
    let mut no_mods = false;
    // `--show-info`: in play, start with the developer info panel shown (F6 toggles it).
    let mut show_info = false;
    let mut catch_up = MAX_CATCH_UP;
    let mut play_mode = false;
    let mut goal_start = None;
    let mut play_pack = PLAY_PACK;
    let mut autowalk = None;
    let mut shot_at = 4.0f32;
    let mut start_resource = 0u32;
    let mut trace: Option<u64> = None;
    let mut trace_to: Option<[f32; 2]> = None;
    let mut flags: Vec<u16> = Vec::new();
    let mut look: Option<[f32; 2]> = None;
    let mut seed: Option<u32> = None;
    let mut give: Vec<u16> = Vec::new();
    // `--guard`: the fight trace holds L1 (the shield guard) while it is close to its enemy.
    let mut guard = false;
    // `--save-test`: at the end of a trace, save slot 0 to private/saves/trace.bin, read it back
    // and load it into a rebuilt game.
    let mut save_test = false;
    let mut import_save: Option<Option<std::path::PathBuf>> = None;
    let mut export_save: Option<(String, Option<std::path::PathBuf>)> = None;
    let mut render: Option<(u32, u32, u32, u32)> = None;
    let mut render_cue: Option<(u32, i32)> = None;
    // `--effects-check`: run SPEC-0034's per-tick vectors 70 to 72 on the disc's records.
    let mut effects_check = false;
    // `--title`: start at the front end's card state (logo, legal screen, title) instead of in
    // play.
    let mut title = false;
    let mut autoplay = false;
    let mut start: Option<[f32; 3]> = None;
    while let Some(arg) = args.next() {
        if arg == "--iso" {
            explicit = Some(
                args.next()
                    .unwrap_or_else(|| {
                        eprintln!("--iso requires a path");
                        std::process::exit(2)
                    })
                    .into(),
            );
        } else if arg == "--smoke-test" {
            smoke_test = true;
        } else if arg == "--resource" {
            start_resource = args
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| {
                    eprintln!("--resource requires a resource number");
                    std::process::exit(2)
                });
        } else if arg == "--autowalk" {
            autowalk = Some(AutoWalk { jump: false });
        } else if arg == "--autojump" {
            autowalk = Some(AutoWalk { jump: true });
        } else if arg == "--render-cue" {
            // `--render-cue BLOCK CUE`: render one sound-block cue for 3 s to
            // private/audio/cue-BLOCK-CUE.wav.
            let mut n = || args.next().and_then(|v| v.parse::<i32>().ok());
            render_cue = Some((n().unwrap_or(347) as u32, n().unwrap_or(20)));
        } else if arg == "--effects-check" {
            effects_check = true;
        } else if arg == "--render-music" {
            // `--render-music BANK SECONDS [G] [R2]`: render a bank's music offline to
            // private/audio/bank-BANK.wav (for checking the sequencer and synth).
            let mut n = || args.next().and_then(|v| v.parse::<u32>().ok());
            render = Some((n().unwrap_or(28), n().unwrap_or(20), n().unwrap_or(0), n().unwrap_or(0)));
        } else if arg == "--play-trace" {
            trace = Some(args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| {
                eprintln!("--play-trace requires a tick count");
                std::process::exit(2)
            }));
        } else if arg == "--pack" {
            play_pack = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| {
                eprintln!("--pack requires a world pack resource number");
                std::process::exit(2)
            });
        } else if arg == "--trace-to" {
            trace_to = args.next().and_then(|v| {
                if v == "swap" {
                    return Some([f32::NAN, f32::NAN]);
                }
                if v == "new" {
                    return Some([f32::NAN, 0.0]);
                }
                if v == "door" {
                    return Some([f32::NAN, 1.0]);
                }
                if v == "herd" {
                    return Some([f32::NAN, 2.0]);
                }
                if v == "fight" {
                    return Some([f32::NAN, 3.0]);
                }
                let (x, z) = v.trim().split_once(',')?;
                Some([x.parse().ok()?, z.parse().ok()?])
            });
        } else if arg == "--look" {
            look = args.next().and_then(|v| {
                let (x, z) = v.trim().split_once(',')?;
                Some([x.parse::<f32>().ok()?, z.parse::<f32>().ok()?])
            });
        } else if arg == "--start" {
            // x,z or x,z,y: y is the height the ground probe starts from (default far above).
            start = args.next().and_then(|v| {
                let n: Vec<f32> = v.trim().split(',').map(|t| t.trim().parse::<f32>().ok()).collect::<Option<_>>()?;
                match n[..] {
                    [x, z] => Some([x, z, 1.0e6]),
                    [x, z, y] => Some([x, z, y]),
                    _ => None,
                }
            });
        } else if arg == "--give" {
            give.extend(args.next().and_then(|v| v.parse::<u16>().ok()));
        } else if arg == "--guard" {
            guard = true;
        } else if arg == "--save-test" {
            save_test = true;
        } else if arg == "--import-save" {
            // `--import-save [card or file]`: copy the original's saves from a PS2 memory card
            // (with no place, every PCSX2 card) into the save file, then exit (import_save.rs).
            import_save = Some(args.next().map(std::path::PathBuf::from));
        } else if arg == "--export-save" {
            // `--export-save PICKS [card]`: put saves on a PS2 memory card (PICKS: `9>3,2>4`, your
            // slot to the card's slot; with no card, PCSX2's slot 1), then exit (export_save.rs).
            let picks = args.next().unwrap_or_default();
            let card = args.next_if(|a| !a.starts_with("--")).map(std::path::PathBuf::from);
            export_save = Some((picks, card));
        } else if arg == "--title" {
            title = true;
        } else if arg == "--campaign" {
            // `--campaign [FILE]` (docs/EDITOR-ROADMAP.md part 51): the user's campaign, its file or the levels
            // folder's; read by `play::campaign::wanted`.
            let _ = args.next_if(|a| !a.starts_with("--"));
        } else if arg == "--autoplay" {
            autoplay = true;
        } else if arg == "--seed" {
            seed = args.next().and_then(|v| v.parse::<u32>().ok());
        } else if arg == "--flag" {
            flags.extend(args.next().and_then(|v| v.parse::<u16>().ok()));
        } else if arg == "--play" {
            play_mode = true;
        } else if arg == "--goal" {
            play_mode = true;
            goal_start = args.next().and_then(|v| v.parse::<u32>().ok()).or(Some(1));
        } else if arg == "--setup" {
            setup_wanted = true;
        } else if arg == "--viewer" {
            // The resource viewer (what a start with no arguments opened before releases).
        } else if arg == "--original-pacing" {
            catch_up = 1;
        } else if arg == "--hide-hud" {
            hide_hud = true;
        } else if arg == "--no-mods" {
            no_mods = true;
        } else if arg == "--show-info" {
            show_info = true;
        } else if arg == "--screenshot-at" {
            shot_at = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| {
                eprintln!("--screenshot-at requires seconds");
                std::process::exit(2)
            });
        } else if arg == "--no-edits" {
            // The level editor's edits are left out for this run (level_editor::edits_on reads the arguments).
        } else if arg == "--screenshot" {
            screenshot = Some(args.next().unwrap_or_else(|| {
                eprintln!("--screenshot requires an output .png path");
                std::process::exit(2)
            }));
        } else {
            eprintln!("Unknown argument: {arg}");
            std::process::exit(2);
        }
    }
    if let Some(from) = import_save {
        match import_save::run(from, std::path::Path::new(&save_file())) {
            Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
        return;
    }
    if bare {
        play_mode = true;
        title = true;
    }
    let root = std::env::current_dir().expect("Current directory");
    if let Some((picks, card)) = export_save {
        match iso_path(&root, explicit.clone()).and_then(|p| export_save::world_ids(&p)).and_then(|ids| export_save::run_cli(&picks, card, &ids)) {
            Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
        return;
    }
    let result = iso_path(&root, explicit).and_then(|path| {
        let mut disc = Disc::open(&path)?;
        let name = disc.verify_neopets()?;
        let index = ArchiveIndex::from_disc(&mut disc)?;
        let status = format!(
            "{name}\n{} disc files indexed. Opened read-only. Boot fingerprint matches; {} archive resources.",
            disc.files().len(),
            index.len()
        );
        Ok((status, Archive { disc, index }))
    });
    let (status, archive) = match result {
        Ok((s, archive)) => (s, Some(archive)),
        Err(e) => (format!("ISO not ready\n{e}"), None),
    };
    if effects_check {
        let Some(mut archive) = archive else {
            eprintln!("{status}");
            std::process::exit(1)
        };
        let Archive { disc, index } = &mut archive;
        if let Err(e) = check_effects(disc, index) {
            eprintln!("{e}");
        }
        return;
    }
    if let Some((number, cue)) = render_cue {
        let Some(mut archive) = archive else {
            eprintln!("{status}");
            std::process::exit(1)
        };
        let Archive { disc, index } = &mut archive;
        let block = index.read(disc, number).and_then(|b| neopets_data::block::Block::parse(&b));
        match block {
            Ok(b) => {
                if crate::envs::var_os("NEOPETS_CUE_DUMP").is_some() {
                    if let Some(c) = b.cues.get(cue as usize) {
                        println!("cue {c:?}");
                        for cmd in &b.commands[c.first..c.first + c.count as usize] {
                            println!("  {cmd:?} voice {:?}", b.voices.get(&cmd.value()));
                        }
                    }
                }
                let def = std::sync::Arc::new(audio_view::block_def(number, &b));
                let mut fx = neopets_sim::cues::Effects::default();
                let started = fx.play(1, def, cue, 1024, None);
                let mut out = vec![0f32; 2 * 3 * neopets_sim::synth::RATE as usize];
                fx.render(&mut out);
                let peak = out.iter().fold(0f32, |a, &b| a.max(b.abs()));
                let last = out.chunks(2).rposition(|f| f[0] != 0.0 || f[1] != 0.0).unwrap_or(0);
                let pcm: Vec<i16> = out.iter().map(|&v| (v * 32767.0) as i16).collect();
                let path = format!("private/audio/cue-{number}-{cue}.wav");
                let _ = std::fs::create_dir_all("private/audio");
                let _ = std::fs::write(&path, wav(&pcm, 2, neopets_sim::synth::RATE));
                println!("Cue {cue} of block {number}: started {started}, peak {peak:.3}, sound until {:.3} s; {path}", last as f32 / neopets_sim::synth::RATE as f32);
            }
            Err(e) => eprintln!("Block {number}: {e}"),
        }
        return;
    }
    if let Some((bank, secs, excite, reg2)) = render {
        let Some(mut archive) = archive else {
            eprintln!("{status}");
            std::process::exit(1)
        };
        match audio_view::load_bank(&mut archive, bank) {
            Ok(mut engine) => {
                engine.volume = 93;
                engine.sequencer.excite = excite as u8;
                let frames = (secs * neopets_sim::synth::RATE) as usize;
                let mut out = vec![0f32; 2 * frames];
                let mut peak_voices = 0;
                for chunk in out.chunks_mut(2 * neopets_sim::sequencer::FRAMES_PER_TICK) {
                    engine.sequencer.registers[2] = reg2 as u8;
                    engine.render(chunk);
                    peak_voices = peak_voices.max(engine.synth.active());
                }
                let pcm: Vec<i16> = out.iter().map(|&v| (v * 32767.0) as i16).collect();
                let data = pcm.len() as u32 * 2;
                let mut w = Vec::new();
                w.extend(b"RIFF");
                w.extend((36 + data).to_le_bytes());
                w.extend(b"WAVEfmt ");
                w.extend(16u32.to_le_bytes());
                w.extend(1u16.to_le_bytes());
                w.extend(2u16.to_le_bytes());
                w.extend(neopets_sim::synth::RATE.to_le_bytes());
                w.extend((neopets_sim::synth::RATE * 4).to_le_bytes());
                w.extend(4u16.to_le_bytes());
                w.extend(16u16.to_le_bytes());
                w.extend(b"data");
                w.extend(data.to_le_bytes());
                for v in &pcm {
                    w.extend(v.to_le_bytes());
                }
                let path = format!("private/audio/bank-{bank}.wav");
                let _ = std::fs::create_dir_all("private/audio");
                match std::fs::write(&path, w) {
                    Ok(()) => println!("Rendered bank {bank} for {secs} s at G {excite}, register 2 {reg2}: {path}; peak voices {peak_voices}; playing children {:?}", engine.sequencer.playing()),
                    Err(e) => eprintln!("{path}: {e}"),
                }
            }
            Err(e) => eprintln!("Bank {bank}: {e}"),
        }
        return;
    }
    if let Some(ticks) = trace {
        let Some(mut archive) = archive else {
            eprintln!("{status}");
            std::process::exit(1)
        };
        play_trace(&mut archive, play_pack, ticks, autowalk.is_some_and(|a| a.jump), trace_to, &flags, seed, &give, start, (guard, save_test));
        return;
    }
    // The Setup screen (docs/RELEASE.md) when play has no usable ISO, or when asked for.
    if setup_wanted || (play_mode && archive.is_none() && !smoke_test) {
        if !setup_wanted {
            eprintln!("{status}");
        }
        setup::run(render_settings());
        return;
    }
    let driver = SimDriver {
        sim: Simulation::default(),
        clock: FixedStep::new(GAME_TICK_HZ, catch_up).expect("Positive tick rate"),
        input: PlayerInput::default(),
        last_ticks: 0,
    };
    let mut app = App::new();
    if let Some(archive) = archive {
        app.insert_resource(archive);
        if play_mode {
            app.insert_resource(PlayRequest(play_pack, look, give.clone(), title, flags.clone(), start));
        }
        if let Some(auto) = autowalk {
            app.insert_resource(auto);
        }
    }
    // In play the developer info panel starts hidden unless asked for.
    let hide_hud = hide_hud || (play_mode && !show_info);
    app.insert_resource(DiscStatus(status))
        .insert_resource(HudHidden(hide_hud))
        .insert_resource(driver)
        .insert_resource(Browser {
            selected: if play_mode { play_pack } else { start_resource },
            typing: None,
        })
        // NEOPETS_BOSS_BOX: the F6 boss box starts on (diagnostic, for screenshots).
        .insert_resource(BossBoxOn(crate::envs::var_os("NEOPETS_BOSS_BOX").is_some()))
        // `--autoplay`: the autopilot turns on once play has started.
        .insert_resource(AutoplayStart(autoplay))
        .add_systems(PreUpdate, (press_keys, press_pad).after(bevy::input::InputSystems))
        .add_systems(Update, mod_manager::flip_signs)
        .init_resource::<BrowserView>()
        .init_resource::<SceneSigs>()
        .init_resource::<TextureView>()
        .init_resource::<ModelView>()
        .insert_resource(ClearColor(Color::srgb(graphics::CLEAR[0], graphics::CLEAR[1], graphics::CLEAR[2])))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "neo-rs • Neopets: The Darkest Faerie".into(),
                // Linux: the name the shortcut's StartupWMClass matches, for the window's icon.
                name: win_shell::window_name(),
                // NEOPETS_WINDOW=WxH: the starting window size (diagnostic; 1000 x 600 by default).
                resolution: crate::envs::var("NEOPETS_WINDOW")
                    .ok()
                    .and_then(|v| {
                        let (w, h) = v.split_once('x')?;
                        Some((w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?))
                    })
                    .unwrap_or((1000, 600))
                    .into(),
                // NEOPETS_HIDDEN_WINDOW: no window on the screen and no sound, for a --screenshot run (diagnostic).
                visible: !smoke_test && !hidden_window(),
                // NEOPETS_PERF_NOVSYNC: no vsync, to measure the real frame cost (diagnostic).
                present_mode: if crate::envs::var_os("NEOPETS_PERF_NOVSYNC").is_some() { bevy::window::PresentMode::AutoNoVsync } else { bevy::window::PresentMode::AutoVsync },
                ..default()
            }),
            ..default()
        }).set(bevy::render::RenderPlugin { render_creation: render_settings().into(), ..default() }))
        .init_resource::<dev_menu::DevMenu>()
        .init_resource::<level_editor::Editor>()
        .init_resource::<level_editor::test_panel::TestPanel>()
        .init_resource::<added_view::AddedModels>()
        .init_resource::<level_add::AddWindow>()
        .init_resource::<asset_pics::Pics>()
        .init_resource::<level_editor::ui::EditorUi>()
        .insert_gizmo_config(level_editor::EditorHandles, level_editor::handle_config())
        .init_resource::<level_editor::SceneStore>()
        .init_resource::<states_menu::StatesMenu>()
        .init_resource::<dev_spawn::SpawnPicker>()
        .insert_resource(bindings::Bindings::load())
        .init_resource::<bindings::Pad>()
        .init_resource::<bindings::PadMute>()
        .init_resource::<bindings::PadExclude>()
        .init_resource::<coop::Coop>()
        .init_resource::<net::Net>()
        .init_resource::<chat::Chat>()
        .init_resource::<net::JoinAddress>()
        .init_resource::<net::NetPassword>()
        .init_resource::<bindings::MouseLook>()
        .init_resource::<menu_view::MenuHits>()
        .init_resource::<menu_view::BoxHits>()
        .init_resource::<controls_page::ControlsPage>()
        .init_resource::<perf::PerfOverlay>()
        .init_resource::<speedrun::Speedrun>()
        .insert_resource({
            let mut d = display::DisplaySettings::load();
            if hidden_window() {
                (d.mode, d.sound.master) = (0, 0);
            }
            d
        })
        // The mods folder and the Mods page's choices (mod_manager.rs).
        .insert_resource({
            let mods = mod_manager::Mods::load(no_mods);
            println!("{}", mods.summary());
            mods
        })
        .add_plugins(graphics::GraphicsPlugin)
        .add_plugins(haze::HazePlugin)
        .add_plugins(fast_lit::FastLitPlugin)
        .add_plugins(gpu_skin::GpuSkinPlugin)
        .add_plugins(godrays::GodRaysPlugin)
        .add_plugins(water_reflect::WaterReflectPlugin)
        .add_plugins(scene_merge::OverlayPlugin)
        .add_plugins(ground_tex::GroundTexPlugin)
        .add_plugins(prepass_normals::PrepassNormalsPlugin)
        .add_plugins(pass1::Pass1Plugin)
        .add_plugins(draw_order::DrawOrderPlugin)
        .add_plugins((shadow_view::ShadowPlugin, fade_view::FadePlugin))
        .init_resource::<display::SceneTarget>()
        .add_systems(Startup, no_gpu_clustering)
        // The window takes the exe's icon (build.rs; docs/RELEASE.md).
        .add_systems(Update, win_shell::window_icon)
        .add_systems(Startup, (setup_viewer, setup_hud, setup_play, dev_menu::spawn_panel, display::setup))
        // The developer and settings windows are made while open (ui_lazy.rs).
        .add_systems(First, ui_lazy::sync_windows)
        .add_systems(Update, (display::take_requests, display::apply_window, display::sync_scene).chain())
        .add_systems(Update, debug_tools::trace_assets)
        .add_systems(Update, (audio_view::sync_levels, audio_view::sync_music, audio_view::sync_bank, audio_view::sync_effects, audio_view::sync_stingers).chain().after(step_sim))
        .add_systems(
            Update,
            (
                (controls_page::page_mouse, controls_page::page_input, controls_page::grab_cursor, chat::chat_keys, bindings::read_pad, dev_spawn::picker_input, dev_menu::dev_mouse, dev_menu::dev_input, menu_view::menu_mouse, read_input, coop::read_coop, net::type_address, net::net_step, step_sim, stream_worlds).chain(),
                (browse_resources, cycle_textures, toggle_view, choose_action, orbit_camera, toggle_hud, toggle_autopilot, sync_haze),
                (show_sim, show_browser),
                (apply_texture, apply_model, skin_hero, sync_worlds, sync_zones, sync_uv_scroll, (play_frame, mode_hides_hero, coop::draw_others, coop::split_cameras, coop::main_view_layer, coop::player_tags, sync_hero_items, sync_hero_glows, sync_effect_models, debris_view::sync_debris).chain(), (sync_characters, sync_attachments).chain(), (sync_shots, sync_rope, sync_aim_marker, cloud_fx::sync, cloud_view::sync_golem, storm_arena::animate, stage_view::drift_wisps, shadow_view::sync_shadows, shadow_view::sync_sun, shadow_view::mark_faint, shadow_view::sync_casters, shadow_view::heroes_unshadowed), (effect_view::sync_effects, effect_view::sync_trails), (foliage_view::sync_bushes, foliage_view::sync_pieces), sync_objects, sync_items, (hud_view::sync_hud::<0>, hud_view::sync_hud::<1>, hud_view::sync_hud::<2>, hud_view::sync_hud::<3>).chain(), hud_view::sync_textbox, menu_view::sync_menu, sync_fade, dev_menu::free_camera, (dev_menu::show_panel, dev_menu::show_toast, show_boss_box, show_auto_box), perf::perf_overlay).chain(),
            )
                .chain(),
        );
    app.add_systems(Update, sync_breakables.after(sync_objects));
    // SPEC-0023 section 35: the loading spinner over the fade.
    app.add_systems(Update, hud_view::sync_spinner.after(sync_fade));
    // Closing the game while online: a goodbye, and the router's forward closed (net.rs).
    app.add_systems(Last, net::leave_on_exit);
    app.add_systems(Update, sync_blocks.after(sync_objects));
    app.add_systems(Update, sync_fuses.after(sync_objects));
    app.add_systems(Update, sync_object_fades.after(sync_objects));
    app.add_systems(Update, sync_layer_fades.after(sync_objects));
    app.add_systems(Update, send_rumble);
    app.add_systems(Update, sync_uv_flip);
    app.add_systems(Startup, (setup_movies, movie_view::spawn_screen));
    app.init_resource::<HeroItemFrames>();
    app.add_systems(Update, (movie_view::collect, movie_view::sync_screen, movie_view::sync_skip, movie_view::sync_sound, movie_view::hush).chain().after(step_sim));
    app.add_systems(Update, ((display::shot_display, display::window_mouse, display::slider_mouse, display::listen_pads).chain().before(step_sim), (display::show_window, display::show_sliders, display::chart_window).after(step_sim)));
    app.add_systems(Update, controls_page::show_page.after(dev_menu::show_panel));
    // The input display, a built-in mod (input_display.rs).
    app.add_systems(Update, input_display::sync.after(step_sim));
    app.add_systems(Update, (speedrun::step, speedrun::draw).chain().after(step_sim));
    app.add_systems(Update, (controls_page::slider_mouse, controls_page::show_slider));
    app.add_systems(Update, dev_spawn::picker_show);
    // The level editor (level_editor.rs, docs/LEVEL-EDITOR.md): its keys before the developer menu's, the mouse and
    // the outlines after the free camera has placed the view, and the solids' blocks in play.
    app.add_systems(Update, level_editor::editor_keys.after(bindings::read_pad).before(dev_menu::dev_input));
    // Online text chat's lines on screen (chat.rs).
    app.add_systems(Update, chat::show_chat.after(net::net_step));
    // NEOPETS_CHAT_KEYS (diagnostic): key events for the chat checks, before Bevy reads the window's keys.
    app.add_systems(PreUpdate, chat::test_keys.before(bevy::input::InputSystems));
    // Bug report 406: the open editor's undo steps kept in the levels folder as the game quits.
    app.add_systems(Last, level_editor::keep_history_on_exit);
    // The level tools' scripts (NEOPETS_EDITOR_SCRIPT): their keys are pressed before the frame's systems read them.
    app.add_systems(PreUpdate, level_editor::hush_keys.after(bevy::input::InputSystems).before(level_editor::editor_script));
    app.add_systems(PreUpdate, level_editor::editor_script.after(bevy::input::InputSystems));
    // The live link (part 70): the MCP server's requests, only while File > AI live link is on.
    app.add_systems(PreUpdate, level_editor::live_link::live_link.run_if(level_editor::live_link::running).after(level_editor::editor_script));
    app.add_systems(
        Update,
        (
            level_editor::editor_test,
            level_editor::ui::ui_pointer,
            level_editor::ui::ui_input,
            level_editor::ui::timeline::tl_input,
            level_editor::ui::flags_panel::fl_input,
            level_add::add_input,
            level_editor::ui::editor_view,
            level_editor::editor_mouse,
            level_editor::ui::ui_show,
            level_editor::ui::timeline::tl_show,
            level_editor::ui::flags_panel::fl_show,
            level_add::add_show,
            level_add::add_pictures,
            level_add::add_preview,
            level_add::add_ghost,
            level_editor::editor_draw,
            level_editor::ui::sync_id_labels,
        )
            .chain()
            .after(dev_menu::free_camera)
            .after(level_editor::editor_keys),
    );
    // Bug report 407: the lists' scroll bars take the mouse before the panels do, and are drawn once the lists have said
    // where they are (the Inspector's scrolled body too).
    app.add_systems(Update, level_editor::ui::scroll_bar::bar_input.after(level_editor::ui::ui_pointer).before(level_editor::ui::ui_input));
    app.add_systems(Update, (level_editor::ui::scroll_bar::inspector_scroll, level_editor::ui::scroll_bar::bar_show).chain().after(level_add::add_show).before(level_add::add_pictures));
    // The panels' borders dragged (report 379): the parts placed by their sizes, and the resize arrows.
    app.add_systems(Update, (level_editor::ui::dock_panels, level_editor::ui::border_cursor).after(level_editor::ui::ui_input));
    app.add_systems(Update, (level_editor::sync_solids, level_editor::sync_climbs, level_editor::sync_puzzles, level_editor::sync_paths, added_view::sync_added_models, added_view::sync_chests, added_view::sync_digs, added_view::sync_user_breakables, added_view::sync_line_sources, sign_view::sync_user_signs, quest_view::sync_land, quest_view::sync_terrain, quest_view::sync_water).after(step_sim));
    app.add_systems(Update, quest_view::sync_falls.after(step_sim));
    // The play-test panel (part 37), after the frame's ticks.
    app.add_systems(Update, level_editor::test_panel::test_panel.after(play_frame));
    // Changes to look at first (part 85): a proposal's panel, and its pieces drawn over the world.
    app.add_systems(Update, (level_editor::proposal_view::proposal_panel, level_editor::proposal_view::proposal_marks).chain().after(play_frame).after(level_editor::editor_draw));
    // Part 86: the editor's Quest map page.
    app.add_systems(Update, level_editor::quest_map_view::quest_map_page.after(play_frame).after(level_editor::editor_draw));
    // A user's world's map picture (part 51): the view held straight down after the frame's cameras are placed.
    app.init_resource::<map_shot::MapShot>();
    app.add_systems(Update, map_shot::map_shot.after(dev_menu::free_camera).after(level_editor::ui::sync_id_labels));
    // Pictures for AIs (part 69): the top view with a grid and a piece from four sides, the view held as each is taken.
    app.init_resource::<ai_pics::AiShot>();
    app.add_systems(Update, ai_pics::ai_shot.after(dev_menu::free_camera).after(level_editor::ui::sync_id_labels).after(map_shot::map_shot));
    app.add_systems(PostUpdate, quest_view::light_lamps.after(bevy::transform::TransformSystems::Propagate));
    app.add_systems(Update, (quest_view::sync_rocks, quest_view::sync_paint).after(step_sim));
    app.add_systems(Update, quest_view::show_quests.after(step_sim));
    app.add_systems(Update, race_view::show_bet_screen.after(step_sim));
    // Part 88: a minigame's score and lives on the HUD.
    app.add_systems(Update, score_view::show_score_hud.after(step_sim));
    // Part 91: a minigame's end screen.
    app.add_systems(Update, score_view::show_end_screen.after(step_sim));
    app.add_systems(Update, race_view::sync_race_edge.after(step_sim));
    app.init_resource::<book_view::BookView>();
    app.add_systems(Update, book_view::sync_book.after(play_frame));
    app.add_systems(Update, pick_view::pick.after(play_frame));
    app.init_resource::<debug_tools::DebugState>();
    app.add_plugins(debug_tools::WireframeTool);
    app.init_resource::<item_gallery::Gallery>();
    app.add_systems(Update, item_gallery::step.after(play_frame));
    app.add_systems(Update, debug_tools::trace_shadows);
    app.add_systems(Update, (debug_tools::track_events, debug_tools::save_report, debug_tools::note_input, states_menu::states_menu, debug_tools::show_panel, debug_tools::hide_hud, debug_tools::show_lines).after(play_frame));
    app.insert_resource(goal_start.map_or_else(story_run::GoalWalk::default, story_run::GoalWalk::open));
    app.add_systems(Startup, story_run::spawn_goal_panel);
    // The Strafe lock-on mod's arrow (lock_arrow.rs): its picture, then each frame over the locked
    // enemies, after the cameras have moved.
    app.add_systems(Startup, lock_arrow::make_picture);
    app.add_systems(Update, lock_arrow::lock_arrows.after(coop::player_tags));
    app.add_systems(Update, (story_run::goal_walk_step.before(play_frame), story_run::show_goal_panel));
    app.add_systems(PostUpdate, ui_fit::fit_to_window.after(bevy::ui::UiSystems::Layout));
    app.init_resource::<button_style::LastDevice>().add_systems(Update, (button_style::pad_lost, button_style::track_device, button_style::apply).chain());
    app.add_systems(Last, (display::pace_frames, display::limit_frame).chain());
    // NEOPETS_PERF_GPU: Bevy's render diagnostics (CPU and GPU time per render pass), logged
    // every 4 seconds (diagnostic).
    if crate::envs::var_os("NEOPETS_PERF_GPU").is_some() {
        app.add_plugins((bevy::render::diagnostic::RenderDiagnosticsPlugin, bevy::diagnostic::LogDiagnosticsPlugin { wait_duration: std::time::Duration::from_secs(4), ..default() }));
    }
    if perf::lag_file().is_some() {
        perf::add_lag_timing(&mut app);
    }
    if perf::perf_enabled() {
        app.init_resource::<perf::PerfLog>().add_systems(First, perf::perf_first).add_systems(Last, (perf::perf_last, perf_kinds, perf::perf_text, perf::perf_materials));
        perf::add_render_timing(&mut app);
        perf::add_draw_count(&mut app);
    }
    audio_view::register(&mut app);
    if hidden_sound() {
        app.insert_resource(bevy::audio::GlobalVolume::new(bevy::audio::Volume::SILENT));
    }
    if smoke_test {
        app.insert_resource(bevy::winit::WinitSettings::continuous());
        app.add_systems(Update, smoke_exit);
    } else if let Some(path) = screenshot {
        app.insert_resource(bevy::winit::WinitSettings::continuous())
            .insert_resource(ScreenshotPath(path, shot_at.max(1.0)))
            .add_systems(Update, screenshot_and_exit);
    }
    app.run();
}

#[derive(Resource)]
struct ScreenshotPath(String, f32);

/// Capture one frame once rendering has settled, then exit; for reviewing the window.
static SERIES_TAKEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// NEOPETS_HIDDEN_WINDOW (diagnostic): a run that shows no window and plays no sound.
fn hidden_window() -> bool {
    crate::envs::var_os("NEOPETS_HIDDEN_WINDOW").is_some()
}

/// NEOPETS_HIDDEN_SOUND with NEOPETS_HIDDEN_WINDOW (diagnostic): the hidden window's game makes its
/// sounds (a hidden window's Sound page master level of 0 started none), for a check that looks at
/// them; none is heard: every player starts at Bevy's global volume 0 and the streams' level is 0
/// (audio_view.rs).
fn hidden_sound() -> bool {
    hidden_window() && crate::envs::var_os("NEOPETS_HIDDEN_SOUND").is_some()
}

/// Waits on real time, not frames: render pipelines compile asynchronously after startup,
/// and meshes are simply not drawn until theirs are ready.
fn screenshot_and_exit(
    mut commands: Commands,
    time: Res<Time<Real>>,
    path: Res<ScreenshotPath>,
    state: Option<Res<PlayState>>,
    mut taken: Local<bool>,
    mut seen: Local<Option<f32>>,
    mut exit: MessageWriter<AppExit>,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let elapsed = time.elapsed_secs();
    // NEOPETS_SHOT_ON="text:ms" (diagnostic): the capture is taken ms after the boss or pickup
    // line first contains the text, instead of at the fixed time (which then only bounds the
    // wait at 120 s).
    let on = crate::envs::var("NEOPETS_SHOT_ON").ok().and_then(|v| {
        let (text, ms) = v.rsplit_once(':')?;
        Some((text.to_string(), ms.trim().parse::<f32>().ok()? / 1000.0))
    });
    // NEOPETS_SHOT_TICK=n (diagnostic): the capture is taken once play reaches tick n.
    let on_tick = crate::envs::var("NEOPETS_SHOT_TICK").ok().and_then(|v| v.trim().parse::<u64>().ok());
    let at = match (&on, on_tick) {
        (_, Some(n)) => {
            if seen.is_none() && state.as_ref().is_some_and(|s| s.play.ticks >= n) {
                *seen = Some(elapsed);
            }
            seen.unwrap_or(120.0)
        }
        (Some((text, delay)), None) => {
            if seen.is_none() && state.as_ref().is_some_and(|s| s.play.last_mote.contains(text.as_str()) || s.play.last_boss.contains(text.as_str()) || s.play.last_pickup.contains(text.as_str())) {
                *seen = Some(elapsed);
            }
            seen.map_or(120.0, |t| t + delay)
        }
        (None, None) => path.1,
    };
    let path = ScreenshotPath(path.0.clone(), at);
    // NEOPETS_SHOT_SERIES=n: n captures on consecutive frames, saved as <path>.<k>.png
    // (diagnostic, for flicker).
    let series = crate::envs::var("NEOPETS_SHOT_SERIES").ok().and_then(|v| v.parse::<usize>().ok());
    if let Some(n) = series {
        if elapsed >= path.1 && !*taken {
            let k = SERIES_TAKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if k < n {
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}.{k}.png", path.0)));
                return;
            }
            *taken = true;
        }
        if *taken && elapsed >= path.1 + 2.0 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if !*taken && elapsed >= path.1 {
        *taken = true;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.0.clone()));
    } else if elapsed >= path.1 + 2.0 {
        // Saving runs asynchronously; exiting too soon drops the capture.
        exit.write(AppExit::Success);
    }
}

fn smoke_exit(
    frame: Res<bevy::diagnostic::FrameCount>,
    driver: Res<SimDriver>,
    mut exit: MessageWriter<AppExit>,
) {
    if frame.0 >= 5 {
        info!(
            "Startup smoke check passed after five frames; scaffold sim at tick {}.",
            driver.sim.tick
        );
        exit.write(AppExit::Success);
    }
}

/// Orbit camera over a diagnostic grid and axes (X red, Y green, Z blue). None of this is
/// game content; decoded textures, models, and areas will replace it in M3/M4/M6.
fn setup_viewer(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // The quad starts with the synthetic pattern; a selected resource's textures replace it.
    let texture = match pattern::rgba() {
        Ok(rgba) => Some(images.add(rgba_image(pattern::SIZE, pattern::SIZE, rgba))),
        Err(e) => {
            error!("Synthetic test pattern failed to decode: {e}");
            None
        }
    };
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(QUAD_HEIGHT, QUAD_HEIGHT))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: texture,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        Transform::from_xyz(-3.0, QUAD_HEIGHT / 2.0 + 0.2, -3.0),
        TextureQuad,
    ));
    let orbit = Orbit::default();
    // No tone mapping: decoded textures should show their stored colours.
    commands.spawn((
        Camera3d::default(),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        Projection::Perspective(PerspectiveProjection {
            near: 0.02,
            far: 400_000.0,
            ..default()
        }),
        orbit.transform(),
        orbit,
        // One light cluster instead of Bevy's grid: the game has no point lights, spotlights,
        // light probes or decals (the sun and the ambient light are global, and the disc's light
        // blocks are applied in gpu_skin.rs and on the CPU), so the per-frame grid was empty work
        // (performance pass of 2026-11-12). ClusterConfig::None would skip it entirely, but Bevy
        // 0.19's GPU clustering then makes a texture of width 0 and the renderer stops. A point
        // light or spotlight added later still lights correctly, only less efficiently.
        bevy::light::cluster::ClusterConfig::Single,
        // NEOPETS_SHADOW_FILTER=0/1/2: hardware 2x2, Gaussian, temporal (diagnostic).
        match crate::envs::var("NEOPETS_SHADOW_FILTER").ok().as_deref() {
            Some("0") => bevy::light::ShadowFilteringMethod::Hardware2x2,
            Some("2") => bevy::light::ShadowFilteringMethod::Temporal,
            _ => bevy::light::ShadowFilteringMethod::Gaussian,
        },
    ));
    let mut unlit = |r: f32, g: f32, b: f32| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            unlit: true,
            ..default()
        })
    };
    let grid = unlit(0.16, 0.20, 0.28);
    let axes = [
        (Vec3::new(5.0, 0.0, 0.0), Vec3::new(10.0, 0.06, 0.06), unlit(0.9, 0.25, 0.25)),
        (Vec3::new(0.0, 2.5, 0.0), Vec3::new(0.06, 5.0, 0.06), unlit(0.3, 0.85, 0.35)),
        (Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.06, 0.06, 10.0), unlit(0.3, 0.5, 0.95)),
    ];
    const HALF: i32 = 10;
    let line_x = meshes.add(Cuboid::new(2.0 * HALF as f32, 0.02, 0.02));
    let line_z = meshes.add(Cuboid::new(0.02, 0.02, 2.0 * HALF as f32));
    for i in -HALF..=HALF {
        let at = i as f32;
        commands.spawn((
            Mesh3d(line_x.clone()),
            MeshMaterial3d(grid.clone()),
            Transform::from_xyz(0.0, 0.0, at),
            DiagnosticGrid,
        ));
        commands.spawn((
            Mesh3d(line_z.clone()),
            MeshMaterial3d(grid.clone()),
            Transform::from_xyz(at, 0.0, 0.0),
            DiagnosticGrid,
        ));
    }
    for (center, size, material) in axes {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(material),
            Transform::from_translation(center),
            DiagnosticGrid,
        ));
    }
}

fn setup_hud(mut commands: Commands, status: Res<DiscStatus>, hidden: Res<HudHidden>) {
    let font = |px: f32| TextFont {
        font_size: bevy::text::FontSize::Px(px),
        ..default()
    };
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(18),
                margin: UiRect::all(px(32)),
                max_width: percent(90),
                display: if hidden.0 { Display::None } else { Display::Flex },
                padding: UiRect::all(px(20)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.85)),
            Hud,
        ))
        .with_children(|ui| {
            ui.spawn((
                Text::new(format!(
                    "NEOPETS\nThe Darkest Faerie - rewrite workspace\n\n{}\n\nArea rendering and gameplay are not implemented yet. Original content comes from your ISO. No BIOS is used.",
                    // Bevy's built-in font has no bullet glyph.
                    status.0.replace(" • ", " | ")
                )),
                font(20.0),
                TextColor(Color::srgb(0.87, 0.91, 0.97)),
            ));
            ui.spawn((
                Text::default(),
                font(16.0),
                TextColor(Color::srgb(0.70, 0.85, 0.75)),
                SimText,
            ));
            ui.spawn((
                Text::default(),
                font(16.0),
                TextColor(Color::srgb(0.95, 0.82, 0.62)),
                BrowserText,
            ));
            ui.spawn((
                Text::new(
                    "VIEWER - diagnostic grid and axes. The quad shows the selected resource's textures, \
                     decoded from your ISO (or a synthetic pattern when there is no ISO)\n\
                     Drag with a mouse button to orbit | scroll to zoom | Tab hides this text",
                ),
                font(16.0),
                TextColor(Color::srgb(0.65, 0.72, 0.95)),
            ));
        });
}

fn read_input(
    pad: Res<bindings::Pad>,
    mute: Res<bindings::PadMute>,
    gamepads: Query<(Entity, &Gamepad)>,
    exclude: Res<bindings::PadExclude>,
    mut driver: ResMut<SimDriver>,
) {
    let _span = crate::perf::span("read_input");
    // The bound movement keys, and the gamepads' left sticks (not while the bindings page is up).
    // Player 2's controller (local co-op) moves only player 2.
    let sticks: Vec<Vec2> = if mute.0 { Vec::new() } else { gamepads.iter().filter(|(e, _)| exclude.p1(*e)).map(|(_, g)| g.left_stick()).collect() };
    driver.input = movement(pad.movement, sticks);
}

fn step_sim(
    time: Res<Time>,
    vpad: Res<bindings::Pad>,
    mute: Res<bindings::PadMute>,
    gamepads: Query<(Entity, &Gamepad)>,
    mut driver: ResMut<SimDriver>,
    mut models: ResMut<ModelView>,
    mut play: Option<ResMut<PlayState>>,
    autowalk: Option<Res<AutoWalk>>,
    mut menu: Option<ResMut<menu_view::Menu>>,
    art: Option<Res<hud_view::HudArt>>,
    mut archive: Option<ResMut<Archive>>,
    mut commands: Commands,
    mut dev: ResMut<dev_menu::DevMenu>,
    mut movies: Option<ResMut<movie_view::Movies>>,
    (exclude, mut coop, menu_pads, mut netr, mut movie_frames, display_settings): (Res<bindings::PadExclude>, ResMut<coop::Coop>, Query<&Gamepad>, ResMut<net::Net>, Local<u32>, Res<display::DisplaySettings>),
) {
    let _span = crate::perf::span("step_sim");
    let mut elapsed = time.delta().as_nanos().min(u64::MAX as u128) as u64;
    // SPEC-0026 Movies: the movies queued last frame play now, and while one plays the whole
    // game loop waits (no ticks, no input to the game).
    // SPEC-0026 hand-off step 1 (added 2026-11-09): while a world load is in progress no queued
    // movie starts; the queue is kept and the game runs on until the load completes.
    let loading = play.as_deref().is_some_and(|p| p.play.job_pack().is_some());
    if let Some(mv) = movies.as_deref_mut().filter(|mv| !(loading && mv.idle())) {
        // The autopilot playing player 1 skips movies (docs/AUTOPLAY.md phase 1): Cross held
        // from half a second into each, as a player would (SPEC-0026's skip latches after a
        // frame without it and five with it). Players 2 to 4 only on autoplay skip nothing.
        let auto = play.as_deref().is_some_and(|p| p.play.autopilot.is_some()) && crate::envs::var_os("NEOPETS_AUTO_MOVIES").is_none();
        let held = vpad.held(bindings::CROSS) || vpad.held(bindings::START) || (auto && *movie_frames > 30);
        let playing = mv.step(elapsed, held, archive.as_deref_mut().map(|a| &mut a.disc));
        // Frames into the movie playing (from 0 again as each one starts).
        *movie_frames = if !playing || mv.started.is_some() { 0 } else { *movie_frames + 1 };
        // The played word is set as each movie starts, whoever queued it.
        if let (Some(m), Some(p)) = (mv.started.take(), play.as_deref_mut()) {
            p.play.state.movies.insert(m);
        }
        if std::mem::take(&mut mv.ended) {
            if let Some(p) = play.as_deref_mut() {
                p.play.after_movies();
            }
        }
        if playing {
            driver.last_ticks = 0;
            return;
        }
    }
    // The developer menu's game speed: the elapsed time scaled (0 while paused); a step while
    // paused runs exactly one tick's time.
    if dev.speed() != 1.0 {
        elapsed = (elapsed as f64 * dev.speed()) as u64;
    }
    if std::mem::take(&mut dev.step) {
        elapsed = 1_000_000_000 / 60 + 1;
    }
    let SimDriver {
        sim, clock, input, ..
    } = &mut *driver;
    let ticks = sim.run_for(clock, elapsed, *input);
    driver.last_ticks = ticks;
    if let Some(hero) = models.hero.as_mut() {
        for _ in 0..ticks {
            let _ = hero.tick();
        }
    }
    if let Some(mut play) = play {
        let i = driver.input;
        let mut input = neopets_sim::hero::HeroInput {
            side: -(i.move_x as f32) / i16::MAX as f32,
            forward: i.move_y as f32 / i16::MAX as f32,
            // The virtual pad (bindings.rs): R1 runs, L1 holds the shield guard, Circle or R2
            // attacks.
            run: vpad.held(bindings::R1),
            jump: false,
            square: false,
            square_held: vpad.held(bindings::SQUARE),
            cross_held: vpad.held(bindings::CROSS),
            // NEOPETS_TRACE_GUARD="n-m" holds the guard here too, as in the trace (diagnostic).
            guard: vpad.held(bindings::L1)
                || crate::envs::var("NEOPETS_TRACE_GUARD").ok().is_some_and(|v| {
                    let (a, b) = v.split_once('-').unwrap_or((v.as_str(), ""));
                    a.trim().parse::<u64>().is_ok_and(|n| play.play.ticks >= n) && b.trim().parse::<u64>().map_or(true, |m| play.play.ticks <= m)
                }),
            attack_held: vpad.held(bindings::CIRCLE) || vpad.held(bindings::R2),
            attack: false,
            r2_held: vpad.held(bindings::R2),
            circle_held: vpad.held(bindings::CIRCLE),
            l2: vpad.held(bindings::L2),
        };
        // The attack button (Circle or R2): its press edge, kept for the next tick when this
        // frame runs none.
        play.play.attack_latch |= vpad.pressed(bindings::CIRCLE) || vpad.pressed(bindings::R2);
        // Part 87: the level's button triggers (by the game's actions on the buttons, as the player bound them), their
        // presses kept for the next tick when this frame runs none.
        {
            let (pressed, held) = bindings::trigger_buttons(&vpad);
            play.play.button_latch |= pressed;
            play.play.buttons_held = held;
        }
        // The quick-item panel (SPEC-0021): the D-pad for its directions and Triangle; Cross
        // and Circle are the jump and attack edges.
        {
            let l = &mut play.play.panel_latch;
            l.up |= vpad.pressed(bindings::UP);
            l.left |= vpad.pressed(bindings::LEFT);
            l.right |= vpad.pressed(bindings::RIGHT);
            l.down |= vpad.pressed(bindings::DOWN);
            l.triangle |= vpad.pressed(bindings::TRIANGLE);
        }
        // NEOPETS_TRACE_SWITCHKEY="tick,...": the Switch hero input on those ticks here too
        // (diagnostic).
        if crate::envs::var("NEOPETS_TRACE_SWITCHKEY").unwrap_or_default().split(',').filter_map(|t| t.trim().parse::<u64>().ok()).any(|k| k == play.play.ticks + 1) {
            play.play.switch_latch = true;
        }
        // NEOPETS_TRACE_EFFECT="id": a diagnostic one-shot of that effect 3 units in front of
        // the hero every 120 play ticks.
        if let Some(id) = crate::envs::var("NEOPETS_TRACE_EFFECT").ok().and_then(|v| v.trim().parse::<i32>().ok()) {
            static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = play.play.ticks / 120;
            if LAST.swap(n, std::sync::atomic::Ordering::Relaxed) != n {
                play.play.diagnostic_effect(id);
            }
        }
        // NEOPETS_TRACE_TIMER="start": a diagnostic countdown timer from `start` seconds (limit 0),
        // shown at play tick 60.
        if let Some(start) = crate::envs::var("NEOPETS_TRACE_TIMER").ok().and_then(|v| v.trim().parse::<f32>().ok()) {
            static TIMER_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if play.play.ticks >= 60 && !TIMER_DONE.swap(true, std::sync::atomic::Ordering::Relaxed) {
                play.play.state.timer.activate(start, 0.0, false);
            }
        }
        // NEOPETS_TRACE_POPUP=id: the small pickup popup started every 150 ticks (diagnostic, for pictures).
        if let Some(id) = crate::envs::var("NEOPETS_TRACE_POPUP").ok().and_then(|v| v.trim().parse::<u16>().ok()) {
            if play.play.ticks % 150 == 1 {
                play.play.diag_popup(id);
            }
        }
        // NEOPETS_TRACE_SHOWCASE="tick:id" in the window too: the item showcase started once.
        if let Some((k, id)) = crate::envs::var("NEOPETS_TRACE_SHOWCASE").ok().and_then(|v| {
            let (a, b) = v.split_once(':')?;
            Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u16>().ok()?))
        }) {
            static SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if play.play.ticks >= k && !SHOWN.swap(true, std::sync::atomic::Ordering::Relaxed) {
                play.play.diag_showcase(id);
            }
        }
        // NEOPETS_TRACE_MOVIE="index[,index...]": diagnostic PlayFMV calls at play tick 60.
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_MOVIE") {
            static MOVIE_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if play.play.ticks >= 60 && !MOVIE_DONE.swap(true, std::sync::atomic::Ordering::Relaxed) {
                for m in v.split(',').filter_map(|t| t.trim().parse::<u16>().ok()) {
                    play.play.state.queue_movie(m);
                }
            }
        }
        // NEOPETS_TRACE_STATUS="code,seconds": a diagnostic status on the hero once, at play
        // tick 60.
        if let Some((code, secs)) = crate::envs::var("NEOPETS_TRACE_STATUS").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.trim().parse::<usize>().ok()?, b.trim().parse::<i32>().ok()?))
        }) {
            static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if play.play.ticks >= 60 && !DONE.swap(true, std::sync::atomic::Ordering::Relaxed) {
                play.play.player.statuses.apply(code as i32, secs);
            }
        }
        // NEOPETS_TRACE_DOWN, NEOPETS_TRACE_LEFT and NEOPETS_TRACE_CIRCLE="tick,...": a D-pad Down
        // or Left edge, or a Circle edge, once,
        // on the first frame at or past each tick (diagnostic; Down opens the Mote panel).
        {
            static FIRED: std::sync::Mutex<Vec<(u8, u64)>> = std::sync::Mutex::new(Vec::new());
            for (dir, var) in [(0u8, "NEOPETS_TRACE_DOWN"), (1, "NEOPETS_TRACE_LEFT"), (2, "NEOPETS_TRACE_CIRCLE")] {
                for k in crate::envs::var(var).unwrap_or_default().split(',').filter_map(|t| t.trim().parse::<u64>().ok()) {
                    let mut fired = FIRED.lock().unwrap();
                    if play.play.ticks >= k && !fired.contains(&(dir, k)) {
                        fired.push((dir, k));
                        match dir {
                            0 => play.play.panel_latch.down = true,
                            1 => play.play.panel_latch.left = true,
                            _ => play.play.attack_latch = true,
                        }
                    }
                }
            }
        }
        // NEOPETS_TRACE_ATTACK also works in the window: the attack pressed on those play ticks.
        if crate::envs::var("NEOPETS_TRACE_ATTACK").is_ok_and(|v| v.split(',').any(|t| t.trim().parse::<u64>().ok() == Some(play.play.ticks + 1))) {
            play.play.attack_latch = true;
        }
        // NEOPETS_TRACE_SWITCH also works in the window: the chord on those play ticks.
        if crate::envs::var("NEOPETS_TRACE_SWITCH").ok().is_some_and(|v| v.split(',').filter_map(|t| t.trim().parse::<u64>().ok()).any(|k| (k..k + 3).contains(&(play.play.ticks + 1)))) {
            play.play.l1_latch = true;
            play.play.r1_latch = true;
        }
        // The hero switch chord's press edges: L1 (Q or the left bumper) and R1 (Shift or the
        // right bumper), kept for the next tick (SPEC-0053 3.8 c).
        play.play.l1_latch |= vpad.pressed(bindings::L1);
        play.play.r1_latch |= vpad.pressed(bindings::R1);
        // This build's Switch hero input: the switch on one button.
        play.play.switch_latch |= vpad.pressed(bindings::SWITCH);
        // Square confirms a prompt; a press edge like Cross.
        play.play.square_latch |= vpad.pressed(bindings::SQUARE);
        // Cross is a press edge; keep it for the next tick when this frame runs none.
        play.play.jump_latch |= vpad.pressed(bindings::CROSS);
        if let Some(auto) = autowalk.as_deref() {
            // NEOPETS_AUTO_STAND: --autojump presses only, the hero stands (diagnostic).
            input.forward = if crate::envs::var_os("NEOPETS_AUTO_STAND").is_some() { 0.0 } else { 0.7 };
            if auto.jump && ticks > 0 && play.play.ticks % 120 == 0 {
                play.play.jump_latch = true;
            }
        }
        // The right stick as PS2 pad bytes (X right 255, Y up 0); the bound camera keys and the
        // mouse (bindings.rs) add to it.
        let mut right = if mute.0 { Vec2::ZERO } else { gamepads.iter().filter(|(e, _)| exclude.p1(*e)).map(|(_, g)| g.right_stick()).find(|v| v.length() > 0.2).unwrap_or(Vec2::ZERO) };
        right += vpad.look;
        // This build's mouse look: the frame's turn, kept for the next tick when this frame runs
        // none (at most half a turn piles up, as while the game is paused).
        if !mute.0 {
            let m = &mut play.play.mouse_turn;
            m[0] = (m[0] + vpad.mouse.x).clamp(-1.6, 1.6);
            m[1] = (m[1] + vpad.mouse.y).clamp(-1.6, 1.6);
        }
        let byte = |v: f32| (127.5 + 127.5 * v.clamp(-1.0, 1.0)).round() as u8;
        let r3_held = vpad.held(bindings::R3);
        play.play.r3_latch |= vpad.pressed(bindings::R3);
        // L3 shows every HUD group again.
        play.play.l3_latch |= vpad.pressed(bindings::L3);
        // SPEC-0035: the front end runs once per tick; outside play and the game-over page the
        // world is frozen and the hero's buttons are dropped.
        let (mut edge, mut buttons) = menu_view::menu_words(&vpad);
        let mut held = menu_view::menu_held(&vpad);
        // Esc and the mouse on a menu page (menu_view.rs `menu_mouse`): their buttons, and a click
        // the page took is not also the hero's attack or jump.
        if let Some(m) = menu.as_deref_mut() {
            let (add, drop) = std::mem::take(&mut m.extra);
            edge = (edge & !drop) | add;
            buttons = (buttons & !drop) | add;
            if std::mem::take(&mut m.ate_click) {
                let p = &mut play.play;
                (p.attack_latch, p.square_latch, p.jump_latch) = (false, false, false);
                p.button_latch = 0;
            }
        }
        // The left stick's direction bits join the rising-edge and held words (never the
        // button-only word). Edges seen on a frame that runs no tick are kept for the next
        // tick, so no press is lost when the frame rate is above the 60 Hz tick rate.
        if let Some(m) = menu.as_deref_mut() {
            // A page open while the game plays on (coop.rs `live_page`): player 1's controllers
            // alone (the others' sticks walk their heroes).
            let stick = if mute.0 {
                0
            } else if coop::live_page(&play.play, &m.flow) {
                menu_view::stick_bits(gamepads.iter().filter(|(e, _)| exclude.p1(*e)).map(|(_, g)| g))
            } else {
                menu_view::stick_bits(menu_pads.iter())
            };
            edge |= stick & !m.stick;
            held |= stick;
            m.stick = stick;
            edge |= m.latched.0;
            buttons |= m.latched.1;
            m.latched = (0, 0);
        }
        // --autojump also presses Square every 10 ticks while a dialogue box is open, as the
        // trace does (diagnostic, for screenshots past a scene's lines).
        let shot_lines = crate::envs::var_os("NEOPETS_SHOT_BOSS").is_some() && play.play.ticks > 120;
        if (autowalk.as_deref().is_some_and(|a| a.jump) || shot_lines) && ticks > 0 && play.play.dialogue_open && play.play.ticks % 10 == 0 {
            play.play.square_latch = true;
        }
        // A slot to apply after this frame's ticks (a load, or Continue with the snapshot).
        // The developer menu or free camera holds the hero's and the game menus' input.
        if dev.blocks_input() {
            input = neopets_sim::hero::HeroInput::default();
            right = Vec2::ZERO;
            edge = 0;
            buttons = 0;
            let p = &mut play.play;
            (p.jump_latch, p.square_latch, p.attack_latch, p.l1_latch, p.r1_latch, p.r3_latch, p.l3_latch) = (false, false, false, false, false, false, false);
            p.panel_latch = Default::default();
            (p.button_latch, p.buttons_held) = (0, 0);
        }
        let r3_held = r3_held && !dev.blocks_input();
        // With no tick this frame the menu edges wait for the next one.
        if ticks == 0 {
            if let Some(m) = menu.as_deref_mut() {
                m.latched = (std::mem::take(&mut edge), std::mem::take(&mut buttons));
            }
        }
        let mut pending: Option<neopets_sim::save::Slot> = None;
        // The pending slot is the session snapshot a game over's Continue applies (the speedrun
        // timer's run goes on through it).
        let mut continued = false;
        // Online (net.rs): a joined, left or lost line for the player; the host paused; a
        // joiner whose host left goes back to the title screen.
        // (About 5 seconds at 120 frames a second: a "Could not join" line is long.)
        if let Some(n) = netr.notice.take() {
            info!("net notice: {n}");
            dev.toast = Some((n, 600));
        }
        // While joining: what is happening (asking the host, loading its game), on any screen.
        if let Some(line) = netr.join_line() {
            if dev.toast.as_ref().is_none_or(|t| t.1 < 20 || t.0.starts_with("Joining") || t.0.starts_with("Loading the host") || t.0.starts_with("Lost the host")) {
                dev.toast = Some((line, 20));
            }
        }
        if netr.following() && netr.peer_paused && dev.toast.as_ref().is_none_or(|t| t.1 < 20) {
            let line = if netr.peer_page == 2 { "Game over. The host chooses what happens next." } else { "The host paused the game." };
            dev.toast = Some((line.into(), 20));
        }
        let net_ended = std::mem::take(&mut netr.ended);
        // Online (net.rs): the host's game, sent at joining and at each of its world changes.
        // (Once the host's level files it names have all come: part 57.)
        let net_load = if netr.levels_wait() { None } else { netr.load.take() };
        if net_load.is_some() {
            pending = net_load.clone();
        }
        // NEOPETS_LOAD_SLOT=k (diagnostic): load slot k (1 to 4) of the save file once, on the
        // first play frame, as the Load page would.
        static SLOT_LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if let Some(k) = crate::envs::var("NEOPETS_LOAD_SLOT").ok().and_then(|v| v.parse::<usize>().ok()) {
            if !SLOT_LOADED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                pending = read_save(&save_file()).and_then(|f| f.slot(k.saturating_sub(1)).cloned());
                if pending.is_none() {
                    error!("NEOPETS_LOAD_SLOT: slot {k} is empty or the save file is unreadable");
                }
            }
        }
        // Part 91: a level script's `load N`.
        if let Some(k) = SCRIPT_LOAD.lock().ok().and_then(|mut l| l.take()) {
            pending = read_save(&save_file()).and_then(|f| f.slot(k.saturating_sub(1)).cloned());
            println!("script: {}", if pending.is_some() { format!("loading slot {k}") } else { format!("slot {k} is empty or the save file is unreadable") });
        }
        // Quit's world teardown, run after this frame's ticks.
        let mut quit = false;
        if net_ended {
            quit = true;
            if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                m.flow.set(&a.f, menus::CARD);
            }
        }
        // SPEC-0026: the movie step runs at the end of the pass that queued a movie, so a
        // frame's catch-up ticks after that pass wait for the next frame (the movie screen comes
        // first). The first frame after a title New Game, slow with the world's loads, ran ticks
        // 2 to 5 at once: the herd was counted and Lucy's talk began before the act start's
        // movies, whose hand-off then cleared her box (user report 355).
        let movies_queued = play.play.state.movie_queue.len();
        for _ in 0..ticks {
            if pending.is_some() || quit || play.play.state.movie_queue.len() > movies_queued {
                break;
            }
            let mut p1_page = false;
            if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                // SPEC-0035 section 6: the map and journal shortcuts take the D-pad's Left and
                // Right edges while no quick panel is open or opening and no box is up.
                let l = play.play.panel_latch;
                // A joiner's own quick item and Mote panels are its player's (player 2's, as the host sends them),
                // not player 1's (found by the multiplayer sweep: a joiner's Left in its own open panel opened the
                // map). NEOPETS_NET_OWN_PANELS=0 (diagnostic): player 1's, as before.
                let own = play.play.others.first().filter(|_| play.play.net_follow && crate::envs::var("NEOPETS_NET_OWN_PANELS").map_or(true, |v| v.trim() != "0"));
                let panels_open = own.map_or(play.play.quick.open || play.play.mote_panel.open, |o| o.quick.open || o.mote_panel.open);
                let ctx = menus::Ctx {
                    game_over: play.play.death.page.is_some() || play.play.death.flag_e,
                    dpad: if l.left { menus::LEFT } else { 0 } | if l.right { menus::RIGHT } else { 0 },
                    shortcuts: !panels_open && !l.up && !l.down && !play.play.dialogue_open && !play.play.race_busy() && !play.play.gallery_on(),
                    book_gate: play.play.books.gate(),
                    book_index: play.play.books.index(),
                    box_busy: play.play.dialogue_open && play.play.textbox.open,
                    scene: play.play.in_scene(),
                    pad_lost: play.play.pad_lost,
                };
                if !matches!(m.flow.current, menus::PLAY | menus::BOX_HOST) {
                    play.play.pad_lost = false;
                }
                m.flow.held = held;
                // Back in play the menu is player 1's again (player 2's Start sets it to 2's).
                if m.flow.current == menus::PLAY {
                    play.play.menu_player = 0;
                }
                // A joiner's menus are player 2's (its own hero is player 2 here).
                if play.play.net_follow {
                    play.play.menu_player = 1;
                }
                let grid = m.flow.grid_ids;
                m.flow.view = play.play.as_menu_player(|p| p.item_view(&grid));
                m.flow.map_view = play.play.map_view();
                m.flow.set_user_map(play.play.user_map());
                m.flow.user_quests = play.play.journal_quests();
                // Menus set to Keep playing (coop.rs `live_page`): the open page is its
                // player's alone. Another player's is worked by that player's controller (its
                // seat's menu words), and player 1's presses stay with player 1's hero; player
                // 1's own is worked as always. A game over closes it, so the game-over page
                // comes up.
                if coop::live_page(&play.play, &m.flow) {
                    if ctx.game_over {
                        m.flow.set(&a.f, menus::PLAY);
                    } else if let Some(s) = play.play.menu_player.checked_sub(1).filter(|_| !coop::own_page(&play.play)).and_then(|i| coop.seats.get_mut(i)) {
                        m.flow.held = s.menu_held;
                        (edge, buttons) = std::mem::take(&mut s.menu);
                    }
                }
                // NEOPETS_TRACE_MENUKEYS (diagnostic): each tick's menu press words with the page,
                // the focused row and the quit box.
                if (edge | buttons) != 0 && crate::envs::var_os("NEOPETS_TRACE_MENUKEYS").is_some() {
                    info!("menu keys on tick {}: edge {edge:#06x} buttons {buttons:#06x} page {} focus {} quit box {} box busy {} players {}", play.play.ticks, m.flow.current, m.flow.focus, m.flow.quit_box, ctx.box_busy, play.play.others.len() + 1);
                }
                // SPEC-0025 Clean-side mapping of the card jobs: the scans read the save file,
                // the write job writes the whole file at once.
                let page_before = m.flow.current;
                // The Gameplay page's Opening movies (display::OPENING_ROW).
                m.flow.skip_opening = display_settings.skip_opening;
                let command = m.flow.tick(&a.f, std::mem::take(&mut edge), std::mem::take(&mut buttons), &ctx);
                m.flow.animate(&a.f);
                // NEOPETS_TRACE_PAGES (diagnostic, bug reports 437 to 439): each change of page, with
                // this window's own hero's place (a joiner's is player 2's).
                if m.flow.current != page_before && crate::envs::var_os("NEOPETS_TRACE_PAGES").is_some() {
                    let own = if play.play.net_follow { play.play.others.first().map(|o| o.loco.position()) } else { Some(play.play.player.loco.position()) };
                    println!("PAGES tick {} page {} -> {} live {} own at {:?}", play.play.ticks, page_before, m.flow.current, coop::live_page(&play.play, &m.flow), own.map(|p| p.map(|v| (v * 100.0).round() / 100.0)));
                }
                match command {
                    Some(menus::Command::Scan) => {
                        m.flow.scanned(read_save(&save_file_for(netr.following())));
                        // NEOPETS_TRACE_PICKER_CURSOR=k: the picker's cursor on slot k after the
                        // scan (diagnostic, for a screenshot of the scrolled list).
                        if let Some(k) = crate::envs::var("NEOPETS_TRACE_PICKER_CURSOR").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
                            m.flow.picker.cursor = k.min(m.flow.slot_count().max(1) - 1);
                        }
                    }
                    Some(menus::Command::Rebuild(k)) => {
                        play.play.write_slot(m.flow.picker.file.slot_mut(k), &save_date());
                        play.play.progress.world = play.play.user_world_place();
                        if let Err(e) = play::quests::keep_progress(&save_file_for(netr.following()), &m.flow.picker.file.slots[k], &play.play.progress) {
                            error!("The quests weren't kept with the save: {e}");
                        }
                        // The snapshot and the pending flag are set at the confirm, before the
                        // write's question and result.
                        play.play.snapshot = Some(m.flow.picker.file.slots[k].clone());
                    }
                    Some(menus::Command::Write) => {
                        let ok = write_save(&save_file_for(netr.following()), &m.flow.picker.file);
                        if netr.following() {
                            info!("net: saved the host's game to the co-op saves ({})", save_file_for(true));
                        }
                        if let Err(e) = &ok {
                            error!("Save failed: {e}");
                        }
                        m.flow.written(ok.is_ok());
                        // Online, hosting: the joiner is told (it keeps no save of its own).
                        if ok.is_ok() && netr.role == net::Role::Host && netr.any_peer() {
                            netr.push_event(net::Event::Notice(net::NOTICE_SAVED));
                        }
                    }
                    Some(menus::Command::Load(k)) => pending = m.flow.picker.file.slot(k).cloned(),
                    Some(menus::Command::BookClose(saved)) => {
                        play.play.books.cursor = -1;
                        if saved {
                            play.play.books.saved = -1;
                        }
                    }
                    Some(menus::Command::Quit) => {
                        quit = true;
                        // Online (net.rs): quitting ends the session (the host's joiner goes back
                        // to the title screen; a joiner leaves the host's game).
                        if netr.role != net::Role::Off {
                            netr.request = Some(net::Request::Leave);
                        }
                    }
                    // Part 51: the title's New Game with the user's campaign chosen starts the campaign's new game.
                    Some(menus::Command::NewGame) if m.flow.campaign_on => match play::campaign::read() {
                        Some(c) => {
                            let line = play.play.start_campaign(&c);
                            info!("{line}");
                        }
                        None => error!("The campaign couldn't be read; the game's own new game goes on"),
                    },
                    // Online, joining: the command goes to the host (its game is the one kept).
                    Some(c) if netr.following() && play.play.net_follow => {
                        if let Some(k) = net::cmd_of(&c) {
                            netr.cmds.push_back(k);
                            info!("net: item-screen command {c:?} sent to the host");
                        }
                    }
                    Some(c) => {
                        play.play.as_menu_player(|p| p.item_command(&c));
                        if play.play.menu_player != 0 && crate::envs::var_os("NEOPETS_TRACE_COOPMENU").is_some() {
                            println!("COOPMENU tick {}: player 2's item command {c:?}; p2 hp {:?}", play.play.ticks, play.play.others.first().map(|o| o.hero_hp));
                        }
                    }
                    None => {}
                }
                // NEOPETS_SHOT_BOOK=value: the window opens that book at once (diagnostic, to picture it).
                static SHOT_BOOK: std::sync::Once = std::sync::Once::new();
                SHOT_BOOK.call_once(|| {
                    if let Some(v) = crate::envs::var("NEOPETS_SHOT_BOOK").ok().and_then(|v| v.trim().parse::<i32>().ok()) {
                        play.play.books.cursor = v;
                    }
                });
                // SPEC-0024 Book index: the reader's request; a new index replaces the loaded
                // book and starts its page timer, the loaded one is kept.
                if m.flow.current == menus::BOOK {
                    if let (Some(i), Some(archive)) = (play.play.books.index(), archive.as_deref_mut()) {
                        if m.flow.book.as_ref().map(|b| b.index) != Some(i) {
                            let crate::Archive { disc, index } = archive;
                            let book = play.play.book_entry(i).and_then(|e| index.read(disc, neopets_data::book::RESOURCE).ok().and_then(|bytes| neopets_data::book::read(&bytes, e)));
                            let (start, min) = m.flow.book_words;
                            m.flow.book = book.map(|book| menus::BookPage { index: i, book, timer: neopets_sim::book::PageTimer::new(start, min) });
                        }
                    }
                }
                // The box host sets the play-active word too, so the world runs under it (and a
                // player's own page with Menus set to Keep playing: coop.rs `live_page`).
                let live = coop::live_page(&play.play, &m.flow);
                let frozen = !matches!(m.flow.current, menus::PLAY | menus::GAME_OVER | menus::BOX_HOST) && !live;
                // Player 1's own page open while the others play on: player 1's hero stands.
                p1_page = live && coop::own_page(&play.play);
                // SPEC-0023 section 4.1: opening the pause page clears the HUD timers and the
                // monster bar timer, so the HUD stays hidden on return until a re-arm.
                // SPEC-0023 section 8: opening the quest journal clears the notification.
                if m.flow.current == menus::JOURNAL {
                    play.play.hud.journal = false;
                }
                // A press a menu page took (Triangle closing the item screen, Cross choosing) is
                // not kept for play: on a page, and on the frame a page closes, player 1's latched
                // presses are dropped (user report 202: Y closing a menu also used the quick item).
                // The hero switch chord's L1 and R1 edges too: L1 and R1 change the item
                // screen's tab, and those presses, kept until the page closed, made a chord there
                // (user's report 289: L1 and R1 pressed at any time switched heroes on leaving).
                if frozen || play.play.menu_open {
                    play.play.panel_latch = Default::default();
                    play.play.attack_latch = false;
                    (play.play.l1_latch, play.play.r1_latch, play.play.switch_latch) = (false, false, false);
                    (play.play.button_latch, play.play.buttons_held) = (0, 0);
                }
                // SPEC-0021 Panel visibility item 5 (R-0195): the Select and Start openers run the HUD reset.
                if frozen && !play.play.menu_open {
                    play.play.hud_reset();
                }
                // SPEC-0031: pause and unpause cues (148, 149); the Start opener of the item
                // screens plays 148 (0x94) as well (SPEC-0023 G1, SPEC-0035 Controller map).
                // Keyed on the page shown last frame, frozen or not: a co-op player's own page
                // with the game playing on leaves `menu_open` off, and 148 started again every
                // tick (user reports 346 to 348). Both play on the Menu sounds level (348).
                if let Some(c) = page_cue(m.flow.current, play.play.page_shown, m.flow.stack_was_pause()) {
                    play.play.cue_menu(c);
                    // NEOPETS_TRACE_VOICES: the page's cue with its tick (a test tool; a window
                    // with no sound starts no voices).
                    if crate::envs::var_os("NEOPETS_TRACE_VOICES").is_some() {
                        println!("PAGE CUE tick {}: cue {c} page {} live {live}", play.play.ticks, m.flow.current);
                    }
                }
                play.play.page_shown = frozen || live;
                // Menu-table sounds play at the fixed 1,024; the save-complete cue at the default.
                for c in std::mem::take(&mut m.flow.sounds) {
                    if c == 0xA9 {
                        play.play.cue(c);
                    } else {
                        play.play.cue_fixed(c);
                    }
                }
                // The front end owns the options; play reads them.
                play.play.options = m.flow.options;
                // Online a page the game plays on under (Menus set to Keep playing) fills the window, so the HUD and
                // the talk box are hidden under it as under a paused page (a talk box drew over the pause menu). In
                // split screen such a page is drawn in its player's part, and the others' HUDs stay.
                play.play.menu_open = frozen || (live && (play.play.net_follow || play.play.coop_remote));
                if frozen {
                    // SPEC-0009 Pass gate: once the title has been shown the music controller
                    // also runs on front-end passes: the title's bank override 25, the pause
                    // page's level, the stream gate closed.
                    if m.flow.current == menus::TITLE {
                        m.flow.title_seen = true;
                    }
                    if m.flow.title_seen {
                        play.play.frontend_music(m.flow.bank_override, m.flow.current == menus::PAUSE);
                    }
                    play.play.jump_latch = false;
                    play.play.square_latch = false;
                    play.play.attack_latch = false;
                    play.play.panel_latch = Default::default();
                    play.play.l3_latch = false;
                    continue;
                }
            }
            // Player 1's own page open while the others play on (coop.rs `live_page`): its hero
            // stands and its camera stays.
            if p1_page {
                input = neopets_sim::hero::HeroInput::default();
                right = Vec2::ZERO;
                let p = &mut play.play;
                (p.jump_latch, p.square_latch, p.attack_latch, p.r3_latch, p.l3_latch) = (false, false, false, false, false);
                (p.l1_latch, p.r1_latch, p.switch_latch) = (false, false, false);
                p.panel_latch = Default::default();
                (p.button_latch, p.buttons_held) = (0, 0);
            }
            input.jump = std::mem::take(&mut play.play.jump_latch);
            input.square = std::mem::take(&mut play.play.square_latch);
            input.attack = std::mem::take(&mut play.play.attack_latch);
            // NEOPETS_HOST_WALK (diagnostic, not on a joiner): this side runs round in circles
            // (R1 held), running into whatever is in the way.
            if let Some(v) = crate::envs::var_os("NEOPETS_HOST_WALK").filter(|_| !play.play.net_follow) {
                (input.forward, input.side, input.run) = (1.0, 0.35, true);
                // NEOPETS_HOST_WALK=slash: a swing every 40 ticks as well (and not running).
                if v == "slash" {
                    input.run = false;
                    input.attack = play.play.ticks % 40 == 0;
                }
            }
            let mut pad = neopets_sim::camera::CameraPad {
                // SPEC-0035 Behavior 3: the invert flags complement the right-stick bytes.
                right_x: if play.play.options.invert.0 { 255 - byte(right.x) } else { byte(right.x) },
                right_y: if play.play.options.invert.1 { 255 - byte(-right.y) } else { byte(-right.y) },
                r3_held,
                r3_pressed: std::mem::take(&mut play.play.r3_latch),
                // The mouse turn, taken by this tick; the invert flags apply as to the stick.
                mouse: {
                    let m = std::mem::take(&mut play.play.mouse_turn);
                    [if play.play.options.invert.0 { -m[0] } else { m[0] }, if play.play.options.invert.1 { -m[1] } else { m[1] }]
                },
                yaw: None,
            };
            // The autopilot (F7; this build's test tool) plays in the player's place.
            if !p1_page {
                play.play.autopilot_input(&mut input);
            }
            // The autopilot's yardstick (docs/AUTOPLAY.md) in the log every minute.
            if play.play.ticks % 3600 == 0 && play.play.ticks > 0 {
                if let Some(r) = play.play.autopilot_report() {
                    info!("{r}");
                }
            }
            // NEOPETS_DEV_SCRIPT=1 (diagnostic): the trace's NEOPETS_TRACE_STICK, _FACE, _CROSS and _SQUARE
            // scripts drive the window's hero by play tick, so a traced moment can be pictured.
            if crate::envs::var_os("NEOPETS_DEV_SCRIPT").is_some() {
                dev_script(&mut play.play, &mut input);
                rope_script(&mut play.play, &mut input, &mut pad);
                // NEOPETS_TRACE_MOUSE="a-b:r" (diagnostic, bug reports 440 and 441): a mouse turn of r
                // radians each play tick from a to b, as the mouse's look gives one.
                if let Some((a, b, r)) = crate::envs::var("NEOPETS_TRACE_MOUSE").ok().and_then(|v| {
                    let (span, r) = v.split_once(':')?;
                    let (a, b) = span.split_once('-')?;
                    Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u64>().ok()?, r.trim().parse::<f32>().ok()?))
                }) {
                    if (a..=b).contains(&play.play.ticks) {
                        pad.mouse[0] += r;
                    }
                }
            }
            // NEOPETS_SHOT_CLOAK="on,off" (diagnostic): from play tick `on` the active hero wears
            // the Tattered Cloak; from tick `off` its removal sequence runs, as a hit starts it.
            if let Ok(v) = crate::envs::var("NEOPETS_SHOT_CLOAK") {
                let t: Vec<u64> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
                let (on, off) = (t.first().copied().unwrap_or(0), t.get(1).copied().unwrap_or(u64::MAX));
                let now = play.play.ticks;
                if now >= on {
                    play.play.diag_cloak(now >= off);
                }
            }
            // NEOPETS_SHOT_BOSS's companions: NEOPETS_TRACE_AUTO, _BOSSHP and _LEVEL, as in the
            // trace, on those play ticks (diagnostic).
            if crate::envs::var_os("NEOPETS_SHOT_BOSS").is_some() {
                play.play.cheats.god |= crate::envs::var_os("NEOPETS_TRACE_GOD").is_some();
                if play.play.ticks == 5 && crate::envs::var_os("NEOPETS_TRACE_AUTO").is_some() && play.play.autopilot.is_none() {
                    play.play.toggle_autopilot();
                }
                for (k, h) in crate::envs::var("NEOPETS_TRACE_BOSSHP").unwrap_or_default().split(';').filter_map(|e| e.split_once(':')) {
                    if k.trim().parse::<u64>().ok() == Some(play.play.ticks) {
                        if let Ok(h) = h.trim().parse::<i32>() {
                            play.play.diag_gelert_hp(h);
                        }
                    }
                }
                // NEOPETS_SHOT_BREAK="first:every": from that tick, on each period, the hero is put beside
                // the nearest intact breakable and it breaks (diagnostic, for the debris).
                if let Some((a, b)) = crate::envs::var("NEOPETS_SHOT_BREAK").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u64>().ok()?))) {
                    if play.play.ticks >= a && (play.play.ticks - a) % b.max(1) == 0 {
                        play.play.diag_break_nearest();
                    }
                }
                // NEOPETS_SHOT_LOOKBOSS="dist": when the Gelert Assassin winds up his light arc
                // (LightArc 0), the hero is put dist units from him on the hero's side, facing him,
                // with the camera behind, so the shot frames the arc; a negative dist puts the hero
                // that far behind him when the loop starts (LightArc 2), out of the beam's way
                // (diagnostic, for its look).
                if let Some(dist) = crate::envs::var("NEOPETS_SHOT_LOOKBOSS").ok().and_then(|v| v.trim().parse::<f32>().ok()) {
                    let p = &mut play.play;
                    let pack = p.world.pack;
                    let when = neopets_sim::gelert::State::LightArc(if dist < 0.0 { 2 } else { 0 });
                    if let Some((b, facing)) = p.characters.iter().find(|c| c.pack == pack && c.gelert.as_ref().is_some_and(|g| !g.clone && g.state == when)).map(|c| (c.position, c.facing)) {
                        let h = p.player.loco.position();
                        let l = (b[0] - h[0]).hypot(b[2] - h[2]).max(1e-6);
                        let mut f = [(b[0] - h[0]) / l, 0.0, (b[2] - h[2]) / l];
                        if dist < 0.0 {
                            let n = facing[0].hypot(facing[2]).max(1e-6);
                            f = [facing[0] / n, 0.0, facing[2] / n];
                        }
                        let dist = dist.abs();
                        if (l - dist).abs() > 0.5 {
                            let at = [b[0] - f[0] * dist, b[2] - f[2] * dist];
                            let y = p.world.ground_at(at[0], at[1], b[1] + 5.0).unwrap_or(b[1]);
                            p.diag_arrive([at[0], y, at[1]], f);
                        }
                    }
                }
                // NEOPETS_SHOT_ARCCAM="back,up,ahead": when the light arc's loop starts (LightArc 2),
                // the free camera back units behind the Gelert Assassin and up units above him,
                // looking at the floor ahead units in front of him, where the beam sweeps
                // (diagnostic, for its pictures; the free camera holds the hero's input).
                if dev.free.is_none() {
                    if let Some(n) = crate::envs::var("NEOPETS_SHOT_ARCCAM").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|n| n.len() == 3) {
                        let p = &play.play;
                        let pack = p.world.pack;
                        let looping = neopets_sim::gelert::State::LightArc(2);
                        if let Some((b, facing)) = p.characters.iter().find(|c| c.pack == pack && c.gelert.as_ref().is_some_and(|g| !g.clone && g.state == looping)).map(|c| (c.position, c.facing)) {
                            let l = facing[0].hypot(facing[2]).max(1e-6);
                            let f = [facing[0] / l, facing[2] / l];
                            let cam = Vec3::new(b[0] - f[0] * n[0], b[1] + n[1], b[2] - f[1] * n[0]);
                            let at = Vec3::new(b[0] + f[0] * n[2], b[1], b[2] + f[1] * n[2]);
                            dev.free = Some(dev_menu::FreeCam::looking(cam, at));
                        }
                    }
                }
                // NEOPETS_SHOT_WARP="tick:x,z,y": the hero placed on the ground below y.
                if let Some((k, r)) = crate::envs::var("NEOPETS_SHOT_WARP").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.to_string(), b.to_string())) {
                    let n: Vec<f32> = r.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                    if k.trim().parse::<u64>().ok() == Some(play.play.ticks) && n.len() == 3 {
                        let y = play.play.world.ground_at(n[0], n[1], n[2]).unwrap_or(n[2]);
                        let f = play.play.player.loco.facing;
                        play.play.player.loco.teleport([n[0], y, n[1]], f);
                    }
                }
                for (f, k) in crate::envs::var("NEOPETS_TRACE_LEVEL").unwrap_or_default().split(',').filter_map(|e| e.split_once('@')) {
                    if k.trim().parse::<u64>().ok() == Some(play.play.ticks) {
                        if let Ok(f) = f.trim().parse() {
                            play.play.state.set_level(f, true);
                        }
                    }
                }
            }
            // NEOPETS_TRACE_NETCHAR (diagnostic, host and joiner): the clip, progress and rate of
            // the enemy nearest player 1, every 30 ticks (to see the joiner's play as the host's).
            if crate::envs::var_os("NEOPETS_TRACE_NETCHAR").is_some() && play.play.ticks % 30 == 0 {
                let p = &play.play;
                let h = p.player.loco.position();
                let d = |c: &crate::play::Character| (c.position[0] - h[0]).powi(2) + (c.position[2] - h[2]).powi(2);
                let n = p.characters.iter().filter(|c| c.enemy.is_some()).count();
                println!("NETCHAR {} tick {}: {} characters, {} enemies, world {}", if p.net_follow { "joiner" } else { "host" }, p.ticks, p.characters.len(), n, p.world.pack);
                if let Some(c) = p.characters.iter().filter(|c| c.enemy.is_some() && !c.inactive).min_by(|a, b| d(a).total_cmp(&d(b))) {
                    let k = c.anim.clip_state();
                    println!("NETCHAR {} tick {}: {} ({}, {}) d {:.1} clip {} progress {:.3} rate {:.2}", if p.net_follow { "joiner" } else { "host" }, p.ticks, c.name, c.slot, c.ordinal, d(c).sqrt(), k.action, k.progress, c.anim.rate());
                }
            }
            // NEOPETS_NET_LEAVEAT=T (diagnostic, hosting or joining): this side leaves the online
            // game on play tick T, as the Join or Host row's press would.
            if crate::envs::var("NEOPETS_NET_LEAVEAT").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) && netr.role != net::Role::Off {
                netr.request = Some(net::Request::Leave);
                info!("net: leaving on tick {} (diagnostic)", play.play.ticks);
            }
            // NEOPETS_NET_HITP="T:k" (diagnostic, hosting or local co-op): on play tick T the
            // player of seat k (0 is player 2) takes a hit of 5, as an enemy's would.
            if let Some((t, k)) = crate::envs::var("NEOPETS_NET_HITP").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<usize>().ok()?))) {
                if t == play.play.ticks && k < play.play.others.len() && !play.play.net_follow {
                    play.play.swap_player(k);
                    play.play.diag_hurt(5.0);
                    play.play.swap_player(k);
                    info!("net: player {} hit on tick {t} (diagnostic)", k + 2);
                }
            }
            // NEOPETS_NET_BLOCK="T:dx,dz" (diagnostic, hosting): on play tick T the current
            // world's block nearest player 1 is moved by (dx, dz), its box with it (the place alone,
            // as a push moves it: the box is the corner plus the displacement from home; before user
            // reports 457 and 458 the corner was moved too, which put the box twice as far).
            // NEOPETS_TRACE_BLOCKS: every 60 ticks, the current world's moved blocks.
            if let Some((t, d)) = crate::envs::var("NEOPETS_NET_BLOCK").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| {
                let n: Vec<f32> = b.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                Some((a.trim().parse::<u64>().ok()?, [*n.first()?, *n.get(1)?]))
            }) {
                if t == play.play.ticks && !play.play.net_follow {
                    let h = play.play.player.loco.position();
                    if let Some((i, b)) = play.play.world.blocks.iter_mut().enumerate().min_by(|a, b| ((a.1.position[0] - h[0]).hypot(a.1.position[2] - h[2])).total_cmp(&(b.1.position[0] - h[0]).hypot(b.1.position[2] - h[2]))) {
                        b.position[0] += d[0];
                        b.position[2] += d[1];
                        info!("net: block {i} moved to {:?} (diagnostic)", b.position);
                    }
                }
            }
            if crate::envs::var_os("NEOPETS_TRACE_BLOCKS").is_some() && play.play.ticks % 60 == 0 {
                let moved: Vec<String> = play.play.world.blocks.iter().enumerate().filter(|(_, b)| (0..3).any(|k| (b.position[k] - b.home[k]).abs() > 1e-3)).map(|(i, b)| format!("{i} at {:?}", b.position.map(|v| (v * 10.0).round() / 10.0))).collect();
                println!("BLOCKS {} tick {}: world {} has {} blocks, moved {:?}", if play.play.net_follow { "joiner" } else { "host" }, play.play.ticks, play.play.world.pack, play.play.world.blocks.len(), moved);
            }
            // NEOPETS_TRACE_TALKSTATE (diagnostic): the dialogue and scene state every 60 ticks.
            if crate::envs::var_os("NEOPETS_TRACE_TALKSTATE").is_some() && play.play.ticks % 60 == 0 {
                let p = &play.play;
                println!("TALKSTATE tick {}: dialogue {} box open {} asking {} partner {:?} held {} cut {:?} fade {:.2} job {:?} bars {:.2} state {} flags {}", p.ticks, p.dialogue_open, p.textbox.open, p.textbox.asking(), p.talk_partner, p.held, p.cut.map(|c| c.state), p.fade.alpha, p.job_pack(), p.bars.progress, p.player.loco.state, p.state.flags.len());
            }
            // NEOPETS_TRACE_COOPPOS (diagnostic): every player's position, hero and camera eye
            // every 60 ticks (local co-op).
            if crate::envs::var_os("NEOPETS_TRACE_COOPPOS").is_some() && play.play.ticks % 60 == 0 && !play.play.others.is_empty() {
                let p = &play.play;
                let row = |q: &crate::play::Player| format!("{:?} who {} eye {:?} flash {} items {}", q.loco.position().map(|v| v.round()), q.who, q.camera.eye.map(|v| v.round()), q.hero_flash, q.items_drawn.len());
                let others: Vec<String> = p.others.iter().map(row).collect();
                println!("COOPPOS tick {}: p1 {} | {}", p.ticks, row(&p.player), others.join(" | "));
            }
            debug_tools::window_replay(&mut play.play, &mut input);
            // NEOPETS_NET_GAMEOVER=T (diagnostic, not on a joiner): every player falls on play
            // tick T (the game-over page); NEOPETS_NET_CONTINUE: Cross on the page every second.
            if !play.play.net_follow {
                if crate::envs::var("NEOPETS_NET_GAMEOVER").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                    // NEOPETS_NET_SNAPSHOT: as if the game had been saved just before (Continue
                    // then reloads it instead of going to the title screen).
                    if crate::envs::var_os("NEOPETS_NET_SNAPSHOT").is_some() {
                        let mut slot = neopets_sim::save::Slot::empty();
                        play.play.write_slot(&mut slot, b"DIAG");
                        play.play.snapshot = Some(slot);
                    }
                    play.play.diag_game_over();
                    info!("net: game over forced on tick {}", play.play.ticks);
                }
                if let Some(t) = crate::envs::var("NEOPETS_NET_GAMEOVER").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&t| play.play.ticks > t && (play.play.ticks - t) % 120 == 0) {
                    let p = &play.play;
                    info!("net: {} ticks after the fall: state {} hero {} page {:?} flag E {} mode {} timer E {} clip {:?} hp {} others down {:?} job {} dialogue {}", p.ticks - t, p.player.loco.state, p.hero_index, p.death.page, p.death.flag_e, p.death.mode, p.death.timer_e.running(), p.player.hero.clip_state(), p.player.hero_hp, p.others.iter().map(|o| o.down).collect::<Vec<_>>(), p.job.is_some(), p.dialogue_open);
                }
                // NEOPETS_NET_MOVIE="T:m": movie m queued on play tick T, as a script would.
                if let Some((t, m)) = crate::envs::var("NEOPETS_NET_MOVIE").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u16>().ok()?))) {
                    if t == play.play.ticks {
                        // Queued before this tick's count of new movies: sent here.
                        play.play.state.movie_queue.push(m);
                        if netr.any_peer() {
                            netr.push_event(net::Event::Movie(m));
                        }
                    }
                }
                // NEOPETS_NET_P2HP="T:hp": player 2's health set on play tick T.
                if let Some((t, hp)) = crate::envs::var("NEOPETS_NET_P2HP").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<i32>().ok()?))) {
                    if t == play.play.ticks {
                        if let Some(o) = play.play.others.first_mut() {
                            o.hero_hp = hp;
                            info!("net: player 2's health set to {hp}");
                        }
                    }
                }
                // NEOPETS_NET_PET="T:type": a petpet of that type activated on play tick T (after
                // any fresh game the start makes).
                if let Some((t, ty)) = crate::envs::var("NEOPETS_NET_PET").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<i32>().ok()?))) {
                    if t == play.play.ticks {
                        play.play.activate_pet(ty, 30000, 30000);
                        info!("net: petpet {ty} activated on tick {t}");
                    }
                    if play.play.ticks > t && (play.play.ticks - t) % 300 == 0 {
                        let p = &play.play;
                        info!("net: petpet {} ({}) character {:?} found {} at {:?}", ty, p.last_pet, p.pet_char, p.pet_char.is_some_and(|id| p.characters.iter().any(|c| c.id == id)), p.pet_char.and_then(|id| p.characters.iter().find(|c| c.id == id)).map(|c| (c.pack, c.slot, c.ordinal, c.inactive)));
                    }
                }
                // NEOPETS_NET_BOSSHP="T:hp[;T:hp...]": every boss of the world set to hp on tick T
                // (as hits would; the monster bar follows).
                for (t, hp) in crate::envs::var("NEOPETS_NET_BOSSHP").unwrap_or_default().split(';').filter_map(|e| e.split_once(':')).filter_map(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<i32>().ok()?))) {
                    if t == play.play.ticks {
                        play.play.diag_gelert_hp(hp);
                        info!("net: bosses set to {hp} on tick {t}");
                    }
                }
                // NEOPETS_TRACE_NETCLIP: the host's own hero's clip every 30 ticks (to compare).
                if crate::envs::var_os("NEOPETS_TRACE_NETCLIP").is_some() && play.play.ticks % 30 == 0 {
                    println!("NETCLIP host tick {}: hero state {} clip {:?} rate {:.2}", play.play.ticks, play.play.player.loco.state, play.play.player.hero.clip_state(), play.play.player.loco.rate);
                }
                // NEOPETS_NET_STOPAT=T: hosting (or joining) stopped on play tick T.
                if crate::envs::var("NEOPETS_NET_STOPAT").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                    netr.request = Some(net::Request::Leave);
                }
                // NEOPETS_NET_REMOVE=T: the Multiplayer page's Remove player 2 on play tick T.
                if crate::envs::var("NEOPETS_NET_REMOVE").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) && netr.any_peer() {
                    netr.request = Some(net::Request::Remove);
                }
                // NEOPETS_NET_NOTICE=T: the saved notice sent on play tick T, as a save would.
                if crate::envs::var("NEOPETS_NET_NOTICE").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) && netr.any_peer() {
                    netr.push_event(net::Event::Notice(net::NOTICE_SAVED));
                }
                if crate::envs::var_os("NEOPETS_NET_CONTINUE").is_some() && play.play.death.page.is_some() && play.play.ticks % 60 == 0 {
                    input.jump = true;
                    info!("net: Cross on the game-over page on tick {}", play.play.ticks);
                }
            }
            // NEOPETS_TRACE_SETFLAG="tick:flag[,...]" in a window too (diagnostic, not on a
            // joiner): a story flag set on those play ticks, as in the trace.
            if !play.play.net_follow {
                for g in crate::envs::var("NEOPETS_TRACE_SETFLAG").unwrap_or_default().split(',') {
                    let n: Vec<u64> = g.split(':').filter_map(|x| x.trim().parse().ok()).collect();
                    if let [t, flag] = n[..] {
                        if t == play.play.ticks {
                            play.play.state.set(flag as u16, true);
                        }
                    }
                }
                // NEOPETS_COOP_TALK="tick:name[:look]" in a window too (diagnostic, hosting or
                // local co-op): player 2 (online, the joiner's) put in front of that character on
                // that play tick, pressing Square (not with :look, which only shows its prompt).
                if let Some((t, rest)) = crate::envs::var("NEOPETS_COOP_TALK").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().ok(), b.to_string())) {
                    if t == Some(play.play.ticks) {
                        let (name, look) = match rest.strip_suffix(":look") {
                            Some(n) => (n.to_string(), true),
                            None => (rest, false),
                        };
                        let found = play.play.diag_p2_talk_at(&name, !look);
                        info!("co-op test: player 2 at {name} on play tick {t:?}: {found}");
                    }
                }
                // NEOPETS_BOSS_DEFEAT="tick" in a window too: the developer menu's defeat of
                // every enemy and boss on that play tick (diagnostic, for a screenshot).
                if let Some(k) = crate::envs::var("NEOPETS_BOSS_DEFEAT").ok().and_then(|v| v.split(',').next()?.trim().parse::<u64>().ok()) {
                    if play.play.ticks == k {
                        let n = play.play.diag_defeat_bosses();
                        info!("developer defeat on play tick {k}: {n} acted on");
                    }
                }
            }
            // Players in separate worlds (net/apart.rs): the joiner going apart takes the door the
            // host handed over with its own game; while apart, each side's story changes go out
            // and the other's come in, and a fallen joiner gets up by itself.
            if let Some((n, at)) = netr.apart_start.take() {
                // NEOPETS_NET_APART_BACK="x,z,y" (diagnostic, joining; user report 435): a walk into the
                // next area puts this side's hero there instead (back on the host's world's ground
                // before its own game made the next area current).
                let back = crate::envs::var("NEOPETS_NET_APART_BACK").ok().filter(|_| n == u16::MAX).and_then(|v| {
                    let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    Some([*n.first()?, *n.get(2)?, *n.get(1)?])
                });
                let at = back.unwrap_or(at);
                play.play.go_apart();
                // Where the host had player 2 when it went (its last state may be a tick behind).
                if at != [0.0; 3] {
                    let f = play.play.player.loco.facing;
                    play.play.player.loco.teleport(at, f);
                }
                // 0xFFFF: player 2 walked into the next area; this side's game makes it current
                // as its hero stands there (no door).
                if n != u16::MAX {
                    play.play.take_door(n as usize);
                }
                netr.start_story(&play.play.state);
                info!("net: apart: this side's game took door {n} ({})", play.play.last_door);
            }
            if netr.any_apart() {
                // The world is 0 while a load runs (not yet anywhere).
                let me = (if play.play.job.is_some() { 0 } else { play.play.world.pack }, play.play.player.hero_hp, play.play.player.hero_mp, play.play.player.loco.position());
                netr.apart_sync(&mut play.play.state, me);
                if play.play.net_apart {
                    play.play.apart_down_step();
                    if crate::envs::var_os("NEOPETS_TRACE_APART").is_some() {
                        static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
                        if let Ok(mut l) = LAST.lock() {
                            if *l != play.play.last_door {
                                info!("net: apart door line on tick {}: {} (world {}, buffer {:?})", play.play.ticks, play.play.last_door, play.play.world.pack, play.play.world.buffer);
                                *l = play.play.last_door.clone();
                            }
                        }
                    }
                    if crate::envs::var_os("NEOPETS_TRACE_APART").is_some() && play.play.ticks % 300 == 0 {
                        let p = &play.play;
                        info!("net: apart tick {}: world {} job {:?} at {:?} state {} dialogue {} cut {} | {}", p.ticks, p.world.pack, p.job.is_some(), p.player.loco.position().map(|v| v.round()), p.player.loco.state, p.dialogue_open, p.cut.is_some_and(|c| c.state != 0), p.last_door);
                    }
                }
            }
            // NEOPETS_NET_P2AT="T:x,z,y" (diagnostic, hosting): player 2 put there on play tick T;
            // NEOPETS_NET_AT="T:x,z,y" (not following): player 1 the same. Its camera is put behind
            // it, as a joining player's is.
            for (key, p2) in [("NEOPETS_NET_P2AT", true), ("NEOPETS_NET_AT", false)] {
                if let Some((t, at)) = crate::envs::var(key).ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| {
                    let n: Vec<f32> = b.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    Some((a.trim().parse::<u64>().ok()?, [*n.first()?, *n.get(2)?, *n.get(1)?]))
                }) {
                    if t == play.play.ticks && !play.play.net_follow && play.play.diag_put(p2 as usize, at) {
                        info!("net: {} put at {at:?} on tick {t}", if p2 { "player 2" } else { "player 1" });
                    }
                }
            }
            // NEOPETS_NET_P2WHINNY=T (diagnostic, hosting; user report 435): on play tick T player 2 is put 2.5 from
            // the Whinny nearest player 1, on its far side from player 1.
            if !play.play.net_follow && crate::envs::var("NEOPETS_NET_P2WHINNY").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                let p1 = play.play.player.loco.position();
                let pack = play.play.world.pack;
                let flat = |a: [f32; 3]| (a[0] - p1[0]).hypot(a[2] - p1[2]);
                let near = play.play.characters.iter().filter(|c| c.pack == pack && c.whinny.is_some()).map(|c| c.position).min_by(|a, b| flat(*a).total_cmp(&flat(*b)));
                if let (Some(w), Some(o)) = (near, play.play.others.first_mut()) {
                    let l = flat(w).max(1e-3);
                    let at = [w[0] + 2.5 * (w[0] - p1[0]) / l, w[1], w[2] + 2.5 * (w[2] - p1[2]) / l];
                    let f = o.loco.facing;
                    o.loco.teleport(at, f);
                    info!("net: player 2 put beside the Whinny at {w:?}, {:.1} from player 1, on tick {}", l + 2.5, play.play.ticks);
                }
            }
            // NEOPETS_NET_P2DOOR="T:n" (diagnostic, hosting): on play tick T player 2 is put in door
            // n of the current world with its door confirmed. NEOPETS_NET_DOORAT="T:n[;T:n...]" (not
            // following): player 1 the same, on each tick listed.
            for (key, p2) in [("NEOPETS_NET_P2DOOR", true), ("NEOPETS_NET_DOORAT", false)] {
                let list = crate::envs::var(key).unwrap_or_default();
                for (t, n) in list.split(';').filter_map(|v| v.split_once(':')).filter_map(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<usize>().ok()?))) {
                    if t == play.play.ticks && !play.play.net_follow {
                        if p2 {
                            play.play.diag_p2_door_at(n);
                        } else {
                            play.play.diag_door_at(n);
                        }
                        info!("net: {} put in door {n} of {} on tick {t}", if p2 { "player 2" } else { "player 1" }, play.play.world.pack);
                    }
                }
            }
            if play.play.diag_p1_square > 0 {
                play.play.diag_p1_square -= 1;
                input.square = true;
            }
            // (Not while a welcome's game waits for the host's level files: part 57.)
            if netr.following() && play.play.net_follow && !netr.levels_wait() {
                // Online, joining (net.rs): this side's controller goes to the host as player 2's;
                // this side's game runs without it and is then put where the host's is.
                // NEOPETS_NET_WALK (diagnostic): this side walks ahead, jumping every 1.5 seconds.
                // NEOPETS_NET_WALK=circle: it also steers to one side, walking round in circles
                // (it does not end up against a wall).
                // NEOPETS_NET_SWITCHAT=T (diagnostic): this side holds L1 and R1 (the hero switch)
                // for play ticks T to T+5.
                if let Some(t) = crate::envs::var("NEOPETS_NET_SWITCHAT").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
                    if (t..t + 6).contains(&play.play.ticks) {
                        (input.guard, input.run) = (true, true);
                    }
                }
                // NEOPETS_NET_WALK_TICKS=n (diagnostic): the walk only for this side's first n play ticks.
                let walk_on = crate::envs::var("NEOPETS_NET_WALK_TICKS").ok().and_then(|v| v.trim().parse::<u64>().ok()).is_none_or(|n| play.play.ticks < n);
                if let Some(v) = crate::envs::var_os("NEOPETS_NET_WALK").filter(|_| walk_on) {
                    input.forward = 1.0;
                    // NEOPETS_NET_WALK=round: round in circles with no jumps (the motion trace).
                    if v == "circle" || v == "round" {
                        input.side = 0.6;
                    }
                    // NEOPETS_NET_WALK=pulse: a second walking, a second standing, in turn (for
                    // the response trace), no jumps.
                    if v == "pulse" {
                        input.forward = if (play.play.ticks / 60) % 2 == 0 { 1.0 } else { 0.0 };
                    } else if v == "slash" {
                        // NEOPETS_NET_WALK=slash: round in circles, a swing every 40 ticks.
                        input.side = 0.5;
                        input.attack = play.play.ticks % 40 == 20;
                    } else if v != "round" {
                        input.jump = play.play.ticks % 90 == 45;
                    }
                }
                // This side's D-pad and Triangle go to the host for player 2's panels (this side's
                // own game opens none).
                let pl = std::mem::take(&mut play.play.panel_latch);
                for (k, on) in [pl.up, pl.left, pl.right, pl.down, pl.triangle].into_iter().enumerate() {
                    netr.dpad[k] = netr.dpad[k].wrapping_add(on as u8);
                }
                // This side's Switch hero press goes to the host for this side's own player; this side's tick (with
                // no input of its own) took it as player 1's and started a swap of the host's hero here, put back by
                // the next state, and the host never heard of it (the multiplayer sweep, 2026-12-16).
                // NEOPETS_NET_SWITCH=0 (diagnostic): the old rule.
                if crate::envs::var("NEOPETS_NET_SWITCH").map_or(true, |v| v.trim() != "0") {
                    netr.dpad[5] = netr.dpad[5].wrapping_add(std::mem::take(&mut play.play.switch_latch) as u8);
                }
                let c = &mut netr.counts;
                c.0 = c.0.wrapping_add(input.jump as u8);
                // NEOPETS_TRACE_NETINPUT (diagnostic): each jump press as it leaves this side.
                if input.jump && crate::envs::var_os("NEOPETS_TRACE_NETINPUT").is_some() {
                    info!("net: jump {} pressed", c.0);
                }
                c.1 = c.1.wrapping_add(input.attack as u8);
                c.2 = c.2.wrapping_add(input.square as u8);
                let counts = netr.counts;
                let generation = netr.loaded;
                let ack = (netr.applied, netr.story_held.as_ref().map_or(0, |h| h.0));
                let mut out = net::Input::from_hero(&input, &pad, generation, counts, ack);
                out.dpad = netr.dpad;
                out.world = netr.world_held.as_ref().map_or(0, |h| h.0);
                out.seen = netr.seen_tick;
                // NEOPETS_NET_ITEMCMD="T:kind:a:b" (diagnostic): an item-screen command from this
                // side on play tick T (net::cmd_of's numbering).
                if let Some(v) = crate::envs::var("NEOPETS_NET_ITEMCMD").ok() {
                    let n: Vec<u64> = v.split(':').filter_map(|x| x.trim().parse().ok()).collect();
                    if let [t, k, a, b] = n[..] {
                        if t == play.play.ticks {
                            netr.cmds.push_back((k as u8, a as u16, b as u16));
                            info!("net: item-screen command {k} {a} {b} sent to the host (diagnostic)");
                        }
                    }
                }
                if let Some(&(k, a, b)) = netr.cmds.front() {
                    out.cmd = (netr.cmds_done.wrapping_add(1), k, a, b);
                }
                out.seq = play.play.ticks as u32;
                netr.outgoing = Some(out);
                // The host's voices that ended here (or never started) are forgotten (net.rs
                // `Net::voices`), and all of them with a new game here.
                if netr.voices_game != play.play.generation {
                    netr.voices_game = play.play.generation;
                    netr.voices.clear();
                    netr.unplayed.clear();
                }
                // NEOPETS_NET_KEEP_VOICES (diagnostic): kept until a stop, as before 2026-12-14.
                if crate::envs::var_os("NEOPETS_NET_KEEP_VOICES").is_none() {
                    for id in &play.play.sound_finished {
                        netr.voices.remove(id);
                    }
                }
                // This side's own voices are numbered above the host's 32-bit ones
                // (`Play::own_hero_sounds`).
                play.play.sound.ids_from(1 << 32);
                // NEOPETS_NET_OWN_SOUNDS=0 (diagnostic): this side's own player's sounds are the
                // host's, a round trip late, as before 2026-12-14.
                let own_sounds = crate::envs::var("NEOPETS_NET_OWN_SOUNDS").map_or(true, |v| v.trim() != "0");
                let sounds = play.play.sound.requests.len();
                let clips = (play.play.stinger_requests.len(), play.play.emote_requests.len());
                let movies = play.play.state.movie_queue.len();
                play.play.effects.share.mute = true;
                play.play.effects.share.log = None;
                // NEOPETS_TRACE_NETOWN (diagnostic): what this side's own game changes of the
                // shared story in its tick (the host's comes with its states).
                let own = crate::envs::var_os("NEOPETS_TRACE_NETOWN").is_some().then(|| {
                    let s = &play.play.state;
                    (s.flags.clone(), s.items.clone(), s.neopoints, s.collected.clone(), s.maps.clone(), play.play.job.is_some(), play.play.world.pack)
                });
                play.play.tick(&neopets_sim::hero::HeroInput::default(), neopets_sim::camera::CameraPad::default());
                // This side's own player moves at once from this side's controller (the host's
                // state then corrects it; play.rs `predict_own`).
                // Each tick's move numbered by this side's play tick, and the input sent (the
                // last of a frame's ticks) carries the number of its last move (several ticks in
                // one frame had one number before, and the host's place was compared with a move
                // up to 12 ticks old).
                let seq = play.play.ticks as u32;
                if let Some(t) = net::lag_trace() {
                    println!("NETLAG made {seq} {t}");
                }
                let swing_before = play.play.others.first().is_some_and(|o| o.loco.state == neopets_sim::hero::ATTACK);
                if input.attack && !swing_before && play.play.predict.attack_response.is_none() {
                    play.play.predict.attack_response = Some(play.play.ticks);
                }
                // This side's own player's sounds (its swings, with its moves; its footsteps,
                // landings, jump voice and warnings) are played at once, from its own view; the
                // rest of its own game's sounds are not (the host's come as events).
                let mine_from = play.play.sound.requests.len();
                let predicted = play.play.predict_own(&input, pad, seq);
                // NEOPETS_TRACE_SELF on a joiner: its own player as it draws it (player 2 here is the joiner's own).
                if let Some(n) = crate::envs::var("NEOPETS_TRACE_SELF").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) {
                    if play.play.ticks % n == 0 {
                        trace_self(&play.play, "join");
                    }
                }
                // Where this side's own camera faces after the tick goes with the controls, and the
                // host turns its copy of the camera to it (bug reports 440 and 441: the mouse's turns
                // never reached the host, which walked the player the old way and pulled it back).
                // NEOPETS_NET_YAW=0 (diagnostic): not sent, as before.
                let yaw = play.play.others.first().filter(|_| predicted && crate::envs::var("NEOPETS_NET_YAW").map_or(true, |v| v.trim() != "0")).map(|o| o.camera.yaw());
                if let Some(o) = netr.outgoing.as_mut() {
                    o.set_yaw(yaw);
                }
                if own_sounds {
                    let (eye, forward, _, _) = play.play.view();
                    play.play.own_hero_sounds(net::listener_of(eye, forward));
                }
                let mine: Vec<neopets_sim::sound::Request> = if own_sounds { play.play.sound.requests.drain(mine_from..).collect() } else { Vec::new() };
                if crate::envs::var_os("NEOPETS_TRACE_OWNSOUND").is_some() {
                    for r in &mine {
                        if let neopets_sim::sound::Request::Play { block, cue, volume, .. } = r {
                            println!("OWNSOUND tick {} played here: block {block} cue {cue} volume {volume}", play.play.ticks);
                        }
                    }
                }
                if let Some(o) = netr.outgoing.as_mut() {
                    o.seq = seq;
                }
                // Each tick's controls go again with the next messages (a message lost or late,
                // or a frame of two ticks, loses none).
                if let Some(s) = netr.outgoing.map(|o| o.step()) {
                    netr.remember_step(s);
                }
                // They go now, not with the next frame's messages (a frame later: up to 17 ms at
                // 60 frames a second; NEOPETS_NET_SEND_LATE, diagnostic, keeps the old way).
                if crate::envs::var_os("NEOPETS_NET_SEND_LATE").is_none() {
                    netr.flush_input();
                }
                // NEOPETS_TRACE_PREDICT (diagnostic): how many ticks from a press of the stick
                // to this side's own player moving, and from an attack press to its swing.
                if crate::envs::var_os("NEOPETS_TRACE_PREDICT").is_some() {
                    let now = play.play.ticks;
                    let swinging = play.play.others.first().is_some_and(|o| o.loco.state == neopets_sim::hero::ATTACK);
                    let a = &mut play.play.predict.attack_response;
                    if let Some(t) = *a {
                        if swinging {
                            println!("PREDICT attack response {} ticks", now - t);
                            *a = None;
                        } else if now - t > 120 {
                            *a = None;
                        }
                    }
                    let pushing = input.forward != 0.0 || input.side != 0.0;
                    if let Some(at) = play.play.others.first().map(|o| o.loco.position()) {
                        let now = play.play.ticks;
                        let r = &mut play.play.predict.response;
                        if pushing && !r.2 {
                            (r.0, r.1) = (Some(now), at);
                        }
                        r.2 = pushing;
                        if let Some(t) = r.0 {
                            if (at[0] - r.1[0]).hypot(at[2] - r.1[2]) > 0.1 {
                                println!("PREDICT response {} ticks", now - t);
                                r.0 = None;
                            }
                        }
                    }
                }
                if let Some((flags, items, np, collected, maps, job, pack)) = own {
                    let s = &play.play.state;
                    let added: Vec<u16> = s.flags.difference(&flags).copied().collect();
                    let removed: Vec<u16> = flags.difference(&s.flags).copied().collect();
                    let mut changed: Vec<(u16, u32, u32)> = s.items.iter().filter(|(k, v)| items.get(k) != Some(v)).map(|(&k, &v)| (k, items.get(&k).copied().unwrap_or(0), v)).chain(items.iter().filter(|(k, _)| !s.items.contains_key(k)).map(|(&k, &v)| (k, v, 0))).collect();
                    changed.sort_unstable();
                    let coll: Vec<u32> = s.collected.symmetric_difference(&collected).copied().collect();
                    let mp: Vec<u32> = s.maps.symmetric_difference(&maps).copied().collect();
                    let load = !job && play.play.job.is_some();
                    if !added.is_empty() || !removed.is_empty() || !changed.is_empty() || s.neopoints != np || !coll.is_empty() || !mp.is_empty() || load || play.play.world.pack != pack {
                        println!("NETOWN joiner tick {}: flags +{:?} -{:?}, items {:?}, NP {} -> {}, collected {:?}, maps {:?}, load started {} ({}), world {} -> {}", play.play.ticks, added, removed, changed, np, s.neopoints, coll, mp, load, play.play.last_door, pack, play.play.world.pack);
                    }
                }
                // The joiner hears the host's sounds, not its own game's (net.rs events).
                // NEOPETS_TRACE_NETEV: the events played so far, every 300 ticks (diagnostic).
                if crate::envs::var_os("NEOPETS_TRACE_NETEV").is_some() && play.play.ticks % 300 == 0 {
                    let cpu = std::mem::take(&mut netr.cpu_us);
                    let own_stalls = std::mem::take(&mut netr.own_smooth.2);
                    let own_jerks = std::mem::take(&mut netr.own_jerk.1);
                    let voices_ns = std::mem::take(&mut netr.voices_ns);
                    println!("NETEV joiner tick {}: {} host events played, {} own sound requests dropped this tick; {} states since the last line, largest gap {} ms, {} ticks with no new state; the host's hero stalled {} times, largest step {:.2}; buffer {} (most {}, holding {}); apply {:.1} us a tick; your hero stalled {} times, jerked {} times; {} host voices kept ({:.1} us a tick here; the sound pass {} requests, {:.1} us a tick)", play.play.ticks, netr.applied, play.play.sound.requests.len() - sounds, netr.gap_states, netr.gap_max, netr.repeats, netr.smooth.2, netr.smooth.3, netr.queue.len(), netr.queue_most, netr.hold, cpu as f32 / 300.0, own_stalls, own_jerks, netr.voices.len(), voices_ns as f32 / 300_000.0, audio_view::REQUEST_COUNT.swap(0, std::sync::atomic::Ordering::Relaxed), audio_view::REQUEST_NS.swap(0, std::sync::atomic::Ordering::Relaxed) as f32 / 300_000.0);
                    netr.queue_most = 0;
                    (netr.gap_states, netr.gap_max, netr.repeats) = (0, 0, 0);
                    (netr.smooth.2, netr.smooth.3) = (0, 0.0);
                }
                play.play.drop_sounds_since(sounds);
                play.play.sound.requests.extend(mine);
                play.play.stinger_requests.truncate(clips.0);
                play.play.emote_requests.truncate(clips.1);
                play.play.state.movie_queue.truncate(movies);
                play.play.motor = None;
                let table = play.play.effect_table.clone();
                // The joiner hears from its own view (player 2's camera, or the host's cutscene).
                let ears = {
                    let (eye, forward, _, _) = play.play.view();
                    net::listener_of(eye, forward)
                };
                // The placed host voices' volume and pan from this side's view, each tick.
                {
                    let started = std::time::Instant::now();
                    let ids: Vec<usize> = netr.voices.keys().copied().collect();
                    for id in ids {
                        let r = net::hear(neopets_sim::sound::Request::Set { id, volume: 0, pan: None }, &mut netr.voices, &ears);
                        play.play.sound.requests.push(r);
                    }
                    netr.voices_ns += started.elapsed().as_nanos() as u64;
                }
                // The host's events and state, with a safety net: should one make this side fail
                // (a damaged or hostile message the checks missed), this side leaves the host's
                // game rather than the game closing.
                let incoming = std::mem::take(&mut netr.incoming);
                let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                for e in incoming {
                    match e {
                        net::Event::Own { id, seat, kind } if kind == net::OWN_TALK => {
                            // Another window's talk (bug report 454): not heard here.
                            let mine = seat as usize == netr.my_seat;
                            if !mine {
                                netr.unplayed.insert(id as usize);
                            }
                            if crate::envs::var_os("NEOPETS_TRACE_TALKSOUND").is_some() {
                                println!("TALKSOUND joiner tick {}: voice {id} of seat {seat}'s talk {}", play.play.ticks, if mine { "played" } else { "passed over" });
                            }
                        }
                        net::Event::Own { id, seat, kind } => {
                            let mine = own_sounds && seat as usize == netr.my_seat && (kind == net::OWN_STEPS || play.play.ticks <= play.play.predict.swing_heard);
                            if mine {
                                netr.unplayed.insert(id as usize);
                            }
                            if crate::envs::var_os("NEOPETS_TRACE_OWNSOUND").is_some() && seat as usize == netr.my_seat {
                                println!("OWNSOUND tick {} host's copy of voice {id} (kind {kind}): {}", play.play.ticks, if mine { "passed over" } else { "played" });
                            }
                        }
                        net::Event::Voice { id, .. } if netr.unplayed.contains(&(id as usize)) => {}
                        net::Event::Voice { id, emitter, base, r, r0 } => {
                            netr.voices.insert(id as usize, (emitter, base, r, r0));
                        }
                        net::Event::Sound(neopets_sim::sound::Request::Play { id, .. }) if netr.unplayed.remove(&id) => {}
                        net::Event::Sound(r) => {
                            let r = net::hear(r, &mut netr.voices, &ears);
                            play.play.sound.requests.push(r);
                        }
                        net::Event::Fx(op) => {
                            let p = &mut play.play;
                            p.effects.apply(&table, &op, &mut p.net_fx, &mut p.rng);
                        }
                        net::Event::Stinger(k) => play.play.stinger_requests.push(k),
                        net::Event::Emote(b, s, l) => play.play.emote_requests.push((b, s, l)),
                        net::Event::Movie(m) => play.play.state.movie_queue.push(m),
                        net::Event::Rumble(level, count) => play.play.motor = Some(neopets_sim::rumble::Send { level, count }),
                        net::Event::Notice(n) => {
                            info!("net: the host's notice {n}");
                            netr.notice = net::notice_text(n).map(String::from);
                        }
                        // Part 57: what the host's level events and chests did.
                        net::Event::Level(pack, line) => play.play.net_level_in(pack, &line),
                        net::Event::Chest(pack, id) => play.play.net_chest_in(pack, id),
                    }
                }
                }));
                let mut bad_host = applied.is_err();
                // Only a state of the world loaded here (one from before a world change waits).
                netr.queue_most = netr.queue_most.max(netr.queue.len());
                if let Some(s) = netr.next_state().filter(|s| s.generation == netr.loaded) {
                    let started = std::time::Instant::now();
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play.play.apply_net_state(&s))).is_err() {
                        bad_host = true;
                    }
                    // NEOPETS_TRACE_NETCLIP (diagnostic): the host's hero's clip here every 30 ticks.
                    if crate::envs::var_os("NEOPETS_TRACE_NETCLIP").is_some() && play.play.ticks % 30 == 0 {
                        println!("NETCLIP joiner tick {}: host hero state {} clip {:?}", play.play.ticks, play.play.player.loco.state, play.play.player.hero.clip_state());
                    }
                    netr.cpu_us = netr.cpu_us.saturating_add(started.elapsed().as_micros() as u64);
                    // NEOPETS_TRACE_NETEV: the host's hero here, a tick with no movement after one
                    // with (a stall) and the largest one-tick step, counted for the trace line.
                    {
                        let at = play.play.player.loco.position();
                        let d = netr.smooth.0.map_or(0.0, |b: [f32; 3]| ((at[0] - b[0]).powi(2) + (at[2] - b[2]).powi(2)).sqrt());
                        if d < 0.001 && netr.smooth.1 > 0.05 {
                            netr.smooth.2 += 1;
                        }
                        if d < 2.0 {
                            netr.smooth.3 = netr.smooth.3.max(d);
                        }
                        netr.smooth.0 = Some(at);
                        netr.smooth.1 = d;
                        if let Some(at) = play.play.others.first().map(|o| o.loco.position()) {
                            let d = netr.own_smooth.0.map_or(0.0, |b: [f32; 3]| ((at[0] - b[0]).powi(2) + (at[2] - b[2]).powi(2)).sqrt());
                            if d < 0.001 && netr.own_smooth.1 > 0.05 {
                                netr.own_smooth.2 += 1;
                            }
                            let step = netr.own_smooth.0.map_or([0.0; 3], |b: [f32; 3]| [at[0] - b[0], 0.0, at[2] - b[2]]);
                            let prev = netr.own_jerk.0;
                            let (l0, l1) = (prev[0].hypot(prev[2]), step[0].hypot(step[2]));
                            if l0 > 0.02 && l1 > 0.02 && (prev[0] * step[0] + prev[2] * step[2] < 0.0 || (l1 - l0).abs() > 0.5 * l0.max(l1)) {
                                netr.own_jerk.1 += 1;
                            }
                            // NEOPETS_TRACE_MOTION (diagnostic): each tick's step of both heroes
                            // here, whether this side's is predicted, and the buffer.
                            if crate::envs::var_os("NEOPETS_TRACE_MOTION").is_some() {
                                println!("MOTION tick {} own {:.4} host {:.4} predict {} starve {} queue {} state {} host state {} from {}", play.play.ticks, step[0].hypot(step[2]), netr.smooth.1, play.play.predict.active as u8, netr.starve, netr.queue.len(), play.play.others[0].loco.state, play.play.player.loco.state, s.tick);
                            }
                            netr.own_jerk.0 = step;
                            netr.own_smooth.0 = Some(at);
                            netr.own_smooth.1 = d;
                        }
                    }
                    // The host walked on into a world this side's game did not: after 1.5 seconds
                    // (no load running here) ask for a new welcome.
                    if s.pack != play.play.world.pack && play.play.job.is_none() {
                        netr.mismatch += 1;
                    } else {
                        netr.mismatch = 0;
                    }
                    if netr.mismatch > 90 {
                        netr.mismatch = 0;
                        netr.ask_resync();
                    }
                }
                if bad_host {
                    netr.drop_host();
                }
                if crate::envs::var_os("NEOPETS_TRACE_NETEV").is_some() && play.play.ticks % 300 == 0 {
                    let p = &play.play;
                    println!("NETFX joiner tick {} (missing {:?}) (told {:?}): {} particles, {} spawners, {} objects, {} shots, music {:?} bank {:?}, fade {}, bars {:.2}, message {:?}, flags {} items {} NP {}, world items {} broken {} hidden {}, objects {:?}, monster bar {:?}, boss hp {:?}, pet {:?}", p.ticks, netr.world_held.as_ref().map(|h| h.1.chars.iter().filter(|k| !p.characters.iter().any(|c| (c.pack, c.slot, c.ordinal as u32) == **k)).count()), netr.world_held.as_ref().map(|h| (h.0, h.1.items.len(), h.1.items.iter().filter(|e| e.0 == p.world.pack || p.other.as_ref().is_some_and(|o| o.pack == e.0)).count(), h.1.pack)), p.effects.live_particles(), p.effects.live_spawners(), p.effects.objects.iter().flatten().count(), p.shots.slots.iter().flatten().count(), p.music.channels.map(|c| (c.stream, c.volume)), p.bank_music.playing, p.fade.alpha, p.bars.progress, p.message.map(|m| m.0), p.state.flags.len(), p.state.items.len(), p.state.neopoints, p.pools.iter().filter(|(k, _)| **k == p.world.pack || p.other.as_ref().is_some_and(|o| o.pack == **k)).map(|(_, pl)| pl.live()).sum::<usize>(), p.world.breakables.iter().filter(|b| b.state == 2).count(), p.characters.iter().filter(|c| c.inactive).count(), p.world.object_anims.iter().enumerate().filter(|(_, o)| o.state != 3).map(|(i, o)| (i, o.state, o.drawn)).collect::<Vec<_>>(), p.monster_bar.target.map(|_| (p.monster_bar.name.clone(), p.monster_bar.fill)), p.characters.iter().filter(|c| c.boss.is_some() || c.gnarfas.is_some() || c.knight.is_some() || c.gelert.is_some() || c.ixi.is_some() || c.serpent.is_some()).map(|c| c.hp).collect::<Vec<_>>(), p.pet_char.and_then(|id| p.characters.iter().find(|c| c.id == id)).map(|c| (c.pack, c.slot, c.ordinal, c.position.map(|v| (v * 10.0).round() / 10.0))));
                    println!("NETREEDS joiner tick {}: {} reeds down", play.play.ticks, play.play.net_reeds().iter().map(|e| (0..e.2 as usize).filter(|k| e.3[k / 4] >> (2 * (k % 4)) & 3 != 0).count()).sum::<usize>());
                }
            } else {
                let sounds = play.play.sound.requests.len();
                let clips = (play.play.stinger_requests.len(), play.play.emote_requests.len());
                let movies = play.play.state.movie_queue.len();
                let swaps_before = play.play.swaps;
                // Online, hosting: the gameplay effects are logged for the joiner (net.rs).
                let hosting = netr.role == net::Role::Host && netr.any_peer();
                play.play.effects.share.mute = false;
                if hosting {
                    play.play.effects.share.log.get_or_insert_with(Vec::new);
                } else {
                    play.play.effects.share.log = None;
                }
                {
                    let _span = crate::perf::span("sim:tick");
                    play.play.tick(&input, pad);
                }
                // NEOPETS_TRACE_SELF=n (diagnostic, the multiplayer sweep): every n play ticks each player's place, state,
                // health and the like, the world, Neopoints, items and flags; on a host its joiners too (their real places).
                if let Some(n) = crate::envs::var("NEOPETS_TRACE_SELF").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) {
                    if play.play.ticks % n == 0 {
                        trace_self(&play.play, if hosting { "host" } else { "alone" });
                    }
                }
                // NEOPETS_TRACE_SCENE=n in a window too (diagnostic): the scene report on each of the
                // first 11 ticks, then every n ticks, with the scripted walks' targets.
                if let Some(n) = crate::envs::var("NEOPETS_TRACE_SCENE").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) {
                    if play.play.ticks % n == 0 || play.play.ticks < 12 {
                        println!("SCENE {} | {} | walkers {:?}", play.play.diag_scene_report(), play.play.scene_status(), play.play.diag_walk_targets());
                    }
                }
                // Local co-op (coop.rs): player 2's tick after player 1's; online, player 2's input
                // comes from the joiner (net.rs).
                play.play.coop_remote = netr.role == net::Role::Host && netr.with_host() > 0;
                // Separate worlds online: any joiner in the host's world may go off alone.
                play.play.net_apart_ok = play.play.coop_remote;
                // A game started afresh while hosting (a developer warp) brings the joiners'
                // players back.
                if play.play.coop_remote {
                    let want = netr.with_host();
                    while play.play.others.len() < want && play.play.add_player() {}
                }
                if !play.play.others.is_empty() {
                    let n = play.play.others.len();
                    // Hosting: each joiner's next tick of controls, in its order.
                    if play.play.coop_remote {
                        netr.feed_inputs(&mut coop);
                    }
                    play.play.coop_hold = if play.play.coop_remote { coop.hold } else { [false; 3] };
                    let mut inputs: Vec<_> = (0..n).map(|i| coop.take(i)).collect();
                    // The autopilot (F7) plays the other players too on one PC (not a joiner's).
                    if !play.play.coop_remote {
                        play.play.coop_autopilot(&mut inputs);
                    }
                    // Menus set to Keep playing: the player with its page open stands
                    // (coop.rs `live_page`; its controller works the page).
                    let page_seat = menu.as_deref().filter(|m| coop::live_page(&play.play, &m.flow)).and_then(|_| play.play.menu_player.checked_sub(1));
                    if let Some(i) = page_seat.filter(|&i| i < inputs.len()) {
                        inputs[i] = Default::default();
                        if let Some(s) = coop.seats.get_mut(i) {
                            s.panel = Default::default();
                        }
                    }
                    for (i, o) in play.play.others.iter_mut().enumerate() {
                        o.switch_press |= coop.seats.get_mut(i).is_some_and(|s| std::mem::take(&mut s.switch));
                        let pl = coop.seats.get_mut(i).map(|s| std::mem::take(&mut s.panel)).unwrap_or_default();
                        let q = &mut o.dpad;
                        (q.up, q.left, q.right, q.down, q.triangle) = (q.up | pl.up, q.left | pl.left, q.right | pl.right, q.down | pl.down, q.triangle | pl.triangle);
                    }
                    play.play.coop_step(&inputs);
                    // NEOPETS_TRACE_FEED (diagnostic, hosting): each tick, whether each joiner's
                    // player was held and player 2's place.
                    if play.play.coop_remote && crate::envs::var_os("NEOPETS_TRACE_FEED").is_some() {
                        println!("FEED tick {} hold {:?} input {:?} p2 {:?}", play.play.ticks, coop.hold, netr.fed_input(), play.play.others.first().map(|o| o.loco.position().map(|v| (v * 100.0).round() / 100.0)));
                    }
                }
                // Doors take Only you: a joiner's player took a door alone; it goes off into its
                // own world.
                if let Some((seat, n)) = play.play.apart_door.take() {
                    netr.go_apart_seat(seat, n, &mut play.play);
                }
                // Apart: each joiner meets the host again when it reports this world, or a story
                // moment here (a movie, a hero switch, game over) calls it back.
                // (Player 1's own hero switch is play now, not a story moment.)
                let story = play.play.state.movie_queue.len() > movies || play.play.death.page.is_some() || play.play.death.flag_e;
                netr.host_rejoins(&mut play.play, story);
                // NEOPETS_NET_BREAK="first:every" (diagnostic, hosting): from that tick, on each
                // period, the hero breaks the nearest intact breakable and drops coins (so the
                // joiner's copy can be checked).
                if play.play.coop_remote {
                    if let Some((a, b)) = crate::envs::var("NEOPETS_NET_BREAK").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u64>().ok()?))) {
                        if play.play.ticks >= a && (play.play.ticks - a) % b.max(1) == 0 {
                            play.play.diag_break_nearest();
                            let n = play.play.dev_drop(160, 6.0);
                            info!("net test: broke the nearest breakable and dropped coins ({n} world items)");
                        }
                    }
                }
                // NEOPETS_NET_COINS="first:every" (diagnostic, hosting): from that tick, on each
                // period, coins dropped ahead of the host's hero (so a joiner beside it sees them).
                if play.play.coop_remote {
                    if let Some((a, b)) = crate::envs::var("NEOPETS_NET_COINS").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u64>().ok()?))) {
                        if play.play.ticks >= a && (play.play.ticks - a) % b.max(1) == 0 {
                            let n = play.play.dev_drop(160, 6.0);
                            info!("net test: dropped coins ahead of the host ({n} world items)");
                        }
                    }
                }
                // Online, hosting: the state after this tick, and a new welcome after a world change.
                if play.play.coop_remote {
                    // A world change, or a new game or load here (Continue after a game over): a
                    // new welcome. Walking into the loaded neighbour needs none (the joiner's own
                    // game makes the same move; it asks for a welcome if it ends up elsewhere).
                    let walked = play.play.swaps != swaps_before && play.play.job.is_none();
                    let own = std::mem::take(&mut play.play.net_own_sounds);
                    // A talk's sounds under Talk boxes set to Only the talker (bug report 454): sent marked
                    // for the talker's window; another window's are not played here.
                    let talk = std::mem::take(&mut play.play.net_talk_sounds);
                    let mut not_here = Vec::new();
                    for r in play.play.sound.requests[sounds.min(play.play.sound.requests.len())..].to_vec() {
                        // A voice with a place: where, so the joiner hears it from its own player
                        // (and works out its volume and pan each tick itself: the host's changes
                        // for it are not sent).
                        match r {
                            neopets_sim::sound::Request::Play { id, .. } => {
                                // One an online player's computer makes itself: marked first.
                                if let Some(&(_, seat, kind)) = own.iter().find(|o| o.0 == id) {
                                    netr.push_event(net::Event::Own { id: id as u32, seat, kind });
                                }
                                if let Some(&(_, by)) = talk.iter().find(|t| t.0 == id) {
                                    netr.push_event(net::Event::Own { id: id as u32, seat: by.map_or(net::OWN_HOST, |s| s as u8), kind: net::OWN_TALK });
                                    if by.is_some() {
                                        not_here.push(id);
                                    }
                                }
                                if let Some((emitter, base, rr, r0)) = play.play.sound.source(id) {
                                    netr.push_event(net::Event::Voice { id: id as u32, emitter, base, r: rr, r0 });
                                    netr.placed.insert(id);
                                }
                            }
                            neopets_sim::sound::Request::Set { id, .. } if netr.placed.contains(&id) => continue,
                            neopets_sim::sound::Request::Stop { id } | neopets_sim::sound::Request::Cut { id } => {
                                netr.placed.remove(&id);
                            }
                            _ => {}
                        }
                        netr.push_event(net::Event::Sound(r));
                    }
                    if !not_here.is_empty() {
                        // NEOPETS_TRACE_TALKSOUND (diagnostic): the talk sounds this window does not play.
                        if crate::envs::var_os("NEOPETS_TRACE_TALKSOUND").is_some() {
                            println!("TALKSOUND host tick {}: voices {not_here:?} are another window's talk", play.play.ticks);
                        }
                        play.play.drop_sounds_of(&not_here);
                    }
                    for op in play.play.effects.share.log.as_mut().map(std::mem::take).unwrap_or_default() {
                        netr.push_event(net::Event::Fx(op));
                    }
                    for k in play.play.stinger_requests[clips.0.min(play.play.stinger_requests.len())..].to_vec() {
                        netr.push_event(net::Event::Stinger(k));
                    }
                    for (b, s, l) in play.play.emote_requests[clips.1.min(play.play.emote_requests.len())..].to_vec() {
                        netr.push_event(net::Event::Emote(b, s, l));
                    }
                    for m in play.play.state.movie_queue[movies.min(play.play.state.movie_queue.len())..].to_vec() {
                        netr.push_event(net::Event::Movie(m));
                    }
                    // Each joiner's welcome (after a world change), rumble and state.
                    netr.host_tick(&mut play.play, walked);
                    // NEOPETS_TRACE_MOTION (diagnostic): the host's own hero's step each tick.
                    if crate::envs::var_os("NEOPETS_TRACE_MOTION").is_some() {
                        let at = play.play.player.loco.position();
                        let b = std::mem::replace(&mut netr.own_smooth.0, Some(at)).unwrap_or(at);
                        println!("HOSTMOTION tick {} step {:.4} state {}", play.play.ticks, (at[0] - b[0]).hypot(at[2] - b[2]), play.play.player.loco.state);
                    }
                    if crate::envs::var_os("NEOPETS_TRACE_NETEV").is_some() && play.play.ticks % 300 == 0 {
                        let p = &play.play;
                        if let Some(o) = p.others.first() {
                            println!("NETP2 host tick {}: p2 quick open {} mote open {} selection {}", p.ticks, o.quick.open, o.mote_panel.open, o.mote_panel.selection);
                        }
                        println!("NETFX host tick {}: {} sound voices; {} particles, {} spawners, {} objects, {} shots, music {:?} bank {:?}, fade {}, bars {:.2}, message {:?}, flags {} items {} NP {}, world items {} broken {} hidden {}, objects {:?}, monster bar {:?}, boss hp {:?}, pet {:?}", p.ticks, p.sound.voices(), p.effects.live_particles(), p.effects.live_spawners(), p.effects.objects.iter().flatten().count(), p.shots.slots.iter().flatten().count(), p.music.channels.map(|c| (c.stream, c.volume)), p.bank_music.playing, p.fade.alpha, p.bars.progress, p.message.map(|m| m.0), p.state.flags.len(), p.state.items.len(), p.state.neopoints, p.pools.iter().filter(|(k, _)| **k == p.world.pack || p.other.as_ref().is_some_and(|o| o.pack == **k)).map(|(_, pl)| pl.live()).sum::<usize>(), p.world.breakables.iter().filter(|b| b.state == 2).count(), p.characters.iter().filter(|c| c.inactive).count(), p.world.object_anims.iter().enumerate().filter(|(_, o)| o.state != 3).map(|(i, o)| (i, o.state, o.drawn)).collect::<Vec<_>>(), p.monster_bar.target.map(|_| (p.monster_bar.name.clone(), p.monster_bar.fill)), p.characters.iter().filter(|c| c.boss.is_some() || c.gnarfas.is_some() || c.knight.is_some() || c.gelert.is_some() || c.ixi.is_some() || c.serpent.is_some()).map(|c| c.hp).collect::<Vec<_>>(), p.pet_char.and_then(|id| p.characters.iter().find(|c| c.id == id)).map(|c| (c.pack, c.slot, c.ordinal, c.position.map(|v| (v * 10.0).round() / 10.0))));
                    println!("NETREEDS host tick {}: {} reeds down", play.play.ticks, play.play.net_reeds().iter().map(|e| (0..e.2 as usize).filter(|k| e.3[k / 4] >> (2 * (k % 4)) & 3 != 0).count()).sum::<usize>());
                    }
                }
            }
            // A save point's Square press opens the save screen (a direct set of record 18).
            if std::mem::take(&mut play.play.save_open) {
                if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                    m.flow.open_save(&a.f);
                }
                // A joiner saves the host's game to its co-op saves, never over its own.
                if netr.following() {
                    dev.toast = Some(("Online: this saves the host's game to your co-op saves. Your own saves are not changed.".into(), 600));
                }
            }
            if std::mem::take(&mut play.play.reload_wanted) {
                pending = play.play.snapshot.clone();
                continued = true;
            }
            // SPEC-0026 Credits: the gate on story bit 368 opens record 14 with the pending flag.
            if std::mem::take(&mut play.play.credits_wanted) {
                if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                    // A campaign's game (part 51): the campaign's credit lines with the game's rows.
                    if let Some(c) = play.play.progress.campaign.then(play::campaign::read).flatten() {
                        m.flow.campaign_credits(&c);
                    }
                    m.flow.open_credits_from_play(&a.f);
                }
            }
            // The game-over exit with nothing pending: the teardown and record 0.
            if std::mem::take(&mut play.play.teardown_wanted) {
                quit = true;
                if netr.role != net::Role::Off {
                    netr.request = Some(net::Request::Leave);
                }
                if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                    m.flow.set(&a.f, menus::CARD);
                    // Part 51: the title offers the campaign as the levels folder has it now (the editor may have made it).
                    m.flow.campaign_name = play::campaign::read().as_ref().map(play::campaign::title_name);
                    m.flow.campaign_on &= m.flow.campaign_name.is_some();
                }
            }
            // NEOPETS_TRACE_QUICK=n: an Up press edge on play tick n (the quick-item panel opens).
            if crate::envs::var("NEOPETS_TRACE_QUICK").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                play.play.panel_latch.up = true;
            }
            // NEOPETS_TRACE_BOOK="value@n": the book cursor set to a station value on play tick n
            // (diagnostic: the reader opens on the next pass).
            if let Some((v, k)) = crate::envs::var("NEOPETS_TRACE_BOOK").ok().and_then(|v| v.split_once('@').and_then(|(a, b)| Some((a.trim().parse::<i32>().ok()?, b.trim().parse::<u64>().ok()?)))) {
                if k == play.play.ticks {
                    play.play.books.cursor = v;
                }
            }
            // NEOPETS_TRACE_ARMS: each player's weapon flags and clip every 30 ticks (user report 434).
            if crate::envs::var_os("NEOPETS_TRACE_ARMS").is_some() && play.play.ticks % 30 == 0 {
                let p = &play.play.player;
                println!("ARMS {} p1 who {} state {} drawn {} p1flag {} clip {} weapon {:?} entries {:?}", play.play.ticks, play.play.hero_index, p.loco.state, p.weapon_drawn, p.loco.p1, p.hero.clip_state().action, play.play.weapon, play.play.equipment.entries[0]);
                for (k, o) in play.play.others.iter().enumerate() {
                    println!("ARMS {} p{} who {} state {} drawn {} p1flag {} clip {} attack {}", play.play.ticks, k + 2, o.who, o.loco.state, o.weapon_drawn, o.loco.p1, o.hero.clip_state().action, o.attack.is_some());
                }
            }
            // NEOPETS_TRACE_HERD: each Whinny's mode and place, and how far each player is, every 60
            // ticks (user report 435).
            if crate::envs::var_os("NEOPETS_TRACE_HERD").is_some() && play.play.ticks % 60 == 0 {
                let mut heroes = vec![play.play.player.loco.position()];
                heroes.extend(play.play.others.iter().map(|o| o.loco.position()));
                let w: Vec<String> = play
                    .play
                    .characters
                    .iter()
                    .filter(|c| c.pack == play.play.world.pack)
                    .filter_map(|c| c.whinny.as_ref().map(|w| (c, w)))
                    .map(|(c, w)| format!("{:?} at ({:.0}, {:.0}) players {:?}", w.mode, c.position[0], c.position[2], heroes.iter().map(|h| (c.position[0] - h[0]).hypot(c.position[2] - h[2]).round()).collect::<Vec<_>>()))
                    .collect();
                println!("HERD {} {} others, follow {} | {}", play.play.ticks, play.play.others.len(), play.play.net_follow, w.join(" | "));
            }
            // NEOPETS_TRACE_PAGE="map@n", "journal@n", "options@n" or "sound@n": View Map, View Quests,
            // the Options page or the Sound page on play tick n
            // (diagnostic, for a screenshot).
            if let Some((page, k)) = crate::envs::var("NEOPETS_TRACE_PAGE").ok().and_then(|v| v.split_once('@').map(|(a, b)| (a.to_string(), b.trim().parse::<u64>().ok()))) {
                if k == Some(play.play.ticks) {
                    // "save@n": the save screen, as a save point's Square press opens it.
                    if page == "save" {
                        play.play.save_open = true;
                    } else if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                        m.flow.map_view = play.play.map_view();
                        m.flow.set_user_map(play.play.user_map());
                        m.flow.user_quests = play.play.journal_quests();
                        m.flow.trace_open(&a.f, &page);
                    }
                }
            }
            // NEOPETS_COOP_START=tick (diagnostic): player 2's Start on that play tick.
            if crate::envs::var("NEOPETS_COOP_START").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                coop.pause = Some(0);
            }
            // Co-op on one PC: another player's Start opens its item screen, as player 1's Start
            // does (the party's shared items, its own hero's page and Motes; an item used goes
            // to it). It opened the pause page, which has no inventory (the user's report).
            if let Some(i) = coop.pause.take().filter(|&i| i < play.play.others.len()) {
                if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                    if m.flow.current == menus::PLAY {
                        play.play.menu_player = i + 1;
                        let grid = m.flow.grid_ids;
                        m.flow.view = play.play.as_menu_player(|p| p.item_view(&grid));
                        let page = m.flow.items() + m.flow.item_tab;
                        m.flow.set(&a.f, page);
                        info!("co-op: player {} opened its item screen", i + 2);
                    }
                }
            }
            // NEOPETS_P1_SWITCH_AT=n (diagnostic, reports 449 to 452): on play tick n the story
            // switches player 1 to the other hero, in a window that is not a joiner's.
            if !play.play.net_follow && crate::envs::var("NEOPETS_P1_SWITCH_AT").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                play.play.diag_story_switch();
                info!("P1 switch on tick {}: {}", play.play.ticks, play.play.last_swap);
            }
            // NEOPETS_TRACE_QUITBOX=n: the pause page with its quit box open on play tick n
            // (diagnostic, for a screenshot).
            if crate::envs::var("NEOPETS_TRACE_QUITBOX").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                    m.flow.set(&a.f, menus::PAUSE);
                    m.flow.open_quit_box();
                }
            }
            // NEOPETS_TRACE_QUIT=n also works in the window: Quit's teardown on play tick n of
            // the first game, then play again at once (the front end's pages are skipped).
            if play.play.generation == 0 && crate::envs::var("NEOPETS_TRACE_QUIT").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.play.ticks) {
                quit = true;
                if netr.role != net::Role::Off {
                    netr.request = Some(net::Request::Leave);
                }
                if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                    m.flow.set(&a.f, menus::PLAY);
                }
            }
        }
        // The developer menu's warp list names: each world pack's map area (design table 5).
        if let Some(archive) = archive.as_deref_mut() {
            for pack in dev_menu::warp_names_wanted(&dev, &play.play) {
                let area = archive.index.read(&mut archive.disc, pack).ok().and_then(|b| {
                    let chain = neopets_data::resource::walk_chunks(&b, None).ok()?;
                    neopets_data::travel::map_area(&b, &chain.chunks)
                });
                dev.warp_names.insert(pack, area.and_then(|m| play.play.area_name(m)).unwrap_or_default());
            }
        }
        // SPEC-0021 Outfit items: the active hero wears the outfit its body entry (or the worn
        // cloak) names; a change loads that outfit's model and rig from the disc.
        if let Some(archive) = archive.as_deref_mut() {
            // NEOPETS_TRACE_OUTFITS (diagnostic, once): each of Tor's outfit models (resources
            // 504 to 511): every texture saved as private/shots/outfit_R_K.png with its fur
            // verdict, and the fur ones recoloured blue as outfit_R_K_blue.png (hero_colour.rs).
            static OUTFITS: std::sync::Once = std::sync::Once::new();
            if crate::envs::var_os("NEOPETS_TRACE_OUTFITS").is_some() {
                OUTFITS.call_once(|| {
                    for r in 504..=519u32 {
                        let Ok(Some(m)) = archive_view::model(&mut archive.disc, &archive.index, r) else { continue };
                        for (k, t) in m.textures.iter().enumerate() {
                            let fur = hero_colour::fur_texture(&t.image.rgba);
                            let parts = m.parts.iter().filter(|p| p.texture == Some(k)).count();
                            if let Ok(png) = neopets_data::png::encode_rgba(t.image.width, t.image.height, &t.image.rgba) {
                                let _ = std::fs::write(format!("private/shots/outfit_{r}_{k}.png"), png);
                            }
                            if fur {
                                let mut c = t.image.rgba.clone();
                                hero_colour::recolour(&mut c, 2);
                                if let Ok(png) = neopets_data::png::encode_rgba(t.image.width, t.image.height, &c) {
                                    let _ = std::fs::write(format!("private/shots/outfit_{r}_{k}_blue.png"), png);
                                }
                            }
                            info!("OUTFIT {r} texture {k}: {}x{}, {parts} parts, fur {fur}", t.image.width, t.image.height);
                        }
                        let tinted: Vec<(usize, Option<usize>, usize, [i32; 3], [i32; 3])> = m.parts.iter().enumerate().filter(|(_, p)| p.colors.iter().any(|c| { let k = c[0].max(c[1]).max(c[2]).max(1e-6); c[2] / k < 0.5 && c[1] / k > 0.5 })).map(|(i, p)| {
                            let n = p.raw_colors.len().max(1) as i32;
                            let avg = (0..3).map(|j| p.raw_colors.iter().map(|c| c[j] as i32).sum::<i32>() / n).collect::<Vec<_>>();
                            let lo = p.positions.iter().fold([f32::MAX; 3], |a, v| [a[0].min(v[0]), a[1].min(v[1]), a[2].min(v[2])]);
                            let hi = p.positions.iter().fold([f32::MIN; 3], |a, v| [a[0].max(v[0]), a[1].max(v[1]), a[2].max(v[2])]);
                            (i, p.texture, p.positions.len(), [avg[0], avg[1], avg[2]], [((hi[0] - lo[0]) * 10.0) as i32, ((hi[1] - lo[1]) * 10.0) as i32, ((hi[2] - lo[2]) * 10.0) as i32])
                        }).collect();
                        info!("OUTFIT {r} parts with a yellow tint (part, texture): {tinted:?}");
                    }
                });
            }
            // NEOPETS_OUTFIT=k (diagnostic, 0 to 7): Tor wears body item 119 + k (outfit 504 + k)
            // once play runs, to picture each outfit.
            if let Some(k) = crate::envs::var("NEOPETS_OUTFIT").ok().and_then(|v| v.trim().parse::<u16>().ok()).filter(|&k| k < 8 && play.play.ticks > 30) {
                play.play.equipment.entries[2][0] = Some(119 + k);
            }
            let h = play.play.hero_index.min(1);
            let want = play.play.wanted_outfit(h);
            if want != play.play.outfits[h] {
                match (archive_view::model(&mut archive.disc, &archive.index, want), archive_view::hero(&mut archive.disc, &archive.index, want)) {
                    (Ok(Some(m)), Ok(Some(a))) => {
                        info!("Outfit {want} for hero {h}");
                        play.play.set_outfit(want, m, a);
                    }
                    _ => {
                        error!("Outfit {want} could not be loaded");
                        play.play.outfits[h] = want;
                    }
                }
            }
            // The waiting hero's outfit too, for a co-op partner playing it (user reports 451 and
            // 452; play.rs `parked_outfit_wanted`).
            if let Some((h, want)) = play.play.parked_outfit_wanted() {
                match (archive_view::model(&mut archive.disc, &archive.index, want), archive_view::hero(&mut archive.disc, &archive.index, want)) {
                    (Ok(Some(m)), Ok(Some(a))) => {
                        info!("Outfit {want} for the waiting hero {h}");
                        play.play.set_parked_outfit(want, m, a);
                    }
                    _ => {
                        error!("Outfit {want} could not be loaded");
                        play.play.outfits[h] = want;
                    }
                }
            }
        }
        // A level editor's warp or go event (docs/LEVEL-EDITOR.md, parts 4 to 6): in the same world the hero goes to
        // the entry record or point; the user's own worlds are entered in place; another world is reached as the
        // developer menu's warp reaches it, then the entry record or point.
        let mut edit_entry = None;
        let mut edit_point = None;
        if let Some((pack, entry)) = play.play.edit_warp.take() {
            if pack == play.play.world.pack {
                play.play.arrive_entry(entry as usize);
                info!("Warp event: entry record {entry} of this world");
            } else if play::quests::is_user_world(pack) {
                play.play.enter_user_world(pack, None);
                play.play.arrive_entry(entry as usize);
                info!("Warp event: the user's world {pack}, entry record {entry}");
            } else if dev.warp.is_none() {
                dev.warp = Some(pack);
                edit_entry = Some(entry as usize);
            }
        }
        if let Some((pack, point)) = play.play.edit_go.take() {
            if play::quests::is_user_world(pack) {
                play.play.enter_user_world(pack, Some(point));
                info!("Go event: the user's world {pack}, point {point}");
            } else if dev.warp.is_none() {
                dev.warp = Some(pack);
                edit_point = Some(point);
            }
        }
        // The developer menu's warp to one of the user's own worlds: entered in place, keeping the game.
        if let Some(pack) = dev.warp.filter(|&p| play::quests::is_user_world(p)) {
            dev.warp = None;
            play.play.enter_user_world(pack, None);
            info!("Warped to the user's world {pack}");
        }
        // A level editor's boss fight (docs/LEVEL-EDITOR.md, part 21): the developer menu's fight in the boss's own
        // arena, with this game waiting in it; when the fight is over, this game goes on.
        if let (Some(start), Some(archive)) = (play.play.fight_start.take(), archive.as_deref_mut()) {
            let b = start.start;
            match boss_fight(&mut archive.disc, &archive.index, &play.play, &b) {
                Ok(new) => {
                    let home = std::mem::replace(&mut play.play, new);
                    play.play.begin_boss_trip(home, start);
                    match archive.disc.reopen() {
                        Ok(second) => commands.insert_resource(Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                        Err(e) => error!("No loader thread, streaming is off: {e}"),
                    }
                    info!("Boss fight {}: {} in {}", start.piece, b.name, b.pack);
                }
                Err(e) => error!("Boss fight {} failed: {e}", b.name),
            }
        }
        if play.play.boss_trip_over() {
            if let Some(home) = play.play.end_boss_trip() {
                play.play = home;
                if let Some(archive) = archive.as_deref_mut() {
                    match archive.disc.reopen() {
                        Ok(second) => commands.insert_resource(Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                        Err(e) => error!("No loader thread, streaming is off: {e}"),
                    }
                }
                info!("Boss fight over: back in {}", play.play.world.pack);
            }
        }
        if let (Some(trip), Some(archive)) = (play.play.land_trip.take(), archive.as_deref_mut()) {
            match land(&mut archive.disc, &archive.index, &play.play, trip) {
                Ok(new) => {
                    play.play = new;
                    match archive.disc.reopen() {
                        Ok(second) => commands.insert_resource(Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                        Err(e) => error!("No loader thread, streaming is off: {e}"),
                    }
                    info!("The user's world {} on the land of world {}", trip.user, trip.base);
                }
                Err(e) => error!("The user's world {} on the land of {} failed: {e}", trip.user, trip.base),
            }
        }
        if let (Some(pack), Some(archive)) = (dev.warp.take(), archive.as_deref_mut()) {
            match warp(&mut archive.disc, &archive.index, &play.play, pack) {
                Ok(new) => {
                    play.play = new;
                    if let Some(e) = edit_entry {
                        play.play.arrive_entry(e);
                        info!("Warp event: world {pack}, entry record {e}");
                    }
                    if let Some(pt) = edit_point {
                        let found = play.play.arrive_point(pt);
                        info!("Go event: world {pack}, point {pt}{}", if found { "" } else { " (not there: the world's start)" });
                    }
                    match archive.disc.reopen() {
                        Ok(second) => commands.insert_resource(Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                        Err(e) => error!("No loader thread, streaming is off: {e}"),
                    }
                    // A cut world with no entry record: the hero by hand (SPEC-0066).
                    if let Some([x, y, z]) = dev.warp_point.take() {
                        play.play.place_at(x, z, y + 8.0);
                    }
                    // A cut character group into its owner world.
                    if let Some(region) = dev.group.take() {
                        play.play.dev_load_group(region);
                    }
                    info!("Warped to world pack {pack}");
                }
                Err(e) => {
                    dev.warp_point = None;
                    dev.group = None;
                    error!("Warp to {pack} failed: {e}");
                }
            }
        }
        // NEOPETS_SHOT_BOSS=n (diagnostic): the window starts as the developer menu's boss fight n,
        // god mode with NEOPETS_TRACE_GOD, so a traced moment can be pictured.
        static SHOT_BOSS: std::sync::Once = std::sync::Once::new();
        SHOT_BOSS.call_once(|| {
            if let Some(n) = crate::envs::var("NEOPETS_SHOT_BOSS").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|&n| n < play::BOSSES.len()) {
                dev.boss = Some(n);
            }
        });
        if let (Some(i), Some(archive)) = (dev.boss.take(), archive.as_deref_mut()) {
            let b = play::BOSSES[i];
            match boss_fight(&mut archive.disc, &archive.index, &play.play, &b) {
                Ok(new) => {
                    play.play = new;
                    match archive.disc.reopen() {
                        Ok(second) => commands.insert_resource(Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                        Err(e) => error!("No loader thread, streaming is off: {e}"),
                    }
                    info!("Boss fight: {} in {}", b.name, b.pack);
                }
                Err(e) => error!("Boss fight {} failed: {e}", b.name),
            }
        }
        if let (true, Some(archive)) = (quit, archive.as_deref_mut()) {
            match new_game(&mut archive.disc, &archive.index, &play.play) {
                Ok(new) => {
                    play.play = new;
                    match archive.disc.reopen() {
                        Ok(second) => commands.insert_resource(Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                        Err(e) => error!("No loader thread, streaming is off: {e}"),
                    }
                    info!("Quit: the world was torn down; a new game waits in {}", play.play.world.pack);
                }
                Err(e) => error!("Quit teardown failed: {e}"),
            }
        }
        if let (Some(slot), Some(archive)) = (pending, archive.as_deref_mut()) {
            let eligible = play.play.speedrun_eligible;
            // A joiner plays by the host's level progress (part 57).
            let host_progress = net_load.as_ref().and_then(|_| netr.load_progress.take()).map(|t| neopets_sim::level_edit::Progress::parse_slots(&t).0.into_iter().next().map(|(_, p)| p).unwrap_or_default());
            match load_game_with(&mut archive.disc, &archive.index, &play.play, &slot, host_progress) {
                Ok(new) => {
                    play.play = new;
                    // A game over's Continue: a new game's speedrun goes on (speedrun.rs).
                    if continued {
                        play.play.speedrun_eligible = eligible;
                        play.play.speedrun_continued = true;
                    }
                    // Online (net.rs): the joiner follows the host's game from here, in play.
                    if net_load.is_some() {
                        play.play.net_follow = true;
                        // A world this build makes (the reed field, the test stage): made here
                        // too.
                        let made = std::mem::take(&mut netr.load_made);
                        if made != 0 {
                            play.play.make_world(made);
                            info!("net: the host is in a world this build makes ({made}); made it here");
                        }
                        // The host is in an interior: enter it (the slot loaded the outdoor world;
                        // user report 148).
                        if let Some(p) = netr.load_interior.take() {
                            play.play.enter_interior(p);
                            info!("net: the host is in interior {p}; entering it");
                        }
                        // The level actions the host's events did on this visit (part 57).
                        let shown = std::mem::take(&mut netr.load_shown);
                        if !shown.is_empty() {
                            info!("net: {} level actions done on the host's visit so far", shown.len());
                        }
                        let pack = play.play.edit_pack();
                        for line in shown {
                            play.play.net_level_in(pack, &line);
                        }
                        // The host's effects running at the welcome.
                        let table = play.play.effect_table.clone();
                        for op in std::mem::take(&mut netr.load_fx) {
                            let p = &mut play.play;
                            p.effects.apply(&table, &op, &mut p.net_fx, &mut p.rng);
                        }
                        info!("net: the welcome's game loaded with {} running effects", play.play.net_fx.len());
                        if let (Some(m), Some(a)) = (menu.as_deref_mut(), art.as_deref()) {
                            m.flow.set(&a.f, menus::PLAY);
                            m.flow.title_seen = true;
                        }
                    }
                    if let Some(m) = menu.as_deref_mut() {
                        m.flow.options = play.play.options;
                    }
                    match archive.disc.reopen() {
                        Ok(second) => commands.insert_resource(Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                        Err(e) => error!("No loader thread, streaming is off: {e}"),
                    }
                    info!("Loaded: {}", play.play.status());
                }
                Err(e) => error!("Load failed: {e}"),
            }
        }
    }
}

fn browse_resources(keys: Res<ButtonInput<KeyCode>>, mut browser: ResMut<Browser>) {
    let _span = crate::perf::span("browse_resources");
    const DIGITS: [(KeyCode, KeyCode, char); 10] = [
        (KeyCode::Digit0, KeyCode::Numpad0, '0'),
        (KeyCode::Digit1, KeyCode::Numpad1, '1'),
        (KeyCode::Digit2, KeyCode::Numpad2, '2'),
        (KeyCode::Digit3, KeyCode::Numpad3, '3'),
        (KeyCode::Digit4, KeyCode::Numpad4, '4'),
        (KeyCode::Digit5, KeyCode::Numpad5, '5'),
        (KeyCode::Digit6, KeyCode::Numpad6, '6'),
        (KeyCode::Digit7, KeyCode::Numpad7, '7'),
        (KeyCode::Digit8, KeyCode::Numpad8, '8'),
        (KeyCode::Digit9, KeyCode::Numpad9, '9'),
    ];
    for (main, pad, digit) in DIGITS {
        if keys.just_pressed(main) || keys.just_pressed(pad) {
            browser.type_digit(digit);
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        browser.backspace();
    }
    if keys.just_pressed(KeyCode::Escape) {
        browser.cancel();
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        browser.commit();
    }
    let step: i64 = [
        (KeyCode::BracketLeft, -1),
        (KeyCode::BracketRight, 1),
        (KeyCode::PageDown, -100),
        (KeyCode::PageUp, 100),
    ]
    .into_iter()
    .filter(|(key, _)| keys.just_pressed(*key))
    .map(|(_, d)| d)
    .sum();
    if step != 0 {
        browser.step(step);
    }
}

fn orbit_camera(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time<Real>>,
    models: Res<ModelView>,
    play: Option<Res<PlayState>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    let _span = crate::perf::span("orbit_camera");
    // In play mode the follow camera owns the view.
    if play.is_some() {
        return;
    }
    let dragging = buttons.any_pressed([MouseButton::Left, MouseButton::Right, MouseButton::Middle]);
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / PIXELS_PER_LINE,
    };
    // While a model is shown, WASD and Q/E move the point the camera orbits (a fly camera).
    let held = |k: KeyCode| keys.pressed(k) as i32 as f32;
    let fly = if models.showing() && play.is_none() {
        Vec3::new(
            held(KeyCode::KeyD) - held(KeyCode::KeyA),
            held(KeyCode::KeyE) - held(KeyCode::KeyQ),
            held(KeyCode::KeyS) - held(KeyCode::KeyW),
        )
    } else {
        Vec3::ZERO
    };
    if !(dragging && motion.delta != Vec2::ZERO) && lines == 0.0 && fly == Vec3::ZERO {
        return;
    }
    let boost = if keys.pressed(KeyCode::ShiftLeft) { 4.0 } else { 1.0 };
    for (mut orbit, mut transform) in &mut cameras {
        if dragging {
            // Screen y grows downward; dragging up should raise the camera.
            orbit.drag(Vec2::new(motion.delta.x, -motion.delta.y));
        }
        orbit.zoom(lines);
        let step = orbit.distance * 0.75 * boost * time.delta_secs();
        orbit.fly(fly * step);
        *transform = orbit.transform();
    }
}

/// The save states' folder (this build's tool): each state is `<id>.bin`, a one-slot save
/// file written as a save point would, and `<id>.txt` beside it: the world, place and facing
/// of the hero, then the player's name for it, then the date. NEOPETS_STATES_DIR moves it
/// (diagnostic, so a trace never touches the player's states).
fn states_dir() -> String {
    crate::envs::var("NEOPETS_STATES_DIR").unwrap_or_else(|_| "private/saves/states".to_string())
}

/// A save state under a new id, named `name`; returns its id.
fn save_state(play: &play::Play, name: &str) -> Result<String, String> {
    let dir = states_dir();
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut id = format!("s{secs}");
    let mut k = 1;
    while std::path::Path::new(&format!("{dir}/{id}.bin")).exists() {
        k += 1;
        id = format!("s{secs}-{k}");
    }
    let mut file = neopets_sim::save::SaveFile::default();
    let date = save_date();
    play.write_slot(&mut file.slots[0], &date);
    // A load puts the hero in the exterior (SPEC-0025: key C is not read), so a state made indoors
    // has the place outside where leaving would put him, not his place in the room.
    if let Some((p, f)) = play.outside() {
        file.slots[0].set_vec4(neopets_sim::save::at::POSITION, [p[0], p[1], p[2], 1.0]);
        file.slots[0].set_vec4(neopets_sim::save::at::FACING, [f[0], f[1], f[2], 0.0]);
    }
    let (p, f) = (play.player.loco.position(), play.player.loco.facing);
    let name = name.replace(['\n', '\r'], " ");
    let place = format!("{} {} {} {} {} {} {}\n{}\n{}\n", play.world.pack, p[0], p[1], p[2], f[0], f[1], f[2], name.trim(), String::from_utf8_lossy(&date));
    write_save(&format!("{dir}/{id}.bin"), &file)?;
    std::fs::write(format!("{dir}/{id}.txt"), place).map_err(|e| e.to_string())?;
    Ok(id)
}

/// Save state `id` loaded as the menu's Load loads a slot, then the hero put back at its
/// place when the loaded world is the saved one. None when the state is missing.
fn load_state(disc: &mut Disc, index: &ArchiveIndex, old: &play::Play, id: &str) -> Option<Result<play::Play, String>> {
    let dir = states_dir();
    let file = read_save(&format!("{dir}/{id}.bin"))?;
    let text = std::fs::read_to_string(format!("{dir}/{id}.txt")).unwrap_or_default();
    let place: Vec<f32> = text.lines().next().unwrap_or("").split_whitespace().filter_map(|v| v.parse().ok()).collect();
    Some(load_game_from(disc, index, old, &file.slots[0]).map(|mut new| {
        if let [pack, x, y, z, fx, fy, fz] = place[..] {
            if new.world.pack == pack as u32 {
                new.state_place([x, y, z], [fx, fy, fz]);
            }
        }
        new
    }))
}

/// `--autoplay`: turn the autopilot on once play has started.
#[derive(Resource)]
struct AutoplayStart(bool);

/// NEOPETS_PRESS="F1@4,F3@4.5" (diagnostic): each function key pressed for one frame that many
/// seconds after the start, for checks of the developer keys (Dev mode) in a hidden window. Up,
/// Down, Left, Right, Enter, Escape, Insert, Delete, Tab, Backspace, Minus, Period, the letters A
/// to Z and the digits 0 to 9 are taken too, to work the developer menu's rows and the level editor.
fn press_keys(time: Res<Time<bevy::time::Real>>, mut keys: ResMut<ButtonInput<KeyCode>>, mut plan: Local<Option<Vec<(KeyCode, f32, u8)>>>) {
    const F: [KeyCode; 12] = [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7, KeyCode::F8, KeyCode::F9, KeyCode::F10, KeyCode::F11, KeyCode::F12];
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ];
    const DIGITS: [KeyCode; 10] = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    let plan = plan.get_or_insert_with(|| {
        crate::envs::var("NEOPETS_PRESS")
            .unwrap_or_default()
            .split(',')
            .filter_map(|w| {
                let (k, at) = w.trim().split_once('@')?;
                let key = match k.trim() {
                    "Up" => KeyCode::ArrowUp,
                    "Down" => KeyCode::ArrowDown,
                    "Left" => KeyCode::ArrowLeft,
                    "Right" => KeyCode::ArrowRight,
                    "Enter" => KeyCode::Enter,
                    "Escape" => KeyCode::Escape,
                    "Insert" => KeyCode::Insert,
                    "Delete" => KeyCode::Delete,
                    "Tab" => KeyCode::Tab,
                    "Backspace" => KeyCode::Backspace,
                    "Minus" => KeyCode::Minus,
                    "Period" => KeyCode::Period,
                    k if k.len() == 1 && k.as_bytes()[0].is_ascii_uppercase() => LETTERS[(k.as_bytes()[0] - b'A') as usize],
                    k if k.len() == 1 && k.as_bytes()[0].is_ascii_digit() => DIGITS[(k.as_bytes()[0] - b'0') as usize],
                    k => *F.get(k.strip_prefix('F')?.parse::<usize>().ok()?.checked_sub(1)?)?,
                };
                Some((key, at.trim().parse().ok()?, 0))
            })
            .collect()
    });
    let now = time.elapsed_secs();
    for (k, at, state) in plan.iter_mut() {
        if *state == 1 {
            keys.release(*k);
            *state = 2;
        } else if *state == 0 && now >= *at {
            keys.press(*k);
            info!("NEOPETS_PRESS: {k:?} pressed at {now:.1} s");
            *state = 1;
        }
    }
}

/// The pretend gamepad of NEOPETS_PAD_PRESS.
#[derive(Component)]
struct TestPad;

/// NEOPETS_PAD_PRESS="South@4,DPadRight@5" (diagnostic): a pretend gamepad whose buttons are each
/// pressed for one frame that many seconds after the start, for checks of the controller paths
/// (the developer menu's pick of 2026-12-07) in a hidden window with no controller. Names are
/// Bevy's: South, East, North, West, DPadUp, DPadDown, DPadLeft, DPadRight, LeftTrigger,
/// RightTrigger, LeftTrigger2, RightTrigger2, Start, Select.
fn press_pad(mut commands: Commands, time: Res<Time<bevy::time::Real>>, mut pads: Query<&mut Gamepad, With<TestPad>>, mut plan: Local<Option<Vec<(GamepadButton, f32, u8)>>>) {
    let plan = plan.get_or_insert_with(|| {
        crate::envs::var("NEOPETS_PAD_PRESS")
            .unwrap_or_default()
            .split(',')
            .filter_map(|w| {
                let (k, at) = w.trim().split_once('@')?;
                let b = match k.trim() {
                    "South" => GamepadButton::South,
                    "East" => GamepadButton::East,
                    "North" => GamepadButton::North,
                    "West" => GamepadButton::West,
                    "DPadUp" => GamepadButton::DPadUp,
                    "DPadDown" => GamepadButton::DPadDown,
                    "DPadLeft" => GamepadButton::DPadLeft,
                    "DPadRight" => GamepadButton::DPadRight,
                    "LeftTrigger" => GamepadButton::LeftTrigger,
                    "RightTrigger" => GamepadButton::RightTrigger,
                    "LeftTrigger2" => GamepadButton::LeftTrigger2,
                    "RightTrigger2" => GamepadButton::RightTrigger2,
                    "Start" => GamepadButton::Start,
                    "Select" => GamepadButton::Select,
                    _ => return None,
                };
                Some((b, at.trim().parse().ok()?, 0))
            })
            .collect()
    });
    if plan.is_empty() {
        return;
    }
    let Ok(mut pad) = pads.single_mut() else {
        commands.spawn((Gamepad::default(), bevy::input::gamepad::GamepadSettings::default(), TestPad));
        return;
    };
    let now = time.elapsed_secs();
    for (b, at, state) in plan.iter_mut() {
        if *state == 1 {
            pad.digital_mut().release(*b);
            *state = 2;
        } else if *state == 0 && now >= *at {
            pad.digital_mut().press(*b);
            info!("NEOPETS_PAD_PRESS: {b:?} pressed at {now:.1} s");
            *state = 1;
        }
    }
}

/// F7 turns the autopilot (this build's test tool) on or off; in local co-op it steps through
/// every player, players 2 to 4 only (you play player 1) and off.
fn toggle_autopilot(keys: Res<ButtonInput<KeyCode>>, play: Option<ResMut<PlayState>>, mut start: ResMut<AutoplayStart>, settings: Res<display::DisplaySettings>, mut was_on: Local<bool>) {
    let Some(mut play) = play else { return };
    // F7 is a developer tool: only in Dev mode (the Gameplay page); turning Dev mode off ends a
    // running autopilot (--autoplay still starts it, as a launch switch).
    if std::mem::replace(&mut *was_on, settings.dev_mode) && !settings.dev_mode && (play.play.autopilot.is_some() || play.play.autoplay_helpers) {
        play.play.autopilot = None;
        play.play.autoplay_helpers = false;
        info!("Autopilot off (Dev mode off)");
    }
    // NEOPETS_AUTO_HELPERS (diagnostic): --autoplay starts with players 2 to 4 only.
    let helpers = start.0 && crate::envs::var_os("NEOPETS_AUTO_HELPERS").is_some();
    if (settings.dev_mode && keys.just_pressed(KeyCode::F7)) || std::mem::take(&mut start.0) {
        play.play.toggle_autopilot();
        if helpers && play.play.autopilot.is_some() {
            play.play.autopilot = None;
            play.play.autoplay_helpers = true;
        }
        info!("Autopilot {}", play.play.autoplay_mode());
    }
}

/// The autopilot's line at the bottom left while it plays.
#[derive(Component)]
struct AutoBox;

fn show_auto_box(mut commands: Commands, play: Option<Res<PlayState>>, mut boxes: Query<(Entity, &mut Text), With<AutoBox>>) {
    let line = play.as_ref().and_then(|p| p.play.autopilot_line());
    match (line, boxes.iter_mut().next()) {
        (Some(l), Some((_, mut t))) => {
            if t.0 != l {
                t.0 = l;
            }
        }
        (Some(l), None) => {
            commands.spawn((
                Text::new(l),
                TextFont { font_size: bevy::text::FontSize::Px(16.0), ..default() },
                TextColor(Color::srgb(0.7, 1.0, 0.75)),
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
                Node { position_type: PositionType::Absolute, bottom: px(12), left: px(12), padding: UiRect::all(px(6)), ..default() },
                GlobalZIndex(1001),
                AutoBox,
            ));
        }
        (None, Some((e, _))) => commands.entity(e).despawn(),
        (None, None) => {}
    }
}

/// The F6 boss box (this build's tool): a small box at the top right with the boss's short
/// readout, while a boss controller writes one.
#[derive(Component)]
struct BossBox;

/// Whether the F6 boss box is on.
#[derive(Resource, Default)]
struct BossBoxOn(bool);

fn show_boss_box(mut commands: Commands, on: Res<BossBoxOn>, play: Option<Res<PlayState>>, mut boxes: Query<(Entity, &mut Text), With<BossBox>>) {
    let lines = play.as_ref().filter(|_| on.0).map(|p| p.play.boss_lines().join("\n")).filter(|l| !l.is_empty());
    match (lines, boxes.iter_mut().next()) {
        (Some(l), Some((_, mut t))) => {
            if t.0 != l {
                t.0 = l;
            }
        }
        (Some(l), None) => {
            commands.spawn((
                Text::new(l),
                TextFont { font_size: bevy::text::FontSize::Px(17.0), ..default() },
                TextColor(Color::srgb(1.0, 0.92, 0.6)),
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
                Node { position_type: PositionType::Absolute, top: px(12), right: px(12), max_width: px(560), padding: UiRect::all(px(8)), ..default() },
                GlobalZIndex(1001),
                BossBox,
            ));
        }
        (None, Some((e, _))) => commands.entity(e).despawn(),
        (None, None) => {}
    }
}

/// F6 shows or hides the developer info panel (Tab is the game's Start key); during a boss
/// fight it toggles the small boss box instead.
fn toggle_hud(keys: Res<ButtonInput<KeyCode>>, mut huds: Query<&mut Node, With<Hud>>, play: Option<Res<PlayState>>, mut boss_box: ResMut<BossBoxOn>, settings: Res<display::DisplaySettings>, mut was_on: Local<bool>) {
    let _span = crate::perf::span("toggle_hud");
    // F6 is a developer tool: only in Dev mode (the Gameplay page); turning it off hides both.
    if std::mem::replace(&mut *was_on, settings.dev_mode) && !settings.dev_mode {
        boss_box.0 = false;
        for mut node in &mut huds {
            node.display = Display::None;
        }
    }
    if !settings.dev_mode {
        return;
    }
    if keys.just_pressed(KeyCode::F6) && play.as_ref().is_some_and(|p| !p.play.boss_lines().is_empty()) {
        boss_box.0 = !boss_box.0;
        return;
    }
    if keys.just_pressed(KeyCode::F6) {
        for mut node in &mut huds {
            node.display = match node.display {
                Display::None => Display::Flex,
                _ => Display::None,
            };
        }
    }
}

/// Whether the developer info panel is shown (F6). Its texts are written only then: a changed
/// text is laid out and measured again every frame, hidden or not (performance pass of
/// 2026-11-12: the two texts changed on every frame of play while the panel was hidden).
fn hud_shown(huds: &Query<&Node, With<Hud>>) -> bool {
    huds.iter().any(|n| n.display != Display::None)
}

/// Writes a text only when it differs (a write marks it changed even with the same words).
fn set_text(text: &mut Mut<Text>, s: String) {
    if text.0 != s {
        text.0 = s;
    }
}

fn show_sim(driver: Res<SimDriver>, play: Option<Res<PlayState>>, mut texts: Query<&mut Text, With<SimText>>, huds: Query<&Node, With<Hud>>) {
    let _span = crate::perf::span("show_sim");
    if !hud_shown(&huds) {
        return;
    }
    let d = &*driver;
    let play_line = play
        .map(|p| format!("{}\n{}\n{}\n", p.play.status(), p.play.status_camera(), p.play.status_worlds()))
        .unwrap_or_default();
    for mut text in &mut texts {
        set_text(&mut text, play_line.clone() + &format!(
            "SIMULATION LOOP - fixed 1/60 s step (SPEC-0007); no gameplay systems yet\n\
             Tick {} at {} Hz | {} this frame | {} dropped | alpha {:.2}\n\
             Input: move ({}, {}) from WASD / arrows / left stick",
            d.sim.tick,
            d.clock.rate_hz(),
            d.last_ticks,
            d.clock.dropped(),
            d.clock.alpha(),
            d.input.move_x,
            d.input.move_y,
        ));
    }
}

fn show_browser(
    mut browser: ResMut<Browser>,
    archive: Option<ResMut<Archive>>,
    mut view: ResMut<BrowserView>,
    mut textures: ResMut<TextureView>,
    mut models: ResMut<ModelView>,
    mut texts: Query<&mut Text, With<BrowserText>>,
    play_request: Option<Res<PlayRequest>>,
    huds: Query<&Node, With<Hud>>,
) {
    let _span = crate::perf::span("show_browser");
    let Some(mut archive) = archive else {
        for mut text in &mut texts {
            set_text(&mut text, "RESOURCE BROWSER\nNo validated ISO, so the archive is unavailable.".into());
        }
        return;
    };
    let Archive { disc, index } = &mut *archive;
    browser.clamp(index.len() as u32);
    let n = browser.selected;
    if view.shown != Some(n) {
        view.shown = Some(n);
        view.text = archive_view::describe(disc, index, n)
            .unwrap_or_else(|e| format!("Resource #{n}: {e}"));
        let decoded = archive_view::textures(disc, index, n);
        if let Err(e) = &decoded {
            view.text.push_str(&format!("\nTextures could not be decoded: {e}"));
        }
        *textures = TextureView {
            images: decoded.unwrap_or_default(),
            current: 0,
            dirty: true,
        };
        // In play mode the resident worlds are drawn by `sync_worlds` instead.
        let model = if play_request.is_some() { Ok(None) } else { archive_view::model(disc, index, n) };
        if let Err(e) = &model {
            view.text.push_str(&format!("\nModel could not be built: {e}"));
        }
        let data = model.ok().flatten();
        let hero = match archive_view::hero(disc, index, n) {
            Ok(h) => h,
            Err(e) => {
                view.text.push_str(&format!("\nAnimation could not be loaded: {e}"));
                None
            }
        };
        *models = ModelView {
            show_model: data.is_some(),
            data,
            dirty: true,
            skinned: Vec::new(),
            hero,
        };
    }
    let model_line = match &models.data {
        Some(m) => {
            let verts: usize = m.parts.iter().map(|p| p.positions.len()).sum();
            let tris: usize = m.parts.iter().map(|p| p.indices.len() / 3).sum();
            let mut skipped = String::new();
            if !m.skipped_leaves.is_empty() {
                skipped += &format!(", {} leaves not drawn", m.skipped_leaves.len());
            }
            if m.unresolved_placements > 0 {
                skipped += &format!(", {} stale placements skipped", m.unresolved_placements);
            }
            format!(
                "Model (SPEC-0004): {} parts, {verts} vertices, {tris} triangles, {} textures{skipped}. \
                 Unlit. V switches model/texture view; WASD/QE fly",
                m.parts.len(),
                m.textures.len()
            )
        }
        None if play_request.is_some() => "Play mode draws the resident worlds (SPEC-0006).".into(),
        None => "No models in this resource.".into(),
    };
    let model_line = match &models.hero {
        Some(h) => format!("{model_line}\n{}", h.status()),
        None => model_line,
    };
    let texture_line = match textures.images.get(textures.current) {
        Some((label, image)) => format!(
            "Texture {}/{}: {label}, {}x{} (, and . to cycle)",
            textures.current + 1,
            textures.images.len(),
            image.width,
            image.height
        ),
        None => "No textures in this resource.".into(),
    };
    // The view above is loaded whatever the panel shows (the viewer draws its model); the
    // panel's text is built only while it is shown.
    if !hud_shown(&huds) {
        return;
    }
    let entry = match &browser.typing {
        Some(t) => format!("Go to: {t}_   (Enter to jump, Esc to cancel)"),
        None => "Type a number and press Enter | [ ] step 1 | PgUp/PgDn step 100".into(),
    };
    for mut text in &mut texts {
        set_text(&mut text, format!("RESOURCE BROWSER - archive index (SPEC-0001/0002), textures (SPEC-0003)\n{}\n{model_line}\n{texture_line}\n{entry}", view.text));
    }
}

fn cycle_textures(keys: Res<ButtonInput<KeyCode>>, mut textures: ResMut<TextureView>) {
    let _span = crate::perf::span("cycle_textures");
    let len = textures.images.len();
    if len < 2 {
        return;
    }
    let forward = keys.just_pressed(KeyCode::Period) as usize;
    let back = keys.just_pressed(KeyCode::Comma) as usize * (len - 1);
    let step = (forward + back) % len;
    if step != 0 {
        textures.current = (textures.current + step) % len;
        textures.dirty = true;
    }
}

/// Put the current decoded texture on the quad, sized to its aspect ratio; hide the quad when
/// the selected resource has no textures. The quad is the resource viewer's: in play it stays
/// hidden (it stood at (-3, 2, -3) in every world, showing the pack's first texture, and in the
/// middle of the Juppie arena, 1217, it could be seen).
fn apply_texture(
    play: Option<Res<PlayState>>,
    mut textures: ResMut<TextureView>,
    models: Res<ModelView>,
    mut quads: Query<
        (&MeshMaterial3d<StandardMaterial>, &mut Transform, &mut Visibility),
        With<TextureQuad>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let _span = crate::perf::span("apply_texture");
    if play.is_some() {
        for (_, _, mut visibility) in &mut quads {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
        }
        return;
    }
    if !textures.dirty {
        return;
    }
    textures.dirty = false;
    for (material, mut transform, mut visibility) in &mut quads {
        let Some((_, image)) = textures.images.get(textures.current) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        if models.showing() {
            *visibility = Visibility::Hidden;
            continue;
        }
        *visibility = Visibility::Inherited;
        transform.scale.x = image.width as f32 / image.height as f32;
        if let Some(mut m) = materials.get_mut(&material.0) {
            let handle = images.add(rgba_image(image.width, image.height, image.rgba.clone()));
            if let Some(old) = m.base_color_texture.replace(handle) {
                images.remove(&old);
            }
        }
    }
}

fn toggle_view(
    keys: Res<ButtonInput<KeyCode>>,
    mut models: ResMut<ModelView>,
    mut textures: ResMut<TextureView>,
) {
    let _span = crate::perf::span("toggle_view");
    if keys.just_pressed(KeyCode::KeyV) && models.data.is_some() {
        models.show_model = !models.show_model;
        models.dirty = true;
        textures.dirty = true;
    }
}

/// Performance: whether a textured part can draw Opaque instead of Mask(0.5) with the same
/// result: no fragment is cut when the texture's lowest alpha times the part's lowest vertex
/// alpha is at least 0.5. Opaque keeps early depth rejection and draws the shadow and depth
/// passes without the texture.
fn mask_never_cuts(t: &neopets_data::model::ModelTexture, part: &neopets_data::model::MeshPart) -> bool {
    // NEOPETS_NO_OPAQUE_TWIN: every textured part keeps Mask(0.5) (diagnostic).
    if crate::envs::var_os("NEOPETS_NO_OPAQUE_TWIN").is_some() {
        return false;
    }
    let tex = t.image.rgba.chunks_exact(4).map(|p| p[3]).min().unwrap_or(255) as f32 / 255.0;
    let vertex = part.colors.iter().map(|c| c[3].min(1.0)).fold(1.0f32, f32::min);
    tex * vertex >= 0.5
}

/// The indices a Mask(0.5) part draws: a triangle whose three vertex alphas are all below 0.5
/// is cut at every pixel (the interpolated vertex alpha stays below 0.5 and the texture alpha
/// is at most 1), so it is left out. Bevy's depth prepass tests only the material and texture
/// alpha, so such a triangle would otherwise write depth and leave a black hole where the main
/// pass draws nothing (seen on Roberta's head with the sun or ambient occlusion on).
fn drawn_indices(part: &neopets_data::model::MeshPart) -> Vec<u32> {
    // Only a textured part draws Mask(0.5); an untextured one draws solid whatever its vertex
    // alpha, so it keeps every triangle.
    if part.colors.is_empty() || part.texture.is_none() || crate::envs::var_os("NEOPETS_KEEP_CUT").is_some() {
        return part.indices.clone();
    }
    let cut = |i: u32| part.colors.get(i as usize).is_none_or(|c| c[3].min(1.0) < 0.5);
    part.indices.chunks_exact(3).filter(|t| !(cut(t[0]) && cut(t[1]) && cut(t[2]))).flatten().copied().collect()
}

/// The opaque twin of a Mask(0.5) material (see `mask_never_cuts`).
/// A textured part whose vertex alpha fades: some vertices below 0.5 and some at or above it
/// (path edges laid over the grass). Drawn with Mask(0.5) its cut would follow the vertex alpha,
/// which Bevy's depth prepass does not see, so with the sun or ambient occlusion on the prepass
/// wrote depth where the main pass drew nothing: black holes in the ground (user's F8 view 3 in
/// 1230). Such a part is drawn blended with its vertex alpha instead (`blend_twin`), outside
/// the prepass.
fn vertex_fades(part: &neopets_data::model::MeshPart) -> bool {
    crate::envs::var_os("NEOPETS_NO_FADE_BLEND").is_none()
        && part.texture.is_some()
        && part.colors.iter().any(|c| c[3] < 0.5)
        && part.colors.iter().any(|c| c[3] >= 0.5)
}

/// A model part none of whose pixels can pass the alpha test (SPEC-0003 TEST: GEQUAL 120 of 128, a failing pixel still
/// drawn and blended, writing no depth): an ordinary blend whose texture's largest alpha times its largest vertex alpha
/// is below 120 of 128. In the original such a part is only ever a see-through layer; the 0.5 mask cut most of it away
/// and drew the rest solid (bug reports 408 and 409: the clouds and wisps of 1299's starry void; placed objects only).
/// Not an additive, destination-alpha, scrolling, flipbook or environment-map part, which have their own materials.
fn only_blended(m: &neopets_data::model::ModelData, p: &neopets_data::model::MeshPart) -> bool {
    p.scroll.is_none() && p.flipbook.is_none() && !p.env_map && fails_alpha_test(m, p)
}

/// A textured part with the ordinary blend none of whose pixels passes the alpha test (SPEC-0003 TEST: GEQUAL 120 of
/// 128): its texture's largest alpha times its largest vertex alpha is below 120 of 128, so the original only blends it
/// and writes no depth. Placed objects (`only_blended`) and environment-mapped scene parts (`pass1::layer`; bug
/// report 415: 1411's evening-sky card outside the tower windows, vertex alpha 96, drawn solid purple over the sky)
/// are drawn so. NEOPETS_NO_LAYER_BLEND turns the rule off (diagnostic).
pub(crate) fn fails_alpha_test(m: &neopets_data::model::ModelData, p: &neopets_data::model::MeshPart) -> bool {
    let Some(t) = p.texture.and_then(|t| m.textures.get(t)) else { return false };
    if pass1::blend_of(p.alpha).0 < 2 || pass1::dest_alpha(p.alpha) || crate::envs::var_os("NEOPETS_NO_LAYER_BLEND").is_some() {
        return false;
    }
    let texture = t.image.rgba.chunks_exact(4).map(|q| q[3]).max().unwrap_or(255) as f32 / 255.0;
    let vertex = p.colors.iter().map(|c| c[3].min(1.0)).fold(0.0f32, f32::max);
    texture * vertex < 120.0 / 128.0
}

/// A still additive scene part (ALPHA 0x48, Cs x As + Cd; no scroll, no flipbook, not environment-mapped) whose
/// strongest pixel (its texture's largest alpha times its largest vertex alpha) adds something but stays under the 0.5
/// mask, which therefore drew none of it. The GS adds it over what lies behind it (SPEC-0034 4.7; TCC is always 1,
/// SPEC-0003), so it is drawn with `pass1::gamma_add`, as a scrolling additive part is (bug report 424: the square of
/// light on the floor of Fyora's shrine garden column, 1398 part 0, solid texels at vertex alpha 38 of 128 fading to 0
/// at its edge, had never shown). An additive part some pixel of which passes the mask keeps its material, and one that
/// adds nothing (1398 part 1, the beam over the square: texels of alpha 0) is left as it is. NEOPETS_NO_STILL_ADD turns
/// the rule off (diagnostic).
pub(crate) fn still_adds_unseen(m: &neopets_data::model::ModelData, p: &neopets_data::model::MeshPart) -> bool {
    let Some(t) = p.texture.and_then(|t| m.textures.get(t)) else { return false };
    if p.scroll.is_some() || p.flipbook.is_some() || p.env_map || p.alpha.is_none() || pass1::blend_of(p.alpha).0 != 0 || crate::envs::var_os("NEOPETS_NO_STILL_ADD").is_some() {
        return false;
    }
    let texture = t.image.rgba.chunks_exact(4).map(|q| q[3]).max().unwrap_or(255) as f32 / 255.0;
    let vertex = p.colors.iter().map(|c| c[3].min(1.0)).fold(0.0f32, f32::max);
    texture * vertex > 0.0 && texture * vertex < 0.5
}

/// The cut core of a soft material: Mask at the alpha test's reference, 120 of 128.
fn cut_twin(materials: &mut Assets<StandardMaterial>, mask: &Handle<StandardMaterial>) -> Handle<StandardMaterial> {
    let mut m = materials.get(mask).cloned().unwrap_or_default();
    m.alpha_mode = AlphaMode::Mask(120.0 / 128.0);
    materials.add(m)
}

/// The blended twin of a Mask(0.5) material (see `vertex_fades`).
/// It is a world surface, so it turns lit with the solid ones when world shadows or ambient
/// occlusion are on (`graphics::SCENE_BLENDS`).
fn blend_twin(materials: &mut Assets<StandardMaterial>, mask: &Handle<StandardMaterial>) -> Handle<StandardMaterial> {
    let mut m = materials.get(mask).cloned().unwrap_or_default();
    m.alpha_mode = AlphaMode::Blend;
    let h = materials.add(m);
    if let Ok(mut set) = graphics::SCENE_BLENDS.lock() {
        set.get_or_insert_with(Default::default).insert(h.id());
    }
    h
}

fn opaque_twin(materials: &mut Assets<StandardMaterial>, mask: &Handle<StandardMaterial>) -> Handle<StandardMaterial> {
    let mut m = materials.get(mask).cloned().unwrap_or_default();
    m.alpha_mode = AlphaMode::Opaque;
    materials.add(m)
}

fn model_texture(t: &neopets_data::model::ModelTexture) -> Image {
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    // With mipmaps for the Display page's distant-texture option (graphics.rs).
    let mut image = graphics::with_mipmaps(rgba_image(t.image.width, t.image.height, t.image.rgba.clone()));
    let wrap = |repeat: bool| {
        if repeat { ImageAddressMode::Repeat } else { ImageAddressMode::ClampToEdge }
    };
    // Materials on disc magnify bilinearly (TEX1 MMAG = 1, SPEC-0003).
    image.sampler = graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: wrap(t.repeat_u),
        address_mode_v: wrap(t.repeat_v),
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Spawn the selected model's parts (or remove them), and frame the camera on what is shown.
fn apply_model(
    mut commands: Commands,
    play_request: Option<Res<PlayRequest>>,
    mut models: ResMut<ModelView>,
    old: Query<Entity, With<ModelPart>>,
    mut grid: Query<&mut Visibility, With<DiagnosticGrid>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let _span = crate::perf::span("apply_model");
    if !models.dirty {
        return;
    }
    models.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let grid_visibility = if models.showing() || play_request.is_some() { Visibility::Hidden } else { Visibility::Inherited };
    for mut v in &mut grid {
        *v = grid_visibility;
    }
    let mut skinned = Vec::new();
    let framing = match (&models.data, models.show_model) {
        (Some(m), true) => {
            for (i, mesh, material) in part_assets(m, &mut meshes, &mut materials, &mut images) {
                if !m.parts[i].weights.is_empty() {
                    skinned.push((mesh.clone(), i));
                }
                commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, ModelPart));
            }
            let (lo, hi) = if m.world { m.dense_box(0.6) } else { (m.min, m.max) };
            Orbit::framing(Vec3::from(lo), Vec3::from(hi))
        }
        _ => Orbit::default(),
    };
    models.skinned = skinned;
    for (mut orbit, mut transform) in &mut cameras {
        *orbit = framing.clone();
        *transform = orbit.transform();
    }
}

/// NEOPETS_PERF: every 240 frames, the meshes by owner (scene, objects, foliage, dome,
/// characters and the rest), counting a mesh by its nearest tagged ancestor.
fn perf_kinds(meshes: Query<Entity, With<Mesh3d>>, parents: Query<&ChildOf>, parts: Query<&WorldPart>, chars: Query<(), Or<(With<CharacterRoot>, With<HeroRoot>)>>, mut frames: Local<u32>, mut events: MessageReader<AssetEvent<Mesh>>, assets: Res<Assets<Mesh>>, mut changed: Local<(usize, usize)>, users: Query<(Entity, &Mesh3d)>, mut by: Local<std::collections::HashMap<AssetId<Mesh>, usize>>, names: Query<&Name>, mut mat_events: MessageReader<AssetEvent<StandardMaterial>>, mut img_events: MessageReader<AssetEvent<Image>>, mut other: Local<(usize, usize)>, mut added: Local<(usize, usize, usize)>) {
    *frames += 1;
    other.0 += mat_events.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count();
    other.1 += img_events.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count();
    for e in events.read() {
        if let AssetEvent::Added { id } = e {
            added.0 += 1;
            added.1 += assets.get(*id).map_or(0, |m| m.count_vertices());
        }
        if let AssetEvent::Removed { .. } = e {
            added.2 += 1;
        }
        if let AssetEvent::Modified { id } = e {
            changed.0 += 1;
            changed.1 += assets.get(*id).map_or(0, |m| m.count_vertices());
            *by.entry(*id).or_default() += 1;
        }
    }
    if *frames % 240 != 0 {
        return;
    }
    // The owners of the meshes changed in the last frame window, by kind.
    info!("perf: meshes modified per frame {:.1}, vertices {:.0}; added {:.1} ({:.0} vertices), removed {:.1}; materials {:.1}, images {:.1}", changed.0 as f32 / 240.0, changed.1 as f32 / 240.0, added.0 as f32 / 240.0, added.1 as f32 / 240.0, added.2 as f32 / 240.0, other.0 as f32 / 240.0, other.1 as f32 / 240.0);
    *added = (0, 0, 0);
    *other = (0, 0);
    *changed = (0, 0);
    let mut owners: std::collections::BTreeMap<String, usize> = Default::default();
    for (e, m) in &users {
        let Some(&n) = by.get(&m.0.id()) else { continue };
        let root = std::iter::successors(Some(e), |&x| parents.get(x).ok().map(|p| p.parent())).last().unwrap_or(e);
        let kind = if chars.contains(root) { "characters".to_string() } else { names.get(root).map_or_else(|_| format!("{root:?}").split('v').next().unwrap_or("").to_string(), |n| n.to_string()) };
        let kind = if kind == "characters" { kind } else if parts.get(root).is_ok() { "world".into() } else { format!("other {}", if names.get(root).is_ok() { kind } else { String::new() }) };
        *owners.entry(kind).or_default() += n;
    }
    by.clear();
    info!("perf: mesh modifications by owner over 240 frames {owners:?}");
    let mut n: std::collections::BTreeMap<&str, usize> = Default::default();
    for e in &meshes {
        let kind = std::iter::successors(Some(e), |&x| parents.get(x).ok().map(|p| p.parent())).find_map(|x| {
            parts.get(x).ok().map(|p| match p {
                WorldPart::Scene(..) => "scene",
                WorldPart::Dome(_) => "dome",
                WorldPart::Foliage(..) => "foliage",
                WorldPart::Objects(..) => "objects",
                WorldPart::Stage => "stage",
                WorldPart::Storm => "storm",
                WorldPart::Field => "field",
                WorldPart::UserFloor(_) => "user floor",
                WorldPart::MaskTree(..) => "mask tree",
            }).or_else(|| chars.contains(x).then_some("characters"))
        });
        *n.entry(kind.unwrap_or("other")).or_default() += 1;
    }
    info!("perf: meshes by owner {n:?}");
}

/// Performance: write a component's value only when it differs (a write through `Mut` marks
/// the component changed, and Bevy then propagates and prepares the entity again).
fn set_if<T: PartialEq, D: std::ops::DerefMut<Target = T>>(d: &mut D, v: T) {
    if **d != v {
        **d = v;
    }
}

/// A drawn piece of a resident world in play mode: a world pack's scene or a sky dome.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum WorldPart {
    /// The world's static scene with its world layer mask (SPEC-0046 Culling).
    Scene(u32, u32),
    Dome(u32),
    /// The world's foliage patches (SPEC-0060), and whether static patches are merged (the
    /// Display page's Full distant foliage): a change of that setting builds them again.
    /// A world's foliage: its pack, whether static patches are merged, and its painted plants' number
    /// (`Play::plants_built`; a new one draws it again).
    Foliage(u32, bool, u64),
    /// The world's placed objects (type 29), each on its own transform (SPEC-0028 7.1), built
    /// with the world's display mask word.
    Objects(u32, u32),
    /// The developer test stage's floor and ring (stage_view.rs; this build's own art).
    Stage,
    /// The test stage drawn as the Cloud Beast's storm arena while the boss is fought there
    /// (storm_arena.rs; this build's own art).
    Storm,
    /// The reed field's plain floor (stage_view.rs; this build's own art).
    Field,
    /// A user's world's floor (the reed field's, in its ground's colour: `level_edit::GROUNDS`).
    UserFloor(u32),
    /// Pack 1299's display node 401 (the role-401 tree of its type-8 container), drawn with the
    /// looping-door puzzle's own mask word, not the display word or the story layers
    /// (SPEC-0046 The pack 1299 mask tree; SPEC-0028).
    MaskTree(u32, u32),
}

/// A placed object's root entity: (pack, object index).
#[derive(Component, Clone, Copy)]
struct ObjectRoot(u32, usize);

/// Each frame: a placed object's root takes its drawn transform from the play, or hides.
/// SPEC-0033 Behavior 1C step 4: the motor send of the last tick goes to pad 0's large motor
/// (the first connected controller's strong motor) for its countdown, replacing what it played.
fn send_rumble(state: Option<ResMut<PlayState>>, gamepads: Query<Entity, With<Gamepad>>, mut out: MessageWriter<bevy::input::gamepad::GamepadRumbleRequest>, coop: Res<coop::Coop>, exclude: Res<bindings::PadExclude>) {
    let _span = crate::perf::span("send_rumble");
    let Some(mut state) = state else { return };
    // Co-op on one PC: each other player's send goes to its own controller.
    for (i, o) in state.play.others.iter_mut().enumerate() {
        let (Some(send), Some(gamepad)) = (o.motor.take(), coop.seats.get(i).and_then(|s| s.pad)) else { continue };
        out.write(bevy::input::gamepad::GamepadRumbleRequest::Stop { gamepad });
        if send.level > 0 && send.count > 0 {
            out.write(bevy::input::gamepad::GamepadRumbleRequest::Add {
                gamepad,
                duration: std::time::Duration::from_secs_f32(send.count as f32 / 60.0),
                intensity: bevy::input::gamepad::GamepadRumbleIntensity::strong_motor(send.level as f32 / 255.0),
            });
        }
    }
    let Some(send) = state.play.motor.take() else { return };
    let Some(gamepad) = gamepads.iter().filter(|g| exclude.p1(*g)).min() else { return };
    out.write(bevy::input::gamepad::GamepadRumbleRequest::Stop { gamepad });
    if send.level > 0 && send.count > 0 {
        out.write(bevy::input::gamepad::GamepadRumbleRequest::Add {
            gamepad,
            duration: std::time::Duration::from_secs_f32(send.count as f32 / 60.0),
            intensity: bevy::input::gamepad::GamepadRumbleIntensity::strong_motor(send.level as f32 / 255.0),
        });
    }
}

/// A drawn movable block, by (pack, block index).
#[derive(Component)]
struct BlockRoot(u32, usize);

/// Movable blocks draw their mesh (local, about the base centre) at the block position with
/// axis B as its x and axis A as its z.
fn sync_blocks(state: Option<Res<PlayState>>, mut roots: Query<(&BlockRoot, &mut Transform)>) {
    let _span = crate::perf::span("sync_blocks");
    let Some(state) = state else { return };
    for (b, mut t) in &mut roots {
        if let Some(m) = state.play.block_matrix(b.0, b.1) {
            set_if(&mut t, Transform::from_matrix(Mat4::from_cols_array(&m)));
        }
    }
}

/// A drawn breakable, by (pack, entry index).
#[derive(Component)]
struct BreakableRoot(u32, usize);

/// Breakables are drawn in states 1 and 3 with their own matrix (SPEC-0048 Breakable draw).
fn sync_breakables(state: Option<Res<PlayState>>, mut roots: Query<(&BreakableRoot, &mut Visibility)>) {
    let _span = crate::perf::span("sync_breakables");
    let Some(state) = state else { return };
    for (b, mut vis) in &mut roots {
        let want = if state.play.breakable_matrix(b.0, b.1).is_some() { Visibility::Visible } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
    }
}

/// A proximity fuse's copy of a template stage object, by (pack, fuse slot, stage) (SPEC-0048).
#[derive(Component)]
struct FuseRoot(u32, usize, usize);

/// A fuse copy's mesh part: its fuse slot, its material's own colour and the red factor last set.
#[derive(Component)]
struct FusePart(usize, Color, f32);

/// The fuse copies follow their fuses: drawn at the fuse while the stage is shown, and their
/// own materials' red scaled by the fuse's flicker (SPEC-0048 Proximity fuse step 5).
fn sync_fuses(state: Option<Res<PlayState>>, mut roots: Query<(&FuseRoot, &mut Transform, &mut Visibility)>, mut parts: Query<(&mut FusePart, &MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some(state) = state else { return };
    for (f, mut t, mut vis) in &mut roots {
        match state.play.fuse_matrix(f.0, f.1, f.2) {
            Some(m) => {
                set_if(&mut t, Transform::from_matrix(Mat4::from_cols_array(&m)));
                set_if(&mut vis, Visibility::Visible);
            }
            None => set_if(&mut vis, Visibility::Hidden),
        }
    }
    for (mut p, mat) in &mut parts {
        let red = state.play.fuse_red(p.0);
        if (red - p.2).abs() > 1e-3 {
            p.2 = red;
            if let Some(mut m) = materials.get_mut(&mat.0) {
                let c = p.1.to_linear();
                m.base_color = Color::linear_rgba(c.red * red, c.green, c.blue, c.alpha);
            }
        }
    }
}

/// A placed object's pass-0 part, for its draw opacity (SPEC-0028 Draw gate; SetAnimObjColorMultiplier,
/// SPEC-0030 row 21): its own material, a blended copy made on its first fade, and the opacity
/// last drawn.
#[derive(Component)]
struct ObjFade {
    pack: u32,
    obj: usize,
    own: Handle<StandardMaterial>,
    twin: Option<Handle<StandardMaterial>>,
    opacity: f32,
}

/// Each frame: an object whose colour bytes give an opacity below 1 ((a + 1) / 256) is drawn
/// with a blended copy of each part's material at that opacity; back at 255 the part takes its
/// own material again. The pass-1 layers of a fading object are not faded (not built).
/// NEOPETS_NO_OBJ_FADE: no fades drawn (diagnostic).
fn sync_object_fades(state: Option<Res<PlayState>>, mut parts: Query<(&mut ObjFade, &mut MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some(state) = state else { return };
    if crate::envs::var_os("NEOPETS_NO_OBJ_FADE").is_some() {
        return;
    }
    for (mut f, mut mat) in &mut parts {
        let want = state.play.object_opacity(f.pack, f.obj);
        if (want - f.opacity).abs() < 1e-4 {
            continue;
        }
        f.opacity = want;
        if want >= 1.0 {
            if mat.0 != f.own {
                mat.0 = f.own.clone();
            }
            continue;
        }
        let own = f.own.clone();
        let base = materials.get(&own).map_or(Color::WHITE, |m| m.base_color);
        let twin = f.twin.get_or_insert_with(|| blend_twin(&mut materials, &own)).clone();
        if let Some(mut m) = materials.get_mut(&twin) {
            m.base_color = base.with_alpha(base.alpha() * want);
        }
        if mat.0 != twin {
            mat.0 = twin;
        }
    }
}

/// A placed object's layer part (`pass1::layer`; bug reports 408 and 409), for the object's draw opacity as `ObjFade`
/// has it: the opacity is its own layer material's mode z, which scales the alpha before the blend.
#[derive(Component)]
struct LayerFade {
    pack: u32,
    obj: usize,
    opacity: f32,
}

/// Each frame: a layer part takes its object's opacity (`sync_object_fades`). NEOPETS_NO_OBJ_FADE: none (diagnostic).
fn sync_layer_fades(state: Option<Res<PlayState>>, mut parts: Query<(&mut LayerFade, &MeshMaterial3d<pass1::Pass1Material>)>, mut materials: ResMut<Assets<pass1::Pass1Material>>) {
    let Some(state) = state else { return };
    if crate::envs::var_os("NEOPETS_NO_OBJ_FADE").is_some() {
        return;
    }
    for (mut f, mat) in &mut parts {
        let want = state.play.object_opacity(f.pack, f.obj).min(1.0);
        if (want - f.opacity).abs() < 1e-4 {
            continue;
        }
        f.opacity = want;
        if let Some(mut m) = materials.get_mut(&mat.0) {
            m.params.mode.z = want;
        }
    }
}

fn sync_objects(state: Option<Res<PlayState>>, mut roots: Query<(&ObjectRoot, &mut Transform, &mut Visibility)>) {
    let _span = crate::perf::span("sync_objects");
    let Some(state) = state else { return };
    for (o, mut t, mut vis) in &mut roots {
        match state.play.object_matrix(o.0, o.1) {
            Some(m) => {
                set_if(&mut t, Transform::from_matrix(Mat4::from_cols_array(&m)));
                set_if(&mut vis, Visibility::Visible);
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

/// Keep the drawn worlds in step with the resident buffers (SPEC-0006): the current world, the
/// other world when the neighbour-world test passes, and the current world's sky dome.
#[allow(clippy::too_many_arguments)]
fn sync_worlds(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    archive: Option<ResMut<Archive>>,
    mut streamer: Option<ResMut<Streamer>>,
    parts: Query<(Entity, &WorldPart)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
    mut shown: Local<Vec<WorldPart>>,
    mut built: Local<std::collections::HashMap<WorldPart, scene_merge::Built>>,
    mut overlays: ResMut<scene_merge::Overlays>,
    mut ext_materials: ResMut<Assets<scene_merge::OverlayMaterial>>,
    mut sigs: ResMut<SceneSigs>,
    mut pending_fresh: Local<Vec<WorldPart>>,
    (settings, mods, art, mut sign_cache, mut signs_were, menu, mut scene_store, mut foliage_models): (Res<display::DisplaySettings>, Option<Res<mod_manager::Mods>>, Option<Res<hud_view::HudArt>>, Local<std::collections::HashMap<u32, Vec<sign_text::Sign>>>, Local<Option<bool>>, Option<Res<menu_view::Menu>>, ResMut<level_editor::SceneStore>, Local<foliage_view::ModelCache>),
) {
    let _span = crate::perf::span("sync_worlds");
    let (Some(state), Some(mut archive)) = (play, archive) else { return };
    let p = &state.play;
    let mask = |pack: u32| p.display_mask.get(&pack).copied().unwrap_or(0);
    // NEOPETS_SCENE_MASK=n: the world layer mask forced (diagnostic).
    let forced = crate::envs::var("NEOPETS_SCENE_MASK").ok().and_then(|v| v.parse::<u32>().ok());
    let layers = |pack: u32| forced.unwrap_or(mask(pack) | p.story_layers());
    if crate::envs::var_os("NEOPETS_SCENE_MASK_LOG").is_some() {
        info!("scene layers of {}: display {} story {:#x}", p.world.pack, mask(p.world.pack), p.story_layers());
    }
    let mut want = vec![WorldPart::Scene(p.world.pack, layers(p.world.pack)), WorldPart::Objects(p.world.pack, mask(p.world.pack))];
    // NEOPETS_PERF_NOFOLIAGE: no foliage drawn (diagnostic, to measure its cost).
    let no_foliage = crate::envs::var_os("NEOPETS_PERF_NOFOLIAGE").is_some();
    let merge_foliage = !settings.original_foliage && foliage_view::merge_enabled();
    let plants_gen = |pack: u32| p.plants_built.get(&pack).copied().unwrap_or(0);
    if p.foliage.contains_key(&p.world.pack) && !no_foliage {
        want.push(WorldPart::Foliage(p.world.pack, merge_foliage, plants_gen(p.world.pack)));
    }
    if let (true, Some(o)) = (p.other_drawn(), &p.other) {
        want.push(WorldPart::Scene(o.pack, layers(o.pack)));
        want.push(WorldPart::Objects(o.pack, mask(o.pack)));
        if p.foliage.contains_key(&o.pack) && !no_foliage {
            want.push(WorldPart::Foliage(o.pack, merge_foliage, plants_gen(o.pack)));
        }
    }
    if let Some((pack, m)) = p.mask_tree() {
        want.push(WorldPart::MaskTree(pack, m));
    }
    let slot = p.boot.areas.slot_of(p.world.pack);
    // A user's world that takes a disc world's sky (`sky PACK`, docs/EDITOR-ROADMAP.md part 52): that world's dome,
    // on a land too.
    let user_sky = p.user_sky().map(|(_, dome, _)| dome);
    // NEOPETS_PERF_NODOME: no sky dome (diagnostic, to measure its cost).
    if crate::envs::var_os("NEOPETS_PERF_NODOME").is_none() {
        want.push(WorldPart::Dome(user_sky.unwrap_or(neopets_data::area::dome_for_slot(slot))));
    }
    // The test stage has no disc scene: its own floor under the default sky dome.
    if p.on_test_stage() {
        // The reed field's world is a plain floor; the test stage has the arena, drawn as the
        // storm arena (with its own sky, no dome) while the Cloud Beast is fought there.
        want = if p.world.pack == play::FIELD_PACK {
            vec![WorldPart::Field, WorldPart::Dome(neopets_data::area::dome_for_slot(None))]
        } else if play::quests::is_user_world(p.world.pack) {
            let level = p.world.user_level.clone().unwrap_or_default();
            vec![WorldPart::UserFloor(level.ground), WorldPart::Dome(user_sky.unwrap_or(level.sky))]
        } else if p.storm_arena() {
            vec![WorldPart::Storm]
        } else {
            vec![WorldPart::Stage, WorldPart::Dome(neopets_data::area::dome_for_slot(None))]
        };
        // The reed field's plants.
        if p.foliage.get(&p.world.pack).is_some_and(|v| !v.is_empty()) && !no_foliage {
            want.push(WorldPart::Foliage(p.world.pack, merge_foliage, plants_gen(p.world.pack)));
        }
    }
    // The main menu with nothing behind it (the user's request of 2026-12-07): no world part is
    // built before a game is under the pages, and a quit game's go.
    if menu.as_deref().is_some_and(|m| !m.flow.game_on) {
        want.clear();
    }
    // NEOPETS_NO_OBJECTS / NEOPETS_NO_MASKTREE: those world parts left out (diagnostic).
    if crate::envs::var_os("NEOPETS_NO_OBJECTS").is_some() {
        want.retain(|w| !matches!(w, WorldPart::Objects(..)));
    }
    if crate::envs::var_os("NEOPETS_NO_MASKTREE").is_some() {
        want.retain(|w| !matches!(w, WorldPart::MaskTree(..)));
    }
    // Readable signs (sign_text.rs) switched on or off: the scenes are built again.
    let readable = mods.as_deref().is_some_and(|m| m.readable_signs_on()) && art.is_some();
    if signs_were.replace(readable).is_some_and(|was| was != readable) {
        if crate::envs::var_os("NEOPETS_TRACE_SIGNS").is_some() {
            println!("SIGNS readable now {readable}: the scenes are built again");
        }
        for (e, part) in &parts {
            if matches!(part, WorldPart::Scene(..)) {
                commands.entity(e).despawn();
            }
        }
        shown.retain(|w| !matches!(w, WorldPart::Scene(..)));
        built.retain(|k, _| !matches!(k, WorldPart::Scene(..)));
        pending_fresh.retain(|k| !matches!(k, WorldPart::Scene(..)));
    }
    // The level editor's scenery edits changed (level_editor.rs): a drawn scene is made again from
    // the disc's model with them, and spawned again in this frame.
    let world_of = |pack: u32| [&p.world].into_iter().chain(p.other.as_ref()).find(|w| w.pack == pack);
    for (k, b) in built.iter_mut() {
        let WorldPart::Scene(pack, _) = *k else { continue };
        let Some(w) = world_of(pack) else { continue };
        if w.scenery_gen == b.edit_gen || !shown.contains(k) || pending_fresh.contains(k) {
            continue;
        }
        let started = std::time::Instant::now();
        b.set_model(level_editor::drawn_scene(&b.source, &w.scenery), w.scenery_gen, pack, &mut materials);
        for (e, part) in &parts {
            if part == k {
                commands.entity(e).despawn();
            }
        }
        let n = scene_merge::spawn(&mut commands, *k, pack, b, &mut meshes, &mut materials, &mut pass1_materials, &mut images, &mut overlays, &mut ext_materials);
        sigs.0.insert(pack, b.sigs.clone());
        info!("scene of {pack} made again for {} scenery edits: {n} entities, {:.1} ms", w.scenery.len(), started.elapsed().as_secs_f64() * 1000.0);
    }
    if *shown == want {
        return;
    }
    // A part whose replacement (the same kind of part of the same world, with other layers: the
    // display mask of SPEC-0059's prize wheel, written every 5 ticks of its light show) is still
    // to be built stays drawn until the replacement is spawned, and goes in that same frame. It
    // had gone at once, and the world was missing until the new one was built (user report 176:
    // "when I spin the wheel it glitches out the world for a second"). A part with no
    // replacement (another world's) goes at once as before.
    let slot = |w: &WorldPart| match *w {
        WorldPart::Scene(pack, _) => Some((0, pack)),
        WorldPart::Objects(pack, _) => Some((1, pack)),
        WorldPart::Foliage(pack, _, _) => Some((2, pack)),
        WorldPart::MaskTree(pack, _) => Some((3, pack)),
        _ => None,
    };
    let mut kept: Vec<(Entity, WorldPart)> = Vec::new();
    for (e, part) in &parts {
        if !want.contains(part) {
            if slot(part).is_some() && want.iter().any(|w| slot(w) == slot(part)) {
                kept.push((e, *part));
            } else {
                commands.entity(e).despawn();
            }
        }
    }
    built.retain(|k, _| want.contains(k));
    pending_fresh.retain(|k| want.contains(k));
    let mut fresh: Vec<WorldPart> = std::mem::take(&mut *pending_fresh);
    let Archive { disc, index } = &mut *archive;
    // The worlds whose scenes are drawn (Readable signs looks for each one's signs in every scene).
    let drawn_packs: Vec<u32> = want.iter().filter_map(|w| if let WorldPart::Scene(q, _) = w { Some(*q) } else { None }).collect();
    // World parts are built until this frame's budget is spent and the rest on later frames, so
    // a load is several short frames rather than one long one.
    let started = std::time::Instant::now();
    let mut done: Vec<WorldPart> = shown.iter().copied().filter(|k| want.contains(k)).collect();
    let mut deferred = false;
    for part in &want {
        if shown.contains(part) {
            continue;
        }
        if started.elapsed().as_secs_f32() * 1000.0 > WORLD_BUILD_BUDGET_MS {
            deferred = true;
            break;
        }
        done.push(*part);
        if let WorldPart::Objects(pack, layers) = *part {
            let world = [&p.world].into_iter().chain(p.other.as_ref()).find(|w| w.pack == pack);
            let _load = crate::perf::span("load:objects");
            let built = index.read(disc, pack).and_then(|bytes| {
                let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
                let mut out = Vec::new();
                let mut breakables = Vec::new();
                for (i, b) in world.map_or(&[][..], |w| &w.breakables[..]).iter().enumerate() {
                    let Some(tree) = b.mesh.clone() else { continue };
                    if let Ok(m) = neopets_data::model::build_tree(&bytes, &chain.chunks, tree, layers) {
                        if !m.parts.is_empty() {
                            breakables.push((i, b.matrix, m));
                        }
                    }
                }
                for (i, o) in world.map_or(&[][..], |w| &w.objects[..]).iter().enumerate() {
                    let Some(tree) = o.as_ref().and_then(|o| o.tree.clone()) else { continue };
                    if let Ok(m) = neopets_data::model::build_tree(&bytes, &chain.chunks, tree, layers) {
                        if !m.parts.is_empty() {
                            out.push((i, m));
                        }
                    }
                }
                // SPEC-0048 Movable block record +0x64: each block draws its inline mesh.
                let mut blocks = Vec::new();
                for (i, tree) in world.map_or(&[][..], |w| &w.block_meshes[..]).iter().enumerate() {
                    let Some(tree) = tree.clone() else { continue };
                    if let Ok(m) = neopets_data::model::build_tree(&bytes, &chain.chunks, tree, layers) {
                        if !m.parts.is_empty() {
                            if crate::envs::var_os("NEOPETS_TRACE_BLOCK").is_some() {
                                let pts = m.parts.iter().flat_map(|p| p.positions.iter());
                                let (lo, hi) = pts.fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
                                println!("      block {i} of {pack} mesh bounds {lo:?} to {hi:?}");
                            }
                            blocks.push((i, m));
                        }
                    }
                }
                Ok((out, breakables, blocks))
            });
            // SPEC-0048 Proximity fuse: the template's stage objects and the number of source
            // slots, for the fuse copies below.
            let fuse_stages: Vec<usize> = world.and_then(|w| w.groups.iter().find(|g| g.kind == 3 && !g.objects.is_empty())).map(|g| g.objects.iter().filter_map(|&o| usize::try_from(o).ok()).collect()).unwrap_or_default();
            let fuse_slots = world.map_or(0, |w| w.groups.iter().filter(|g| g.kind == 3 && g.objects.is_empty() && !g.locators.is_empty()).count());
            match built {
                Ok((list, breakables, blocks)) => {
                    for (i, m) in blocks {
                        let parts = flip_parts(&m, part_assets(&m, &mut meshes, &mut materials, &mut images), &mut materials);
                        let ranks = draw_order::ranks(&m);
                        let second = pass1_assets(&m, &mut meshes, &mut pass1_materials, &mut images);
                        let dst = dest_alpha_materials(&m, &mut images, &mut pass1_materials);
                        commands.spawn((Transform::IDENTITY, Visibility::Visible, BlockRoot(pack, i), *part)).with_children(|c| {
                            for (k, mesh, material, flip) in parts {
                                if let Some((d, scroll)) = dst.get(&k) {
                                    let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(d.clone()), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0))));
                                    if let Some(s) = scroll {
                                        e.insert(pass1::Pass1Scroll(*s));
                                    }
                                    continue;
                                }
                                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0))));
                                if let Some(f) = flip {
                                    e.insert(UvFlip(f));
                                }
                            }
                            for (k, mesh, material, scroll) in second {
                                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0) + 1)));
                                if let Some(s) = scroll {
                                    e.insert(pass1::Pass1Scroll(s));
                                }
                            }
                        });
                    }
                    for (i, matrix, m) in breakables {
                        let parts = flip_parts(&m, part_assets(&m, &mut meshes, &mut materials, &mut images), &mut materials);
                        let ranks = draw_order::ranks(&m);
                        let second = pass1_assets(&m, &mut meshes, &mut pass1_materials, &mut images);
                        let dst = dest_alpha_materials(&m, &mut images, &mut pass1_materials);
                        commands.spawn((Transform::from_matrix(Mat4::from_cols_array(&matrix)), Visibility::Visible, BreakableRoot(pack, i), *part)).with_children(|c| {
                            for (k, mesh, material, flip) in parts {
                                if let Some((d, scroll)) = dst.get(&k) {
                                    let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(d.clone()), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0))));
                                    if let Some(s) = scroll {
                                        e.insert(pass1::Pass1Scroll(*s));
                                    }
                                    continue;
                                }
                                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0))));
                                if let Some(f) = flip {
                                    e.insert(UvFlip(f));
                                }
                            }
                            for (k, mesh, material, scroll) in second {
                                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0) + 1)));
                                if let Some(s) = scroll {
                                    e.insert(pass1::Pass1Scroll(s));
                                }
                            }
                        });
                    }
                    for (i, m) in list {
                        // NEOPETS_TRACE_OBJPART=PACK: each placed object part's material facts (diagnostic).
                        if crate::envs::var("NEOPETS_TRACE_OBJPART").ok().and_then(|v| v.trim().parse::<u32>().ok()) == Some(pack) {
                            for (k, p) in m.parts.iter().enumerate() {
                                let ta = p.texture.and_then(|t| m.textures.get(t)).map(|t| {
                                    let px: Vec<&[u8]> = t.image.rgba.chunks_exact(4).collect();
                                    let n = px.len().max(1) as u32;
                                    let mean = |c: usize| px.iter().map(|q| q[c] as u32).sum::<u32>() / n;
                                    (px.iter().map(|q| q[3]).min(), px.iter().map(|q| q[3]).max(), [mean(0), mean(1), mean(2), mean(3)], t.image.width, t.image.height)
                                });
                                let ca: Vec<[u8; 4]> = p.raw_colors.iter().take(4).copied().collect();
                                println!("OBJPART {pack}:{i}:{k} verts {} tex {:?} alpha reg {:?} program {:?} scroll {:?} pass {} pass1 {:?} env {} lit {} texture alpha min/max, mean rgba, size {ta:?} vertex colours {ca:?} only blended {}", p.positions.len(), p.texture, p.alpha.map(|a| format!("{a:#x}")), p.program, p.scroll, p.pass, p.pass1.as_ref().map(|q| (q.texture, q.alpha.map(|a| format!("{a:#x}")), q.uv_mode)), p.env_map, p.lit, only_blended(&m, p));
                            }
                        }
                        let parts = flip_parts(&m, part_assets(&m, &mut meshes, &mut materials, &mut images), &mut materials);
                        // Bug reports 408 and 409: a part no pixel of which passes the alpha test is a blended layer,
                        // with every triangle (`only_blended`): 1299's misty purple clouds and grey wisps around the
                        // stairs were cut away by the 0.5 mask, or left as hard black shapes. It is drawn by the pass-1
                        // layer (`pass1::layer`), which blends as the GS does, in display bytes, matched over the far
                        // sprites' dark floor: in linear light the purple mist lifted the dark starfield behind it to a
                        // bright violet. A fuse's copies keep a blended standard material, its opacity scaled by
                        // `gamma_blend_factor`.
                        let mut layers = std::collections::HashMap::new();
                        let parts: Vec<_> = parts
                            .into_iter()
                            .map(|(k, mesh, material, flip)| match m.parts.get(k).filter(|p| only_blended(&m, p)) {
                                Some(p) => {
                                    if let Some(mut mm) = meshes.get_mut(&mesh) {
                                        mm.insert_indices(bevy::mesh::Indices::U32(p.indices.clone()));
                                    }
                                    let mut own = materials.get(&material).cloned().unwrap_or_default();
                                    own.alpha_mode = AlphaMode::Blend;
                                    let colour = p.raw_colors.iter().copied().max_by_key(|c| c[3]).unwrap_or([128; 4]);
                                    let a = own.base_color.alpha() * foliage_view::gamma_blend_factor(&m, k, colour);
                                    own.base_color.set_alpha(a);
                                    if let Some(t) = own.base_color_texture.clone() {
                                        layers.insert(k, pass1_materials.add(pass1::layer(t, false, foliage_view::sprite_floor())));
                                    }
                                    (k, mesh, materials.add(own), flip)
                                }
                                None => (k, mesh, material, flip),
                            })
                            .collect();
                        let ranks = draw_order::ranks(&m);
                        let second = pass1_assets(&m, &mut meshes, &mut pass1_materials, &mut images);
                        let dst = dest_alpha_materials(&m, &mut images, &mut pass1_materials);
                        // A template stage object: one copy per fuse slot, each with its own
                        // materials so a fuse's flicker tints only its stages.
                        if let Some(stage) = fuse_stages.iter().position(|&o| o == i) {
                            for slot in 0..fuse_slots {
                                let own: Vec<_> = parts
                                    .iter()
                                    .map(|(_, mesh, mat, flip)| {
                                        let base = materials.get(mat).cloned();
                                        let colour = base.as_ref().map_or(Color::WHITE, |b| b.base_color);
                                        let mat = base.map_or_else(|| mat.clone(), |b| materials.add(b));
                                        (mesh.clone(), mat, *flip, colour)
                                    })
                                    .collect();
                                let second = second.clone();
                                commands.spawn((Transform::IDENTITY, Visibility::Hidden, FuseRoot(pack, slot, stage), *part)).with_children(|c| {
                                    for (mesh, material, flip, colour) in own {
                                        let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, FusePart(slot, colour, 1.0)));
                                        if let Some(f) = flip {
                                            e.insert(UvFlip(f));
                                        }
                                    }
                                    for (_, mesh, material, scroll) in second {
                                        let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                                        if let Some(s) = scroll {
                                            e.insert(pass1::Pass1Scroll(s));
                                        }
                                    }
                                });
                            }
                        }
                        // NEOPETS_TRACE_DST_ALPHA: each part's rank and blend in an object with a 0x58 part (diagnostic).
                        if !dst.is_empty() && crate::envs::var_os("NEOPETS_TRACE_DST_ALPHA").is_some() {
                            for (k, _, material, _) in &parts {
                                println!("object {i} part {k}: rank {:?} mode {:?} dst {} pass1 {}", ranks.get(*k), materials.get(material).map(|m| m.alpha_mode), dst.contains_key(k), m.parts[*k].pass1.is_some());
                            }
                        }
                        commands.spawn((Transform::IDENTITY, Visibility::Visible, ObjectRoot(pack, i), *part)).with_children(|c| {
                            for (k, mesh, material, flip) in parts {
                                // SPEC-0046 Frame alpha plane: a 0x58 pass 0 adds by the stored alpha.
                                if let Some((d, scroll)) = dst.get(&k) {
                                    let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(d.clone()), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0))));
                                    if let Some(s) = scroll {
                                        e.insert(pass1::Pass1Scroll(*s));
                                    }
                                    continue;
                                }
                                // Bug reports 408 and 409: a layer, drawn by the pass-1 layer (above), with the object's
                                // draw opacity (`LayerFade`).
                                if let Some(l) = layers.get(&k) {
                                    c.spawn((Mesh3d(mesh), MeshMaterial3d(l.clone()), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0)), LayerFade { pack, obj: i, opacity: 1.0 }));
                                    continue;
                                }
                                let fade = ObjFade { pack, obj: i, own: material.clone(), twin: None, opacity: 1.0 };
                                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0)), fade));
                                if let Some(f) = flip {
                                    e.insert(UvFlip(f));
                                }
                            }
                            for (k, mesh, material, scroll) in second {
                                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, draw_order::PartOrder(ranks.get(k).copied().unwrap_or(0) + 1)));
                                if let Some(s) = scroll {
                                    e.insert(pass1::Pass1Scroll(s));
                                }
                            }
                        });
                    }
                }
                Err(e) => error!("objects of {pack}: {e}"),
            }
            continue;
        }
        if let WorldPart::Stage = *part {
            stage_view::spawn(&mut commands, &mut meshes, &mut materials, &mut images, *part);
            continue;
        }
        if let WorldPart::Storm = *part {
            storm_arena::spawn(&mut commands, &mut meshes, &mut materials, &mut images, *part);
            continue;
        }
        if let WorldPart::Field = *part {
            stage_view::spawn_floor(&mut commands, &mut meshes, &mut materials, &mut images, *part);
            continue;
        }
        if let WorldPart::UserFloor(ground) = *part {
            crate::quest_view::spawn_floor(&mut commands, &mut meshes, &mut materials, &mut images, *part, ground);
            continue;
        }
        if let WorldPart::Foliage(pack, merge, _) = *part {
            let _load = crate::perf::span("load:foliage");
            match foliage_view::models(disc, index, p, pack, &mut foliage_models) {
                Ok(models) => {
                    let n = foliage_view::spawn(&mut commands, p, pack, &models, *part, &mut meshes, &mut materials, &mut pass1_materials, &mut images, merge);
                    info!("foliage of {pack}: {n} plants of {} models", models.len());
                }
                Err(e) => error!("foliage of {pack}: {e}"),
            }
            continue;
        }
        // SPEC-0046 Sky domes, step 6: the dome's role-10 layer, drawn while the atmosphere
        // blend factor b is above 0 with b as its opacity (sync_haze); play had none, so a gated
        // purple zone such as pack 1230's showed no haze (user's report 71).
        if let WorldPart::Dome(d) = *part {
            let haze = archive_view::dome_haze(disc, index, d);
            if crate::envs::var_os("NEOPETS_TRACE_ATMOS").is_some() {
                eprintln!("ATMOS dome {d} role-10 layer: {:?}", haze.as_ref().map(|m| m.as_ref().map(|m| (m.parts.len(), m.min, m.max))));
            }
            if let Ok(Some(mut m)) = haze {
                // The dome draws first (SPEC-0046 Frame order); Bevy sorts the blended draws by
                // their origin's distance, and the layer's origin at the world origin tied with
                // the scene's, so it drew over the blended road parts of Meridell (user's report
                // 74). Its origin goes far above the world with the mesh moved back, so it always
                // sorts farthest and draws first.
                const FAR: [f32; 3] = [0.0, 100_000.0, 0.0];
                for part in &mut m.parts {
                    for p in &mut part.positions {
                        p[1] -= FAR[1];
                    }
                }
                for (_, mesh, material) in part_assets(&m, &mut meshes, &mut materials, &mut images) {
                    let mut own = materials.get(&material).cloned().unwrap_or_default();
                    own.alpha_mode = AlphaMode::Blend;
                    own.unlit = true;
                    let h = materials.add(own);
                    commands.spawn((Mesh3d(mesh), MeshMaterial3d(h.clone()), Transform::from_translation(Vec3::from(FAR)), *part, Visibility::Hidden, HazeLayer(h), bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver, draw_order::DrawRank { pack: None, rank: 150_000 }));
                }
            }
        }
        let streamed = match (*part, streamer.as_deref_mut()) {
            // The streamed scene is built with mask 0.
            (WorldPart::Scene(pack, 0), Some(s)) => s.scenes.remove(&pack),
            _ => None,
        };
        let model = match *part {
            WorldPart::Scene(..) if streamed.is_some() => Ok(streamed),
            WorldPart::Scene(pack, layers) => {
                let _load = crate::perf::span("load:scene_read");
                index.read(disc, pack).and_then(|bytes| {
                    let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
                    archive_view::world_scene(disc, index, pack, &bytes, &chain.chunks, false, layers)
                })
            }
            WorldPart::Dome(d) => archive_view::dome(disc, index, d),
            WorldPart::MaskTree(pack, m) => index.read(disc, pack).and_then(|bytes| {
                let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
                let data = neopets_data::model::build_masked(&bytes, &chain.chunks, None, Some(&[401]), Some(m))?;
                // NEOPETS_TRACE_MASKTREE: the parts the mask keeps and their bounds (diagnostic).
                if crate::envs::var_os("NEOPETS_TRACE_MASKTREE").is_some() {
                    let (lo, hi) = data.parts.iter().flat_map(|p| p.positions.iter()).fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
                    println!("MASKTREE {pack} mask {m:#x}: {} parts, box {lo:?}..{hi:?}", data.parts.len());
                }
                Ok((!data.parts.is_empty()).then_some(data))
            }),
            WorldPart::Foliage(..) | WorldPart::Objects(..) | WorldPart::Stage | WorldPart::Storm | WorldPart::Field => Ok(None),
            WorldPart::UserFloor(_) => Ok(None),
        };
        match model {
            // A scene is kept and spawned below, merged (scene_merge.rs), once the twins of the
            // other drawn scenes are known.
            Ok(Some(m)) if matches!(*part, WorldPart::Scene(..)) => {
                if let WorldPart::Scene(pack, _) = *part {
                    let mut m = m;
                    // Readable signs: each Examine sign's words on its board (sign_text.rs), the
                    // signs of each world worked out once from its own disc data. A scene also
                    // takes the other drawn world's signs, for its copies of that world's boards
                    // (696 holds a low-detail copy of 1023's town).
                    if let Some(art) = art.as_deref().filter(|_| readable) {
                        let _load = crate::perf::span("load:signs");
                        let started = std::time::Instant::now();
                        let mut signs: Vec<sign_text::Sign> = Vec::new();
                        for q in std::iter::once(pack).chain(drawn_packs.iter().copied().filter(|&q| q != pack)) {
                            let own = sign_cache.entry(q).or_insert_with(|| {
                                let read = index.read(disc, q).ok().and_then(|bytes| {
                                    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
                                    Some(sign_text::signs_of(q, &bytes, &chain.chunks, &p.state))
                                });
                                read.unwrap_or_default()
                            });
                            signs.extend(own.iter().cloned());
                        }
                        let parts = art.parts();
                        let report = sign_text::apply(&mut m, &signs, &sign_text::Font { f: parts.f, mem: parts.mem });
                        // NEOPETS_TRACE_SIGNS: each world's Examine signs and the boards given their
                        // words (diagnostic).
                        if crate::envs::var_os("NEOPETS_TRACE_SIGNS").is_some() {
                            for sg in signs.iter().filter(|s| s.pack == pack) {
                                println!("SIGN {pack} trigger {} at {:.1},{:.1},{:.1}: {:?}", sg.trigger, sg.middle[0], sg.middle[1], sg.middle[2], String::from_utf8_lossy(&sg.text));
                            }
                            for r in &report {
                                println!("BOARD {pack} {r}");
                            }
                            println!("SIGNS {pack}: {} signs looked for, {} boards, {:.1} ms", signs.len(), report.len(), started.elapsed().as_secs_f64() * 1000.0);
                        }
                    }
                    let _load = crate::perf::span("load:scene_textures");
                    // The model as the disc builds it, kept for the level editor, and drawn with
                    // the world's scenery edits.
                    let source = std::sync::Arc::new(level_editor::SceneModel::new(m));
                    scene_store.0.insert(pack, source.clone());
                    let (drawn, edit_gen) = match world_of(pack) {
                        Some(w) => (level_editor::drawn_scene(&source, &w.scenery), w.scenery_gen),
                        None => (source.model.clone(), 0),
                    };
                    if let Some(w) = world_of(pack).filter(|w| !w.scenery.is_empty()) {
                        let hidden = w.scenery.values().filter(|e| e.hidden).count();
                        info!("scene of {pack} drawn with {} scenery edits ({hidden} hidden): {} parts, {} on disc", w.scenery.len(), drawn.parts.len(), source.model.parts.len());
                    }
                    built.insert(*part, scene_merge::Built::new(source, drawn, edit_gen, pack, &mut materials, &mut images));
                    fresh.push(*part);
                }
            }
            Ok(Some(m)) => {
                // An environment-mapped pass 0 is drawn by the pass-1 shader with view-generated
                // UVs (pass1.rs), its texture shared per model texture.
                let mut env_textures: std::collections::HashMap<usize, Handle<Image>> = std::collections::HashMap::new();
                let ranks = draw_order::ranks(&m);
                for (i, mesh, material) in part_assets(&m, &mut meshes, &mut materials, &mut images) {
                    let env = m.parts[i].texture.filter(|_| m.parts[i].env_map && crate::envs::var_os("NEOPETS_NO_PASS1").is_none());
                    let mut e = match env {
                        Some(t) => {
                            if crate::envs::var_os("NEOPETS_TRACE_PASS1").is_some() {
                                let q = &m.parts[i].positions;
                                let n = q.len().max(1) as f32;
                                let c = q.iter().fold([0.0f32; 3], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n, a[2] + p[2] / n]);
                                println!("env pass 0 part {i}: middle ({:.0}, {:.0}, {:.0}), {} vertices", c[0], c[1], c[2], q.len());
                            }
                            let image = env_textures.entry(t).or_insert_with(|| images.add(model_texture(&m.textures[t]))).clone();
                            commands.spawn((Mesh3d(mesh), MeshMaterial3d(pass1_materials.add(pass1::env_base_for(image, m.parts[i].alpha))), Transform::IDENTITY, *part))
                        }
                        None => commands.spawn((Mesh3d(mesh), MeshMaterial3d(material.clone()), Transform::IDENTITY, *part)),
                    };
                    // The sky dome neither casts nor takes the world shadows.
                    if matches!(*part, WorldPart::Dome(_)) {
                        e.insert((bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver, draw_order::DrawRank { pack: None, rank: ranks[i] }));
                    }
                    // A part under a type-3 node, or of an instance or placed object, draws only
                    // while its zone column passes.
                    if let (WorldPart::Scene(pack, _), Some(z)) = (*part, m.parts[i].zone) {
                        e.insert(ZoneGate(pack, z));
                    }
                    if let WorldPart::Scene(pack, _) = *part {
                        e.insert(part_signature(pack, &m.parts[i], false));
                    }
                    // SPEC-0046 Instanced meshes: an instance's parts draw only within the
                    // record's draw distance D1 of the eye (F is 0 on disc: no fade), with
                    // Distant foliage set to Original.
                    if let Some((at, d1, _)) = m.parts[i].cull {
                        e.insert(DrawCull(Vec3::from(at), d1));
                    }
                    if let Some(speed) = m.parts[i].scroll.filter(|_| m.parts[i].texture.is_some()) {
                        e.insert(UvScroll(speed));
                    }
                    // A variant-1 flipbook steps its own copy of the material through the cells.
                    if let (Some(fb), None) = (m.parts[i].flipbook, env) {
                        if crate::envs::var_os("NEOPETS_TRACE_PASS1").is_some() {
                            let q = &m.parts[i].positions;
                            let n = q.len().max(1) as f32;
                            let c = q.iter().fold([0.0f32; 3], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n, a[2] + p[2] / n]);
                            println!("flipbook part {i}: middle ({:.0}, {:.0}, {:.0}), {:?}", c[0], c[1], c[2], fb);
                        }
                        if let Some(own) = materials.get(&material).cloned() {
                            e.insert((MeshMaterial3d(materials.add(own)), UvFlip(fb)));
                        }
                    }
                }
                // Render pass 1 of the two-pass parts (pass1.rs), gated like their pass 0; its
                // signature is kept apart so the duplicate test never hides it as pass 0's twin.
                for (i, mesh, material, scroll) in pass1_assets(&m, &mut meshes, &mut pass1_materials, &mut images) {
                    let mut e = commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, *part));
                    if let (WorldPart::Scene(pack, _), Some(z)) = (*part, m.parts[i].zone) {
                        e.insert(ZoneGate(pack, z));
                    }
                    if let WorldPart::Scene(pack, _) = *part {
                        e.insert(part_signature(pack, &m.parts[i], true));
                    }
                    if matches!(*part, WorldPart::Dome(_)) {
                        e.insert(draw_order::DrawRank { pack: None, rank: ranks[i] + 1 });
                    }
                    if let Some(speed) = scroll {
                        e.insert(pass1::Pass1Scroll(speed));
                    }
                }
            }
            Ok(None) => {}
            Err(e) => error!("{part:?} could not be built: {e}"),
        }
    }
    // The kept parts other than scenes go once their replacement is built (it was spawned above).
    for (e, old) in &kept {
        if !matches!(old, WorldPart::Scene(..)) && want.iter().any(|w| slot(w) == slot(old) && done.contains(w)) {
            commands.entity(*e).despawn();
        }
    }
    // The scenes wait until every wanted part is built, so a scene is not spawned once and again
    // when its neighbour's twins arrive a frame later.
    if deferred {
        *shown = done;
        *pending_fresh = fresh;
        return;
    }
    // Spawn the new scenes, and spawn again an older scene in which a new scene found twins (its
    // twins must be separate entities for the duplicate rule of sync_zones).
    let keys: Vec<WorldPart> = built.keys().copied().collect();
    for k in keys {
        let WorldPart::Scene(pack, _) = k else { continue };
        let twins = {
            let others: Vec<&[PartSig]> = built.iter().filter(|(o, _)| matches!(o, WorldPart::Scene(op, _) if *op != pack)).map(|(_, b)| &b.sigs[..]).collect();
            built[&k].twins(&others)
        };
        let is_fresh = fresh.contains(&k);
        let b = built.get_mut(&k).expect("kept scene");
        let grew = twins.iter().zip(&b.shared).any(|(t, s)| *t && !*s);
        if !is_fresh && !grew {
            continue;
        }
        if !is_fresh {
            for (e, p) in &parts {
                if *p == k {
                    commands.entity(e).despawn();
                }
            }
        }
        for (s, t) in b.shared.iter_mut().zip(twins) {
            *s |= t;
        }
        let _load = crate::perf::span("load:scene_spawn");
        let started = std::time::Instant::now();
        let n = scene_merge::spawn(&mut commands, k, pack, b, &mut meshes, &mut materials, &mut pass1_materials, &mut images, &mut overlays, &mut ext_materials);
        if crate::envs::var_os("NEOPETS_TRACE_SIGNS").is_some() {
            println!("SIGNS scene {k:?} spawned (fresh {is_fresh}, readable {readable}), {} parts", b.model.parts.len());
        }
        // NEOPETS_TRACE_LAYER: also the time each scene took to spawn (diagnostic).
        if crate::envs::var_os("NEOPETS_TRACE_LAYER").is_some() {
            println!("SPAWN {pack} {:.1} ms", started.elapsed().as_secs_f64() * 1000.0);
        }
        sigs.0.insert(pack, b.sigs.clone());
        info!("scene of {pack}: {} parts in {n} entities ({} twins)", b.model.parts.len(), b.shared.iter().filter(|&&s| s).count());
    }
    // The kept scenes go now that their replacements are spawned.
    for (e, old) in &kept {
        if matches!(old, WorldPart::Scene(..)) {
            commands.entity(*e).despawn();
        }
    }
    *shown = want;
}

/// How long one frame may spend building world parts, in milliseconds (a part in progress
/// finishes).
const WORLD_BUILD_BUDGET_MS: f32 = 6.0;

/// The parts with their flipbooks: a flipbook part gets its own copy of the material, which
/// the flipbook steps.
fn flip_parts(
    m: &neopets_data::model::ModelData,
    parts: Vec<(usize, Handle<Mesh>, Handle<StandardMaterial>)>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<(usize, Handle<Mesh>, Handle<StandardMaterial>, Option<neopets_data::material::Flipbook>)> {
    parts
        .into_iter()
        .map(|(i, mesh, material)| match m.parts[i].flipbook {
            Some(f) => {
                let own = materials.get(&material).cloned().map_or(material, |c| materials.add(c));
                (i, mesh, own, Some(f))
            }
            None => (i, mesh, material, None),
        })
        .collect()
}

/// A world part's variant-1 flipbook (SPEC-0003 Sub-texture frame addressing).
#[derive(Component, Clone, Copy)]
struct UvFlip(neopets_data::material::Flipbook);

/// Each frame: a flipbook part shows its cell at the render frame counter (the play tick, which
/// holds under a pause as the cells do). SPEC-0003 Sub-texture frame addressing (G-016): region
/// repeat wraps every texel inside the current cell, so the cell tiles across the mesh, u' =
/// cell x / width + frac(u x columns) / columns and likewise for v (the stored UVs are not kept
/// inside one cell). Here each cell of the sheet is its own image with a repeating sampler; the
/// part's material takes the current cell's image and its UVs are scaled by (columns, rows), so
/// the filtered neighbours wrap inside the cell too. NEOPETS_FLIP_OFFSET: the cell offset added
/// to the stored UVs instead, as before (diagnostic).
#[allow(clippy::type_complexity)]
fn sync_uv_flip(
    state: Option<Res<PlayState>>,
    parts: Query<(&UvFlip, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut sheets: Local<std::collections::HashMap<AssetId<StandardMaterial>, Option<Handle<Image>>>>,
    mut cells: Local<std::collections::HashMap<(AssetId<Image>, i32, i32), Vec<Handle<Image>>>>,
) {
    let _span = crate::perf::span("sync_uv_flip");
    if crate::envs::var_os("NEOPETS_PERF_NOSCROLL").is_some() {
        return;
    }
    let Some(state) = state else { return };
    let n = state.play.ticks as u16;
    let offset_only = crate::envs::var_os("NEOPETS_FLIP_OFFSET").is_some();
    // NEOPETS_TRACE_FLIP: the flipbook parts and their cells every 60 ticks (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_FLIP").is_some() && n % 60 == 0 {
        println!("flipbooks on tick {n}: {} parts, cells {:?}", parts.iter().count(), parts.iter().map(|(f, _)| f.0.cell(n)).collect::<Vec<_>>());
    }
    // Performance: only a changed cell is written (a get_mut marks the material changed, which
    // the renderer prepares again).
    for (f, m) in &parts {
        let fb = f.0;
        let Some(mat) = materials.get(&m.0) else { continue };
        let sheet = sheets.entry(m.0.id()).or_insert_with(|| mat.base_color_texture.clone()).clone();
        let list = match (&sheet, offset_only) {
            (Some(h), false) => cells.entry((h.id(), fb.rows, fb.cols)).or_insert_with(|| flip_cells(&mut images, h, fb)).clone(),
            _ => Vec::new(),
        };
        let (texture, uv) = match list.is_empty() {
            true => {
                let off = fb.offset(n);
                (sheet.clone(), bevy::math::Affine2::from_translation(Vec2::new(off[0], off[1])))
            }
            false => {
                let (c, r) = fb.cell(n);
                let k = (r * fb.cols.max(1) + c) as usize;
                (list.get(k).cloned().or_else(|| sheet.clone()), bevy::math::Affine2::from_scale(Vec2::new(fb.cols.max(1) as f32, fb.rows.max(1) as f32)))
            }
        };
        let Some(mat) = materials.get(&m.0) else { continue };
        if mat.uv_transform != uv || mat.base_color_texture != texture {
            if let Some(mut mat) = materials.get_mut(&m.0) {
                mat.uv_transform = uv;
                mat.base_color_texture = texture;
            }
        }
    }
}

/// A flipbook sheet cut into its cells (row by row), each its own image with a repeating
/// sampler; empty when the sheet's pixels are not at hand or a cell would be empty.
fn flip_cells(images: &mut Assets<Image>, sheet: &Handle<Image>, fb: neopets_data::material::Flipbook) -> Vec<Handle<Image>> {
    let Some(img) = images.get(sheet) else { return Vec::new() };
    let (w, h) = (img.width(), img.height());
    let (cols, rows) = (fb.cols.max(1) as u32, fb.rows.max(1) as u32);
    let (cw, ch) = (w / cols, h / rows);
    let Some(data) = img.data.as_ref().filter(|d| d.len() >= (w * h * 4) as usize) else { return Vec::new() };
    if cw == 0 || ch == 0 {
        return Vec::new();
    }
    let mut tiles = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let mut rgba = Vec::with_capacity((cw * ch * 4) as usize);
            for y in 0..ch {
                let at = (((r * ch + y) * w + c * cw) * 4) as usize;
                rgba.extend_from_slice(&data[at..at + (cw * 4) as usize]);
            }
            tiles.push(neopets_data::model::ModelTexture { image: neopets_data::texture::Image { width: cw, height: ch, rgba }, repeat_u: true, repeat_v: true });
        }
    }
    tiles.iter().map(|t| images.add(model_texture(t))).collect()
}

/// A world part's UV scroll speeds per pass (SPEC-0003 UV mode 2).
#[derive(Component, Clone, Copy)]
pub(crate) struct UvScroll([f32; 2]);

/// Each frame: a scrolling part's UV offset is frac(s x N) per axis, N the 16-bit pass counter
/// at 60 passes a second of real time: the scroll never reads game time, so it runs on during a
/// pause or a cutscene and does not slow with a time scale (SPEC-0003, Speed per second).
fn sync_uv_scroll(state: Option<Res<PlayState>>, time: Res<Time<bevy::time::Real>>, parts: Query<(&UvScroll, &MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let _span = crate::perf::span("sync_uv_scroll");
    if crate::envs::var_os("NEOPETS_PERF_NOSCROLL").is_some() {
        return;
    }
    if state.is_none() {
        return;
    }
    let n = (time.elapsed_secs_f64() * 60.0) as u64 as u16;
    for (s, m) in &parts {
        let off = Vec2::new(neopets_data::material::scroll_offset(s.0[0], n), neopets_data::material::scroll_offset(s.0[1], n));
        let want = bevy::math::Affine2::from_translation(off);
        if materials.get(&m.0).is_some_and(|mat| mat.uv_transform != want) {
            if let Some(mut mat) = materials.get_mut(&m.0) {
                mat.uv_transform = want;
            }
        }
    }
}

/// A world part's zone gate: (world pack, zone column).
#[derive(Component, Clone, Copy)]
struct ZoneGate(u32, u8);

/// A type-20 instance part's translation and draw distance D1 (SPEC-0046 Instanced meshes).
#[derive(Component)]
struct DrawCull(Vec3, f32);

/// NEOPETS_DUP_LEVEL: how many of the wider duplicate rules apply: 0 exact repeats only, 1 the
/// near-copies of large parts, 2 (default) and the 40 percent box overlap, 3 and the 90 percent
/// containment, 4 and the cover by several parts. Levels 3 and 4 hid 696's own canyon walls
/// beside 1023 (the user's F8 views 1 and 2), so they are off.
pub fn dup_level() -> u8 {
    // Read once: the part comparisons call this for every pair, hundreds of thousands of times
    // when a world loads beside another.
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| crate::envs::var("NEOPETS_DUP_LEVEL").ok().and_then(|v| v.parse().ok()).unwrap_or(2))
}

/// Every built scene's part signatures by pack, merged parts included (the duplicate rule of
/// `sync_zones` compares the other world's parts with all of the current world's).
#[derive(Resource, Default)]
struct SceneSigs(std::collections::HashMap<u32, Vec<PartSig>>);

/// A world scene part's pack and geometry signature: whether it is a second-pass part, its
/// vertex count and its bounds.
#[derive(Component, Clone, Copy)]
pub struct PartSig {
    pub pack: u32,
    pass1: bool,
    pub count: usize,
    pub lo: [f32; 3],
    hi: [f32; 3],
}

fn part_signature(pack: u32, p: &neopets_data::model::MeshPart, pass1: bool) -> PartSig {
    let (lo, hi) = p.positions.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
    PartSig { pack, pass1, count: p.positions.len(), lo, hi }
}

impl PartSig {
    /// The same geometry: the same kind and vertex count, every bound within half a unit (the
    /// two packs place a shared mesh through their own matrices, which differ in the last
    /// digits).
    /// A large part (over 200 units across) also repeats one whose bounds all lie within 5
    /// percent of its size, and a mountain-sized one (over 800) within 25 percent, whatever
    /// the vertex count: 696 carries lower-detail copies of 1023's ring of mountains (900 to
    /// 1700 units across, bounds 18 to 250 apart) that overlap them and fight for depth (user
    /// report: the mountains flicker; gone with the second world hidden). A part over 100 units
    /// whose box overlaps by 40 percent or more (intersection over union) is a copy too: the
    /// cliffs and castle rock behind the town (696 parts 64 to 71) and the north cliffs. And a
    /// part whose box lies at least 90 percent inside this one's: 696 holds a low-detail copy
    /// of the whole town (rocks, bushes, ground pieces) inside 1023's own geometry.
    pub fn diff(&self, o: &PartSig) -> f32 {
        (0..3).map(|k| (self.lo[k] - o.lo[k]).abs().max((self.hi[k] - o.hi[k]).abs())).fold(0.0f32, f32::max)
    }

    pub fn size(&self) -> f32 {
        (0..3).map(|k| self.hi[k] - self.lo[k]).fold(0.0f32, f32::max)
    }

    fn same(&self, o: &PartSig) -> bool {
        if self.pass1 != o.pass1 {
            return false;
        }
        let diff = (0..3).map(|k| (self.lo[k] - o.lo[k]).abs().max((self.hi[k] - o.hi[k]).abs())).fold(0.0f32, f32::max);
        if self.count == o.count && diff <= 0.5 {
            return true;
        }
        let size = (0..3).map(|k| self.hi[k] - self.lo[k]).fold(0.0f32, f32::max);
        // NEOPETS_DUP_LEVEL=k (diagnostic): only the first k of the wider rules below.
        let level = dup_level();
        (level >= 1 && ((size > 200.0 && diff <= 0.05 * size) || (size > 800.0 && diff <= 0.25 * size)))
            // Only 696 and 1023 hold such low-detail copies: elsewhere overlapping boxes are different
            // pieces, and hiding them cut holes in 1066's mountains (user's F8 view 13).
            || (matches!((self.pack, o.pack), (696, 1023) | (1023, 696)) && ((level >= 2 && size > 100.0 && self.overlap(o) >= 0.4) || (level >= 3 && self.contains(o) >= 0.9)))
    }

    /// The part of `o`'s box that lies inside this one's (each extent at least 1 unit).
    pub fn contains(&self, o: &PartSig) -> f32 {
        let vol = |lo: [f32; 3], hi: [f32; 3]| (0..3).map(|k| (hi[k] - lo[k]).max(1.0)).product::<f32>();
        let (lo, hi): ([f32; 3], [f32; 3]) = (std::array::from_fn(|k| self.lo[k].max(o.lo[k])), std::array::from_fn(|k| self.hi[k].min(o.hi[k])));
        if (0..3).any(|k| hi[k] < lo[k]) {
            return 0.0;
        }
        vol(lo, hi) / vol(o.lo, o.hi)
    }

    /// The bounding boxes' intersection over their union (each extent at least 1 unit).
    pub fn overlap(&self, o: &PartSig) -> f32 {
        let vol = |lo: [f32; 3], hi: [f32; 3]| (0..3).map(|k| (hi[k] - lo[k]).max(1.0)).product::<f32>();
        let (lo, hi): ([f32; 3], [f32; 3]) = (std::array::from_fn(|k| self.lo[k].max(o.lo[k])), std::array::from_fn(|k| self.hi[k].min(o.hi[k])));
        if (0..3).any(|k| hi[k] <= lo[k]) {
            return 0.0;
        }
        let i = vol(lo, hi);
        i / (vol(self.lo, self.hi) + vol(o.lo, o.hi) - i)
    }
}

/// Each frame: a gated world part shows only while its zone query passes. A part of the other
/// drawn world that repeats a part of the current world exactly (the same vertex count and
/// bounds within half a unit; 696 and 1023 share their castle and mountain parts) is hidden:
/// drawn twice in one place the two copies fight for depth and flicker (this build's draw
/// rule, not a spec rule).
/// What `sync_zones`' answers depend on besides the parts themselves: the current world, its zone
/// manager and grid, the neighbour world's pack and id, the scene signatures' key and the two
/// Original settings.
type ZoneInputs = (u32, neopets_sim::zone::Zones, Option<neopets_sim::zone::Grid>, Option<(u32, i32)>, (u32, usize), (bool, bool));

#[allow(clippy::type_complexity)]
fn sync_zones(
    state: Option<Res<PlayState>>,
    mut parts_set: ParamSet<(
        Query<(Entity, Option<&ZoneGate>, Option<&PartSig>, Option<&DrawCull>, &mut Visibility), Or<(With<ZoneGate>, With<PartSig>, With<DrawCull>)>>,
        Query<(), (Changed<Visibility>, Or<(With<ZoneGate>, With<PartSig>, With<DrawCull>)>)>,
    )>,
    fresh: Query<(), Or<(Added<ZoneGate>, Added<PartSig>, Added<DrawCull>)>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    settings: Res<display::DisplaySettings>,
    mut toggles: Local<(std::collections::HashMap<Entity, (u32, String)>, u32)>,
    sigs: Res<SceneSigs>,
    mut dups: Local<(u32, usize, std::collections::HashMap<Entity, bool>)>,
    mut frame_no: Local<u32>,
    mut last: Local<Option<ZoneInputs>>,
) {
    let _span = crate::perf::span("sync_zones");
    *frame_no += 1;
    let Some(state) = state else { return };
    // The instance draw distance applies only with Distant foliage set to Original; Full (the
    // default) draws every instance at any distance.
    let eye = cameras.iter().next().map(|g| g.translation()).filter(|_| settings.original_foliage);
    let current = state.play.world.pack;
    let mine: &[PartSig] = sigs.0.get(&current).map_or(&[], |v| &v[..]);
    // The duplicate test is cached per entity until the current world or its scene changes.
    let key = (current, mine.len() + sigs.0.len());
    if (dups.0, dups.1) != key {
        *dups = (key.0, key.1, std::collections::HashMap::new());
    }
    // NEOPETS_TRACE_VIS: parts whose visibility changes, counted and printed every 300 frames
    // (diagnostic, for flicker).
    let trace = crate::envs::var_os("NEOPETS_TRACE_VIS").is_some();
    let no_zones = crate::envs::var_os("NEOPETS_NO_ZONES").is_some();
    // NEOPETS_NO_CULL: no part skipped at its draw distance (diagnostic).
    let no_cull = crate::envs::var_os("NEOPETS_NO_CULL").is_some();
    let gate_frame = crate::envs::var("NEOPETS_TRACE_ZONEGATE").ok().and_then(|v| v.parse::<u32>().ok());
    // Performance (2026-12-13, scripts/perf_bench.py): every part's answer stays as it was while
    // nothing it depends on changes, so the pass is skipped then: the same inputs as the last
    // frame, no part added, no part's visibility set by anything else since (this system's own
    // writes don't count as changes on its next run), no camera distance in play (Original
    // distant foliage) and no trace. NEOPETS_ZONES_EVERY_FRAME: the pass every frame (diagnostic).
    // NEOPETS_CHECK_ZONE_SKIP: the pass runs on the frames it would skip too, and the parts whose
    // answer then differs from what they hold are counted and printed every 600 frames (should be 0).
    let other = state.play.other.as_ref().map(|o| (o.pack, o.world_id));
    let flags = (settings.original_neighbour, settings.original_foliage);
    let same = last.as_ref().is_some_and(|l| l.0 == current && l.1 == state.play.zones && l.2.as_ref() == state.play.world.zones.as_ref() && l.3 == other && l.4 == key && l.5 == flags);
    if !same {
        *last = Some((current, state.play.zones, state.play.world.zones.clone(), other, key, flags));
    }
    let skip = same && eye.is_none() && !trace && gate_frame.is_none() && !sigs.is_changed() && fresh.is_empty() && parts_set.p1().is_empty() && crate::envs::var_os("NEOPETS_ZONES_EVERY_FRAME").is_none();
    let check = crate::envs::var_os("NEOPETS_CHECK_ZONE_SKIP").is_some();
    if skip && !check {
        return;
    }
    static SKIP_CHECK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static INPUT_CHANGES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    if !same {
        INPUT_CHANGES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    if check && *frame_no % 600 == 0 {
        println!("zone skip check frame {}: {} parts would have kept a wrong answer; inputs changed on {} frames", *frame_no, SKIP_CHECK.load(std::sync::atomic::Ordering::Relaxed), INPUT_CHANGES.load(std::sync::atomic::Ordering::Relaxed));
    }
    let mut parts = parts_set.p0();
    // With Neighbour world Original: the current world's parts its zone gates hide this frame. A neighbour's copy of
    // one of those still shows (R-0289: 880's gated-off sides show from 702's copy); a copy of a part that shows is
    // hidden as with Full, or the two fight over the same depth far off (user reports 393 and 394: a mountain behind
    // Meridell Village flickered from far away, not close up, and stopped with Full).
    let gated_off: Vec<PartSig> = if settings.original_neighbour && !no_zones {
        parts.iter().filter_map(|(_, g, s, _, _)| Some((g?, s?))).filter(|(g, s)| s.pack == current && g.0 == current && !state.play.zone_visible(g.0, g.1)).map(|(_, s)| *s).collect()
    } else {
        Vec::new()
    };
    for (e, g, s, cull, mut v) in &mut parts {
        // NEOPETS_NO_ZONES: every zone-gated part drawn (diagnostic).
        // The neighbouring world's parts skip the zone gate unless its Original setting is on.
        let zone_ok = g.is_none_or(|g| no_zones || (g.0 != current && !settings.original_neighbour) || state.play.zone_visible(g.0, g.1));
        // A repeat of one current part, or a part whose box the current parts' boxes cover by
        // 90 percent together (the sum of the covered parts, overlaps counted twice): 696's town
        // copy straddles several of 1023's parts. With Neighbour world Original each copy also
        // follows its own zone gate, and a copy of a current part that its gate hides is kept
        // (SPEC-0006 Binary grids, R-0289: pack 880's gated-off sides show from 702's copy);
        // before reports 393 and 394 no copy was removed with Original.
        let dup = s.is_some_and(|s| {
            s.pack != current
                && *dups.2.entry(e).or_insert_with(|| mine.iter().any(|m| m.same(s)) || (dup_level() >= 4 && mine.iter().map(|m| m.contains(s)).sum::<f32>() >= 0.9))
                && !gated_off.iter().any(|m| m.same(s) || m.contains(s) > 0.0)
        });
        // Skipped at D1 or more (squared values compared).
        let near = no_cull || cull.is_none_or(|c| eye.is_none_or(|e| e.distance_squared(c.0) < c.1 * c.1));
        let want = if zone_ok && !dup && near { Visibility::Inherited } else { Visibility::Hidden };
        // NEOPETS_TRACE_ZONEGATE=n: once, on frame n, every zone-gated part of the current world
        // with its zone column, the row's answer and its box (diagnostic).
        if gate_frame == Some(*frame_no) {
            if let (Some(g), Some(s)) = (g, s) {
                if g.0 == current {
                    println!("ZONEGATE part zone {} ok {zone_ok} verts {} lo {:?} hi {:?}", g.1, s.count, s.lo, s.hi);
                }
            }
        }
        if *v != want {
            if skip {
                SKIP_CHECK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            if trace {
                let t = (*toggles).0.entry(e).or_insert((0, String::new()));
                t.0 += 1;
                t.1 = format!("zone {:?} sig {:?} zone_ok {zone_ok} dup {dup} near {near} cull {:?}", g.map(|g| (g.0, g.1)), s.map(|s| (s.pack, s.count, s.lo, s.hi)), cull.map(|c| (c.0, c.1)));
            }
            *v = want;
        }
    }
    if trace {
        (*toggles).1 += 1;
        if (*toggles).1 % 300 == 0 {
            let mut list: Vec<_> = (*toggles).0.iter().filter(|(_, t)| t.0 > 2).map(|(e, t)| (t.0, *e, t.1.clone())).collect();
            list.sort_by(|a, b| b.0.cmp(&a.0));
            println!("vis frame {}: {} parts toggled more than twice", (*toggles).1, list.len());
            for (n, e, d) in list.iter().take(10) {
                println!("  {e:?} toggled {n}: {d}");
            }
        }
    }
}

/// A live enemy projectile's marker, by pool slot.
#[derive(Component)]
struct ShotMarker(usize);

/// One segment record of the Rope Gun's rope, by its index (SPEC-0046 Held items, item 36).
#[derive(Component)]
struct RopeSegment(usize);

/// The rope manager's segment records (SPEC-0046 Held items, item 36).
const ROPE_SEGMENTS: usize = 200;
/// The segment model's registry key: resource 7's boot model with header 61, a five-sided gold
/// and tan striped prism one unit long along its local X (SPEC-0046 Held items, item 36).
const ROPE_SEGMENT_KEY: u32 = 159;
/// The rope manager's claw, registry key 158: the item model of item record 158, a four-pronged
/// grapnel about its local X (SPEC-0046 Held items, item 36; R-0312).
const ROPE_CLAW_KEY: u32 = 158;

/// The rope manager's claw record.
#[derive(Component)]
struct RopeClaw;

/// The aim-view marker (SPEC-0033 section 23; R-0280 resolved): registry model 312, the role 29
/// child of resource 9's model container, a flat eight-pointed star outline with a white texture,
/// drawn unlit with ordinary alpha blend and depth test, tinted by the object's colour vector as
/// the draw colour scale (dark red (0.33, 0, 0, 1) while aiming). It stands 10 units ahead of the
/// camera, faces it, turns by the spin angle about the forward row and is scaled by M. When the
/// model cannot be read, this build's own star outline stands in. Hidden with the developer
/// menu's "Aim marker" switch.
#[derive(Component)]
struct AimMarker;

/// A flat star outline in the xy plane: `points` points at radius `outer`, notches at `inner`,
/// drawn as a band `width` wide centred on the outline (this build's own geometry).
fn aim_star_mesh(points: usize, outer: f32, inner: f32, width: f32) -> Mesh {
    let n = points * 2;
    let corner = |k: usize| {
        let a = k as f32 * std::f32::consts::TAU / n as f32 + std::f32::consts::FRAC_PI_2;
        let r = if k % 2 == 0 { outer } else { inner };
        Vec2::new(r * a.cos(), r * a.sin())
    };
    let mut positions = Vec::with_capacity(n * 2);
    for k in 0..n {
        let (p, a, b) = (corner(k), corner((k + n - 1) % n), corner((k + 1) % n));
        // The mitred offset of the corner, half the band each side, its length capped.
        let n1 = (p - a).perp().normalize();
        let n2 = (b - p).perp().normalize();
        let miter = (n1 + n2).normalize();
        let len = (0.5 * width / miter.dot(n1)).min(2.0 * width);
        for q in [p + miter * len, p - miter * len] {
            positions.push([q.x, q.y, 0.0]);
        }
    }
    let mut indices = Vec::with_capacity(n * 6);
    for k in 0..n {
        let (a, b) = (2 * k as u32, 2 * ((k + 1) % n) as u32);
        indices.extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
    }
    let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

fn sync_aim_marker(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    dev: Res<dev_menu::DevMenu>,
    mut root: Query<(&mut Transform, &mut Visibility), With<AimMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    archive: Option<ResMut<Archive>>,
    mut material: Local<Option<(Handle<StandardMaterial>, bool)>>,
) {
    let Some(state) = state else { return };
    let Some((handle, disc_model)) = material.clone() else {
        // Model 312: role 29 of resource 9's container (R-0280).
        let model = archive.and_then(|mut a| {
            let a = &mut *a;
            let b = a.index.read(&mut a.disc, neopets_data::effect::RESOURCE).ok()?;
            let c = neopets_data::resource::walk_chunks(&b, None).ok()?.chunks;
            neopets_data::model::build_roles(&b, &c, None, Some(&[312 - 283])).ok().filter(|m| !m.parts.is_empty())
        });
        let base = StandardMaterial { base_color: Color::srgba(0.33, 0.0, 0.0, 1.0), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() };
        let mut parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>)> = Vec::new();
        let from_disc = model.is_some();
        if let Some(m) = model {
            info!("aim marker: model 312 from resource 9 ({} parts)", m.parts.len());
            let mat = materials.add(base.clone());
            for (_, mesh, own) in part_assets(&m, &mut meshes, &mut materials, &mut images) {
                // Keep the part's texture (opaque white), take the marker's tint and blend.
                let tex = materials.get(&own).and_then(|o| o.base_color_texture.clone());
                if let Some(mut mm) = materials.get_mut(&mat) {
                    mm.base_color_texture = mm.base_color_texture.clone().or(tex);
                }
                parts.push((mesh, mat.clone()));
            }
        } else {
            warn!("aim marker: model 312 not read; drawing the stand-in star");
            parts.push((meshes.add(aim_star_mesh(8, 1.0, 0.78, 0.07)), materials.add(base)));
        }
        *material = Some((parts[0].1.clone(), from_disc));
        commands
            .spawn((AimMarker, Transform::default(), Visibility::Hidden))
            .with_children(|c| {
                for (mesh, m) in parts {
                    c.spawn((Mesh3d(mesh), MeshMaterial3d(m), Transform::default(), bevy::light::NotShadowCaster));
                }
            });
        return;
    };
    let Ok((mut t, mut vis)) = root.single_mut() else { return };
    match state.play.aim_marker().filter(|_| !dev.debug.no_aim_marker) {
        Some((at, forward, spin, scale, rgba)) => {
            let f = Vec3::from(forward).normalize_or_zero();
            let look = Transform::from_translation(Vec3::from(at)).looking_to(f, Vec3::Y);
            set_if(&mut t, look.with_rotation(look.rotation * Quat::from_rotation_z(spin)).with_scale(Vec3::splat(scale)));
            set_if(&mut vis, Visibility::Visible);
            if let Some(mut m) = materials.get_mut(&handle) {
                // The colour vector is the draw colour scale (R-0280); the stand-in doubles it.
                let k = if disc_model { 1.0 } else { 2.0 };
                let c = Color::srgba((k * rgba[0]).min(1.0), (k * rgba[1]).min(1.0), (k * rgba[2]).min(1.0), rgba[3].clamp(0.0, 1.0));
                if m.base_color != c {
                    m.base_color = c;
                }
            }
        }
        None => set_if(&mut vis, Visibility::Hidden),
    }
}

/// A pool shot's trail model part (SPEC-0029 Visual update): pool slot, owner and table entry.
#[derive(Component)]
struct ShotTrail(usize, u64, i32);

/// The Rope Gun's rope (SPEC-0046 Held items, item 36; SPEC-0040 Rope Gun cord): the rope
/// manager's 200 segment records, each the registry model 159 read from the disc. Segment k sits
/// at the hero-side end (the muzzle) plus k units along the rope axis, with the model's X axis
/// along the rope; the records whose index is below the span are drawn, the one at the span's
/// integer part shortened along X to the leftover, so the rope has its exact length. The roll
/// about the rope comes from a basis built here (world up, then the side), not the hero's rows.
/// Like the held Rope Gun, the segments pass no light context and are not relit. Before, the
/// rope was this build's own plain gold cylinder, with no texture (the user's question). The
/// claw (registry key 158) is drawn at the rope's end whenever the Rope Gun is held, at the
/// muzzle while the manager is idle (R-0312; before, no end model was drawn).
#[allow(clippy::too_many_arguments)]
fn sync_rope(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    archive: Option<ResMut<Archive>>,
    mut segments: Query<(&RopeSegment, &mut Transform, &mut Visibility), Without<RopeClaw>>,
    mut claws: Query<(&mut Transform, &mut Visibility), With<RopeClaw>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut made: Local<bool>,
) {
    let _span = crate::perf::span("sync_rope");
    let Some(state) = state else { return };
    if !*made {
        let Some(mut archive) = archive else { return };
        *made = true;
        let Archive { disc, index } = &mut *archive;
        let model = match item_model(disc, index, &mut None, ROPE_SEGMENT_KEY, state.play.world.pack) {
            Ok(Some(m)) => m,
            Ok(None) => return error!("rope segment model {ROPE_SEGMENT_KEY}: not found"),
            Err(e) => return error!("rope segment model {ROPE_SEGMENT_KEY}: {e}"),
        };
        let parts = part_assets(&model, &mut meshes, &mut materials, &mut images);
        for k in 0..ROPE_SEGMENTS {
            commands.spawn((RopeSegment(k), Transform::default(), Visibility::Hidden)).with_children(|c| {
                for (_, mesh, material) in &parts {
                    c.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), bevy::light::NotShadowCaster));
                }
            });
        }
        match item_model(disc, index, &mut None, ROPE_CLAW_KEY, state.play.world.pack) {
            Ok(Some(claw)) => {
                let parts = part_assets(&claw, &mut meshes, &mut materials, &mut images);
                commands.spawn((RopeClaw, Transform::default(), Visibility::Hidden)).with_children(|c| {
                    for (_, mesh, material) in &parts {
                        c.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), bevy::light::NotShadowCaster));
                    }
                });
            }
            Ok(None) => error!("rope claw model {ROPE_CLAW_KEY}: not found"),
            Err(e) => error!("rope claw model {ROPE_CLAW_KEY}: {e}"),
        }
        return;
    }
    let claw = state.play.rope_claw();
    for (mut t, mut vis) in &mut claws {
        match claw {
            Some((at, [x, y, z])) => {
                let m = Mat4::from_cols(Vec3::from(x).extend(0.0), Vec3::from(y).extend(0.0), Vec3::from(z).extend(0.0), Vec3::from(at).extend(1.0));
                set_if(&mut t, Transform::from_matrix(m));
                set_if(&mut vis, Visibility::Visible);
            }
            None => set_if(&mut vis, Visibility::Hidden),
        }
    }
    let line = state.play.rope_line().map(|(a, b)| (Vec3::from(a), Vec3::from(b) - Vec3::from(a))).filter(|(_, d)| d.length() > 1e-3);
    for (seg, mut t, mut vis) in &mut segments {
        let Some((start, d)) = line else {
            set_if(&mut vis, Visibility::Hidden);
            continue;
        };
        let span = d.length();
        let k = seg.0 as f32;
        if k >= span {
            set_if(&mut vis, Visibility::Hidden);
            continue;
        }
        let x = d / span;
        let side = x.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let up = side.cross(x);
        // The last record is shortened along X to the leftover length.
        let length = (span - k).min(1.0);
        let m = Mat4::from_cols((x * length).extend(0.0), up.extend(0.0), side.extend(0.0), (start + x * k).extend(1.0));
        set_if(&mut t, Transform::from_matrix(m));
        set_if(&mut vis, Visibility::Visible);
    }
}

/// Enemy projectiles of visual kind below 5 draw their trail model part, the owner's extra
/// model part of the shot's table entry, at the shot position with the shot's frame (its
/// forward axis and the world up vector); a shot with flight effects is drawn by them. A shot
/// of visual kind below 5 with neither is drawn as a small plain marker, a diagnostic stand-in
/// (on disc it draws nothing).
#[allow(clippy::too_many_arguments)]
fn sync_shots(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    mut markers: Query<(&ShotMarker, &mut Transform, &mut Visibility), Without<ShotTrail>>,
    mut trails: Query<(Entity, &ShotTrail, &mut Transform, &mut Visibility), Without<ShotMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut made: Local<bool>,
) {
    let _span = crate::perf::span("sync_shots");
    let Some(state) = state else { return };
    if !*made {
        *made = true;
        let mesh = meshes.add(Cuboid::new(0.4, 0.4, 0.4));
        let material = materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.85, 0.2), unlit: true, ..default() });
        // The pool's slots, then 8 for the Undead Draik's spit records.
        for i in 0..neopets_sim::projectile::SLOTS + 8 {
            commands.spawn((ShotMarker(i), Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
        }
        return;
    }
    // The trail parts: (slot, owner, entry, position, velocity) of each live shot that has one.
    let p = &state.play;
    let part = |owner: u64, entry: i32| p.characters.iter().find(|c| c.id == owner).and_then(|c| c.model.attachments.iter().find(|(k, _)| *k as i32 == entry)).map(|(_, m)| m);
    let wanted: Vec<(usize, u64, i32, [f32; 3], [f32; 3])> = p
        .shots
        .slots
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let s = s.as_ref()?;
            let owner = s.s.owner?;
            (s.s.visual < 5 && s.s.trail >= 0 && part(owner, s.s.trail).is_some()).then_some((i, owner, s.s.trail, s.position, s.velocity))
        })
        .collect();
    let frame = |at: [f32; 3], v: [f32; 3]| {
        let fwd = Vec3::from(v).normalize_or_zero();
        let t = Transform::from_translation(Vec3::from(at));
        if fwd.length_squared() == 0.0 { t } else { t.looking_to(-fwd, Vec3::Y) }
    };
    for (e, tr, mut t, mut vis) in &mut trails {
        match wanted.iter().find(|w| (w.0, w.1, w.2) == (tr.0, tr.1, tr.2)) {
            Some(&(_, _, _, at, v)) => {
                set_if(&mut t, frame(at, v));
                set_if(&mut vis, Visibility::Visible);
            }
            None => commands.entity(e).despawn(),
        }
    }
    for &(i, owner, entry, at, v) in wanted.iter().filter(|w| !trails.iter().any(|(_, tr, ..)| (tr.0, tr.1, tr.2) == (w.0, w.1, w.2))) {
        let Some(m) = part(owner, entry) else { continue };
        let parts = part_assets(m, &mut meshes, &mut materials, &mut images);
        commands.spawn((ShotTrail(i, owner, entry), frame(at, v), Visibility::Visible)).with_children(|c| {
            for (_, mesh, material) in parts {
                c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY, bevy::light::NotShadowCaster));
            }
        });
    }
    for (m, mut t, mut vis) in &mut markers {
        // A shot drawn by its trail part has no marker.
        if wanted.iter().any(|w| w.0 == m.0) {
            set_if(&mut vis, Visibility::Hidden);
            continue;
        }
        // A shot drawn by its flight effects, and the spits (drawn by their effects), have no
        // marker. SPEC-0029 Visual update: a shot draws only its flight effects and, for visual
        // kinds below 5, a trail model part, so one of visual kind 5 or more with both flight
        // ids -1 draws nothing (the Spore Monster's lobbed seed, kind 8, visual 23). The marker
        // stays for a visual kind below 5 with no flight effect (its trail part is not drawn).
        let at = match m.0.checked_sub(neopets_sim::projectile::SLOTS) {
            Some(_) => None,
            None if state.play.pool_slot_has_fx(m.0) => None,
            // SPEC-0029 Visual update: a null part pointer draws nothing, so a shot with no effect and no part is unseen (the
            // Plant Gunner's: user's report of yellow dots; R-0240). NEOPETS_SHOT_MARKERS shows them (diagnostic).
            None if crate::envs::var_os("NEOPETS_SHOT_MARKERS").is_none() => None,
            None => state.play.shots.slots.get(m.0).copied().flatten().filter(|s| s.s.visual < 5).map(|s| s.position),
        };
        match at {
            Some(p) => {
                t.translation = Vec3::from(p);
                set_if(&mut vis, Visibility::Visible);
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

/// A world item's marker, by (pack, pool slot).
#[derive(Component)]
struct ItemMarker(u32, usize);

/// An item id's registry model (SPEC-0021 Item model registry; SPEC-0004 Item model registry
/// key): ids 98 to 190 from resource 7's boot containers, by header u16 = id - 98 (the coins
/// 135 to 139, the Motes, the treasure map); the potions 50 to 59 from resource 515 + id, drawn
/// with resource 7's materials. Any other id has no model here (weapon and shield models are
/// registered only while equipped).
fn item_model(
    disc: &mut neopets_data::Disc,
    index: &neopets_data::archive::ArchiveIndex,
    boot: &mut Option<(Vec<u8>, Vec<neopets_data::resource::Chunk>)>,
    id: u32,
    pack: u32,
) -> Result<Option<neopets_data::model::ModelData>, String> {
    let m = match id {
        // SPEC-0021 Item model registry: on disc each of resources 544 to 564 registers under its own item id.
        98..=105 | 111..=118 | 106..=110 => {
            let resource = match id {
                98..=105 => 544 + id - 98,
                111..=118 => 552 + id - 111,
                _ => 560 + id - 106,
            };
            match archive_view::model(disc, index, resource)? {
                Some(m) => m,
                None => return Ok(None),
            }
        }
        98..=190 => {
            if boot.is_none() {
                let b = index.read(disc, 7)?;
                let family = neopets_data::resource::classify(&b);
                let c = neopets_data::resource::walk_chunks(&b, neopets_data::resource::chunk_limit(7, family))?.chunks;
                *boot = Some((b, c));
            }
            let (b, c) = boot.as_ref().unwrap();
            let m = neopets_data::model::build_roles(b, c, None, Some(&[(id - 98) as u16]))?;
            if m.parts.is_empty() {
                // Not in resource 7: a world pack's type-8 child under this id (SPEC-0021 Item model registry).
                let bytes = index.read(disc, pack)?;
                let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
                neopets_data::model::build_roles(&bytes, &chain.chunks, None, Some(&[id as u16]))?
            } else {
                m
            }
        }
        50..=59 => match archive_view::model(disc, index, 515 + id)? {
            Some(m) => m,
            None => return Ok(None),
        },
        // SPEC-0004 / SPEC-0006 type 8: a world pack registers each type-8 child under its role
        // id as a global model id, so other ids (the farm's bucket, 6) are the spawning world's
        // own child models.
        0..=322 => {
            let bytes = index.read(disc, pack)?;
            let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
            neopets_data::model::build_roles(&bytes, &chain.chunks, None, Some(&[id as u16]))?
        }
        _ => return Ok(None),
    };
    Ok((!m.parts.is_empty()).then_some(m))
}

/// The fixed and world-item slots' resources, which register their models under their own ids (as the item gallery
/// reads them).
const ITEM_SLOT_RESOURCES: std::ops::RangeInclusive<u32> = 565..=575;

/// Each item id's home on the disc (docs/EDITOR-ROADMAP.md part 48): the first of the slot resources, then of the world
/// packs `packs` in order, that registers a model under it (a slot resource's model, a world's type-8 child; SPEC-0021
/// Item model registry). An item whose world has no model of it is drawn with its home's (`item_model_anywhere`), so a
/// story item shows in the user's worlds.
pub(crate) fn item_home_scan(disc: &mut neopets_data::Disc, index: &neopets_data::archive::ArchiveIndex, packs: &[u32]) -> std::collections::HashMap<u32, u32> {
    let mut out = std::collections::HashMap::new();
    for pack in ITEM_SLOT_RESOURCES.chain(packs.iter().copied()) {
        let Ok(bytes) = index.read(disc, pack) else { continue };
        let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) else { continue };
        let world = !ITEM_SLOT_RESOURCES.contains(&pack);
        for t in neopets_data::model::find_trees(&bytes, &chain.chunks).0.iter().filter(|t| !world || t.depth > 0) {
            if t.role_id <= 322 {
                out.entry(t.role_id as u32).or_insert(pack);
            }
        }
    }
    out
}

static ITEM_HOMES: std::sync::OnceLock<std::collections::HashMap<u32, u32>> = std::sync::OnceLock::new();
static ITEM_HOMES_STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The items' homes once read (`item_home_scan` over the disc's worlds, `packs`); the first call starts the reading on
/// a thread of its own with its own handle on the disc, and None is returned until it is done.
pub(crate) fn item_homes(archive: &Archive, packs: impl FnOnce() -> Vec<u32>) -> Option<&'static std::collections::HashMap<u32, u32>> {
    if let Some(h) = ITEM_HOMES.get() {
        return Some(h);
    }
    if !ITEM_HOMES_STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        let packs = packs();
        match archive.disc.reopen() {
            Ok(mut disc) => {
                let index = archive.index.clone();
                std::thread::spawn(move || {
                    let homes = item_home_scan(&mut disc, &index, &packs);
                    let _ = ITEM_HOMES.set(homes);
                });
            }
            Err(_) => {
                let _ = ITEM_HOMES.set(Default::default());
            }
        }
    }
    None
}

/// An item's home, once the homes are read (a worker's wait, at most `limit`): None when it has none, or after the wait.
pub(crate) fn item_home_wait(id: u32, limit: std::time::Duration) -> Option<u32> {
    let start = std::time::Instant::now();
    loop {
        if let Some(h) = ITEM_HOMES.get() {
            return h.get(&id).copied();
        }
        if start.elapsed() > limit || !ITEM_HOMES_STARTED.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// An item's model in world `pack` (`item_model`), else its home's (part 48). Err(()) while the homes are still being
/// read, so the caller asks again later.
fn item_model_anywhere(
    archive: &mut Archive,
    boot: &mut Option<(Vec<u8>, Vec<neopets_data::resource::Chunk>)>,
    id: u32,
    pack: u32,
    packs: impl FnOnce() -> Vec<u32>,
) -> Result<Option<neopets_data::model::ModelData>, ()> {
    let own = item_model(&mut archive.disc, &archive.index, boot, id, pack);
    if let Ok(Some(m)) = own {
        return Ok(Some(m));
    }
    let Some(homes) = item_homes(archive, packs) else { return Err(()) };
    match homes.get(&id).copied().filter(|&h| h != pack) {
        Some(home) => Ok(item_model(&mut archive.disc, &archive.index, boot, id, home).unwrap_or_else(|e| {
            error!("item model {id} of world {home}: {e}");
            None
        })),
        None => {
            if let Err(e) = own {
                if !play::quests::is_user_world(pack) {
                    error!("item model {id}: {e}");
                }
            }
            Ok(None)
        }
    }
}

/// A world item's parts, each with its own material so the item's life value can fade it.
/// With its own colour, for the shop item a Buy prompt is on.
#[derive(Component)]
struct ItemPart(LinearRgba);

/// World items are drawn with their registry model (`item_model`), turned by their spin angle,
/// scaled by their drawn scale and faded by their life value (SPEC-0021 Ring layout and item
/// draw). Items with no registry model draw nothing; NEOPETS_ITEM_MARKERS=1 draws small plain
/// markers for them instead (gold for coins, blue for charms, green for other items; diagnostic).
#[allow(clippy::too_many_arguments)]
fn sync_items(
    mut commands: Commands,
    state: Option<ResMut<PlayState>>,
    archive: Option<ResMut<Archive>>,
    mut markers: Query<(Entity, &ItemMarker, &mut Transform, &mut Visibility, Option<&Children>), Without<ShowcaseMarker>>,
    mut showcases: Query<(Entity, &ShowcaseMarker, &mut Transform, &mut Visibility, Option<&ChildOf>), Without<ItemMarker>>,
    cameras: Query<(Entity, &Camera, &GlobalTransform, Option<&crate::orbit::Orbit>, Option<&crate::coop::PlayerCam>), (With<Camera3d>, Without<crate::water_reflect::MirrorCam>)>,
    parts: Query<(&MeshMaterial3d<StandardMaterial>, &ItemPart)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut assets: Local<Option<(Handle<Mesh>, [Handle<StandardMaterial>; 3])>>,
    mut models: Local<std::collections::HashMap<(u32, u32), Option<Vec<(Handle<Mesh>, StandardMaterial, Option<neopets_data::material::Flipbook>)>>>>,
    mut boot: Local<Option<(Vec<u8>, Vec<neopets_data::resource::Chunk>)>>,
    time: Res<Time>,
    mut coin_time: Local<f32>,
) {
    let _span = crate::perf::span("sync_items");
    let Some(mut state) = state else { return };
    let p = &state.play;
    // Each new model's bound centre height, for its world item's effect (SPEC-0034 3.15).
    let mut lifts: Vec<((u32, u32), f32)> = Vec::new();
    let (mesh, mats) = assets.get_or_insert_with(|| {
        let colour = |r, g, b| StandardMaterial { base_color: Color::srgb(r, g, b), unlit: true, ..default() };
        (
            meshes.add(Cuboid::new(0.5, 0.5, 0.15)),
            [materials.add(colour(1.0, 0.8, 0.1)), materials.add(colour(0.3, 0.7, 1.0)), materials.add(colour(0.3, 0.9, 0.3))],
        )
    });
    let mut seen = std::collections::HashSet::new();
    for (e, m, mut t, mut vis, children) in &mut markers {
        match p.pools.get(&m.0).and_then(|pool| pool.slots.get(m.1).copied().flatten()) {
            Some(it) if p.pack_drawn(m.0) => {
                // SPEC-0021 Spawning step 11 and Per-tick step 5: the axis rows, a non-coin's mirrored ones included, times the scale.
                let [ax, ay, az] = it.axes().map(Vec3::from);
                set_if(&mut t, Transform::from_matrix(Mat4::from_cols(ax.extend(0.0), ay.extend(0.0), az.extend(0.0), Vec3::from(it.position).extend(1.0))).with_scale(Vec3::splat(it.drawn_scale().max(0.001)) * Transform::from_matrix(Mat4::from_cols(ax.extend(0.0), ay.extend(0.0), az.extend(0.0), Vec4::W)).scale));
                set_if(&mut vis, Visibility::Visible);
                seen.insert((m.0, m.1));
                let alpha = it.life.clamp(0.0, 1.0);
                // SPEC-0021 World items step 7: the item a Buy prompt is on is drawn with its colour times 2.4, each channel
                // at most 0.99, which from the neutral half comes to about twice as bright.
                let chosen = (p.world.pack == m.0 && p.buyable == Some(m.1)) || p.others.iter().any(|o| o.buy_pick == Some((m.0, m.1)));
                for c in children.into_iter().flatten() {
                    if let Ok((h, part)) = parts.get(*c) {
                        let k = if chosen { 1.98 } else { 1.0 };
                        if materials.get(&h.0).is_some_and(|mat| (mat.base_color.to_linear().red - part.0.red * k).abs() > 1e-3) {
                            if let Some(mut mat) = materials.get_mut(&h.0) {
                                let a = mat.base_color.alpha();
                                mat.base_color = Color::linear_rgba(part.0.red * k, part.0.green * k, part.0.blue * k, a);
                            }
                        }
                        if materials.get(&h.0).is_some_and(|mat| (mat.base_color.alpha() - alpha).abs() > 1e-3) {
                            if let Some(mut mat) = materials.get_mut(&h.0) {
                                mat.base_color.set_alpha(alpha);
                                mat.alpha_mode = AlphaMode::Blend;
                            }
                        }
                    }
                }
            }
            Some(_) => {
                set_if(&mut vis, Visibility::Hidden);
                seen.insert((m.0, m.1));
            }
            None => commands.entity(e).despawn(),
        }
    }
    let mut archive = archive;
    // SPEC-0021 Item showcase, mode 4: the item model floating above the hero. Modes 1 to 3
    // (Medium): anchored to the screen, at E + z F + 640 (x - 0.5)(z / 512) R + 480 (y - 0.5)
    // (z / 512) U (the camera's forward, right and up; the PS2 rows point left and down, so the
    // spec's minus signs become plus here), turned by the angle, then the camera's orientation,
    // scaled by s. A screen-anchored model is a child of the camera, placed in the camera's axes: taken from the camera's
    // GlobalTransform it lagged a frame behind, and shook whenever the camera moved (user's report).
    // Each player's popup and caption coin are its own (co-op, the user's report: every view
    // showed each pickup): player 1's on its follow camera (`Orbit`), another player's on its
    // own (`coop::PlayerCam`); none for a player with no camera here (a joiner's, online).
    let cam_of = |seat: Option<usize>| {
        let mut list = cameras.iter();
        match seat {
            None => list.find(|(_, _, _, orbit, pc)| orbit.is_some() && pc.is_none()).or_else(|| cameras.iter().find(|(.., pc)| pc.is_none())),
            Some(i) => list.find(|(.., pc)| pc.is_some_and(|c| c.0 == i)),
        }
    };
    // (marker key, item model id, pack, transform, the camera it is anchored to); the key is
    // the item id (the caption coin's `CAPTION_COIN`) in its low 16 bits and the player above
    // (0 player 1, 1 to 3 the others, 0xFF the floating item), so two players' alike items differ.
    // The anchored ones are drawn on their player's view layer alone (`coop::view_layer`): a
    // camera's child is still in the world, where the other players' cameras close by saw it.
    let mut wanted: Vec<(u32, u16, u32, Transform, Option<(Entity, usize)>)> = Vec::new();
    if let Some((id, pack, at, angle)) = p.showcase_item() {
        wanted.push((0xFF << 16 | id as u32, id, pack, Transform::from_translation(Vec3::from(at)).with_rotation(Quat::from_rotation_y(-angle)), None));
    }
    // SPEC-0035 section 15.2 (R-0155): while price caption line 1 shows (its counter above 0, both
    // quick panels closed) the one-Neopoint coin model (item 135) is drawn centred at canvas
    // (332.8, 107.5), 6.0 ahead of the camera, scale 0.5886, depth tested, turning at 1 rad/s about
    // the camera's up axis; the angle moves only on drawn frames and is never reset. In a window
    // wider than the canvas it stays with the caption at the window's top-right edge (hud_view;
    // this build's choice, the canvas being the PS2's whole screen). Each player's coin is placed
    // by its own camera's view (its part of a split screen), as its HUD's caption is (before, by
    // the whole window: in split screen player 1's coin sat far left of its number).
    let players = std::iter::once((None, p.corner, p.price_lines[0], p.quick.open || p.mote_panel.open)).chain(p.others.iter().enumerate().map(|(i, o)| (Some(i), o.corner, o.coin_line, o.quick.open || o.mote_panel.open)));
    let mut coin_turned = false;
    for (seat, corner, line, panel) in players {
        let Some((cam_e, cam, g, ..)) = cam_of(seat) else { continue };
        let base = (seat.map_or(0, |i| i + 1) as u32) << 16;
        let anchor = Some((cam_e, crate::coop::view_layer(seat)));
        if let Some(c) = corner {
            let k = c.z / 512.0;
            // (The screen's y counts down: it comes up from below the middle.)
            let origin = Vec3::new(640.0 * (c.x - 0.5) * k, 480.0 * (0.5 - c.y) * k, -c.z);
            wanted.push((base | c.id as u32, c.id, c.pack, Transform { translation: origin, rotation: Quat::from_rotation_y(std::f32::consts::PI - c.angle), scale: Vec3::splat(c.s.max(1e-4)) }, anchor));
        }
        if line.1 == 0 || panel || p.menu_open {
            continue;
        }
        let coin = (|| {
            let view = cam.logical_viewport_size()?;
            let (ww, wh) = (view.x, view.y);
            let sc = (ww / 512.0).min(wh / 448.0);
            let ox = (ww - 512.0 * sc) / 2.0;
            // As fractions of the view, then in its pixels.
            let at = Vec2::new((2.0 * ox + 332.8 * sc) / ww, 107.5 * sc / wh) * view;
            let ray = cam.viewport_to_world(g, at).ok()?;
            let depth = 6.0 / ray.direction.dot(g.forward().into()).max(1e-3);
            Some(g.affine().inverse().transform_point3(ray.get_point(depth)))
        })();
        if let Some(at) = coin {
            if !coin_turned {
                coin_turned = true;
                *coin_time = (*coin_time - time.delta_secs()) % std::f32::consts::TAU;
            }
            wanted.push((base | CAPTION_COIN as u32, 135, 0, Transform { translation: at, rotation: Quat::from_rotation_y(*coin_time), scale: Vec3::splat(0.5886) }, anchor));
        }
    }
    for (e, s, mut t, mut vis, parent) in &mut showcases {
        match wanted.iter().find(|w| w.0 == s.0) {
            Some(&(_, _, _, tr, anchor)) => {
                set_if(&mut t, tr);
                set_if(&mut vis, Visibility::Visible);
                match (anchor.map(|a| a.0), parent.map(|c| c.parent())) {
                    (Some(c), now) if now != Some(c) => {
                        commands.entity(e).insert(ChildOf(c));
                    }
                    (None, Some(_)) => {
                        commands.entity(e).remove::<ChildOf>();
                    }
                    _ => {}
                }
            }
            None => commands.entity(e).despawn(),
        }
    }
    for &(marker, id, pack, at, anchor) in wanted.iter().filter(|w| !showcases.iter().any(|(_, s, ..)| s.0 == w.0)) {
        let id = id as u32;
        let key = (id, if matches!(id, 50..=59 | 98..=190) { 0 } else { pack });
        if !models.contains_key(&key) {
            // Part 48: an item its world has no model of is drawn with its home's, once the homes are read.
            let built = match archive.as_deref_mut() {
                Some(a) => match item_model_anywhere(a, &mut boot, id, pack, || dev_menu::worlds(p)) {
                    Ok(m) => m,
                    Err(()) => continue,
                },
                None => None,
            };
            if let Some(m) = built.as_ref().filter(|m| m.min[1].is_finite() && m.max[1].is_finite()) {
                lifts.push((key, 0.5 * (m.min[1] + m.max[1])));
            }
            let list = built.map(|m| {
                part_assets(&m, &mut meshes, &mut materials, &mut images)
                    .into_iter()
                    .map(|(k, mesh, mat)| (mesh, materials.get(&mat).cloned().unwrap_or_default(), m.parts[k].flipbook))
                    .collect::<Vec<_>>()
            });
            models.insert(key, list);
        }
        if let Some(list) = &models[&key] {
            let mut root = commands.spawn((ShowcaseMarker(marker), at, Visibility::Visible));
            // Render layers are not inherited: the root and each part get the view's.
            let layers = anchor.map_or_else(bevy::camera::visibility::RenderLayers::default, |a| bevy::camera::visibility::RenderLayers::layer(a.1));
            if let Some((c, _)) = anchor {
                root.insert((ChildOf(c), layers.clone()));
            }
            root.with_children(|c| {
                for (mesh, mat, flip) in list {
                    let mut e = c.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(materials.add(mat.clone())), Transform::IDENTITY, layers.clone()));
                    if let Some(f) = flip {
                        e.insert(UvFlip(*f));
                    }
                }
            });
        }
    }
    for (&pack, pool) in &p.pools {
        for (i, it) in pool.slots.iter().enumerate() {
            let Some(it) = it else { continue };
            if seen.contains(&(pack, i)) {
                continue;
            }
            let id = it.id as u32;
            // Boot models and potions are global; other ids come from the spawning world.
            let key = (id, if matches!(id, 50..=59 | 98..=190) { 0 } else { pack });
            if !models.contains_key(&key) {
                // Part 48: an item its world has no model of is drawn with its home's, once the homes are read.
                let built = match archive.as_deref_mut() {
                    Some(a) => match item_model_anywhere(a, &mut boot, id, pack, || dev_menu::worlds(p)) {
                        Ok(m) => m,
                        Err(()) => continue,
                    },
                    None => None,
                };
                if let Some(m) = built.as_ref().filter(|m| m.min[1].is_finite() && m.max[1].is_finite()) {
                    lifts.push((key, 0.5 * (m.min[1] + m.max[1])));
                }
                let list = built.map(|m| {
                    part_assets(&m, &mut meshes, &mut materials, &mut images)
                        .into_iter()
                        .map(|(k, mesh, mat)| (mesh, materials.get(&mat).cloned().unwrap_or_default(), m.parts[k].flipbook))
                        .collect::<Vec<_>>()
                });
                models.insert(key, list);
            }
            let root = (ItemMarker(pack, i), Transform::from_translation(Vec3::from(it.position)), Visibility::Hidden);
            match &models[&key] {
                Some(list) => {
                    commands.spawn(root).with_children(|c| {
                        for (mesh, mat, flip) in list {
                            let mut e = c.spawn((ItemPart(mat.base_color.to_linear()), Mesh3d(mesh.clone()), MeshMaterial3d(materials.add(mat.clone())), Transform::IDENTITY));
                            if let Some(f) = flip {
                                e.insert(UvFlip(*f));
                            }
                        }
                    });
                }
                None => {
                    // SPEC-0021 Item model registry and World-item slot: an id with no registered
                    // model draws nothing. Item 148 (no name), which 990's skeletons drop, is one:
                    // its slot load registers potion 50's model under 50, never under 148. This
                    // build drew a plain green marker for it (user's report 325).
                    if crate::envs::var_os("NEOPETS_ITEM_MARKERS").is_some() {
                        let k = if neopets_sim::items::is_coin(it.id) {
                            0
                        } else if it.charm {
                            1
                        } else {
                            2
                        };
                        commands.spawn((root, Mesh3d(mesh.clone()), MeshMaterial3d(mats[k].clone())));
                    } else {
                        commands.spawn(root);
                    }
                }
            }
        }
    }
    if !lifts.is_empty() {
        state.play.item_lift.extend(lifts);
    }
}

/// The showcase marker key of the coin beside the price caption.
const CAPTION_COIN: u16 = u16::MAX;

/// The floating item of the full showcase (SPEC-0021 Item showcase), by item id, or the coin
/// beside the price caption (`CAPTION_COIN`), with the player it is for above (`sync_items`).
#[derive(Component)]
struct ShowcaseMarker(u32);

/// A focus-hero item's drawn root, by its resource.
#[derive(Component)]
pub(crate) struct HeroItemRoot(u32);

/// Part 87: a mode's `hide` (the level editor's mode pieces): the hero's model hidden while it is on, and shown again
/// as it ends (only then: the map and AI pictures hide him for their own shots); not in the open editor. His held
/// items and his shadow go with it (`Play::hero_items`, `Play::shadow_volume`).
fn mode_hides_hero(state: Option<Res<PlayState>>, dev: Res<dev_menu::DevMenu>, mut heroes: Query<&mut Visibility, With<HeroRoot>>, mut hiding: Local<bool>) {
    let want = state.is_some_and(|s| s.play.mode_hides_hero()) && !dev.editor_open;
    if want {
        for mut v in &mut heroes {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
        }
    } else if *hiding {
        for mut v in &mut heroes {
            *v = Visibility::Visible;
        }
    }
    *hiding = want;
}

/// The focus hero's held items' drawn matrices this frame, by display resource (the saved
/// weapon and shield transforms that the Mote glow takes; SPEC-0046 Hero-item effect matrices).
#[derive(Resource, Default)]
struct HeroItemFrames(std::collections::HashMap<u32, Mat4>);

/// SPEC-0046 Held items, focus hero: the shield and weapon models (SPEC-0021 display slots,
/// resources 544 to 563) at the frames `Play::hero_items` gives, with the stowed rescales. The
/// box minimum and size are the model's vertex bounds (they match the root-node box, SPEC-0004
/// Bounds against vertices).
#[allow(clippy::too_many_arguments)]
fn sync_hero_items(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    archive: Option<ResMut<Archive>>,
    mut roots: Query<(Entity, &HeroItemRoot, &mut Transform, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
    mut models: Local<std::collections::HashMap<u32, Option<([f32; 3], [f32; 3])>>>,
    mut frames: ResMut<HeroItemFrames>,
    mut lit: Local<std::collections::HashMap<u32, (neopets_data::model::ModelData, Vec<(Handle<Mesh>, usize)>)>>,
    mut spawned: Local<std::collections::HashSet<u32>>,
) {
    let _span = crate::perf::span("sync_hero_items");
    frames.0.clear();
    let Some(state) = state else { return };
    // Player 1's held items by their display resource, then each other player's (local co-op,
    // coop.rs) under its own key (the resource with the player's number in the top byte), so
    // that the same sword in two hands is two models.
    let mut items: Vec<(u32, u32, neopets_data::anim::Affine, play::HeroItemScale)> = state.play.hero_items_drawn().into_iter().map(|(r, f, s)| (r, r, f, s)).collect();
    for (k, o) in state.play.others.iter().enumerate() {
        items.extend(o.items_drawn.iter().map(|&(r, f, s)| (r | ((k as u32 + 1) << 24), r, f, s)));
    }
    let mut archive = archive;
    let mut shown = std::collections::HashSet::new();
    // SPEC-0046 Light slots and the lit draw: the focus hero's held items are lit from his own
    // light state, following their rotation. The held entry (the Rope Gun) passes no light
    // context, so it is not relit.
    for (key, res, frame, _) in &items {
        if let (true, Some((m, handles))) = (key == res && *res != play::ROPE_GUN_MODEL, lit.get(res)) {
            relight_model(m, handles, frame, &state.play.lights(None, frame.t), &mut meshes);
        }
    }
    for (key, res, frame, scale) in &items {
        if !models.contains_key(res) {
            let built = match archive.as_deref_mut() {
                Some(Archive { disc, index }) => archive_view::model(disc, index, *res).unwrap_or_else(|e| {
                    error!("hero item model {res}: {e}");
                    None
                }),
                None => None,
            };
            let bounds = built.as_ref().map(|m| (m.min, m.max));
            if let Some(m) = built {
                if crate::envs::var_os("NEOPETS_TRACE_PASS1").is_some() {
                    println!("hero item model {res}: bounds {:?} to {:?}, {} parts, {} two-pass, {} env pass 0, {} flipbook", m.min, m.max, m.parts.len(), m.parts.iter().filter(|p| p.pass1.is_some()).count(), m.parts.iter().filter(|p| p.env_map).count(), m.parts.iter().filter(|p| p.flipbook.is_some()).count());
                }
                lit.insert(*res, (m, Vec::new()));
            }
            models.insert(*res, bounds);
        }
        if !spawned.contains(key) {
            if let Some((m, handles)) = lit.get_mut(res) {
                spawned.insert(*key);
                let parts = part_assets(m, &mut meshes, &mut materials, &mut images);
                // The held model's render pass 1 (the blade and metal shine; pass1.rs).
                let second = pass1_assets(m, &mut meshes, &mut pass1_materials, &mut images);
                if key == res {
                    *handles = parts.iter().filter(|(k, ..)| m.parts[*k].lit).map(|(k, mesh, _)| (mesh.clone(), *k)).collect();
                }
                commands.spawn((HeroItemRoot(*key), Transform::IDENTITY, Visibility::Hidden)).with_children(|c| {
                    for (_, mesh, material) in parts {
                        c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                    }
                    for (_, mesh, material, scroll) in second {
                        let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                        if let Some(s) = scroll {
                            e.insert(pass1::Pass1Scroll(s));
                        }
                    }
                });
            }
        }
        let Some(Some((min, max))) = models.get(res).copied() else { continue };
        let f = match scale {
            play::HeroItemScale::None => 1.0,
            play::HeroItemScale::Shield => 1.6 / (min[0] - (max[0] - min[0])).abs().max(1e-6),
            play::HeroItemScale::Weapon => (2.6 / (min[2] - (max[2] - min[2])).abs().max(1e-6)).min(0.6),
        };
        let c = |k: usize| Vec4::new(frame.cols[k][0] * f, frame.cols[k][1] * f, frame.cols[k][2] * f, 0.0);
        let m = Mat4::from_cols(c(0), c(1), c(2), Vec4::new(frame.t[0], frame.t[1], frame.t[2], 1.0));
        if key == res {
            frames.0.insert(*res, m);
        }
        shown.insert(*key);
        for (_, root, mut t, mut vis) in &mut roots {
            if root.0 == *key {
                set_if(&mut t, Transform::from_matrix(m));
                set_if(&mut vis, Visibility::Visible);
            }
        }
    }
    for (_, root, _, mut vis) in &mut roots {
        if !shown.contains(&root.0) {
            set_if(&mut vis, Visibility::Hidden);
        }
    }
}

/// A Mote glow model's drawn root, by registry model id, with its parts' materials.
#[derive(Component)]
struct GlowRoot(u32, Vec<Handle<StandardMaterial>>);

/// SPEC-0046 Hero-item effect matrices and SPEC-0003 CPU vertex animator 3: Tor's Mote glow
/// models (resource 9 children 16 to 28, ids 299 to 311) at the held item's drawn matrix,
/// unlit and additive, coloured with the Mote's RGB (vertex colour 128 = 1.0). Each drawn frame
/// the animator's U phase advances by 0.06 and its alpha phase p by 0.2, with alpha
/// a = 64 + 186 (1 + sin p) / 2 (both by the time passed here, 60 draws a second).
#[allow(clippy::too_many_arguments)]
fn sync_hero_glows(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    archive: Option<ResMut<Archive>>,
    mut roots: Query<(&GlowRoot, &mut Transform, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut models: Local<std::collections::HashMap<u32, bool>>,
    mut phase: Local<(f32, f32)>,
    frames: Res<HeroItemFrames>,
    time: Res<Time>,
) {
    let _span = crate::perf::span("sync_hero_glows");
    let Some(state) = state else { return };
    // NEOPETS_NO_GLOW: the glow off (diagnostic).
    let glows = if crate::envs::var_os("NEOPETS_NO_GLOW").is_some() { Vec::new() } else { state.play.hero_glows() };
    let mut archive = archive;
    if !glows.is_empty() {
        // (60 draws a second in the original, whatever this screen's rate.)
        let draws = time.delta_secs() * 60.0;
        phase.0 = (phase.0 + 0.06 * draws).rem_euclid(1.0);
        phase.1 = (phase.1 + 0.2 * draws).rem_euclid(std::f32::consts::TAU);
    }
    let alpha = (64.0 + 186.0 * (1.0 + phase.1.sin()) / 2.0 + 0.5).floor();
    let mut shown = std::collections::HashSet::new();
    for (id, item, rgb) in &glows {
        if !models.contains_key(id) {
            let built = archive.as_deref_mut().and_then(|Archive { disc, index }| {
                let b = index.read(disc, neopets_data::effect::RESOURCE).ok()?;
                let c = neopets_data::resource::walk_chunks(&b, None).ok()?.chunks;
                let m = neopets_data::model::build_roles(&b, &c, None, Some(&[(*id - 283) as u16]));
                if crate::envs::var_os("NEOPETS_TRACE_GLOW").is_some() {
                    match &m {
                        Ok(m) => println!("glow model {id}: {} parts, {} trees, skipped {:?}, bounds {:?} to {:?}, first {:?}", m.parts.len(), m.trees, m.skipped_leaves, m.min, m.max, m.parts.first().map(|p| p.positions.iter().take(4).collect::<Vec<_>>())),
                        Err(e) => println!("glow model {id}: {e}"),
                    }
                }
                m.ok()
            });
            let built = built.filter(|m| !m.parts.is_empty());
            let ok = built.is_some();
            if let Some(m) = built {
                let parts = part_assets(&m, &mut meshes, &mut materials, &mut images);
                let mut handles = Vec::new();
                let mut children = Vec::new();
                for (_, mesh, material) in parts {
                    let mut own = materials.get(&material).cloned().unwrap_or_default();
                    own.unlit = true;
                    own.alpha_mode = AlphaMode::Add;
                    own.cull_mode = None;
                    let h = materials.add(own);
                    handles.push(h.clone());
                    children.push((mesh, h));
                }
                commands.spawn((GlowRoot(*id, handles), Transform::IDENTITY, Visibility::Hidden)).with_children(|c| {
                    for (mesh, h) in children {
                        c.spawn((Mesh3d(mesh), MeshMaterial3d(h), Transform::IDENTITY, bevy::light::NotShadowCaster));
                    }
                });
            }
            models.insert(*id, ok);
        }
        // The glow takes the held item's drawn matrix (its frame with the stowed rescale).
        let (Some(true), Some(&m)) = (models.get(id).copied(), frames.0.get(item)) else { continue };
        shown.insert(*id);
        let k = alpha / 128.0;
        let colour = Color::linear_rgb(rgb[0] as f32 / 128.0 * k, rgb[1] as f32 / 128.0 * k, rgb[2] as f32 / 128.0 * k);
        for (root, mut t, mut vis) in &mut roots {
            if root.0 == *id {
                set_if(&mut t, Transform::from_matrix(m));
                set_if(&mut vis, Visibility::Visible);
                let uv = bevy::math::Affine2::from_translation(Vec2::new(phase.0, 0.0));
                for h in &root.1 {
                    if materials.get(h).is_some_and(|mat| mat.base_color != colour || mat.uv_transform != uv) {
                        if let Some(mut mat) = materials.get_mut(h) {
                            mat.base_color = colour;
                            mat.uv_transform = uv;
                        }
                    }
                }
            }
        }
    }
    for (root, _, mut vis) in &mut roots {
        if !shown.contains(&root.0) {
            set_if(&mut vis, Visibility::Hidden);
        }
    }
}

/// An ungated warm-gold zone, left undrawn by the user's choice (user reports 134, 173 and 174:
/// Meridell's (255, 214, 128) and its houses' (255, 204, 0)): red 250 or more, green 190 to 220,
/// blue 130 or less, blend factor 0.
pub(crate) fn warm_gold(o: &neopets_sim::atmosphere::Output) -> bool {
    o.blend <= 0.0 && o.b[0].round() >= 250.0 && (190.0..=220.0).contains(&o.b[1].round()) && o.b[2].round() <= 130.0
}

/// A part of the sky dome's role-10 layer and its own material (SPEC-0046 Sky domes).
#[derive(Component)]
struct HazeLayer(Handle<StandardMaterial>);

/// SPEC-0046 Sky domes, step 6: the role-10 layer shows while the atmosphere blend factor b is
/// above 0, with b as its master opacity.
fn sync_haze(state: Option<Res<PlayState>>, mut layers: Query<(&HazeLayer, &mut Visibility)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let b = state.map_or(0.0, |s| s.play.atmos_out.blend).clamp(0.0, 1.0);
    for (layer, mut vis) in &mut layers {
        set_if(&mut vis, if b > 0.0 { Visibility::Visible } else { Visibility::Hidden });
        if materials.get(&layer.0).is_some_and(|m| (m.base_color.alpha() - b).abs() > 1e-3) {
            if let Some(mut m) = materials.get_mut(&layer.0) {
                m.base_color.set_alpha(b);
            }
        }
    }
}

/// One pooled model particle's drawn root: (resource-9 model, pool slot) and its materials: the
/// standard ones and the display-space adds (`pass1::effect_add`).
#[derive(Component)]
struct EffectModelRoot(u16, usize, Vec<Handle<StandardMaterial>>, Vec<Handle<pass1::Pass1Material>>);

/// SPEC-0034 4.7: each live model particle draws its node's child model with the particle's draw
/// frame, unlit, with colour channel 1 as its colour. A root is made per model the first time
/// that many of it are live, then reused.
#[allow(clippy::too_many_arguments)]
fn sync_effect_models(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    archive: Option<ResMut<Archive>>,
    mut roots: Query<(&EffectModelRoot, &mut Transform, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
    mut built: Local<std::collections::HashMap<u16, Option<neopets_data::model::ModelData>>>,
    mut made: Local<std::collections::HashSet<(u16, usize)>>,
) {
    let _span = crate::perf::span("sync_effect_models");
    let Some(state) = state else { return };
    let play = &state.play;
    let mut archive = archive;
    let mut counts: std::collections::HashMap<u16, usize> = std::collections::HashMap::new();
    let mut shown: std::collections::HashMap<(u16, usize), (Mat4, [f32; 4])> = std::collections::HashMap::new();
    for (model, at, rows, colour) in play.effects.models(&play.effect_table) {
        let slot = counts.entry(model).or_insert(0);
        let v = |r: [f32; 3], w: f32| Vec4::new(r[0], r[1], r[2], w);
        shown.insert((model, *slot), (Mat4::from_cols(v(rows[0], 0.0), v(rows[1], 0.0), v(rows[2], 0.0), v(at, 1.0)), colour));
        *slot += 1;
    }
    // NEOPETS_TRACE_FXMODELS: the live model particles, by model, with their colours, every 120 ticks (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_FXMODELS").is_some() && play.ticks % 120 == 0 && !shown.is_empty() {
        let mut list: Vec<String> = shown.iter().map(|(k, v)| format!("{}:{} {:.2?} at {:.1?} size {:.2} {:.2} {:.2}", k.0, k.1, v.1, v.0.w_axis.truncate().to_array(), v.0.x_axis.length(), v.0.y_axis.length(), v.0.z_axis.length())).collect();
        list.sort();
        println!("fx models on tick {}: {} live: {}", play.ticks, list.len(), list.join("; "));
    }
    for &(model, slot) in shown.keys() {
        if made.contains(&(model, slot)) {
            continue;
        }
        let data = built.entry(model).or_insert_with(|| {
            archive.as_deref_mut().and_then(|Archive { disc, index }| {
                let b = index.read(disc, neopets_data::effect::RESOURCE).ok()?;
                let c = neopets_data::resource::walk_chunks(&b, None).ok()?.chunks;
                // SPEC-0034 2.1: a child-chunk model is the effect group's own type-12 chunk k,
                // not resource-9 model k (user's reports 66, 69 and 94: the save point's rays drew
                // container models 8 and 9, tall shafts the original does not show).
                if let Some(k) = model.checked_sub(neopets_sim::effect::CHILD_MODEL) {
                    let table = neopets_data::effect::table_in_chain(&b, &c)?;
                    let at = table.start + *play.effect_table.child_chunks.get(k as usize)?;
                    return neopets_data::model::build_child(&b, &c, at).ok().filter(|m| !m.parts.is_empty());
                }
                neopets_data::model::build_roles(&b, &c, None, Some(&[model])).ok().filter(|m| !m.parts.is_empty())
            })
        });
        made.insert((model, slot));
        if crate::envs::var_os("NEOPETS_TRACE_FX").is_some() {
            println!("effect model {model} slot {slot}: {:?} parts", data.as_ref().map(|m| m.parts.len()));
            // Each part: its bounds, vertex colour range, program, ALPHA register and blend, and texture alpha range.
            for (i, p) in data.iter().flat_map(|m| m.parts.iter().enumerate()) {
                let span = |k: usize| p.positions.iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v[k]), h.max(v[k])));
                let colour = |k: usize| p.colors.iter().fold((f32::MAX, f32::MIN), |(l, h), c| (l.min(c[k]), h.max(c[k])));
                let tex = p.texture.and_then(|t| data.as_ref()?.textures.get(t)).map(|t| {
                    let a = t.image.rgba.chunks(4).fold((255u8, 0u8), |(l, h), c| (l.min(c[3]), h.max(c[3])));
                    let rgb = t.image.rgba.chunks(4).fold(0u8, |h, c| h.max(c[0]).max(c[1]).max(c[2]));
                    (t.image.width, t.image.height, a, rgb)
                });
                println!(
                    "  part {i}: x {:.2?} y {:.2?} z {:.2?} vertices {} rgb {:.2?} {:.2?} {:.2?} a {:.2?} program {:?} alpha {:?} blend {:?} texture {:?} display-space add {}",
                    span(0), span(1), span(2), p.positions.len(), colour(0), colour(1), colour(2), colour(3), p.program, p.alpha.map(|a| format!("{a:#x}")), crate::pass1::blend_of(p.alpha), tex, p.flipbook.is_none() && crate::pass1::effect_part_adds(p.texture.is_some(), p.alpha)
                );
            }
        }
        let Some(m) = data.as_ref() else { continue };
        let parts = part_assets(m, &mut meshes, &mut materials, &mut images);
        let mut handles = Vec::new();
        let mut adds = Vec::new();
        let mut children = Vec::new();
        let mut added = Vec::new();
        for (i, mesh, material) in parts {
            // SPEC-0034 4.7: a textured part with the add by source alpha (0x48) adds in display
            // space by the particle's clamped colour scale (`pass1::effect_add`; user reports 413
            // and 414). A flipbook part keeps the standard material, which runs its frames.
            let image = materials.get(&material).and_then(|mat| mat.base_color_texture.clone());
            if let Some(image) = image.filter(|_| m.parts[i].flipbook.is_none() && pass1::effect_part_adds(m.parts[i].texture.is_some(), m.parts[i].alpha)) {
                let scroll = m.parts[i].scroll;
                let h = pass1_materials.add(pass1::effect_add(image, scroll));
                adds.push(h.clone());
                added.push((mesh, h, scroll));
                continue;
            }
            let mut own = materials.get(&material).cloned().unwrap_or_default();
            own.unlit = true;
            own.cull_mode = None;
            if own.alpha_mode == AlphaMode::Opaque {
                own.alpha_mode = AlphaMode::Blend;
            }
            // SPEC-0003 Effect model particles: a part with the ordinary blend (Cs - Cd) x As + Cd
            // is alpha-blended, its opacity the texel alpha times the particle's draw alpha. The
            // world parts' 0.5 mask cut it away whole once that alpha fell below 0.5: the Werelupe
            // King's flame ring (effect 415, model 12 at alpha 0.38) was never seen (user report 251).
            if crate::pass1::effect_part_blends(m.parts[i].texture.is_some(), m.parts[i].alpha) {
                own.alpha_mode = AlphaMode::Blend;
            }
            let h = materials.add(own);
            handles.push(h.clone());
            // SPEC-0003 Effect model particles: an effect model's scrolled or flipbook material
            // runs like any mesh's (the lightning columns, bolts and the flame sheet).
            let anim = (m.parts[i].scroll.filter(|_| m.parts[i].texture.is_some()), m.parts[i].flipbook);
            children.push((mesh, h, anim));
        }
        commands.spawn((EffectModelRoot(model, slot, handles, adds), Transform::IDENTITY, Visibility::Hidden)).with_children(|c| {
            for (mesh, h, scroll) in added {
                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(h), Transform::IDENTITY, bevy::light::NotShadowCaster));
                if let Some(s) = scroll {
                    e.insert(pass1::Pass1Scroll(s));
                }
            }
            for (mesh, h, (scroll, flip)) in children {
                let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(h), Transform::IDENTITY, bevy::light::NotShadowCaster));
                if let Some(s) = scroll {
                    e.insert(UvScroll(s));
                }
                if let Some(f) = flip {
                    e.insert(UvFlip(f));
                }
            }
        });
    }
    for (root, mut t, mut vis) in &mut roots {
        // NEOPETS_HIDE_FXMODEL="a,b": those effect models are never shown (diagnostic).
        let hidden = crate::envs::var("NEOPETS_HIDE_FXMODEL").is_ok_and(|v| v.split(',').any(|t| t.trim().parse::<usize>().ok() == Some(root.0 as usize)));
        let Some(&(m, c)) = shown.get(&(root.0, root.1)).filter(|_| !hidden) else {
            set_if(&mut vis, Visibility::Hidden);
            continue;
        };
        set_if(&mut t, Transform::from_matrix(m));
        set_if(&mut vis, Visibility::Visible);
        // SPEC-0034 4.7 (SPEC-0046 draw colour scale; `pass1::colour_scale`). The scale is in the
        // GS's gamma space, so for a standard material the RGB goes to linear like the vertex
        // colours; a display-space add takes it as it is. (Before the child-chunk models were
        // drawn, the wrong save point models glared and this build used c^2.2; reports 66, 69
        // and 94.)
        let scale = pass1::colour_scale(c);
        let tint = Vec4::from_array(scale);
        for h in &root.3 {
            if pass1_materials.get(h).is_some_and(|mat| mat.params.tint != tint) {
                if let Some(mut mat) = pass1_materials.get_mut(h) {
                    mat.params.tint = tint;
                }
            }
        }
        let colour = Color::linear_rgba(scale[0].powf(2.2), scale[1].powf(2.2), scale[2].powf(2.2), scale[3]);
        for h in &root.2 {
            if materials.get(h).is_some_and(|mat| mat.base_color != colour) {
                if let Some(mut mat) = materials.get_mut(h) {
                    mat.base_color = colour;
                }
            }
        }
    }
}

/// A region character's drawn root, by character id.
#[derive(Component)]
pub(crate) struct CharacterRoot(u64);

/// A region character's part that only the character record's draw mask shows (SPEC-0004
/// Drawing a node tree, 3a; SPEC-0006 kind-3 record +0x44): the character's id and the part's
/// layer flags. Only the Undead Draik has such parts (SPEC-0029 6.4, Parts of the model by stage).
#[derive(Component)]
pub(crate) struct RecordLayers(u64, u32);

/// The draw-mask word of a character's record: what the Undead Draik's controller writes from its
/// stage; -1 on every other record, which adds nothing to the region's word (0 here).
fn record_mask(c: &play::Character) -> u32 {
    c.draik.as_ref().map_or(0, |d| d.draw_mask())
}

/// A part with layer flags that the region's own mask word (bit 30 or 31) does not draw: one the
/// record mask alone can show (`archive_view::region_character` keeps them only for a body the
/// region word leaves empty).
fn record_layers(part: &neopets_data::model::MeshPart) -> Option<u32> {
    (part.layers != 0 && part.layers & (neopets_data::model::REGION_MASK | neopets_data::model::REGION_OVERRIDE_MASK) == 0).then_some(part.layers)
}

/// A character's attachment model root, by character id and slot.
#[derive(Component)]
pub(crate) struct AttachmentRoot(u64, u8);

/// SPEC-0046 Second walk and attachment slots: each character's attachment models at the frames
/// `Play::character_attachments` gives; hidden otherwise, despawned with their character.
fn sync_attachments(
    mut commands: Commands,
    state: Option<Res<PlayState>>,
    mut roots: Query<(Entity, &AttachmentRoot, &mut Transform, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
    mut spawned: Local<std::collections::HashSet<(u64, u8)>>,
    mut lit: Local<std::collections::HashMap<u64, Vec<(Handle<Mesh>, usize)>>>,
) {
    let _span = crate::perf::span("sync_attachments");
    let Some(state) = state else { return };
    let p = &state.play;
    // Play as (play/play_as.rs): a stand-in's own held models (the Black Knight's sword) are drawn here too, under
    // its own id.
    let frames: std::collections::HashMap<(u64, u8), neopets_data::anim::Affine> = p.character_attachments().into_iter().chain(p.stand_in_attachments()).map(|(id, slot, f)| ((id, slot), f)).collect();
    let stand_in = p.stand_in_attachment_models();
    let live: std::collections::HashSet<u64> = p.characters.iter().map(|c| c.id).chain(stand_in.map(|s| s.0)).collect();
    lit.retain(|id, _| live.contains(id));
    // SPEC-0046 Light slots and the lit draw: a world-table character's main attachment (slot 0)
    // is lit from the character's own light state; the other slots pass no context and keep the
    // scene default lights.
    for c in &p.characters {
        if let (Some(handles), Some(f), Some((_, m))) = (lit.get(&c.id), frames.get(&(c.id, 0)), c.model.attachments.iter().find(|(slot, _)| *slot == 0)) {
            relight_model(m, handles, f, &p.lights(Some(c.id), f.t), &mut meshes);
        }
    }
    for (e, root, mut t, mut vis) in &mut roots {
        if !live.contains(&root.0) {
            commands.entity(e).despawn();
            spawned.remove(&(root.0, root.1));
            continue;
        }
        match frames.get(&(root.0, root.1)) {
            Some(f) => {
                let c = |k: usize| Vec4::new(f.cols[k][0], f.cols[k][1], f.cols[k][2], 0.0);
                set_if(&mut t, Transform::from_matrix(Mat4::from_cols(c(0), c(1), c(2), Vec4::new(f.t[0], f.t[1], f.t[2], 1.0))));
                set_if(&mut vis, Visibility::Visible);
            }
            None => *vis = Visibility::Hidden,
        }
    }
    let owners = p.characters.iter().map(|c| (c.id, c.model.attachments.as_slice(), true)).chain(stand_in.map(|(id, a)| (id, a, false)));
    for (id, attachments, relit) in owners {
        for (slot, m) in attachments {
            if !spawned.insert((id, *slot)) {
                continue;
            }
            let parts = part_assets(m, &mut meshes, &mut materials, &mut images);
            let second = pass1_assets(m, &mut meshes, &mut pass1_materials, &mut images);
            if *slot == 0 && relit {
                lit.insert(id, parts.iter().filter(|(k, ..)| m.parts[*k].lit).map(|(k, mesh, _)| (mesh.clone(), *k)).collect());
            }
            commands.spawn((AttachmentRoot(id, *slot), Transform::IDENTITY, Visibility::Hidden)).with_children(|ch| {
                for (_, mesh, material) in parts {
                    ch.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                }
                for (_, mesh, material, scroll) in second {
                    let mut e = ch.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                    if let Some(s) = scroll {
                        e.insert(pass1::Pass1Scroll(s));
                    }
                }
            });
        }
    }
}

/// Spawn, place, skin and relight the region characters of drawn worlds; despawn the rest.
#[allow(clippy::too_many_arguments)]
/// A character root's transform: its position and facing (or the carry rows while carried),
/// and a Cloud Beast stand-in's pose (bob, lean and scale; the disc has no clips for them).
fn character_root_transform(p: &play::Play, c: &play::Character) -> Transform {
    let mut want = Transform::from_translation(Vec3::from(c.position)).with_rotation(Quat::from_rotation_y(c.facing[0].atan2(c.facing[2])));
    if let Some([x, y, z]) = c.carry_rows {
        want.rotation = Quat::from_mat3(&Mat3::from_cols(Vec3::from(x), Vec3::from(y), Vec3::from(z)));
    }
    if let Some((bob, lean, s)) = p.cloud_pose(c) {
        want.translation.y += bob;
        want.rotation *= Quat::from_rotation_x(lean);
        want.scale = Vec3::splat(s);
    }
    want
}

fn sync_characters(
    mut commands: Commands,
    state: Option<ResMut<PlayState>>,
    mut roots: Query<(Entity, &CharacterRoot, &mut Transform, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
    mut skinned: Local<std::collections::HashMap<u64, Vec<(Handle<Mesh>, usize)>>>,
    mut generation: Local<u32>,
    mut rigid: Local<std::collections::HashMap<u64, (Vec<(Handle<Mesh>, usize)>, bool)>>,
    mut kids: Local<std::collections::HashMap<u64, (Vec<Entity>, Option<(u64, bool, Transform)>)>>,
    seen: Query<&ViewVisibility>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<gpu_skin::SkinJoint>, Without<crate::water_reflect::MirrorCam>)>,
    (skin_assets, mut joint_query, mut gpu_joints, mut record_parts): (
        Res<gpu_skin::SkinAssets>,
        Query<&mut GlobalTransform, With<gpu_skin::SkinJoint>>,
        Local<std::collections::HashMap<u64, Vec<Entity>>>,
        Query<(&RecordLayers, &mut Visibility), Without<CharacterRoot>>,
    ),
) {
    let _span = crate::perf::span("sync_characters");
    let Some(state) = state else { return };
    let p = &state.play;
    let eye = cameras.iter().next().map(|g| g.translation());
    let live: std::collections::HashSet<u64> = p.characters.iter().map(|c| c.id).collect();
    // A rebuilt game (Quit or a load) draws every character again.
    let rebuilt = std::mem::replace(&mut *generation, p.generation) != p.generation;
    if rebuilt {
        skinned.clear();
        rigid.clear();
        kids.clear();
        gpu_joints.clear();
    }
    for (e, root, mut t, mut vis) in &mut roots {
        if rebuilt {
            commands.entity(e).despawn();
            continue;
        }
        match p.characters.iter().find(|c| c.id == root.0) {
            None => {
                commands.entity(e).despawn();
                skinned.remove(&root.0);
            }
            Some(c) => {
                set_if(&mut t, character_root_transform(p, c));
                // SPEC-0046 Drawable test: the visibility predicate hides a waiting enemy with cue
                // word 0 and an invisible kind in its default state or state 21 before clip 82.
                // SPEC-0010 Vanishing: the Cloud Beast's bodies during the gust's travel.
                let hidden = c.enemy.as_ref().is_some_and(|e| e.lock_vetoed(c.anim.clip_state().action)) || p.cloud_hidden(c);
                set_if(&mut vis, if p.pack_drawn(c.pack) && !c.inactive && !hidden { Visibility::Visible } else { Visibility::Hidden });
            }
        }
    }
    // SPEC-0004 3a with the record's mask word: a part only that word can show is drawn while the
    // character's mask shares a bit with its layer flags (the Undead Draik loses its legs and tail
    // at stage 3, all but its head and neck at stage 5, and the rest when its death clip ends;
    // SPEC-0029 6.4). This build drew it with the region's word alone, so none of its parts was
    // built and the Draik fought unseen (the user's report 366).
    if !record_parts.is_empty() {
        let masks: std::collections::HashMap<u64, u32> = p.characters.iter().filter(|c| c.draik.is_some()).map(|c| (c.id, record_mask(c))).collect();
        for (r, mut vis) in &mut record_parts {
            let on = masks.get(&r.0).is_some_and(|m| r.1 & m != 0);
            set_if(&mut vis, if on { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    skinned.retain(|id, _| live.contains(id));
    gpu_joints.retain(|id, _| live.contains(id));
    rigid.retain(|id, _| live.contains(id));
    kids.retain(|id, _| live.contains(id));
    for c in &p.characters {
        let rotation = Quat::from_rotation_y(c.facing[0].atan2(c.facing[2]));
        if !skinned.contains_key(&c.id) {
            if crate::envs::var_os("NEOPETS_TRACE_CUT").is_some() {
                if let Some(e) = &c.enemy {
                    println!("spawn {}: default state {}, words {:?}", c.name, e.spawn.default_state, e.spawn.words);
                }
            }
            // NEOPETS_TRACE_CUT: each new character's triangles whose three vertex alphas are below
            // 0.5, textured and untextured (diagnostic).
            if crate::envs::var_os("NEOPETS_TRACE_CUT").is_some() {
                let (mut tex, mut plain, mut all) = (0, 0, 0);
                for part in &c.model.parts {
                    let cut = |i: u32| part.colors.get(i as usize).is_some_and(|q| q[3] < 0.5);
                    for t in part.indices.chunks_exact(3) {
                        all += 1;
                        if t.iter().all(|&i| cut(i)) {
                            if part.texture.is_some() { tex += 1 } else { plain += 1 }
                        }
                    }
                }
                println!("cut {}: {all} triangles, {tex} textured and {plain} untextured fully below 0.5", c.name);
            }
            let parts = part_assets(&c.model, &mut meshes, &mut materials, &mut images);
            // SPEC-0003 How a pass is drawn: the second-pass layer of two-pass parts, skinned with
            // pass 0 (its mesh shares the part's vertices, so the skinning loop writes both), and
            // an environment-mapped pass 0 drawn by the pass-1 shader as on the scenes.
            let second = pass1_assets(&c.model, &mut meshes, &mut pass1_materials, &mut images);
            let no_pass1 = crate::envs::var_os("NEOPETS_NO_PASS1").is_some();
            let mut env_textures: std::collections::HashMap<usize, Handle<Image>> = std::collections::HashMap::new();
            let env: std::collections::HashMap<usize, Handle<pass1::Pass1Material>> = c
                .model
                .parts
                .iter()
                .enumerate()
                .filter(|(_, q)| q.env_map && !no_pass1)
                .filter_map(|(i, q)| {
                    let t = q.texture?;
                    let tex = c.model.textures.get(t)?;
                    let image = env_textures.entry(t).or_insert_with(|| images.add(model_texture(tex))).clone();
                    Some((i, pass1_materials.add(pass1::env_base_for(image, q.alpha))))
                })
                .collect();
            // SPEC-0046 Specular alpha term of program 6: the highlighted parts' material.
            let env: std::collections::HashMap<usize, Handle<pass1::Pass1Material>> = env.into_iter().chain(highlight_materials(&c.model, &mut images, &mut pass1_materials)).collect();
            let mut list = Vec::new();
            let mut spawned = Vec::new();
            // GPU skinning (gpu_skin.rs): the skinned parts keep their rest vertices and draw from
            // joint entities written each tick.
            let bones = c.anim.skin_matrices().len();
            let gpu = gpu_skin::enabled() && gpu_skin::fits(bones);
            if gpu {
                let skinned_parts = second.iter().map(|(i, m, _, _)| (*i, m)).chain(parts.iter().map(|(i, m, _)| (*i, m)));
                for (i, mesh) in skinned_parts {
                    let part = &c.model.parts[i];
                    if !part.weights.is_empty() {
                        if let Some(mut m) = meshes.get_mut(mesh) {
                            gpu_skin::prepare_mesh(&mut m, part, bones);
                            if gpu_skin::highlighted(part) && !part.env_map {
                                gpu_skin::prepare_highlight(&mut m, part, bones);
                            }
                        }
                    }
                }
            }
            let mut joints = Vec::new();
            let skin = gpu.then(|| skin_assets.bindposes.clone());
            commands
                .spawn((Transform::from_translation(Vec3::from(c.position)).with_rotation(rotation), Visibility::Visible, CharacterRoot(c.id)))
                .with_children(|ch| {
                    if gpu {
                        joints = (0..bones + gpu_skin::DATA_JOINTS + 1).map(|_| ch.spawn((GlobalTransform::IDENTITY, gpu_skin::SkinJoint)).id()).collect();
                    }
                    let skin_of = |joints: &Vec<Entity>| skin.clone().map(|h| (bevy::mesh::skinning::SkinnedMesh { inverse_bindposes: h, joints: joints.clone() }, bevy::camera::visibility::NoFrustumCulling));
                    for (i, mesh, material, scroll) in second {
                        let skinned_part = !c.model.parts[i].weights.is_empty();
                        if skinned_part && !gpu {
                            list.push((mesh.clone(), i));
                        }
                        let mut e = ch.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                        if let Some(s) = scroll {
                            e.insert(pass1::Pass1Scroll(s));
                        }
                        if let Some(l) = record_layers(&c.model.parts[i]) {
                            e.insert((RecordLayers(c.id, l), if l & record_mask(c) != 0 { Visibility::Inherited } else { Visibility::Hidden }));
                        }
                        if let Some(k) = skin_of(&joints).filter(|_| skinned_part) {
                            e.insert(k);
                        }
                        spawned.push(e.id());
                    }
                    for (i, mesh, material) in parts {
                        let skinned_part = !c.model.parts[i].weights.is_empty();
                        if skinned_part {
                            if !gpu {
                                list.push((mesh.clone(), i));
                            }
                        } else if let (Some(col), Some(mut m)) = (tinted(&c.model.parts[i], None, None, Some(&c.slots)), meshes.get_mut(&mesh)) {
                            // A rigid part keeps its build colours: the slot colour once.
                            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
                            // The Cloud Beast stand-ins have no skinned parts; their rigid parts
                            // take the hit flash instead.
                            if p.cloud_pose(c).is_some() {
                                rigid.entry(c.id).or_default().0.push((mesh.clone(), i));
                            }
                        }
                        // A flipbook part (the Undead Draik's variant-2 groups) steps its own copy of
                        // the material (SPEC-0003 Variant 2, G-016).
                        let flip = c.model.parts[i].flipbook.filter(|_| !env.contains_key(&i));
                        let material = match flip {
                            Some(_) => materials.get(&material).cloned().map_or(material, |m| materials.add(m)),
                            None => material,
                        };
                        let mut e = match env.get(&i) {
                            Some(m) => ch.spawn((Mesh3d(mesh), MeshMaterial3d(m.clone()), Transform::IDENTITY)),
                            None => {
                                // A ghost's parts blend at its level (R-0202).
                                let own = material.clone();
                                let material = if c.ghost.is_some() { blend_twin(&mut materials, &material) } else { material };
                                let mut e = ch.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                                if c.ghost.is_some() {
                                    e.insert(fade_view::PlainLook(own));
                                }
                                e
                            }
                        };
                        if let Some(f) = flip {
                            e.insert(UvFlip(f));
                        }
                        if let Some(l) = record_layers(&c.model.parts[i]) {
                            e.insert((RecordLayers(c.id, l), if l & record_mask(c) != 0 { Visibility::Inherited } else { Visibility::Hidden }));
                        }
                        if let Some(k) = skin_of(&joints).filter(|_| skinned_part) {
                            e.insert(k);
                        }
                        spawned.push(e.id());
                    }
                });
            if gpu {
                gpu_joints.insert(c.id, joints);
            }
            // The townsfolk take no sun shadows on their bodies (the user's report 180: the
            // world's shadows on them looked off); they still cast their own (Character shadows).
            if c.townsfolk.is_some() {
                for &e in &spawned {
                    commands.entity(e).insert(bevy::light::NotShadowReceiver);
                }
            }
            skinned.insert(c.id, list);
            kids.insert(c.id, (spawned, None));
        }
        if !p.pack_drawn(c.pack) {
            continue;
        }
        if let Some((parts, was)) = rigid.get_mut(&c.id) {
            let flashing = c.flash > 0;
            if flashing != *was {
                *was = flashing;
                let slots = if flashing { &play::FLASH_COLOUR } else { &c.slots };
                for (handle, i) in parts.iter() {
                    if let (Some(col), Some(mut m)) = (tinted(&c.model.parts[*i], None, None, Some(slots)), meshes.get_mut(handle)) {
                        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
                    }
                }
            }
        }
        // Performance: the skin is rebuilt only for a drawn character (not inactive or
        // hiding), when one of its meshes was on screen last frame (or it has never been
        // skinned), and when a game tick has run or its flash changed since the last skin.
        let hidden = c.inactive || c.enemy.as_ref().is_some_and(|e| e.lock_vetoed(c.anim.clip_state().action));
        let Some((children, stamp)) = kids.get_mut(&c.id) else { continue };
        // The root's place too: a character moved while the game is paused is skinned again.
        let now = (p.ticks + p.posed, c.flash > 0, character_root_transform(p, c));
        let on_screen = children.iter().any(|&k| seen.get(k).is_ok_and(|v| v.get()));
        // NEOPETS_PERF_NOSKIP: skin every character every frame, as before (diagnostic).
        static NOSKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let noskip = *NOSKIP.get_or_init(|| crate::envs::var_os("NEOPETS_PERF_NOSKIP").is_some());
        // A far character re-skins less often: every tick within 25 units of the camera, every
        // second tick within 60, every fourth beyond (staggered by character); a flash change
        // re-skins at once.
        let d = eye.map_or(0.0, |e| e.distance(Vec3::from(c.position)));
        let every: u64 = if d < 25.0 { 1 } else if d < 60.0 { 2 } else { 4 };
        let due = stamp.is_none_or(|(t, f, _)| f != now.1 || (now.0 >= t + every && (now.0 + c.id) % every == 0) || now.0 >= t + 2 * every);
        // NEOPETS_PERF_FREEZE: characters skinned once only (diagnostic, to measure uploads).
        static FREEZE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let freeze = *FREEZE.get_or_init(|| crate::envs::var_os("NEOPETS_PERF_FREEZE").is_some());
        // GPU skinning: the joints are written on every tick (or flash change) of a drawn
        // character, near or far, on screen or not; only the matrices go to the GPU.
        if let Some(js) = gpu_joints.get(&c.id) {
            if hidden || *stamp == Some(now) || (freeze && stamp.is_some()) {
                continue;
            }
            *stamp = Some(now);
            let lights = p.lights(Some(c.id), c.position);
            let root = now.2.compute_affine();
            // SPEC-0046 Open question 92 (correction pass): a region character's body draw is
            // queued with the plain camera position C as its reference point (nothing
            // subtracted), so its shine vector is normalize(C - P), as the hero's.
            let look = gpu_skin::Look {
                at: [0.0; 3],
                light_rotation: rotation,
                lights: &lights,
                tint: p.draw_tint(Some(c.id), c.position).unwrap_or([1.0; 3]),
                slots: if c.flash > 0 { &play::FLASH_COLOUR } else { &c.slots },
                // SPEC-0029 Behavior 33 (R-0202): a ghost blends at its level / 128.
                ghost: c.ghost.as_ref().map_or(1.0, |g| ((g.opacity * 128.0) as i32).clamp(0, 128) as f32 / 128.0),
            };
            // NEOPETS_REST_POSE="name" (diagnostic): characters of that name drawn in their rest
            // pose (identity skin matrices), to tell a mesh fault from a pose fault.
            let mut skin = c.anim.skin_matrices();
            if crate::envs::var("NEOPETS_REST_POSE").is_ok_and(|n| n == c.name) {
                skin.iter_mut().for_each(|m| *m = neopets_data::anim::Affine::IDENTITY);
            }
            let mut wrote = false;
            for (e, m) in js.iter().zip(gpu_skin::joint_matrices(&root, &skin, &look)) {
                if let Ok(mut g) = joint_query.get_mut(*e) {
                    set_if(&mut g, m);
                    wrote = true;
                }
            }
            // On the frame it is made the joints aren't spawned yet: skinned on the next frame, not
            // the next tick (none comes while the game is paused, as under the developer menu).
            if !wrote {
                *stamp = None;
            }
            continue;
        }
        if (freeze && stamp.is_some()) || (!noskip && (hidden || (stamp.is_some() && (!on_screen || !due)))) {
            continue;
        }
        *stamp = Some(now);
        let matrices = c.anim.skin_matrices();
        let tint = p.draw_tint(Some(c.id), c.position);
        let lights = p.lights(Some(c.id), c.position);
        for (handle, i) in &skinned[&c.id] {
            let part = &c.model.parts[*i];
            let (pos, nrm) = character::skin_part(&matrices, &part.positions, &part.normals, &part.weights, &part.bones);
            let slots = if c.flash > 0 { &play::FLASH_COLOUR } else { &c.slots };
            let mut colours = tinted(part, relight(part, &nrm, rotation, &lights), tint, Some(slots));
            if gpu_skin::highlighted(part) {
                if let (Some(al), Some(col)) = (highlight_alphas(part, &pos, &nrm, rotation, c.position, [0.0; 3], p.view().0, &lights), colours.as_mut()) {
                    col.iter_mut().zip(al).for_each(|(q, a)| q[3] = a);
                }
            }
            // SPEC-0029 Behavior 33 (R-0202): a ghost blends at its level / 128 (level = opacity x 128).
            if let (Some(g), Some(col)) = (c.ghost.as_ref(), colours.as_mut()) {
                let level = ((g.opacity * 128.0) as i32).clamp(0, 128) as f32 / 128.0;
                col.iter_mut().for_each(|q| q[3] *= level);
            }
            if let Some(mut mesh) = meshes.get_mut(handle) {
                mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
                mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
                if let Some(col) = colours {
                    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
                }
            }
        }
    }
}

/// Bevy meshes and materials for every part of a model: (part index, mesh, material). Parts are
/// unlit and double-sided; textured parts mask alpha at 0.5.
pub(crate) fn part_assets(
    m: &neopets_data::model::ModelData,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Vec<(usize, Handle<Mesh>, Handle<StandardMaterial>)> {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let handles: Vec<Handle<StandardMaterial>> = m
        .textures
        .iter()
        .map(|t| {
            materials.add(StandardMaterial {
                base_color_texture: Some(images.add(model_texture(t))),
                unlit: true,
                alpha_mode: AlphaMode::Mask(0.5),
                cull_mode: None,
                ..default()
            })
        })
        .collect();
    let untextured = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let mut opaque: std::collections::HashMap<usize, Handle<StandardMaterial>> = std::collections::HashMap::new();
    let mut additive: std::collections::HashMap<usize, Handle<StandardMaterial>> = std::collections::HashMap::new();
    m.parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            // SPEC-0046 (R-0128): program 6 draws with texture function highlight 2, so its
            // vertex alpha is an additive highlight, never the opacity: a program-6 part is solid
            // wherever its texture is (the Black Knight's armour and legs had alpha 0 and were
            // cut away). A skinned character's program-6 part is drawn with the highlight
            // material instead (`highlight_materials`); here, on every other model (placed
            // objects, items), the highlight is not drawn.
            let solid;
            let part = if part.program == Some(6) && part.colors.iter().any(|c| c[3] < 1.0) {
                let mut q = part.clone();
                for c in &mut q.colors {
                    c[3] = 1.0;
                }
                solid = q;
                &solid
            } else {
                part
            };
            // A scrolling part (level water, SPEC-0046) has its own blended material, whose UV
            // offset moves every frame.
            // An additive pass (the effect lightning and bolts, SPEC-0003 Effect model particles)
            // keeps its additive blend while it scrolls.
            let scroll_adds = part.alpha.is_some() && crate::pass1::blend_of(part.alpha).0 < 2;
            let scrolling = match (part.scroll, part.texture) {
                (Some(_), Some(t)) => Some(materials.add(StandardMaterial {
                    base_color_texture: Some(images.add(model_texture(&m.textures[t]))),
                    unlit: true,
                    alpha_mode: if scroll_adds { AlphaMode::Add } else { AlphaMode::Blend },
                    cull_mode: None,
                    ..default()
                })),
                _ => None,
            };
            let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
            // The GS modulates in gamma space; Bevy blends vertex colour in linear space.
            let g = gs_unit(part);
            // An additive part's colour is capped at 1.0: the GS clamps the modulated colour at
            // 255 and the frame at full white (public GS documentation, TFX modulate and the
            // colour clamp), so in the original added light never passes white; uncapped, the
            // 2x vertex colours and the bloom made the save point's rays glare (user's report 66).
            let cap = if part.texture.is_some() && part.alpha.is_some() && crate::pass1::blend_of(part.alpha).0 < 2 { 1.0 } else { f32::MAX };
            // The add-by-FIX form (Cs x FIX + Cd) scales the added colour by FIX / 128; it was
            // drawn at full strength and the save point's rays stayed too strong (user's report 69).
            let fix = match crate::pass1::blend_of(part.alpha) {
                (1, f) if part.alpha.is_some() && part.texture.is_some() => f.min(1.0),
                _ => 1.0,
            };
            let colors: Vec<[f32; 4]> = part
                .colors
                .iter()
                .map(|c| [((c[0] * g).min(cap) * fix).powf(2.2), ((c[1] * g).min(cap) * fix).powf(2.2), ((c[2] * g).min(cap) * fix).powf(2.2), c[3].min(1.0)])
                .collect();
            // NEOPETS_TRACE_ADDITIVE: each additive part's blend register and colour range (diagnostic).
            if cap == 1.0 && crate::envs::var_os("NEOPETS_TRACE_ADDITIVE").is_some() {
                let (lo, hi) = part.colors.iter().fold((f32::MAX, 0.0f32), |(l, h), c| (l.min(c[3]), h.max(c[0].max(c[1]).max(c[2]))));
                println!("additive part {i}: alpha {:#x} fix {fix} vertex alpha min {lo:.2} colour max {hi:.2} vertices {}", part.alpha.unwrap_or(0), part.positions.len());
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, part.positions.clone());
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, part.normals.clone());
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, part.uvs.clone());
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
            // A blended (scrolling) part keeps every triangle; a masked one drops the cut ones.
            mesh.insert_indices(Indices::U32(if scrolling.is_some() || (part.texture.is_some() && part.alpha.is_some() && crate::pass1::blend_of(part.alpha).0 < 2) { part.indices.clone() } else { drawn_indices(part) }));
            // SPEC-0003 How a pass is drawn: a pass-0 ALPHA of the additive family (Cs x As + Cd,
            // or Cs x FIX + Cd) adds the texture to the frame; drawn with the 0.5 mask it was a
            // grey panel (the sealed chest's light rays, user's report 62). The FIX scale is not
            // applied.
            let adds = part.texture.is_some() && crate::pass1::blend_of(part.alpha).0 < 2 && part.alpha.is_some();
            let material = scrolling.unwrap_or_else(|| match part.texture {
                Some(t) if adds => additive
                    .entry(t)
                    .or_insert_with(|| {
                        let mut own = materials.get(&handles[t]).cloned().unwrap_or_default();
                        own.alpha_mode = AlphaMode::Add;
                        materials.add(own)
                    })
                    .clone(),
                None => untextured.clone(),
                Some(t) if part.flipbook.is_none() && mask_never_cuts(&m.textures[t], part) => opaque.entry(t).or_insert_with(|| opaque_twin(materials, &handles[t])).clone(),
                Some(t) => handles[t].clone(),
            });
            (i, meshes.add(mesh), material)
        })
        .collect()
}

/// Render pass 1 of a model's two-pass parts (SPEC-0003 How a pass is drawn): per part, a
/// mesh with pass 0's positions, normals and colours and the pass-1 UVs, its material and,
/// for a scroll pass, the speeds.
pub(crate) fn pass1_assets(
    m: &neopets_data::model::ModelData,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<pass1::Pass1Material>,
    images: &mut Assets<Image>,
) -> Vec<(usize, Handle<Mesh>, Handle<pass1::Pass1Material>, Option<[f32; 2]>)> {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let mut textures: std::collections::HashMap<usize, Handle<Image>> = std::collections::HashMap::new();
    let mut out = Vec::new();
    // NEOPETS_NO_PASS1: pass 1 is not drawn (diagnostic, for before-and-after comparisons).
    if crate::envs::var_os("NEOPETS_NO_PASS1").is_some() {
        return out;
    }
    for (i, part) in m.parts.iter().enumerate() {
        let Some(p1) = part.pass1.as_ref() else { continue };
        let Some(t) = m.textures.get(p1.texture) else { continue };
        let image = textures.entry(p1.texture).or_insert_with(|| images.add(model_texture(t))).clone();
        let (kind, fix) = pass1::blend_of(p1.alpha);
        // A 0x58 pass adds by the destination alpha and writes its own (R-0316: the 1129 pool's
        // two-pass leaf writes 12 to 19 of 128 there, which the last pool pass then adds by).
        let dst_alpha = pass1::dest_alpha(p1.alpha);
        let material = materials.add(pass1::Pass1Material {
            params: pass1::Pass1Params { mode: Vec4::new(if p1.uv_mode == 1 { 1.0 } else { 0.0 }, kind as f32, fix, if dst_alpha { 1.0 } else { 0.0 }), offset: pass1::scroll_speeds((p1.uv_mode == 2).then_some(p1.scroll)), tint: Vec4::ONE },
            texture: image,
            blend: kind == 2,
            mask: false,
            dst_alpha,
        });
        let g = gs_unit(part);
        let colors: Vec<[f32; 4]> = part.colors.iter().map(|c| [(c[0] * g).powf(2.2), (c[1] * g).powf(2.2), (c[2] * g).powf(2.2), c[3].min(1.0)]).collect();
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, part.positions.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, part.normals.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, p1.uvs.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_indices(Indices::U32(part.indices.clone()));
        // NEOPETS_TRACE_PASS1: each pass-1 part's middle, UV mode and blend (diagnostic).
        if crate::envs::var_os("NEOPETS_TRACE_PASS1").is_some() {
            let n = part.positions.len().max(1) as f32;
            let c = part.positions.iter().fold([0.0f32; 3], |a, q| [a[0] + q[0] / n, a[1] + q[1] / n, a[2] + q[2] / n]);
            let ta: Vec<u8> = t.image.rgba.chunks_exact(4).map(|q| q[3]).collect();
            let (lo, hi) = (ta.iter().copied().min().unwrap_or(0), ta.iter().copied().max().unwrap_or(0));
            println!("pass1 part {i}: middle ({:.0}, {:.0}, {:.0}), {} vertices, uv mode {}, blend {:?}, texture {} alpha {lo} to {hi}, vertex alpha {:.2}", c[0], c[1], c[2], part.positions.len(), p1.uv_mode, p1.alpha.map(|a| a & 0xFF), p1.texture, part.colors.iter().map(|c| c[3]).fold(f32::MAX, f32::min));
        }
        out.push((i, meshes.add(mesh), material, (p1.uv_mode == 2).then_some(p1.scroll)));
    }
    out
}

/// The vertex colours are kept as GS output / 128, the unit a texture is modulated by (128
/// leaves it unchanged). A part with no texture shows its output itself, on the GS's 0 to 255
/// scale, so its scale is 128 / 255: an untextured NPC part whose lit output is 248 is nearly
/// full colour, not twice as bright (SPEC-0046 Light slots and the lit draw; SPEC-0004 Colour).
fn gs_unit(part: &neopets_data::model::MeshPart) -> f32 {
    if part.texture.is_some() { 1.0 } else { 128.0 / 255.0 }
}

/// A part's linear vertex colours: lit (or stored), times the status tint and, for a region
/// character, times the colour of the part's slot (SPEC-0040 Behavior 26 item 9; the scale
/// applies in the GS's gamma space, so it is raised to 2.2 like the colours).
fn tinted(part: &neopets_data::model::MeshPart, lit: Option<Vec<[f32; 4]>>, tint: Option<[f32; 3]>, slots: Option<&[[f32; 3]; 15]>) -> Option<Vec<[f32; 4]>> {
    let base = lit.unwrap_or_else(|| part.colors.iter().map(|c| [c[0].powf(2.2), c[1].powf(2.2), c[2].powf(2.2), c[3].min(1.0)]).collect());
    let s = slots.map_or([1.0; 3], |s| s[part.colour_slot.min(14) as usize]);
    let t = tint.unwrap_or([1.0; 3]);
    let g = gs_unit(part);
    let t = [t[0] * s[0] * g, t[1] * s[1] * g, t[2] * s[2] * g].map(|c| c.max(0.0).powf(2.2));
    Some(base.into_iter().map(|c| [c[0] * t[0], c[1] * t[1], c[2] * t[2], c[3]]).collect())
}

/// The highlight material of each highlighted program-6 part of a model (`gpu_skin::highlighted`,
/// SPEC-0046 Specular alpha term of program 6), by part index.
pub(crate) fn highlight_materials(m: &neopets_data::model::ModelData, images: &mut Assets<Image>, pass1_materials: &mut Assets<pass1::Pass1Material>) -> Vec<(usize, Handle<pass1::Pass1Material>)> {
    let mut textures: std::collections::HashMap<usize, Handle<Image>> = std::collections::HashMap::new();
    m.parts
        .iter()
        .enumerate()
        .filter(|(_, q)| gpu_skin::highlighted(q) && !q.env_map)
        .filter_map(|(i, q)| {
            let t = q.texture?;
            let tex = m.textures.get(t)?;
            let image = textures.entry(t).or_insert_with(|| images.add(model_texture(tex))).clone();
            Some((i, pass1_materials.add(pass1::highlight(image))))
        })
        .collect()
}

/// SPEC-0046 Frame alpha plane (R-0316): the material of each textured pass-0 part whose ALPHA
/// is 0x58 (Cs x Ad + Cd), by part index: the pass-1 shader with the destination-alpha blend,
/// in place of the source-alpha additive material of `part_assets`. The pool of 1129's
/// platform (placed object 24) ends with such a pass, which adds about a tenth of its texture
/// over the faint pass drawn before it (dark green, about (28, 32, 23)); added by its own alpha
/// (1.0) it was a pale glow. The pool's last layers (parts 16 to 19 and 24 to 27 of the
/// platform's model) are environment-mapped, so they take view-generated UVs here as the scenes'
/// environment-mapped parts do (before, the object path drew them with their stored UVs). With
/// the material, the part's scroll speeds (SPEC-0003 UV mode 2) for `pass1::Pass1Scroll`.
/// Flipbook parts keep their own materials. Placed objects, blocks and breakables use it; scenes
/// do not.
pub(crate) fn dest_alpha_materials(m: &neopets_data::model::ModelData, images: &mut Assets<Image>, pass1_materials: &mut Assets<pass1::Pass1Material>) -> std::collections::HashMap<usize, (Handle<pass1::Pass1Material>, Option<[f32; 2]>)> {
    let mut textures: std::collections::HashMap<usize, Handle<Image>> = std::collections::HashMap::new();
    if crate::envs::var_os("NEOPETS_NO_PASS1").is_some() {
        return Default::default();
    }
    // NEOPETS_TRACE_DST_ALPHA: each 0x58 pass-0 part and whether it takes this material (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_DST_ALPHA").is_some() {
        for (i, q) in m.parts.iter().enumerate().filter(|(_, q)| pass1::dest_alpha(q.alpha)) {
            println!("dst alpha part {i}: texture {:?} env {} flipbook {:?} scroll {:?} pass {}", q.texture, q.env_map, q.flipbook.is_some(), q.scroll, q.pass);
        }
    }
    m.parts
        .iter()
        .enumerate()
        .filter(|(_, q)| pass1::dest_alpha(q.alpha) && q.flipbook.is_none())
        .filter_map(|(i, q)| {
            let t = q.texture?;
            let tex = m.textures.get(t)?;
            let image = textures.entry(t).or_insert_with(|| images.add(model_texture(tex))).clone();
            let mut material = pass1::additive(image, q.env_map, q.alpha);
            material.params.offset = pass1::scroll_speeds(q.scroll);
            Some((i, (pass1_materials.add(material), q.scroll)))
        })
        .collect()
}

/// The CPU path's program-6 highlight (SPEC-0046 Specular alpha term of program 6): per vertex
/// of a highlighted part, the additive byte / 255. The skinned positions and normals are in
/// the root's frame (turned by `rotation`, placed at `at`); the view vector is
/// normalize(C - Q - P) with P in world space and Q `reference` (Open question 92: the hero's
/// origin for every character, the hero too, whose reference point is the plain
/// camera position); where X <= 0 the lit alpha byte is kept. None for any other part.
#[allow(clippy::too_many_arguments)]
fn highlight_alphas(part: &neopets_data::model::MeshPart, pos: &[[f32; 3]], nrm: &[[f32; 3]], rotation: Quat, at: [f32; 3], reference: [f32; 3], camera: [f32; 3], lights: &neopets_data::light::Lights) -> Option<Vec<f32>> {
    let [p, z] = part.specular.filter(|_| gpu_skin::highlighted(part) && !part.env_map)?;
    let (axis, f) = (lights.specular_axis(), lights.brightness());
    Some(
        pos.iter()
            .zip(nrm)
            .zip(&part.raw_colors)
            .map(|((q, n), raw)| {
                let world = (rotation * Vec3::from(*q) + Vec3::from(at)).to_array();
                let n = (rotation * Vec3::from(*n)).to_array();
                let v = neopets_data::light::specular_view(camera, reference, world);
                match neopets_data::light::specular_alpha(n, v, axis, p, z, f) {
                    Some(a) => a as f32 / 255.0,
                    None => (128.0 * raw[3] as f32 / 16.0).min(255.0).trunc() / 255.0,
                }
            })
            .collect(),
    )
}

/// Relight a lit part from its skinned normals turned into world space by `rotation`, with a
/// light block in world space (SPEC-0046), as linear vertex colours. None for unlit parts.
/// A held model's lit parts recoloured from a light state at its frame's rotation.
fn relight_model(m: &neopets_data::model::ModelData, handles: &[(Handle<Mesh>, usize)], frame: &neopets_data::anim::Affine, lights: &neopets_data::light::Lights, meshes: &mut Assets<Mesh>) {
    let col = |k: usize| Vec3::from(frame.cols[k]).normalize_or_zero();
    let rotation = Quat::from_mat3(&Mat3::from_cols(col(0), col(1), col(2)));
    for (handle, k) in handles {
        let part = &m.parts[*k];
        if let (Some(colours), Some(mut mesh)) = (relight(part, &part.normals, rotation, lights), meshes.get_mut(handle)) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        }
    }
}

fn relight(part: &neopets_data::model::MeshPart, normals: &[[f32; 3]], rotation: Quat, lights: &neopets_data::light::Lights) -> Option<Vec<[f32; 4]>> {
    if !part.lit {
        return None;
    }
    let world: Vec<[f32; 3]> = normals.iter().map(|n| (rotation * Vec3::from(*n)).to_array()).collect();
    Some(
        neopets_data::model::lit_colours(&part.raw_colors, &world, lights)
            .into_iter()
            .map(|c| [c[0].powf(2.2), c[1].powf(2.2), c[2].powf(2.2), c[3].min(1.0)])
            .collect(),
    )
}

fn choose_action(keys: Res<ButtonInput<KeyCode>>, mut models: ResMut<ModelView>) {
    let _span = crate::perf::span("choose_action");
    let Some(hero) = models.hero.as_mut() else { return };
    let a = hero.action();
    if keys.just_pressed(KeyCode::Equal) {
        hero.play((a + 1) % character::ACTIONS);
    } else if keys.just_pressed(KeyCode::Minus) {
        hero.play((a + character::ACTIONS - 1) % character::ACTIONS);
    }
}

/// Re-skin the hero's layout-A parts from its current pose (CPU skinning, every frame).
fn skin_hero(models: Res<ModelView>, mut meshes: ResMut<Assets<Mesh>>) {
    let _span = crate::perf::span("skin_hero");
    let (Some(hero), Some(data)) = (&models.hero, &models.data) else { return };
    if !models.showing() {
        return;
    }
    let matrices = hero.skin_matrices();
    for (handle, i) in &models.skinned {
        let part = &data.parts[*i];
        let (pos, nrm) = character::skin_part(&matrices, &part.positions, &part.normals, &part.weights, &part.bones);
        let colours = relight(part, &nrm, Quat::IDENTITY, &neopets_data::light::Lights::scene_default());
        if let Some(mut mesh) = meshes.get_mut(handle) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
            if let Some(c) = colours {
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
            }
        }
    }
}

/// Diagnostic (`--play-trace <ticks>`): run play mode without a window, walking forward along
/// the spawn facing (and jumping every 120 ticks with `--autojump`), and print each tick.
#[allow(clippy::too_many_arguments)]
fn play_trace(
    archive: &mut Archive,
    pack: u32,
    ticks: u64,
    jump: bool,
    to: Option<[f32; 2]>,
    flags: &[u16],
    seed: Option<u32>,
    give: &[u16],
    start: Option<[f32; 3]>,
    (guard, save_test): (bool, bool),
) {
    let Archive { disc, index } = &mut *archive;
    // NEOPETS_TRACE_REGIONS="a-b": the character names of regions a to b, and the actions of each
    // whose effect list starts a swing trail (diagnostic).
    if let Some((a, b)) = crate::envs::var("NEOPETS_TRACE_REGIONS").ok().and_then(|v| {
        let (a, b) = v.split_once('-')?;
        Some((a.trim().parse::<u32>().ok()?, b.trim().parse::<u32>().ok()?))
    }) {
        let table = match (index.read(disc, 530), index.read(disc, 531)) {
            (Ok(x), Ok(y)) => neopets_data::monster::MonsterTable::parse(&x, &y).unwrap_or_default(),
            _ => Default::default(),
        };
        for r in a..=b {
            match load_region(disc, index, &table, r, false) {
                Ok((list, _)) => {
                    println!("      region {r}: {:?}", list.iter().map(|c| match c.3.map_or(0, |row| row.can_fly) { 0 => c.0.name.clone(), f => format!("{} (fly {f})", c.0.name) }).collect::<Vec<_>>());
                    for c in list.iter().filter(|c| !c.2.trail_actions().is_empty()) {
                        println!("      region {r}: {} (key {}) swing trails {:?}", c.0.name, c.0.key, c.2.trail_actions());
                    }
                }
                Err(e) => println!("      region {r}: {e}"),
            }
        }
    }
    let mut play = match play::Play::load_with_flags(disc, index, pack, PLAY_OUTFIT, flags) {
        Ok(play) => play,
        Err(e) => {
            eprintln!("Play mode could not start: {e}");
            std::process::exit(1)
        }
    };
    // NEOPETS_LOAD_SLOT=k: the trace starts from slot k (1 to 4) of the save file, as the
    // Load page would load it (diagnostic, for a player's save).
    if let Some(k) = crate::envs::var("NEOPETS_LOAD_SLOT").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        match read_save(&save_file()).and_then(|f| f.slot(k.saturating_sub(1)).cloned()) {
            Some(slot) => match load_game_from(disc, index, &play, &slot) {
                Ok(p) => {
                    play = p;
                    let mut routines: Vec<u16> = play.world.routines.keys().copied().collect();
                    routines.sort_unstable();
                    println!("      loaded slot {k}: world {}, hero at {:?}, script triggers {routines:?}", play.world.pack, play.player.loco.position());
                }
                Err(e) => eprintln!("Slot {k} could not load: {e}"),
            },
            None => eprintln!("Slot {k} is empty or the save file is unreadable"),
        }
    }
    // NEOPETS_TRACE_OTHER=pack: that pack is loaded into the other buffer at the start, as a
    // slot load restores its saved T (diagnostic; 990 with 705 after the Black Knight).
    if let Some(t) = crate::envs::var("NEOPETS_TRACE_OTHER").ok().and_then(|v| v.trim().parse::<u32>().ok()) {
        if let Err(e) = play.load_other(disc, index, t) {
            eprintln!("NEOPETS_TRACE_OTHER: {t} could not load: {e}");
        }
    }
    // NEOPETS_TRACE_PAIRS: the area pairs, and the packs the start world's cells name (the door
    // rule for keeping a transition T; reports 326 and 327).
    if crate::envs::var_os("NEOPETS_TRACE_PAIRS").is_some() {
        println!("      PAIRS area pairs {:?}; cells of {} name {:?}", play.boot.area_pairs, play.world.pack, play.cell_packs(&play.world));
    }
    // NEOPETS_TRACE_GOD: the developer menu's god mode from the start (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_GOD").is_some() {
        play.cheats.god = true;
    }
    // `--campaign [FILE]` (docs/EDITOR-ROADMAP.md part 51): the trace starts as the campaign's new game starts, from
    // the game's new game and its kit.
    if play::campaign::wanted().is_some() {
        match play::campaign::read() {
            Some(c) => {
                play.new_game_kit();
                println!("      {}", play.start_campaign(&c));
            }
            None => println!("      no campaign to start in {}", play::campaign::wanted().unwrap_or_default().display()),
        }
    }
    // NEOPETS_TRACE_AUTO: the autopilot plays the trace (its line every 300 ticks).
    if crate::envs::var_os("NEOPETS_TRACE_AUTO").is_some() {
        play.toggle_autopilot();
    }
    // NEOPETS_TRACE_DUEL="limit": the duel trace, each enemy given at most `limit` ticks
    // (default 2400); its report is printed at the end.
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_DUEL") {
        play.fight_duel = Some(play::Duel { limit: v.trim().parse().unwrap_or(2400), ..Default::default() });
    }
    // NEOPETS_TRACE_BOSS=n: the trace starts as the developer menu's boss fight n does (its
    // world, start flags, stage grants, gear and placement; `play::BOSSES`), so a boss's own
    // timeline can be traced headlessly (diagnostic).
    if let Some(b) = crate::envs::var("NEOPETS_TRACE_BOSS").ok().and_then(|v| v.trim().parse::<usize>().ok()).and_then(|n| play::BOSSES.get(n).copied()) {
        match boss_fight(disc, index, &play, &b) {
            Ok(p) => {
                play = p;
                println!("      boss fight {} in {} (start index {})", b.name, b.pack, b.start);
                play.cheats.god |= crate::envs::var_os("NEOPETS_TRACE_GOD").is_some();
            }
            Err(e) => eprintln!("Boss fight {} could not start: {e}", b.name),
        }
    }
    // NEOPETS_TRACE_QUADS="x,z,r": the world scene's mesh parts of at most 8 vertices whose
    // centre is within r of (x, z), with their texture, zone and vertices.
    if let Some((x, z, r)) = crate::envs::var("NEOPETS_TRACE_QUADS").ok().and_then(|v| {
        let n: Vec<f32> = v.split(',').filter_map(|t| t.trim().parse().ok()).collect();
        (n.len() == 3).then(|| (n[0], n[1], n[2]))
    }) {
        let bytes = index.read(disc, pack).unwrap_or_default();
        if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
            for layers in [0u32, u32::MAX] {
                if let Ok(Some(m)) = archive_view::world_scene(disc, index, pack, &bytes, &chain.chunks, false, layers) {
                    for (i, p) in m.parts.iter().enumerate() {
                        let n = p.positions.len().max(1) as f32;
                        let c = p.positions.iter().fold([0.0f32; 3], |a, q| [a[0] + q[0] / n, a[1] + q[1] / n, a[2] + q[2] / n]);
                        if p.positions.len() <= 8 && (c[0] - x).hypot(c[2] - z) <= r {
                            println!("      layers {layers:#x} part {i}: centre ({:.1}, {:.1}, {:.1}) texture {:?} zone {:?} env {} cull {:?} positions {:?}", c[0], c[1], c[2], p.texture, p.zone, p.env_map, p.cull, p.positions.iter().map(|q| q.map(|v| (v * 10.0).round() / 10.0)).collect::<Vec<_>>());
                        }
                    }
                }
            }
        }
    }
    // NEOPETS_TRACE_CELLS="x0,z0,x1,z1,step": the current world's cell exit values over that box
    // and the packs they name (diagnostic, user report 314).
    if let Some(n) = crate::envs::var("NEOPETS_TRACE_CELLS").ok().map(|v| v.split(',').filter_map(|t| t.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|n| n.len() == 5) {
        println!("      CELLS of {}:\n{}", play.world.pack, play.diag_cells(n[0], n[1], n[2], n[3], n[4]));
    }
    // NEOPETS_TRACE_NP=n: the wallet starts at n Neopoints (diagnostic).
    if let Some(n) = crate::envs::var("NEOPETS_TRACE_NP").ok().and_then(|v| v.trim().parse::<i32>().ok()) {
        play.state.neopoints = n;
    }
    // NEOPETS_TRACE_BOSS=n: start as the developer menu's boss fight n instead (trace only).
    if let Some(b) = crate::envs::var("NEOPETS_TRACE_BOSS").ok().and_then(|v| v.parse::<usize>().ok()).and_then(|i| play::BOSSES.get(i)) {
        match boss_fight(disc, index, &play, b) {
            Ok(p) => play = p,
            Err(e) => eprintln!("Boss fight {} failed: {e}", b.name),
        }
    }
    // NEOPETS_TRACE_AUTO with NEOPETS_TRACE_BOSS: the boss start builds the game afresh, so the
    // autopilot is turned on again here (it was lost, and the boss trace ran without it).
    if crate::envs::var_os("NEOPETS_TRACE_AUTO").is_some() && play.autopilot.is_none() {
        play.toggle_autopilot();
    }
    // `--seed N`: a fixed seed for the random stream (SPEC-0008 developer option).
    if let Some(n) = seed {
        play.rng = neopets_sim::rng::Rng::seeded(n);
    }
    // NEOPETS_TRACE_ENTRY=k: start at the pack's entry record k (diagnostic, for sweeps from
    // the places a player arrives); the count is printed either way.
    println!("Start points: {}", play.dev_start_points());
    if let Some(k) = crate::envs::var("NEOPETS_TRACE_ENTRY").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        play.dev_go_start(k);
    }
    // NEOPETS_LIST_WORLDS: print the world packs of the save's world-key list and stop
    // (diagnostic, for sweeps over every area).
    if crate::envs::var_os("NEOPETS_LIST_WORLDS").is_some() {
        let mut v: Vec<i32> = play.world_keys.0.iter().copied().filter(|&k| k > 0).map(|k| k as i32).collect();
        v.sort_unstable();
        v.dedup();
        println!("WORLDS {}", v.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(" "));
        return;
    }
    // `--give N` (repeatable): a diagnostic weapon or shield equipped at the start; `--start
    // x,z` places the hero.
    for &id in give {
        play.give(id);
    }
    // NEOPETS_TRACE_QUICK=id: that item is the selected quick item (trace only).
    if let Some(id) = crate::envs::var("NEOPETS_TRACE_QUICK").ok().and_then(|v| v.parse::<i32>().ok()) {
        play.quick.marker = id;
    }
    // NEOPETS_TRACE_CLOAK: the active hero starts wearing the Tattered Cloak (trace only).
    if crate::envs::var_os("NEOPETS_TRACE_CLOAK").is_some() {
        play.cloak_worn[play.hero_index.min(1)] = true;
        play.state.cloak_worn = true;
    }
    // NEOPETS_TRACE_ROOTS="a,b,...": each hero clip's key count and summed root records.
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_ROOTS") {
        for id in v.split(',').filter_map(|t| t.trim().parse::<u32>().ok()) {
            println!("      hero clip {id}: {:?}", play.player.hero.root_sum(id));
        }
    }
    // NEOPETS_TRACE_MOTES="w0,w1,w2": diagnostic Mote ids set into Tor's equipment words 0 to
    // 2 (each must be held; "-" leaves a word empty).
    if let Ok(m) = crate::envs::var("NEOPETS_TRACE_MOTES") {
        for (word, id) in m.split(',').enumerate().filter_map(|(k, t)| Some((k, t.trim().parse::<u16>().ok()?))) {
            play.item_command(&menus::Command::EquipMote { word, id });
        }
    }
    if let Some([x, z, y]) = start {
        play.place_at(x, z, y);
    }
    // NEOPETS_TRACE_MAPS="n,...": diagnostic treasure maps held from the start (SPEC-0051).
    for n in crate::envs::var("NEOPETS_TRACE_MAPS").unwrap_or_default().split(',').filter_map(|t| t.trim().parse::<u32>().ok()) {
        play.map_held(n);
    }
    // NEOPETS_TRACE_QUESTS=1: the quest rows (SPEC-0049 table 1) with their flags and texts.
    if crate::envs::var_os("NEOPETS_TRACE_QUESTS").is_some() {
        for (i, q) in play.map_tables().0.iter().enumerate() {
            println!("      quest {i}: kind {} start {} done {} stage {} at ({:.0}, {:.0}) {:?}: {:?}", q.kind, q.start, q.done, q.stage, q.x, q.z, String::from_utf8_lossy(&q.title), String::from_utf8_lossy(&q.objective));
        }
    }
    // NEOPETS_TRACE_REGION="slot,region": a diagnostic region load into a slot at the start.
    if let Some((sl, r)) = crate::envs::var("NEOPETS_TRACE_REGION").ok().and_then(|v| { let (a, b) = v.split_once(',')?; Some((a.trim().parse::<u8>().ok()?, b.trim().parse::<u32>().ok()?)) }) {
        play.diag_load_region(sl, r);
    }
    // NEOPETS_TRACE_CEILINGS: the world's ceiling panels with their middle points and links (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_CEILINGS").is_some() {
        for (k, r) in play.world.panels.iter().enumerate().filter(|(_, r)| r.normal[1] < -0.99) {
            let mid: [f32; 3] = std::array::from_fn(|j| -r.normal[3] * r.normal[j] + (0.5 * r.lu - r.u[3]) * r.u[j] + (0.5 * r.lv - r.v[3]) * r.v[j]);
            println!("      ceiling {k}: middle {mid:?} U {:?} LU {} LV {} links {:?}", r.u, r.lu, r.lv, r.links);
        }
    }
    // NEOPETS_TRACE_ITEMLIST=1: every item of the item table with its type and label (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_ITEMLIST").is_some() {
        for i in &play.items.items {
            println!("ITEM {} kind {} {}", i.id, i.kind, play.item_label(i.id));
        }
    }
    // NEOPETS_TRACE_OBJAUDIT=1: objects still in their disc state 3 or 4 that this build treats as drawn, with their wall counts (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_OBJAUDIT").is_some() {
        println!("OBJAUDIT {} {:?}", play.world.pack, play.undrawn_but_shown());
        println!("RAILOWNERS {} {:?}", play.world.pack, play.rail_owners());
        println!("PANELOWNERS {} {:?} rails {}", play.world.pack, play.panel_owners(), play.world.rails.len());
        println!("CLIMBDEBUG {}", play.climb_debug());
        println!("GATED {}", play.gated_boxes());
        for (k, m) in play.world.navmeshes.iter().enumerate() {
            let (lo, hi) = m.triangles.iter().flatten().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), p| (std::array::from_fn(|i| lo[i].min(p[i])), std::array::from_fn(|i| hi[i].max(p[i]))));
            println!("NAVMESH {k}: kind {} triangles {} bounds {:?} to {:?}", m.kind, m.triangles.len(), lo.map(|v| v.round()), hi.map(|v| v.round()));
        }
    }
    // NEOPETS_TRACE_CUE_RECORDS=1: the type-4 and type-5 records of all sound blocks, against SPEC-0031's counts (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_CUE_RECORDS").is_some() {
        if let Ok(mut second) = disc.reopen() {
            let (mut four, mut five, mut targets, mut shapes) = (0, 0, [0; 7], [0; 6]);
            for number in 347..=490 {
                let Ok(b) = index.read(&mut second, number).and_then(|b| neopets_data::block::Block::parse(&b)) else { continue };
                four += b.commands.iter().filter(|c| c.kind == 4).count();
                five += b.commands.iter().filter(|c| c.kind == 5).count();
                for c in b.commands.iter().filter(|c| c.kind == 4) {
                    if let Some(r) = b.records.get(&c.value()) {
                        targets[(r[1] as usize).min(6)] += 1;
                        shapes[(r[3] as usize).min(5)] += 1;
                    }
                }
            }
            println!("CUE RECORDS type 4 {four}, type 5 {five}; targets 0 to 6 {targets:?}; shapes 0 to 5 {shapes:?}");
        }
    }
    // NEOPETS_TRACE_CUE="block:cue": that cue's record and its commands (diagnostic).
    if let Some((number, cue)) = crate::envs::var("NEOPETS_TRACE_CUE").ok().and_then(|v| {
        let (a, b) = v.split_once(':')?;
        Some((a.trim().parse::<u32>().ok()?, b.trim().parse::<usize>().ok()?))
    }) {
        if let Ok(mut second) = disc.reopen() {
            if let Ok(b) = index.read(&mut second, number).and_then(|b| neopets_data::block::Block::parse(&b)) {
                if let Some(c) = b.cues.get(cue) {
                    println!("CUE {number}:{cue} {c:?}");
                    for (k, cmd) in b.commands.iter().enumerate().skip(c.first).take(c.count as usize) {
                        println!("CUE {number}:{cue} command {k}: {cmd:?} voice {:?}", b.voices.get(&cmd.value()));
                    }
                }
            }
        }
    }
    // NEOPETS_TRACE_DOORS=1: this world's doors with their script context, or none where a scripted door has no rule (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_DOORS").is_some() {
        let doors: Vec<Option<u16>> = (0..play.world.planes.len()).map(|n| neopets_sim::level::teleport_context(play.world.pack, n)).collect();
        println!("DOORS {} scripted {} {:?}", play.world.pack, play.world.scripted_doors, doors);
        for (n, d) in play.world.planes.iter().enumerate() {
            println!("DOOR {n}: p {:?} f {:?} d {:?} w {:.2} h {:.2}", d.p, d.f, d.d, d.w, d.h);
        }
        let h = play.player.loco.position();
        println!("DOORS hero at {h:?} touches {:?}", play.world.touched_door(h));
    }
    // NEOPETS_TRACE_CATALOG=1: the developer menu's character list, one line each (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_CATALOG").is_some() {
        if let Ok(mut second) = disc.reopen() {
            dev_spawn::scan(&mut second, index, |list| {
                for e in list {
                    println!("CATALOG {:?} {} {} {:?}", e.group, e.region, e.ordinal, e.name);
                }
            });
        }
    }
    // NEOPETS_TRACE_GROUP=region: the developer menu's cut group loaded in the trace's world (diagnostic).
    if let Some(r) = crate::envs::var("NEOPETS_TRACE_GROUP").ok().and_then(|v| v.parse::<u32>().ok()) {
        play.dev_load_group(r);
    }
    // NEOPETS_TRACE_ROBERTA=1: the trace starts as Roberta (diagnostic; her attack fires shots).
    if crate::envs::var("NEOPETS_TRACE_ROBERTA").is_ok_and(|v| v == "1") {
        play.trace_select_hero(1);
    }
    // NEOPETS_REED_FIELD=1: the trace starts on the reed field, as a window does (diagnostic).
    if crate::envs::var_os("NEOPETS_REED_FIELD").is_some() {
        println!("{}", play.enter_reed_field());
    }
    // NEOPETS_ATTACK_TURN=original (diagnostic): the trace's attack turn as the original's.
    play.steady_turn = crate::envs::var("NEOPETS_ATTACK_TURN").as_deref() != Ok("original");
    play.camera_waits = crate::envs::var("NEOPETS_CAMERA_TURN").as_deref() != Ok("original");
    play.original_char_light = crate::envs::var("NEOPETS_CHAR_LIGHT").as_deref() == Ok("original");
    play.coop_bump = crate::envs::var("NEOPETS_COOP_BUMP").as_deref() == Ok("1");
    play.split_sound_all = crate::envs::var("NEOPETS_SPLIT_SOUND").as_deref() != Ok("player1");
    play.others_volume = crate::coop::others_volume(100);
    // NEOPETS_DIFFICULTY (diagnostic): the optional co-op difficulty's level for the trace
    // (normal, 2 players, 3 players, 4 players or auto).
    play.difficulty = crate::envs::var("NEOPETS_DIFFICULTY").ok().and_then(|v| neopets_sim::difficulty::parse(&v)).unwrap_or(neopets_sim::difficulty::NORMAL);
    // NEOPETS_TRACE_TARGET=<name>: the fight trace fights only characters with that name.
    play.fight_target = crate::envs::var("NEOPETS_TRACE_TARGET").ok().filter(|n| !n.is_empty());
    // NEOPETS_TRACE_CHEATS="god,magic,charge": the developer menu's cheats from the start ("fly": the play-test's fly; "onehit": the one-hit kill).
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_CHEATS") {
        play.cheats = play::Cheats { god: v.contains("god"), magic: v.contains("magic"), charge: v.contains("charge"), noclip: v.contains("noclip"), fly: v.contains("fly"), haste: 0, swarm: v.contains("swarm"), spin: v.contains("spin"), one_hit: v.contains("onehit") };
    }
    // NEOPETS_TRACE_HASTE=k: the developer menu's Hero Haste slider at step k (17 is 10x; diagnostic).
    if let Some(k) = crate::envs::var("NEOPETS_TRACE_HASTE").ok().and_then(|v| v.parse::<u8>().ok()) {
        play.cheats.haste = k;
    }
    // NEOPETS_TRACE_ITEMSTATS="a,b,...": those items' kind and stats (diagnostic).
    for id in crate::envs::var("NEOPETS_TRACE_ITEMSTATS").unwrap_or_default().split(',').filter_map(|v| v.trim().parse::<u16>().ok()) {
        println!("ITEMSTATS {id}: {:?}", play.items.get(id).map(|it| (it.kind, it.stats)));
    }
    // NEOPETS_TRACE_HP=n: the hero's starting hit points (diagnostic); a value above the
    // maximum raises the maximum too, so the boss-fight refills keep it.
    if let Some(hp) = crate::envs::var("NEOPETS_TRACE_HP").ok().and_then(|v| v.parse::<i32>().ok()) {
        play.player.hero_hp = hp;
        play.player.hero_max = play.player.hero_max.max(hp);
    }
    // NEOPETS_TRACE_MP=n: the hero's starting magic (diagnostic, for a magic item's use, report 401), up to its maximum.
    if let Some(mp) = crate::envs::var("NEOPETS_TRACE_MP").ok().and_then(|v| v.parse::<i32>().ok()) {
        play.player.hero_mp = mp.clamp(0, play.player.hero_mp_max);
    }
    // NEOPETS_TRACE_PET="type,T": a diagnostic petpet activated by type at the start (F = T).
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_PET") {
        let mut it = v.split(',').filter_map(|t| t.trim().parse::<i32>().ok());
        if let (Some(ty), Some(t)) = (it.next(), it.next()) {
            play.activate_pet(ty, t, t);
        }
    }
    // `--level-playtest` (docs/EDITOR-ROADMAP.md part 75): the player bot plays one of the user's worlds toward its
    // goals (NEOPETS_PLAYTEST, set by the tool's run of this program), from a new game's kit; its answer is the
    // `PLAYTEST` lines at the end.
    let playtest = crate::envs::var("NEOPETS_PLAYTEST").ok();
    if let Some(spec) = &playtest {
        let world = match play.playtest_start(spec) {
            Ok(w) => w,
            Err(e) => {
                println!("PLAYTEST {}", serde_json::json!({"error": e, "fix": format!("give goals the world has: {}", neopets_sim::playbot::GOAL_WORDS)}));
                return;
            }
        };
        play.enter_user_world(world, None);
        if let Some(trip) = play.land_trip.take() {
            let pilot = play.autopilot.take();
            match land(disc, index, &play, trip) {
                Ok(new) => play = new,
                Err(e) => {
                    println!("PLAYTEST {}", serde_json::json!({"error": format!("world {world} on the land of world {} didn't load: {e}", trip.base), "fix": "check the world's base line with --level-check"}));
                    return;
                }
            }
            play.autopilot = pilot;
        }
        // The world's chests' disc sources (their press sphere, body and shots), which a window's drawing reads in
        // (`added_view::sync_chests`): read here too, so that the bot can open them headless (part 80).
        let chests: Vec<(u32, u32)> = play.world.user_chests.values().map(|c| (c.pack, c.group)).collect();
        for (pack, group) in chests {
            if !play.chest_sources.contains_key(&(pack, group)) {
                let src = added_view::read_chest_from(disc, index, pack, group).map(std::sync::Arc::new);
                play.chest_sources.insert((pack, group), src);
            }
        }
    }
    let mut streamer = match disc.reopen() {
        Ok(second) => Streamer::start(second, index.clone(), play.boot.clone()),
        Err(e) => {
            eprintln!("No loader thread: {e}");
            std::process::exit(1)
        }
    };
    println!("Location: {}", String::from_utf8_lossy(&play.location_name()));
    println!("Grid bounds: {:?}; nearest swap point {:?}", play.bounds(), play.nearest_swap_point());
    for q in [[-1840.4f32, 48.8, 1125.2], [-1854.0, 49.0, 1144.0], [-1845.75, 49.7, 1143.8]] {
        let inside: Vec<usize> = (0..play.world.navmeshes.len()).filter(|&i| play.world.navmeshes[i].locate_full(q).is_some()).collect();
        println!("Meshes containing {q:?}: {inside:?}");
    }
    for (k, pl) in play.world.planes.iter().enumerate() {
        let g = play.world.ground_at(pl.p[0] + 0.5 * pl.w * pl.d[0], pl.p[2] + 0.5 * pl.w * pl.d[2], pl.p[1] + 10.0);
        println!("Door {k}: P {:?} F {:?} D {:?} Q {:?} w {} h {}; ground below its middle {g:?}", pl.p, pl.f, pl.d, pl.q, pl.w, pl.h);
    }
    // `--trace-to swap` follows a searched route to the nearest reachable swap point.
    let mut route: Vec<[f32; 2]> = Vec::new();
    let mut rerouted = false;
    let mut last_door = String::new();
    let mut hops = 0;
    let mut last_hit = String::new();
    let mut save_prompt = false;
    if let Some((line, at)) = play.message {
        let text = play.world.lines.line(line as usize).map(|l| format!("{}: {}", l.speaker, l.text));
        println!("Open at the start: LevelMsg line {line} on tick {at}: {text:?}");
    }
    println!("Save points of {}: {:?}", play.world.pack, play.world.save_points);
    // NEOPETS_TRACE_BREAKABLES: each breakable's position, state and drop (placement ordinal).
    if crate::envs::var_os("NEOPETS_TRACE_BREAKABLES").is_some() {
        for (i, b) in play.world.breakables.iter().enumerate() {
            let p = b.position();
            println!("      breakable {i}: at ({:.1}, {:.1}, {:.1}) state {} drop {} script {}", p[0], p[1], p[2], b.state, b.drop, b.script);
        }
    }
    // NEOPETS_TRACE_PATCHES: the world's foliage patches (key, family, box) (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_PATCHES").is_some() {
        for (i, p) in play.world.patches.iter().enumerate() {
            println!("      patch {i}: key {} {:?} box {:?}", p.key, neopets_sim::foliage::kind(p.key).map(|k| k.family), p.area);
        }
    }
    // NEOPETS_TRACE_LIMITS: each named item's text category and carry limit (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_LIMITS").is_some() {
        for line in play.item_limits() {
            println!("      {line}");
        }
    }
    println!("Book stations of {} (value, trigger index): {:?}", play.world.pack, play.book_stations());
    println!("Script triggers of {} (index, kind, middle): {:?}", play.world.pack, play.trigger_points());
    if crate::envs::var_os("NEOPETS_TRACE_LOCATORS").is_some() {
        for (k, e) in play.world.entries.iter().enumerate() {
            println!("      locator {k}: tag {:?} at {:?} facing {:?}", play.world.tags.get(k), e.0.map(|x| (x * 100.0).round() / 100.0), e.1.map(|x| (x * 100.0).round() / 100.0));
        }
    }
    // NEOPETS_TRACE_NEAR="x,z,r": the placed objects whose rest origin is within r of (x, z).
    if let Some((x, z, r)) = crate::envs::var("NEOPETS_TRACE_NEAR").ok().and_then(|v| {
        let n: Vec<f32> = v.split(',').filter_map(|t| t.trim().parse().ok()).collect();
        (n.len() == 3).then(|| (n[0], n[1], n[2]))
    }) {
        for (k, o) in play.world.objects.iter().enumerate() {
            let Some(o) = o else { continue };
            let t = [o.rest[12], o.rest[13], o.rest[14]];
            if (t[0] - x).hypot(t[2] - z) <= r {
                println!("      object {k}: at ({:.1}, {:.1}, {:.1}) scale {:?} state {} keys {} zone {} tree {} set {} header {} anim {:?}", t[0], t[1], t[2], o.scale, o.state, o.keys, o.zone, o.tree.is_some(), o.model_set.is_some(), o.header.is_some(), play.world.object_anims.get(k).map(|a| (a.state, a.visible())));
            }
        }
    }
    // NEOPETS_TRACE_SIGNS: this world's Examine signs and their words, as Readable signs finds
    // them (sign_text.rs; diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_SIGNS").is_some() {
        let pack = play.world.pack;
        if let Ok(bytes) = archive.index.read(&mut archive.disc, pack) {
            if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                for sg in sign_text::signs_of(pack, &bytes, &chain.chunks, &play.state) {
                    println!("SIGN {pack} trigger {} at {:.1},{:.1},{:.1}: {:?}", sg.trigger, sg.middle[0], sg.middle[1], sg.middle[2], String::from_utf8_lossy(&sg.text));
                }
            }
        }
    }
    if crate::envs::var_os("NEOPETS_TRACE_TRIGGERS").is_some() {
        for v in &play.world.all_volumes {
            println!("      trigger {} kind {} flags {:#x} mask {:#x} {:?}", v.index, v.kind, v.flags, v.mask, v.shape);
        }
    }
    println!("Entity table of {} (entity: region j or 255 embedded, ordinal): {:?}", play.world.pack, play.world.entity_table());
    let placed: Vec<String> = play.world.placed_effects.iter().take(40).enumerate().map(|(k, p)| format!("{k}: id {} at {:.1},{:.1},{:.1}", p.id, p.position[0], p.position[1], p.position[2])).collect();
    println!("Placed effects of {} ({} records): {}", play.world.pack, play.world.placed_effects.len(), placed.join("; "));
    if crate::envs::var_os("NEOPETS_TRACE_PATCHES").is_some() {
        for p in &play.world.patches {
            println!("      PATCH key {} area {:?} height {} ground {:?}", p.key, p.area, p.height, play.world.ground_at((p.area[0] + p.area[1]) / 2.0, (p.area[2] + p.area[3]) / 2.0, 1.0e4));
        }
    }
    // NEOPETS_TRACE_ITEM_MODELS=1: the item ids 1 to 190 with no model for a world item spawned
    // in this pack (drawn as a plain marker; diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_ITEM_MODELS").is_some() {
        let mut boot = None;
        let missing: Vec<String> = (1..=190u32)
            .filter(|&id| !matches!(item_model(&mut archive.disc, &archive.index, &mut boot, id, play.world.pack), Ok(Some(_))))
            .map(|id| format!("{id} {}", play.item_label(id as u16)))
            .collect();
        println!("ITEM MODELS {}: no model for {missing:?}", play.world.pack);
        // The drop sub-tables' items among them (what an enemy or breakable roll can give).
        let mut rolled: Vec<u16> = play.items.sub_tables.iter().flatten().map(|e| e.0).collect();
        rolled.sort();
        rolled.dedup();
        let rolled_missing: Vec<String> = rolled.iter().filter(|&&id| id <= 190 && !matches!(item_model(&mut archive.disc, &archive.index, &mut boot, id as u32, play.world.pack), Ok(Some(_)))).map(|&id| format!("{id} {}", play.item_label(id))).collect();
        println!("ITEM MODELS {}: drop-table items {rolled:?}; with no model {rolled_missing:?}", play.world.pack);
        // The characters' own drop placements with a direct item key.
        for c in play.characters.iter().filter(|c| c.pack == play.world.pack) {
            if let Some(d) = c.drop.filter(|d| d.key >= 0) {
                let has = matches!(item_model(&mut archive.disc, &archive.index, &mut boot, d.key as u32, play.world.pack), Ok(Some(_)));
                println!("ITEM MODELS {}: {} at ({:.1}, {:.1}, {:.1}) drops item {} {} (model {has})", play.world.pack, c.name, c.position[0], c.position[1], c.position[2], d.key, play.item_label(d.key as u16));
            }
        }
    }
    // NEOPETS_TRACE_ATMOS=1: the type-41 atmosphere zones of the pack (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_ATMOS").is_some() {
        if let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) {
            if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                for (k, z) in neopets_data::atmosphere::zones(&bytes, &chain.chunks).iter().enumerate() {
                    println!("ATMOS {} zone {k}: key {} A {:?} B {:?} depth {} centre {:?} radius {} points {} closed {}", play.world.pack, z.key, z.a, z.b, z.depth, z.centre, z.radius, z.points.len(), z.closed);
                }
            }
        }
        // The dome's layer A: per part, its vertex alpha bytes and its texels' alpha range (the
        // frame alpha the dome leaves for SPEC-0046 step 10 draw 1).
        let d = neopets_data::area::dome_for_slot(None);
        if let Ok(Some(m)) = archive_view::dome(&mut archive.disc, &archive.index, d) {
            for (i, q) in m.parts.iter().enumerate() {
                let (lo, hi) = q.raw_colors.iter().fold((u8::MAX, 0u8), |(lo, hi), c| (lo.min(c[3]), hi.max(c[3])));
                let tex = q.texture.and_then(|t| m.textures.get(t)).map(|t| { let a: Vec<u8> = t.image.rgba.chunks_exact(4).map(|p| p[3]).collect(); (t.image.width, t.image.height, a.iter().copied().min(), a.iter().copied().max()) });
                println!("ATMOS dome {d} part {i}: verts {} vertex alpha bytes {lo}..{hi} colour alpha {:?} tex {:?} pass {} bucket {:?} alpha {:x?}", q.positions.len(), q.colors.first().map(|c| c[3]), tex, q.pass, q.bucket, q.alpha);
            }
        }
    }
    // NEOPETS_TRACE_INSTANCES=1: the type-20 instances of this world: tree, translation, axis lengths, zone, D1, the ground under it (diagnostic).
    if crate::envs::var_os("NEOPETS_TRACE_INSTANCES").is_some() {
        if let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) {
            if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                for t in neopets_data::world::scene(&bytes, &chain.chunks).trees.iter().filter(|t| t.source == neopets_data::world::INSTANCES) {
                    let Some(m) = t.matrix else { continue };
                    let len = |k: usize| (m[k] * m[k] + m[k + 1] * m[k + 1] + m[k + 2] * m[k + 2]).sqrt();
                    println!("      INSTANCE tree {:#x} at {:.1},{:.1},{:.1} axes {:.2},{:.2},{:.2} zone {:?} cull {:?} ground {:?}", t.payload.start, m[12], m[13], m[14], len(0), len(4), len(8), t.zone, t.cull, play.world.ground_at(m[12], m[14], 1.0e4));
                }
            }
        }
    }
    // NEOPETS_TRACE_CORES="pack,pack,...": each world's flat fading parts: their triangles, the ones solid at all three
    // corners, and the ones drawn as solid ground (diagnostic; `scene_merge::flat_core`, user report 233).
    for k in crate::envs::var("NEOPETS_TRACE_CORES").unwrap_or_default().split(',').filter_map(|t| t.trim().parse::<u32>().ok()) {
        let Ok(bytes) = archive.index.read(&mut archive.disc, k) else { continue };
        let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) else { continue };
        let Ok(m) = neopets_data::model::build_world(&bytes, &chain.chunks, u32::MAX) else { continue };
        let started = std::time::Instant::now();
        let cores = scene_merge::flat_cores(&m);
        println!("CORES of {k}: {} flat fading parts of {}, {:.1} ms", cores.len(), m.parts.len(), started.elapsed().as_secs_f64() * 1000.0);
        for (i, [all, solid, core], at) in cores {
            println!("CORE {k} part {i}: {all} triangles, {solid} solid, {core} ground{}", at.map_or(String::new(), |p| format!(" at {:.1},{:.1},{:.1}", p.x, p.y, p.z)));
        }
    }
    // NEOPETS_TRACE_NEAR_PARTS="x,y,z,r": the scene parts with a corner within r of a point, their texture and
    // bounds, and the triangles (corners and UVs) of the small ones (diagnostic; for finding what a sign's board is).
    for v in crate::envs::var("NEOPETS_TRACE_NEAR_PARTS").unwrap_or_default().split(';').map(|v| v.split(',').filter_map(|t| t.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 4) {
        let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) else { continue };
        let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) else { continue };
        let Ok(m) = neopets_data::model::build_world(&bytes, &chain.chunks, u32::MAX) else { continue };
        println!("NEAR {} [{}, {}, {}] within {}", play.world.pack, v[0], v[1], v[2], v[3]);
        for (i, q) in m.parts.iter().enumerate() {
            let near = q.positions.iter().any(|p| (p[0] - v[0]).hypot(p[1] - v[1]).hypot(p[2] - v[2]) <= v[3]);
            if !near {
                continue;
            }
            let span = |f: &dyn Fn(usize) -> f32, n: usize| (0..n).map(f).fold([f32::MAX, f32::MIN], |a, x| [a[0].min(x), a[1].max(x)]);
            let n = q.positions.len();
            let (px, py, pz) = (span(&|k| q.positions[k][0], n), span(&|k| q.positions[k][1], n), span(&|k| q.positions[k][2], n));
            let (u, w) = (span(&|k| q.uvs[k][0], n), span(&|k| q.uvs[k][1], n));
            let size = q.texture.map(|t| (m.textures[t].image.width, m.textures[t].image.height));
            println!("  part {i}: {} triangles, tex {:?} {size:?} layer {:?} alpha {:x?} cull {:?} x {px:.1?} y {py:.1?} z {pz:.1?} u {u:.3?} v {w:.3?}", q.indices.len() / 3, q.texture, q.pass1.as_ref().map(|p| p.texture), q.alpha, q.cull);
            if q.indices.len() / 3 <= 40 {
                for t in q.indices.chunks_exact(3) {
                    let c: Vec<String> = t.iter().map(|&k| format!("{:.2?} uv {:.3?}", q.positions[k as usize], q.uvs[k as usize])).collect();
                    println!("    {}", c.join(" | "));
                }
            }
        }
    }
    // NEOPETS_TRACE_RAY="ex,ey,ez,dx,dy,dz": every scene triangle of this world that the ray meets, nearest first, for
    // finding what a report's picture shows at a pixel (diagnostic; run it with --pack for each world in sight).
    for v in crate::envs::var("NEOPETS_TRACE_RAY").unwrap_or_default().split(';').map(|v| v.split(',').filter_map(|t| t.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 6) {
        let (e, d) = ([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
        let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) else { continue };
        let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) else { continue };
        let Ok(m) = neopets_data::model::build_world(&bytes, &chain.chunks, u32::MAX) else { continue };
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let mut hits: Vec<(f32, String)> = Vec::new();
        for (i, q) in m.parts.iter().enumerate() {
            for t in q.indices.chunks_exact(3) {
                let k = [t[0] as usize, t[1] as usize, t[2] as usize];
                let [a, b, c] = k.map(|k| q.positions[k]);
                let (e1, e2) = (sub(b, a), sub(c, a));
                let h = cross(d, e2);
                let det = dot(e1, h);
                if det.abs() < 1e-9 {
                    continue;
                }
                let s = sub(e, a);
                let u = dot(s, h) / det;
                let g = cross(s, e1);
                let (w, at) = (dot(d, g) / det, dot(e2, g) / det);
                if u < 0.0 || w < 0.0 || u + w > 1.0 || at <= 0.0 {
                    continue;
                }
                let mix = |f: &dyn Fn(usize) -> f32| (1.0 - u - w) * f(k[0]) + u * f(k[1]) + w * f(k[2]);
                let uv = [mix(&|k| q.uvs[k][0]), mix(&|k| q.uvs[k][1])];
                let colour: [f32; 4] = std::array::from_fn(|n| mix(&|k| q.colors[k][n]));
                let shown = q.zone.is_none_or(|z| play.zone_visible(play.world.pack, z));
                // The second layer, when the part has one: its texture group and where the ray meets it.
                let layer = q.pass1.as_ref().filter(|p| p.uvs.len() == q.uvs.len()).map(|p| (p.texture, [mix(&|k| p.uvs[k][0]), mix(&|k| p.uvs[k][1])], p.uv_mode, p.alpha));
                // NEOPETS_TRACE_RAY_TEXTURES: also write the textures the ray meets to private/ray-textures/.
                if crate::envs::var_os("NEOPETS_TRACE_RAY_TEXTURES").is_some() {
                    for t in q.texture.into_iter().chain(q.pass1.as_ref().map(|p| p.texture)) {
                        let image = &m.textures[t].image;
                        let path = std::path::Path::new("private/ray-textures").join(format!("r{}_t{t}.png", play.world.pack));
                        if !path.exists() && std::fs::create_dir_all("private/ray-textures").is_ok() {
                            if let Ok(png) = neopets_data::png::encode_rgba(image.width, image.height, &image.rgba) {
                                let _ = std::fs::write(&path, png);
                            }
                        }
                    }
                }
                hits.push((at, format!("part {i} {} pass {} bucket {:?} alpha {:x?} tex {:?} uv {uv:.2?} layer {layer:.2?} colour {colour:.2?} zone {:?} shown {shown} cull {:?} corners {a:.1?} {b:.1?} {c:.1?}", if det > 0.0 { "front" } else { "back" }, q.pass, q.bucket, q.alpha, q.texture, q.zone, q.cull)));
            }
        }
        // The plants whose place is within 12 units of the ray, seen from above.
        for (pi, p) in play.foliage.get(&play.world.pack).into_iter().flatten().enumerate() {
            for (k, q) in p.plants.iter().enumerate() {
                let (x, z) = (q.position[0] - e[0], q.position[2] - e[2]);
                let l = d[0].hypot(d[2]).max(1e-6);
                let (along, off) = ((x * d[0] + z * d[2]) / l, (x * d[2] - z * d[0]) / l);
                if along > 0.0 && off.abs() < 12.0 {
                    hits.push((along / l, format!("plant {k} of patch {pi} model {} at {:.1?} scale {:.2} off the ray by {off:.1}", p.model, q.position, q.scale)));
                }
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("RAY in {} from {e:.1?} along {d:.3?}: {} triangles", play.world.pack, hits.len());
        for (at, line) in hits.iter().take(12) {
            println!("      at {at:.2} ({:.1}, {:.1}, {:.1}): {line}", e[0] + at * d[0], e[1] + at * d[1], e[2] + at * d[2]);
        }
    }
    // NEOPETS_TRACE_PARTS="x0,z0,x1,z1": the scene parts of this world inside that box (diagnostic).
    if let Some(v) = crate::envs::var("NEOPETS_TRACE_PARTS").ok().map(|v| v.split(',').filter_map(|t| t.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 4) {
        if let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) {
            if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                if let Ok(m) = neopets_data::model::build_world(&bytes, &chain.chunks, u32::MAX) {
                    for (i, q) in m.parts.iter().enumerate() {
                        let (lo, hi) = q.positions.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), p| (std::array::from_fn(|k| lo[k].min(p[k])), std::array::from_fn(|k| hi[k].max(p[k]))));
                        if hi[0] >= v[0] && lo[0] <= v[2] && hi[2] >= v[1] && lo[2] <= v[3] && (crate::envs::var_os("NEOPETS_TRACE_PARTS_ALL").is_some() || (hi[0] - lo[0] < 150.0 && hi[2] - lo[2] < 150.0)) {
                            let g = play.world.ground_at(0.5 * (lo[0] + hi[0]), 0.5 * (lo[2] + hi[2]), hi[1] + 8.0);
                            let placed = neopets_data::world::scene(&bytes, &chain.chunks).trees.get(q.tree).map(|t| (t.source, t.matrix.map(|m| [m[12], m[13], m[14]])));
                            let shown = q.zone.is_none_or(|z| play.zone_visible(play.world.pack, z));
                            println!("      PART {i} tree {} {placed:?} verts {} lo {lo:?} hi {hi:?} zone {:?} shown {shown} group {:?} tex {:?} lit {} pass {} bucket {:?} ground {g:?}", q.tree, q.positions.len(), q.zone, q.group, q.texture, q.lit, q.pass, q.bucket);
                        }
                    }
                }
            }
        }
    }
    // NEOPETS_TRACE_DRAWN="x0,z0,x1,z1,step,top": the highest drawn surface under `top` at each point
    // of that grid less the ground probed there, then the ground entries at the first point (diagnostic).
    if let Some(v) = crate::envs::var("NEOPETS_TRACE_DRAWN").ok().map(|v| v.split(',').filter_map(|t| t.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 6 && v[4] > 0.0) {
        if let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) {
            if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                if let Ok(m) = neopets_data::model::build_world(&bytes, &chain.chunks, u32::MAX) {
                    let drawn = |x: f32, z: f32| {
                        let mut best: Option<f32> = None;
                        for q in &m.parts {
                            for t in q.indices.chunks_exact(3) {
                                let [a, b, c] = [0, 1, 2].map(|k| q.positions[t[k] as usize]);
                                let d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
                                if d.abs() < 1e-6 {
                                    continue;
                                }
                                let u = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d;
                                let w = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d;
                                if u < 0.0 || w < 0.0 || u + w > 1.0 {
                                    continue;
                                }
                                let y = u * a[1] + w * b[1] + (1.0 - u - w) * c[1];
                                if y <= v[5] && best.is_none_or(|h| y > h) {
                                    best = Some(y);
                                }
                            }
                        }
                        best
                    };
                    for e in play.ground_entries(v[0], v[1]) {
                        println!("      ENTRY {e:.2?}");
                        if crate::envs::var_os("NEOPETS_TRACE_OUTLINES").is_some() {
                            for (k, r) in play.ground_outline(e.0, v[0], v[1]).iter().enumerate() {
                                println!("        OUTLINE {} {k} {r:.2?}", e.0);
                            }
                        }
                    }
                    let mut z = v[1];
                    while z <= v[3] {
                        let mut row = format!("      DRAWN z {z:7.1}:");
                        let mut x = v[0];
                        while x <= v[2] {
                            row.push_str(&match (drawn(x, z), play.world.ground_at(x, z, v[5])) {
                                (Some(d), Some(g)) => format!(" {d:6.1}{:+5.1}", d - g),
                                (Some(d), None) => format!(" {d:6.1}    ?"),
                                _ => "           -".to_string(),
                            });
                            x += v[4];
                        }
                        println!("{row}");
                        z += v[4];
                    }
                }
            }
        }
    }
    // NEOPETS_TRACE_PART_PNG="i,...": those scene parts' decoded textures of this world as PNGs in private/shots/texdump, and
    // each texture's mean and largest colour (diagnostic: a part drawn too dark or not at all, user report 424).
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_PART_PNG") {
        let want: Vec<usize> = v.split(',').filter_map(|t| t.trim().parse().ok()).collect();
        if let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) {
            if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                if let Ok(m) = neopets_data::model::build_world(&bytes, &chain.chunks, u32::MAX) {
                    let dir = std::path::Path::new("private/shots/texdump");
                    let _ = std::fs::create_dir_all(dir);
                    for &i in &want {
                        let Some(t) = m.parts.get(i).and_then(|q| q.texture).and_then(|t| m.textures.get(t)) else { continue };
                        let px: Vec<&[u8]> = t.image.rgba.chunks_exact(4).collect();
                        let n = px.len().max(1) as u32;
                        let mean: Vec<u32> = (0..4).map(|k| px.iter().map(|p| p[k] as u32).sum::<u32>() / n).collect();
                        let top: Vec<u8> = (0..4).map(|k| px.iter().map(|p| p[k]).max().unwrap_or(0)).collect();
                        println!("PARTPNG {} part {i}: {}x{} mean {mean:?} largest {top:?}", play.world.pack, t.image.width, t.image.height);
                        if let Ok(png) = neopets_data::png::encode_rgba(t.image.width, t.image.height, &t.image.rgba) {
                            let _ = std::fs::write(dir.join(format!("{}-part{i}.png", play.world.pack)), png);
                        }
                    }
                }
            }
        }
    }
    // NEOPETS_TRACE_PART_VERTS=n: the scene parts of this world with n vertices: their vertex alpha, in tenths, and material (diagnostic).
    if let Some(n) = crate::envs::var("NEOPETS_TRACE_PART_VERTS").ok().and_then(|v| v.parse::<usize>().ok()) {
        if let Ok(bytes) = archive.index.read(&mut archive.disc, play.world.pack) {
            if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                if let Ok(m) = neopets_data::model::build_world(&bytes, &chain.chunks, u32::MAX) {
                    for (i, q) in m.parts.iter().enumerate().filter(|(_, q)| q.positions.len() == n) {
                        let mut tenths = [0usize; 13];
                        for c in &q.colors {
                            tenths[((c[3] * 10.0) as usize).min(12)] += 1;
                        }
                        let tex = q.texture.and_then(|t| m.textures.get(t)).map(|t| { let a: Vec<u8> = t.image.rgba.chunks_exact(4).map(|p| p[3]).collect(); (t.image.width, t.image.height, a.iter().copied().min(), a.iter().copied().max()) });
                        println!("      PARTV {i} group {:?} program {:?} zone {:?} pass {} bucket {:?} scroll {:?} flip {} env {} lit {} pass1 {} alpha tenths {tenths:?} tex {:?} fades {}", q.group, q.program, q.zone, q.pass, q.bucket, q.scroll, q.flipbook.is_some(), q.env_map, q.lit, q.pass1.is_some(), tex, vertex_fades(q));
                    }
                }
            }
        }
    }
    let trees: Vec<String> = play.world.patches.iter().filter(|p| p.key == 4).take(3).map(|p| format!("({:.1},{:.1})", (p.area[0] + p.area[1]) / 2.0, (p.area[2] + p.area[3]) / 2.0)).collect();
    println!("Foliage of {}: {} patches; key-4 tree patches at {}", play.world.pack, play.world.patches.len(), trees.join(" "));
    let kinds: Vec<String> = play.world.groups.iter().enumerate().map(|(i, g)| format!("{i}:k{} t{:?} o{:?}", g.kind, g.triggers.first(), g.objects.iter().take(2).collect::<Vec<_>>())).collect();
    println!("Script groups of {}: {}", play.world.pack, kinds.join(" "));
    println!("Script volumes of {} (index, a point inside): {:?}", play.world.pack, play.world.volume_points());
    let solid_kinds: Vec<usize> = [1u8, 3, 4, 7].iter().map(|k| play.world.solids.iter().filter(|v| v.kind == *k).count()).collect();
    let hero = play.player.loco.position();
    let mut near: Vec<(f32, u8, [f32; 3])> = play.world.solids.iter().map(|v| {
        let at = match v.shape {
            neopets_sim::trigger::Shape::Sphere { centre, .. } => centre,
            neopets_sim::trigger::Shape::Cylinder { base, .. } => base,
            neopets_sim::trigger::Shape::Rectangle { origin, .. } => origin,
        };
        (((at[0] - hero[0]).powi(2) + (at[2] - hero[2]).powi(2)).sqrt(), v.kind, at)
    }).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("Solid volumes of {} (kinds 1, 3, 4, 7): {:?}; nearest {:?}", play.world.pack, solid_kinds, near.iter().take(3).map(|n| (n.1, n.2.map(|x| x.round()))).collect::<Vec<_>>());
    if to.is_some_and(|t| t[0].is_nan()) {
        let goal = match to.map(|t| t[1]) {
            Some(g) if g == 0.0 => play::Goal::NewNeighbour,
            Some(g) if g == 1.0 => play::Goal::Door,
            _ => play::Goal::Swap,
        };
        route = if to.is_some_and(|t| t[1] >= 2.0) {
            Vec::new()
        } else if goal == play::Goal::Door {
            // NEOPETS_TRACE_DOOR=k: the first door walked through is door k (default 0).
            let k = crate::envs::var("NEOPETS_TRACE_DOOR").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            println!("      doors of {}: {}", play.world.pack, play.world.planes.len());
            play.stand_before_door(k).map(|m| vec![m]).unwrap_or_default()
        } else {
            play.route_to(400_000, goal).unwrap_or_default()
        };
        println!("Route to a swap point: {} steps, ending at {:?}", route.len(), route.last());
    }
    // NEOPETS_TRACE_PATH="x,z;x,z;...": waypoints walked in turn along searched routes; each is
    // left once the hero has stood within 2 units of it for 30 ticks with no dialogue box up.
    // A leg may carry a third value, the height of its floor (stacked floors).
    let leg_list: Vec<([f32; 2], Option<f32>)> = crate::envs::var("NEOPETS_TRACE_PATH")
        .ok()
        .map(|v| {
            v.split(';')
                .filter_map(|w| {
                    let n: Vec<f32> = w.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                    (n.len() >= 2).then(|| ([n[0], n[1]], n.get(2).copied()))
                })
                .collect()
        })
        .unwrap_or_default();
    let mut legs: Vec<[f32; 2]> = leg_list.iter().map(|l| l.0).collect();
    let mut leg_y: Vec<Option<f32>> = leg_list.iter().map(|l| l.1).collect();
    let walk_path = !legs.is_empty();
    // NEOPETS_NEOPOINTS=n: a diagnostic starting wallet.
    if let Some(n) = crate::envs::var("NEOPETS_NEOPOINTS").ok().and_then(|v| v.parse().ok()) {
        play.state.neopoints = n;
    }
    let mut dwell = 0;
    let mut leg_pack = play.world.pack;
    let mut scene = String::new();
    let mut last_hurt = String::new();
    let mut last_mote = String::new();
    let mut last_status = String::new();
    let mut last_pet = String::new();
    let mut last_boss = String::new();
    let mut last_summon = String::new();
    let mut last_swap = String::new();
    let mut last_fx = String::new();
    let mut last_block = String::new();
    let mut moving_before: Vec<bool> = Vec::new();
    let cross_at: Vec<u64> = crate::envs::var("NEOPETS_TRACE_CROSS").unwrap_or_default().split(',').filter_map(|t| t.trim().parse().ok()).collect();
    let mut replay = debug_tools::Replay::from_env();
    let mut last_sun = String::new();
    // NEOPETS_TRACE_SPEEDRUN: the speedrun timer over the trace (speedrun.rs), with its best
    // times kept in memory only (never written): each split as it is taken.
    let mut speedrun = speedrun::Speedrun::default();
    let switch_at: Vec<u64> = crate::envs::var("NEOPETS_TRACE_SWITCH").unwrap_or_default().split(',').filter_map(|t| t.trim().parse().ok()).collect();
    let mut flags_seen = play.state.flags.clone();
    // NEOPETS_TRACE_HOLD=n: the fight trace holds the attack n ticks (default 10; 50 or more
    // releases a power attack).
    let hold: u64 = crate::envs::var("NEOPETS_TRACE_HOLD").ok().and_then(|v| v.parse().ok()).unwrap_or(10).min(240);
    let mice = crate::envs::var_os("NEOPETS_TRACE_MICE").is_some();
    let mut faerie_code = 0u8;
    // NEOPETS_TRACE_FIGHT: the boss fights begun so far, and the ticks into the one running (part 55).
    let (mut fight_no, mut fighting) = (0u32, None::<u32>);
    // NEOPETS_TRACE_PRESSES="a,b,...": attack press edges at these offsets of every 120 ticks
    // (the first held 10 ticks), for combos.
    let presses: Vec<u64> = crate::envs::var("NEOPETS_TRACE_PRESSES").unwrap_or_default().split(',').filter_map(|t| t.trim().parse().ok()).collect();
    // NEOPETS_TRACE_LEVEL="flag@tick,...": diagnostic level flags set on given ticks.
    let level_at: Vec<(u16, u64)> = crate::envs::var("NEOPETS_TRACE_LEVEL")
        .unwrap_or_default()
        .split(',')
        .filter_map(|t| {
            let (f, k) = t.trim().split_once('@')?;
            Some((f.parse().ok()?, k.parse().ok()?))
        })
        .collect();
    // NEOPETS_TRACE_ACT="stage@tick": a diagnostic TriggerActStart(stage) on the given tick.
    let act_at: Option<(i32, u64)> = crate::envs::var("NEOPETS_TRACE_ACT").ok().and_then(|v| {
        let (st, k) = v.trim().split_once('@')?;
        Some((st.parse().ok()?, k.parse().ok()?))
    });
    let mut last_pickup = String::new();
    let mut statuses_shown: Vec<usize> = Vec::new();
    // NEOPETS_TRACE_STORY=path: the story checker's goal file, run through in order (scripts/story_check.py).
    let mut story = crate::envs::var("NEOPETS_TRACE_STORY").ok().and_then(|p| story_run::StoryRun::from_file(&p));
    let mut story_order = story_run::Order::default();
    // NEOPETS_TRACE_QUIT=n: Quit's world teardown on tick n (diagnostic; the pause page's Quit).
    let mut quit_at: Option<u64> = crate::envs::var("NEOPETS_TRACE_QUIT").ok().and_then(|v| v.trim().parse().ok());
    // NEOPETS_TRACE_VOICES: the sound blocks' driver runs in the trace too (silent), and its running cues are printed.
    let mut voices = crate::envs::var_os("NEOPETS_TRACE_VOICES").map(|_| audio_view::EffectsLink::default());
    // NEOPETS_TRACE_SPREAD: (ticks, sum of helper distances to player 1, sum between helpers, pairs, ticks on the same target).
    let mut spread: (u64, f64, f64, u64, u64) = (0, 0.0, 0.0, 0, 0);
    // The added things' models and scenery copies read so far (`read_added_solids`).
    let mut added_store = added_view::AddedModels::default();
    for _ in 0..ticks {
        // A playtest ends once the bot's run is over.
        if playtest.is_some() && play.playbot_over() {
            break;
        }
        // The duel trace ends once every enemy it found has been fought (after a 600-tick
        // grace for regions to load).
        if play.ticks > 600 && play.fight_duel.as_ref().is_some_and(|d| d.done) {
            break;
        }
        // Once: the new game's tick count starts again. A game-over exit with nothing pending
        // tears the world down the same way.
        // NEOPETS_TRACE_CEILING="tick:k": the hero grabs ceiling panel k on that tick (diagnostic).
        if let Some((t, k)) = crate::envs::var("NEOPETS_TRACE_CEILING").ok().and_then(|v| Some((v.split(':').next()?.parse::<u64>().ok()?, v.split(':').nth(1)?.parse::<usize>().ok()?))) {
            if t == play.ticks {
                play.diag_ceiling(k);
            }
        }
        // NEOPETS_TRACE_CHEST="tick:group": chest group pays out with the hero at its locator; its drops every 30 ticks.
        if let Some((k, g)) = crate::envs::var("NEOPETS_TRACE_CHEST").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<usize>().ok()?))) {
            if play.ticks == k {
                play.diag_chest(g);
            }
            if play.ticks >= k && (play.ticks - k) % 30 == 0 {
                println!("DROPS {}: {}", play.ticks, play.diag_drops());
            }
        }
        // NEOPETS_TRACE_WORDS="pack:a,b,...": those module words of the pack, every 30 ticks (diagnostic).
        if let Some((pk, ws)) = crate::envs::var("NEOPETS_TRACE_WORDS").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u32>().unwrap_or(0), b.split(',').filter_map(|w| w.trim().parse::<usize>().ok()).collect::<Vec<_>>())) {
            if play.ticks % if crate::envs::var_os("NEOPETS_TRACE_WORDS_EVERY").is_some() { 1 } else { 30 } == 0 {
                println!("WORDS tick {} pack {pk}: {:?} shots {} at {:?}", play.ticks, ws.iter().map(|&w| play.state.words.get(&(pk, w as u8)).copied().unwrap_or(0)).collect::<Vec<_>>(), play.shots.slots.iter().flatten().count(), play.shots.slots.iter().flatten().map(|s| s.position.map(|v| v.round() as i32)).collect::<Vec<_>>());
            }
        }
        // NEOPETS_TRACE_PLACEDLIST=tick: on that tick, each placed effect record of the current world: its slot, its
        // definition, its place, its zone, and whether it is on and has a running spawner (diagnostic).
        if crate::envs::var("NEOPETS_TRACE_PLACEDLIST").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.ticks) {
            for line in play.diag_placed_list() {
                println!("PLACEDLIST {line}");
            }
        }
        // NEOPETS_TRACE_PLACED="pack:a-b": how many of those placed effects are active, every 100 ticks.
        if let Some((pack, range)) = crate::envs::var("NEOPETS_TRACE_PLACED").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.to_string(), b.to_string())) {
            if let (Ok(pack), Some((a, b))) = (pack.parse::<u32>(), range.split_once('-')) {
                if play.ticks % 100 == 0 {
                    let (a, b) = (a.parse().unwrap_or(0), b.parse().unwrap_or(0));
                    let (live, seen, off) = play.diag_placed_seen(pack, a, b);
                    println!("PLACED tick {} world {}: {} active, {live} of {seen} before the camera run; {}", play.ticks, play.world.pack, play.diag_placed(pack, a, b), off.join(", "));
                }
            }
        }
        // NEOPETS_TRACE_LOCMESH="tick:a-b": which walking maps hold locators a to b of the current world.
        if let Some((k, range)) = crate::envs::var("NEOPETS_TRACE_LOCMESH").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.to_string(), b.to_string())) {
            if k.parse::<u64>().ok() == Some(play.ticks) {
                if let Some((a, b)) = range.split_once('-') {
                    play.diag_locator_meshes(a.parse().unwrap_or(0), b.parse().unwrap_or(0));
                }
            }
        }
        // NEOPETS_TRACE_WILD=tick: the hero placed beside the first wild petpet on that tick; the petpets every 60 ticks.
        if let Some(k) = crate::envs::var("NEOPETS_TRACE_WILD").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
            if play.ticks == k || play.ticks % 60 == 0 {
                let tick = play.ticks;
                println!("WILD {}: {}", tick, play.diag_wild(tick == k));
            }
        }
        // NEOPETS_TRACE_PETGONE="tick[,tick...]" (part 54): the live petpet removed on those ticks, as an act start
        // removes it (SPEC-0047 Acquisition).
        if crate::envs::var("NEOPETS_TRACE_PETGONE").is_ok_and(|v| v.split(',').any(|t| t.trim().parse::<u64>().ok() == Some(play.ticks))) {
            println!("PETGONE on tick {}: the live petpet removed", play.ticks);
            play.deactivate_pet();
        }
        // NEOPETS_TRACE_CHESTDROP="tick:group": the hero dropped onto the chest's body; its state every 30 ticks.
        if let Some((k, g)) = crate::envs::var("NEOPETS_TRACE_CHESTDROP").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<usize>().ok()?))) {
            if play.ticks % 30 == 0 || play.ticks == k {
                let tick = play.ticks;
                println!("CHESTBODY {tick}: {:?}", play.diag_chest_body(g, tick == k));
            }
        }
        // NEOPETS_TRACE_CHARPARTS="name@tick" (diagnostic): on that tick, the model parts of the
        // first character of that name: vertices, program, pass, vertex alpha in tenths, the
        // texture's size and alpha range, and its pass-1 and blend words.
        if let Some((name, k)) = crate::envs::var("NEOPETS_TRACE_CHARPARTS").ok().and_then(|v| v.split_once('@').map(|(a, b)| (a.to_string(), b.trim().parse::<u64>().ok()))) {
            if k == Some(play.ticks) {
                if let Some(c) = play.characters.iter().find(|c| c.name == name) {
                    let m = &c.model;
                    for (i, q) in m.parts.iter().enumerate() {
                        let mut tenths = [0usize; 13];
                        for col in &q.colors {
                            tenths[((col[3] * 10.0) as usize).min(12)] += 1;
                        }
                        let tex = q.texture.and_then(|t| m.textures.get(t)).map(|t| { let a: Vec<u8> = t.image.rgba.chunks_exact(4).map(|p| p[3]).collect(); (t.image.width, t.image.height, a.iter().copied().min(), a.iter().copied().max()) });
                        let sums: Vec<f32> = q.weights.iter().map(|w| w[0] + w[1] + w[2]).collect();
                        // Rest-pose edge lengths (the slivers of a bad strip would show as long edges).
                        let mut edges: Vec<f32> = q.indices.chunks_exact(3).flat_map(|t| { let p = |k: u32| q.positions[k as usize]; let d = |a: [f32; 3], b: [f32; 3]| ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt(); [d(p(t[0]), p(t[1])), d(p(t[1]), p(t[2])), d(p(t[2]), p(t[0]))] }).collect();
                        edges.sort_by(|a, b| a.total_cmp(b));
                        let pc = |f: f32| edges.get(((edges.len() as f32 - 1.0) * f) as usize).copied().unwrap_or(0.0);
                        println!("CHARPART {name} {i} rest edges: median {:.3} p99 {:.3} max {:.3}, over 4x median {}", pc(0.5), pc(0.99), pc(1.0), edges.iter().filter(|&&e| e > 4.0 * pc(0.5)).count());
                        // Open edges: vertices merged by position (to 0.001), each edge counted by the
                        // triangles that use it; an edge with one triangle borders a hole or an opening.
                        let key = |k: u32| { let p = q.positions[k as usize]; [(p[0] * 1000.0).round() as i64, (p[1] * 1000.0).round() as i64, (p[2] * 1000.0).round() as i64] };
                        let mut uses: std::collections::HashMap<([i64; 3], [i64; 3]), u32> = std::collections::HashMap::new();
                        let mut degenerate = 0;
                        for t in q.indices.chunks_exact(3) {
                            let (a, b, cc) = (key(t[0]), key(t[1]), key(t[2]));
                            if a == b || b == cc || a == cc { degenerate += 1; continue; }
                            for (x, y) in [(a, b), (b, cc), (cc, a)] {
                                *uses.entry(if x < y { (x, y) } else { (y, x) }).or_insert(0) += 1;
                            }
                        }
                        let open = uses.values().filter(|&&n| n == 1).count();
                        let over = uses.values().filter(|&&n| n > 2).count();
                        println!("CHARPART {name} {i} edges {} open {open} shared by 3+ {over} degenerate triangles {degenerate}", uses.len());
                        let med = pc(0.5);
                        let long: Vec<String> = q.indices.chunks_exact(3).filter(|t| { let p = |k: u32| q.positions[k as usize]; let d = |a: [f32; 3], b: [f32; 3]| ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt(); d(p(t[0]), p(t[1])).max(d(p(t[1]), p(t[2]))).max(d(p(t[2]), p(t[0]))) > 4.0 * med }).take(24).map(|t| format!("{:?}", t)).collect();
                        println!("CHARPART {name} {i} long triangles: {}", long.join(" "));
                        // The current pose, skinned on the CPU (v' = sum of w_k S_k v): edges stretched
                        // to more than twice their rest length.
                        let skin = c.anim.skin_matrices();
                        let posed: Vec<[f32; 3]> = q.positions.iter().enumerate().map(|(v, &p)| {
                            let (w, b) = (q.weights.get(v).copied().unwrap_or([1.0, 0.0, 0.0]), q.bones.get(v).copied().unwrap_or([0; 3]));
                            let mut out = [0.0f32; 3];
                            for k in 0..3 {
                                let m = skin.get(b[k] as usize).copied().unwrap_or(neopets_data::anim::Affine::IDENTITY);
                                let r = m.apply(p);
                                for j in 0..3 { out[j] += w[k] * r[j]; }
                            }
                            out
                        }).collect();
                        let d = |a: [f32; 3], b: [f32; 3]| ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt();
                        let mut stretched = 0;
                        let mut worst = 0.0f32;
                        for t in q.indices.chunks_exact(3) {
                            for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                                let (r, p2) = (d(q.positions[x as usize], q.positions[y as usize]), d(posed[x as usize], posed[y as usize]));
                                if p2 > 2.0 * r.max(0.05) { stretched += 1; worst = worst.max(p2 / r.max(0.05)); }
                            }
                        }
                        println!("CHARPART {name} {i} posed: {stretched} edges over twice their rest length (worst x{worst:.1}) of {}", q.indices.len());
                        // Blended vertices (more than one weight above 0.01), and the stretched-edge
                        // count under each pairing of the three weights with the three bone slots.
                        let blended = q.weights.iter().filter(|w| w.iter().filter(|&&x| x > 0.01).count() > 1).count();
                        let perms: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
                        let counts: Vec<String> = perms.iter().map(|pm| {
                            let pos: Vec<[f32; 3]> = q.positions.iter().enumerate().map(|(v, &p)| {
                                let (w, b) = (q.weights.get(v).copied().unwrap_or([1.0, 0.0, 0.0]), q.bones.get(v).copied().unwrap_or([0; 3]));
                                let mut out = [0.0f32; 3];
                                for k in 0..3 {
                                    let m = skin.get(b[pm[k]] as usize).copied().unwrap_or(neopets_data::anim::Affine::IDENTITY);
                                    let r = m.apply(p);
                                    for j in 0..3 { out[j] += w[k] * r[j]; }
                                }
                                out
                            }).collect();
                            let n = q.indices.chunks_exact(3).map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])].iter().filter(|&&(x, y)| d(pos[x as usize], pos[y as usize]) > 2.0 * d(q.positions[x as usize], q.positions[y as usize]).max(0.05)).count()).sum::<usize>();
                            format!("{pm:?}:{n}")
                        }).collect();
                        println!("CHARPART {name} {i} blended vertices {blended} of {}; stretched by pairing {}", q.positions.len(), counts.join(" "));
                        // The bones of the stretched edges' vertices, and each skin matrix's column
                        // lengths (a scale other than 1 would show here).
                        let mut hit: std::collections::BTreeMap<u16, usize> = std::collections::BTreeMap::new();
                        for t in q.indices.chunks_exact(3) {
                            for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                                let (r, p2) = (d(q.positions[x as usize], q.positions[y as usize]), d(posed[x as usize], posed[y as usize]));
                                if p2 > 2.0 * r.max(0.05) {
                                    for v in [x, y] {
                                        let (w, b) = (q.weights[v as usize], q.bones[v as usize]);
                                        for k in 0..3 { if w[k] > 0.01 { *hit.entry(b[k]).or_insert(0) += 1; } }
                                    }
                                }
                            }
                        }
                        let scale: Vec<String> = skin.iter().enumerate().filter(|(_, m)| m.cols.iter().any(|c| ((c[0]*c[0] + c[1]*c[1] + c[2]*c[2]).sqrt() - 1.0).abs() > 0.05)).map(|(k, m)| format!("{k}:{:.2}/{:.2}/{:.2}", (m.cols[0][0].powi(2) + m.cols[0][1].powi(2) + m.cols[0][2].powi(2)).sqrt(), (m.cols[1][0].powi(2) + m.cols[1][1].powi(2) + m.cols[1][2].powi(2)).sqrt(), (m.cols[2][0].powi(2) + m.cols[2][1].powi(2) + m.cols[2][2].powi(2)).sqrt())).collect();
                        println!("CHARPART {name} {i} stretched bones {hit:?} | scaled skin matrices {}", scale.join(" "));
                        if i == 0 { println!("CHARPART {name} rig: {:?}", c.anim.rig_check()); }
                        if i == 0 { for line in c.anim.clip_offsets(&[1, 3, 4, 5, 10]) { println!("CHARPART {name} offsets {line}"); } }
                        if i == 0 { println!("CHARPART {name} clip {:?} bone lengths changed: {:?}", c.anim.clip_state(), c.anim.bone_lengths().iter().map(|(j, r, p)| format!("{j}:{r:.2}->{p:.2}")).collect::<Vec<_>>()); }
                        let off = sums.iter().filter(|&&x| (x - 1.0).abs() > 0.02).count();
                        let (wmin, wmax) = sums.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
                        let bmax = q.bones.iter().flat_map(|b| b.iter().copied()).max();
                        let tex_mean = q.texture.and_then(|t| m.textures.get(t)).map(|t| { let n = (t.image.rgba.len() / 4).max(1) as u64; let mut sum = [0u64; 3]; for p in t.image.rgba.chunks_exact(4) { for k in 0..3 { sum[k] += p[k] as u64; } } (q.texture, sum.map(|v| v / n)) });
                        let colour_mean = { let n = q.colors.len().max(1) as f32; q.colors.iter().fold([0.0f32; 3], |a, c| [a[0] + c[0] / n, a[1] + c[1] / n, a[2] + c[2] / n]) };
                        println!("CHARPART {name} {i}: layers {:#x} texture mean {tex_mean:?} vertex colour mean {colour_mean:.2?} colour slot {} slot colour {:.2?}", q.layers, q.colour_slot, c.slots.get(q.colour_slot as usize));
                        println!("CHARPART {name} {i}: verts {} tris {} layout {:?} program {:?} pass {} alpha {:?} pass1 {} lit {} env {} vertex alpha tenths {tenths:?} tex {:?} weights {} sum {wmin:.3}..{wmax:.3} off {off} bone max {bmax:?} of {} rig bones", q.positions.len(), q.indices.len() / 3, q.layout, q.program, q.pass, q.alpha, q.pass1.is_some(), q.lit, q.env_map, tex, q.weights.len(), c.anim.bone_frames().len());
                    }
                }
            }
        }
        // NEOPETS_TRACE_MODELS=tick: on that tick the live items with no model, and each named character's model parts.
        if crate::envs::var("NEOPETS_TRACE_MODELS").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.ticks) {
            let mut boot = None;
            let mut ids: Vec<(u32, u16)> = play.pools.iter().flat_map(|(&pk, pool)| pool.slots.iter().flatten().map(move |it| (pk, it.id))).collect();
            ids.extend([151u16, 154, 174].map(|id| (play.world.pack, id)));
            ids.sort_unstable();
            ids.dedup();
            for (pk, id) in ids {
                let parts = item_model(&mut archive.disc, &archive.index, &mut boot, id as u32, pk).ok().flatten().map(|m| m.parts.len());
                println!("MODEL item {id} of {pk}: parts {parts:?}");
            }
            let mut seen = std::collections::HashSet::new();
            for c in &play.characters {
                if seen.insert(c.name.clone()) {
                    println!("MODEL {:?}: attachment slots {:?}", c.name, c.model.attachments.iter().map(|(k, _)| *k).collect::<Vec<_>>());
                }
            }
        }
        // NEOPETS_TRACE_TEXDUMP=tick: on that tick each current-world character model's decoded textures as PNGs in
        // private/shots/texdump (diagnostic: a character drawn in the wrong colours, user report 416).
        if crate::envs::var("NEOPETS_TRACE_TEXDUMP").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.ticks) {
            let dir = std::path::Path::new("private/shots/texdump");
            let _ = std::fs::create_dir_all(dir);
            let mut seen = std::collections::HashSet::new();
            for c in play.characters.iter().filter(|c| c.pack == play.world.pack) {
                if !seen.insert(c.id) {
                    continue;
                }
                for (i, t) in c.model.textures.iter().enumerate() {
                    if let Ok(png) = neopets_data::png::encode_rgba(t.image.width, t.image.height, &t.image.rgba) {
                        let _ = std::fs::write(dir.join(format!("c{}-e{:?}-t{i}.png", c.id, c.entity)), png);
                    }
                }
                println!("TEXDUMP {:?} (id {}, entity {:?}): {} textures", c.name, c.id, c.entity, c.model.textures.len());
            }
        }
        // NEOPETS_TRACE_OWNED="tick:x,z,r,top": the object-owned ground patches near (x, z) (diagnostic).
        if let Some((k, n)) = crate::envs::var("NEOPETS_TRACE_OWNED").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().unwrap_or(0), b.split(',').filter_map(|s| s.trim().parse::<f32>().ok()).collect::<Vec<_>>())) {
            if k == play.ticks && n.len() == 4 {
                play.diag_owned(n[0], n[1], n[2], n[3]);
            }
        }
        // NEOPETS_TRACE_RAILS=x,y,z: every ladder's grab distances from that point, on tick 10.
        if play.ticks == 10 {
            if let Some(at) = crate::envs::var("NEOPETS_TRACE_RAILS").ok().and_then(|v| { let n: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect(); (n.len() == 3).then(|| [n[0], n[1], n[2]]) }) {
                play.diag_rails(at);
            }
        }
        // NEOPETS_TRACE_HEROCLIP=n: the hero's state, clip and its progress every n ticks.
        if crate::envs::var("NEOPETS_TRACE_HEROCLIP").ok().and_then(|v| v.trim().parse::<u64>().ok()).is_some_and(|n| n > 0 && play.ticks % n == 0) {
            let c = play.player.hero.clip_state();
            println!("HEROCLIP {} state {} action {} progress {:.3} drawn {}", play.ticks, play.player.loco.state, c.action, c.progress, play.player.weapon_drawn);
        }
        // NEOPETS_TRACE_EYE=n: the camera every n ticks.
        if crate::envs::var("NEOPETS_TRACE_EYE").ok().and_then(|v| v.trim().parse::<u64>().ok()).is_some_and(|n| play.ticks % n == 0) {
            let h = play.player.loco.position();
            println!("EYE {} pack {} hero {:.2},{:.2},{:.2} state {} facing {:.2},{:.2} eye {:.2},{:.2},{:.2} focus {:.2},{:.2},{:.2} polar {:?} recentre {:?} stuck {} scene {}", play.ticks, play.world.pack, h[0], h[1], h[2], play.player.loco.state, play.player.loco.facing[0], play.player.loco.facing[2], play.player.camera.eye[0], play.player.camera.eye[1], play.player.camera.eye[2], play.player.camera.focus[0], play.player.camera.focus[1], play.player.camera.focus[2], play.player.camera.current, play.player.camera.last_recentre, play.player.camera.eye_state.stuck, play.scene_camera());
            // A scripted camera's own view: its eye and where it looks (report 246).
            if play.scene_camera() {
                let (e, f, ..) = play.view();
                println!("SCENEVIEW {} eye {:.2},{:.2},{:.2} along {:.3},{:.3},{:.3}", play.ticks, e[0], e[1], e[2], f[0], f[1], f[2]);
            }
            if play.ticks % 500 == 0 {
                println!("FRONTPICKS {} {}", play.ticks, play.player.camera.front_picks);
            }
            if crate::envs::var_os("NEOPETS_TRACE_EYE_LINE").is_some() {
                println!("EYELINE {} {}", play.ticks, play.debug_eye_line());
            }
        }
        // NEOPETS_DEV_OBJEND="tick:a,b": as in the window, in the trace (diagnostic).
        if let Some((k, objs)) = crate::envs::var("NEOPETS_DEV_OBJEND").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().unwrap_or(0), b.split(',').filter_map(|s| s.trim().parse::<usize>().ok()).collect::<Vec<_>>())) {
            if k == play.ticks {
                let acts: Vec<neopets_sim::level::Action> = objs.into_iter().map(|obj| neopets_sim::level::Action::InitObjOn { obj, end: true }).collect();
                play.apply(&acts);
            }
        }
        // NEOPETS_TRACE_OBJS="tick:a-b": placed objects a to b on that tick.
        if let Some((k, a, b)) = crate::envs::var("NEOPETS_TRACE_OBJS").ok().and_then(|v| { let (k, r) = v.split_once(':')?; let (a, b) = r.split_once('-')?; Some((k.trim().parse::<u64>().ok()?, a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?)) }) {
            if play.ticks == k {
                play.diag_objects(a, b);
                println!("OBJECT SOLIDS {}", play.debug_object_solids());
            }
        }
        // NEOPETS_TRACE_BREAKLIST=tick: every breakable's state on that tick.
        if crate::envs::var("NEOPETS_TRACE_BREAKLIST").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.ticks) {
            play.diag_breakables();
        }
        // NEOPETS_TRACE_CATCH=tick: the hero stood beside the first Miamouse on that tick; its carry state every 60 ticks.
        if let Some(k) = crate::envs::var("NEOPETS_TRACE_CATCH").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
            if play.ticks == k {
                play.diag_catch();
            }
            if play.ticks % 60 == 0 {
                println!("CATCH {}: {}", play.ticks, play.debug_carry());
            }
        }
        // NEOPETS_TRACE_SUN: the sun's direction whenever it or the world changes.
        if crate::envs::var_os("NEOPETS_TRACE_SUN").is_some() {
            let now = format!("world {} lights {} sun {:?}", play.world.pack, play.world.lights.len(), play.sun_direction());
            if last_sun != now {
                println!("SUN tick {}: {now}", play.ticks);
                last_sun = now;
            }
        }
        if crate::envs::var_os("NEOPETS_TRACE_SPEEDRUN").is_some() {
            let before = speedrun.run.as_ref().map_or(0, |r| r.splits.len());
            let started = speedrun.run.is_some();
            speedrun::advance(&mut speedrun, &play, true, true, false, 0.0, true);
            if !started && speedrun.run.is_some() {
                let rows: Vec<String> = speedrun.quest_rows().iter().take(crate::envs::var("NEOPETS_TRACE_SPEEDRUN").ok().and_then(|v| v.parse().ok()).unwrap_or(8)).map(|(t, f)| format!("{t} {f:?}")).collect();
                println!("SPEEDRUN tick {}: run started, {} quests, first {}", play.ticks, speedrun.quest_rows().len(), rows.join(" | "));
            }
            if let Some(r) = speedrun.run.as_ref() {
                if r.splits.len() < before {
                    println!("SPEEDRUN tick {}: a new run (the game state was replaced)", play.ticks);
                }
                for sp in r.splits.get(before..).unwrap_or(&r.splits[..]) {
                    println!("SPEEDRUN tick {}: split \"{}\" at {} (clock {})", play.ticks, sp.name, speedrun::clock(sp.time), speedrun::clock(r.elapsed));
                }
            }
        }
        // NEOPETS_TRACE_SETFLAG="tick:flag[,tick:flag...]": a story flag set on those ticks.
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_SETFLAG") {
            for g in v.split(',') {
                let n: Vec<u64> = g.split(':').filter_map(|x| x.trim().parse().ok()).collect();
                if let [t, flag] = n[..] {
                    if t == play.ticks {
                        play.state.set(flag as u16, true);
                    }
                }
            }
        }
        // NEOPETS_TRACE_GIVE="tick:id:n[,tick:id:n...]": the party add on those ticks.
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_GIVE") {
            for g in v.split(',') {
                let n: Vec<i64> = g.split(':').filter_map(|x| x.trim().parse().ok()).collect();
                if let [t, id, count] = n[..] {
                    if t as u64 == play.ticks {
                        play.diag_give(id as u16, count as i32);
                    }
                }
            }
        }
        // NEOPETS_TRACE_USE="tick:id[,tick:id...]": the item use step on those ticks.
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_USE") {
            for g in v.split(',') {
                let n: Vec<u64> = g.split(':').filter_map(|x| x.trim().parse().ok()).collect();
                if let [t, id] = n[..] {
                    if t == play.ticks {
                        play.diag_use(id as u16);
                    }
                }
            }
        }
        // NEOPETS_TRACE_CASTERS: the characters casting a shadow on tick 1000.
        if crate::envs::var_os("NEOPETS_TRACE_CASTERS").is_some() && play.ticks == 1000 {
            println!("CASTERS {:?}", play.diag_casters());
        }
        // NEOPETS_TRACE_ROUTINES: every pack and entity with a talk routine (for a check against the specs).
        if crate::envs::var_os("NEOPETS_TRACE_ROUTINES").is_some() && play.ticks == 1 {
            for pack in 600..1500u32 {
                let v: Vec<usize> = (0..256).filter(|&e| neopets_sim::level::proximity_routine(pack, e).is_some()).collect();
                if !v.is_empty() {
                    println!("ROUTINES {pack} {v:?}");
                }
            }
        }
        // NEOPETS_TRACE_INITS: the triggers each pack's Init registers, with no flags and with all set.
        if crate::envs::var_os("NEOPETS_TRACE_INITS").is_some() && play.ticks == 1 {
            for pack in 600..1500u32 {
                let mut got = std::collections::BTreeSet::new();
                for all in [false, true] {
                    let mut st = neopets_sim::level::GameState::default();
                    if all {
                        for f in 0..800 {
                            st.set(f, true);
                        }
                    }
                    for a in neopets_sim::level::on_init(pack, &mut st) {
                        if let neopets_sim::level::Action::RegisterTrigger { index, .. } = a {
                            got.insert(index);
                        }
                    }
                }
                println!("INITS {pack} {got:?}");
            }
        }
        // NEOPETS_TRACE_STATUPS: the items the stat-up rule accepts.
        if crate::envs::var_os("NEOPETS_TRACE_STATUPS").is_some() && play.ticks == 1 {
            println!("STATUPS {:?}", play.stat_up_list());
        }
        // NEOPETS_TRACE_NPCWALK="n": the townsfolk walking audit's report on tick n.
        if crate::envs::var("NEOPETS_TRACE_NPCWALK").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.ticks) {
            play.npc_audit_report();
        }
        // NEOPETS_TRACE_SPAWN="tick:region:ordinal;...": the developer menu's character spawn on those ticks.
        for e in crate::envs::var("NEOPETS_TRACE_SPAWN").unwrap_or_default().split(';') {
            let mut it = e.split(':').filter_map(|v| v.trim().parse::<u64>().ok());
            if let (Some(t), Some(r), Some(o)) = (it.next(), it.next(), it.next()) {
                if t == play.ticks {
                    play.dev_spawn(r as u32, o as usize);
                }
            }
        }
        // NEOPETS_TRACE_KILL="n[,n...]": the developer menu's enemy defeat on those ticks.
        // NEOPETS_DEV_KILL_ENTITY="tick:e,e,...": those entities of the current world killed on that tick (diagnostic).
        if let Some((k, list)) = crate::envs::var("NEOPETS_DEV_KILL_ENTITY").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().unwrap_or(0), b.split(',').filter_map(|s| s.trim().parse::<usize>().ok()).collect::<Vec<_>>())) {
            if k == play.ticks {
                let (tick, n) = (play.ticks, play.dev_kill_entities(&list));
                println!("      developer kill of entities {list:?} on tick {tick}: {n} hit");
            }
        }
        if crate::envs::var("NEOPETS_TRACE_KILL").is_ok_and(|v| v.split(',').any(|t| t.trim().parse::<u64>().ok() == Some(play.ticks))) {
            let pk = play.world.pack;
            let alive: Vec<(String, bool)> = play.characters.iter().filter(|c| c.pack == pk && c.enemy.as_ref().is_some_and(|e| !e.dead)).map(|c| (c.name.clone(), c.inactive)).collect();
            println!("      enemies before (name, inactive): {alive:?}");
            let n = play.dev_kill_enemies();
            println!("      developer kill on tick {}: {n} enemies hit", play.ticks);
        }
        // NEOPETS_TRACE_RIG=Name: that character's main joint translations on tick 30.
        if play.ticks == 30 {
            if let Ok(name) = crate::envs::var("NEOPETS_TRACE_RIG") {
                if let Some(c) = play.characters.iter().find(|c| c.name == name) {
                    for (i, p, t, r) in c.anim.main_translations() {
                        println!("      {name} joint {i} parent {p:?}: sampled {t:?} rest {r:?}");
                    }
                }
            }
        }
        // NEOPETS_TRACE_BEND: every 20 ticks, the current world's most tilted bush (its up y and
        // position) and how many are tilted; on tick 1 the first bush positions.
        if crate::envs::var_os("NEOPETS_TRACE_BEND").is_some() {
            let bushes: Vec<([f32; 3], [f32; 3])> = play.foliage.get(&play.world.pack).into_iter().flatten().flat_map(|p| p.plants.iter().zip(&p.bushes).map(|(q, b)| (q.position, b.up))).collect();
            if play.ticks == 1 {
                let hero = play.player.loco.position();
                let mut near: Vec<_> = bushes.iter().map(|(q, _)| (((q[0] - hero[0]).hypot(q[2] - hero[2])), *q)).collect();
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
                println!("      bushes {} nearest {:?}", bushes.len(), &near[..near.len().min(3)]);
            }
            if play.ticks % 20 == 0 {
                let tilted = bushes.iter().filter(|(_, u)| u[1] < 0.999).count();
                if let Some((q, u)) = bushes.iter().min_by(|a, b| a.1[1].total_cmp(&b.1[1])) {
                    println!("      bend tick {}: {tilted} tilted, most {:.3} at {:.0},{:.0}", play.ticks, u[1], q[0], q[2]);
                }
            }
        }
        // NEOPETS_TRACE_DEFENCE: on tick 60, each enemy's defence words (SPEC-0038 0xE0 to 0x10C).
        if play.ticks == 60 && crate::envs::var_os("NEOPETS_TRACE_DEFENCE").is_some() {
            for c in play.characters.iter().filter(|c| c.enemy.is_some()) {
                let d = c.enemy.as_ref().unwrap().p.defence;
                println!("      defence {} (pack {}): {d:?}", c.name, c.pack);
            }
        }
        // NEOPETS_TRACE_BREAK: on tick 60 the current world's breakables (count, kinds of
        // volume, the nearest three) and its switch groups.
        // NEOPETS_TRACE_NPCBLOCK=n: on tick n block 0 is moved onto the first walking character.
        if crate::envs::var("NEOPETS_TRACE_NPCBLOCK").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.ticks) {
            println!("      block 0 moved onto character {:?} on tick {}", play.block_onto_npc(), play.ticks);
        }
        // NEOPETS_TRACE_BLOCK on tick 5: the current world's blocks and the volumes blocks fire.
        // NEOPETS_TRACE_LEDGES: on tick 5 the jump-to-ledge candidates of the world, and each
        // ledge-state tick (diagnostic).
        if play.ticks == 5 && crate::envs::var_os("NEOPETS_TRACE_LEDGES").is_some() {
            for line in play.ledge_survey() {
                println!("      {line}");
            }
            for (k, l) in play.world.grab_lines.iter().enumerate() {
                println!("      grab line {k}: A {:?} B {:?} L {} r {} mask {}", l.a, l.b(), l.length, l.radius, l.mask);
                let hs: Vec<String> = (0..=30).step_by(3).map(|s| {
                    let q: [f32; 3] = std::array::from_fn(|i| l.a[i] + s as f32 * l.u[i]);
                    let off = [-l.u[2], 0.0, l.u[0]];
                    let g = |d: f32| play.world.ground_at(q[0] + d * off[0], q[2] + d * off[2], q[1]).map_or("-".to_string(), |h| format!("{:.1}", q[1] - h));
                    format!("s{s}:{}/{}/{}", g(-3.0), g(0.0), g(3.0))
                }).collect();
                println!("        line height above ground (left/under/right): {}", hs.join(" "));
            }
            for (k, r) in play.world.rails.iter().enumerate() {
                println!("      rail {k}: normal {:?} u {:?} v {:?} lu {} lv {}", r.normal, r.u, r.v, r.lu, r.lv);
            }
        }
        if play.ticks == 5 && crate::envs::var_os("NEOPETS_TRACE_BLOCK").is_some() {
            for line in play.block_survey() {
                println!("      {line}");
            }
        }
        // NEOPETS_TRACE_BLOCK: each block's centre when a move ends, at full precision.
        if crate::envs::var_os("NEOPETS_TRACE_BLOCK").is_some() {
            let now: Vec<bool> = play.world.blocks.iter().map(|b| b.moving).collect();
            for (k, b) in play.world.blocks.iter().enumerate() {
                if moving_before.get(k) == Some(&true) && !b.moving {
                    println!("      block {k} rests at ({:.4}, {:.4}) on tick {}", b.position[0], b.position[2], play.ticks);
                }
            }
            moving_before = now;
        }
        // NEOPETS_TRACE_BLOCK: the hero's block state and the held block whenever they change.
        if crate::envs::var_os("NEOPETS_TRACE_BLOCK").is_some() {
            let now = play.block_trace();
            if now != last_block {
                println!("      tick {}: {now}", play.ticks);
                last_block = now;
            }
        }
        if play.ticks == 60 && crate::envs::var_os("NEOPETS_TRACE_BREAK").is_some() {
            let hero = play.player.loco.position();
            let mut near: Vec<(f32, usize, [f32; 3], Option<u8>, i32)> = play.world.breakables.iter().enumerate().map(|(i, b)| { let p = b.position(); (((p[0] - hero[0]).powi(2) + (p[2] - hero[2]).powi(2)).sqrt(), i, p, b.volume.map(|v| v.kind), b.state) }).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("      breakables {} (meshes {}), nearest {:?}", play.world.breakables.len(), play.world.breakables.iter().filter(|b| b.mesh.is_some()).count(), &near[..near.len().min(3)]);
            // The switch groups (kind 4): each member with its position and state.
            for (gi, g) in play.world.groups.iter().enumerate().filter(|(_, g)| g.kind == 4) {
                let members: Vec<(i32, [f32; 3], i32)> = g.breakables.iter().map(|&m| (m, usize::try_from(m).ok().and_then(|m| play.world.breakables.get(m)).map_or([0.0; 3], |b| b.position()), usize::try_from(m).ok().and_then(|m| play.world.breakables.get(m)).map_or(-1, |b| b.state))).collect();
                println!("      switch group {gi}: {members:?}");
                for &m in &g.breakables {
                    if let Some(v) = usize::try_from(m).ok().and_then(|m| play.world.breakables.get(m)).and_then(|b| b.volume) {
                        println!("        member {m} volume kind {} centre {:?} axes {:?} extents {:?} radius {} height {}", v.kind, v.centre, v.axes, v.extents, v.radius, v.height);
                    }
                }
            }
        }
        // NEOPETS_TRACE_DROP=n: the developer menu's coin drop (with item 160) on tick n.
        if crate::envs::var_os("NEOPETS_TRACE_POOL").is_some() && play.ticks % 20 == 0 {
            let live: Vec<String> = play.pools.get(&play.world.pack).map(|p| p.slots.iter().flatten().map(|it| format!("{}:{:.1}/{:.1}", it.id, it.age, it.lifetime)).collect()).unwrap_or_default();
            println!("      pool on tick {} (hero state {} dialogue {}): {}", play.ticks, play.player.loco.state, play.dialogue_open, live.join(" "));
        }
        // NEOPETS_TRACE_DROP_ITEM=id picks the item; NEOPETS_TRACE_DROP takes a list of ticks.
        if crate::envs::var("NEOPETS_TRACE_DROP").unwrap_or_default().split(',').filter_map(|t| t.trim().parse::<u64>().ok()).any(|k| k == play.ticks) {
            let id = crate::envs::var("NEOPETS_TRACE_DROP_ITEM").ok().and_then(|v| v.parse().ok()).unwrap_or(160);
            // NEOPETS_TRACE_DROP_AHEAD=d: that far ahead of the hero (default 6).
            let ahead = crate::envs::var("NEOPETS_TRACE_DROP_AHEAD").ok().and_then(|v| v.parse().ok()).unwrap_or(6.0);
            let n = play.dev_drop(id, ahead);
            println!("      developer drop on tick {}: {n} world items", play.ticks);
        }
        if quit_at.is_some_and(|k| k == play.ticks) || std::mem::take(&mut play.teardown_wanted) {
            quit_at = None;
            let held = |p: &play::Play| (p.world.pack, p.hero_index, p.player.hero_hp, p.state.flags.len(), p.state.neopoints, p.snapshot.is_some(), p.characters.len(), p.generation);
            println!("      Quit on tick {}: before (world, hero, hp, flags, NP, snapshot, characters, game) {:?}", play.ticks, held(&play));
            match new_game(&mut archive.disc, &archive.index, &play) {
                Ok(new) => {
                    play = new;
                    if let Ok(second) = archive.disc.reopen() {
                        streamer = Streamer::start(second, archive.index.clone(), play.boot.clone());
                    }
                    println!("      after {:?}; {}", held(&play), play.status());
                }
                Err(e) => println!("      Quit teardown failed: {e}"),
            }
        }
        if let Some(run) = story.as_mut() {
            story_order = run.step(&mut play);
            if story_order.finished {
                println!("STORY finished on tick {}, world {}", play.ticks, play.world.pack);
                break;
            }
            if let Some(pack) = story_order.warp {
                match warp(&mut archive.disc, &archive.index, &play, pack) {
                    Ok(new) => {
                        play = new;
                        if let Ok(second) = archive.disc.reopen() {
                            streamer = Streamer::start(second, archive.index.clone(), play.boot.clone());
                        }
                    }
                    Err(e) => println!("STORY warp to {pack} failed: {e}"),
                }
            }
        }
        // The trace waits for region loads (characters) before the next tick, up to a minute,
        // so that runs do not depend on the loader's speed.
        let waited = std::time::Instant::now();
        while streamer.regions_out > 0 && waited.elapsed().as_secs() < 60 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            for line in streamer.pump(&mut play) {
                println!("      {line}");
            }
        }
        // `--trace-to x,z` steers the stick toward a point through the camera's rows; without
        // one the stick is held forward at 0.7, or left centred with NEOPETS_TRACE_STAND.
        let (mut forward, mut side) = (if crate::envs::var_os("NEOPETS_TRACE_STAND").is_some() && !story_order.walk { 0.0 } else { 0.7 }, 0.0);
        // After a swap along a `swap` route, go on to a cell that names a new neighbour.
        if play.swaps > 0 && to.is_some_and(|t| t[1].is_nan()) && route.len() <= 1 && !rerouted {
            rerouted = true;
            route = play.route_to(400_000, play::Goal::NewNeighbour).unwrap_or_default();
            println!("      rerouted on tick {} toward a new neighbour: {} steps", play.ticks, route.len());
        }
        if walk_path && play.job_pack().is_none() {
            // Arriving in another world ends the leg that led there (a door).
            if play.world.pack != leg_pack {
                leg_pack = play.world.pack;
                if legs.len() > 1 {
                    legs.remove(0);
                    if !leg_y.is_empty() {
                        leg_y.remove(0);
                    }
                }
                route.clear();
                println!("      waypoint left with the world on tick {}; {} left", play.ticks, legs.len() - 1);
            }
            let p = play.player.loco.position();
            if route.is_empty() && legs.len() > 1 {
                route = match leg_y.first().copied().flatten() {
                    Some(y) => play.route_to(200_000, play::Goal::PointAt([legs[0][0], legs[0][1], y])),
                    None => play.route_to(200_000, play::Goal::Point(legs[0])),
                }
                .unwrap_or_default();
                route.push(legs[0]);
            }
            while route.len() > 1 && (route[0][0] - p[0]).powi(2) + (route[0][1] - p[2]).powi(2) < 4.0 {
                route.remove(0);
            }
            let near = route.len() == 1 && (route[0][0] - p[0]).powi(2) + (route[0][1] - p[2]).powi(2) < 4.0;
            dwell = if near && !play.dialogue_open { dwell + 1 } else { 0 };
            if dwell >= 30 && legs.len() > 1 {
                dwell = 0;
                legs.remove(0);
                if !leg_y.is_empty() {
                    leg_y.remove(0);
                }
                route.clear();
                println!("      waypoint reached on tick {}; {} left", play.ticks, legs.len() - 1);
            }
            if route.is_empty() {
                route.push(legs[0]);
            }
        }
        while !walk_path && route.len() > 1 && {
            let p = play.player.loco.position();
            (route[0][0] - p[0]).powi(2) + (route[0][1] - p[2]).powi(2) < 4.0
        } {
            route.remove(0);
        }
        // NEOPETS_TRACE_FOLLOW=<name>: keep within 4.5 units of the character with that name.
        if let Ok(name) = crate::envs::var("NEOPETS_TRACE_FOLLOW") {
            // The name "wild" follows the first wild petpet, to within 3 units.
            let wild = name == "wild";
            if let Some(c) = play.characters.iter().find(|c| (c.name == name || wild && c.wild.is_some()) && c.pack == play.world.pack) {
                let p = play.player.loco.position();
                let t = [c.position[0], c.position[2]];
                if (t[0] - p[0]).hypot(t[1] - p[2]) <= if wild { 3.0 } else { 4.5 } {
                    route.clear();
                } else if route.last().is_none_or(|r| (r[0] - t[0]).hypot(r[1] - t[1]) > 4.0) {
                    // A searched route to the character, refreshed when it has moved on.
                    // NEOPETS_TRACE_Y=y: the target is on the floor near that height.
                    let goal = match crate::envs::var("NEOPETS_TRACE_Y").ok().and_then(|v| v.parse::<f32>().ok()) {
                        Some(y) => play::Goal::PointAt([t[0], t[1], y]),
                        None => play::Goal::Point(t),
                    };
                    route = play.route_to(200_000, goal).unwrap_or_default();
                    println!("      following {name} at {:?}: {} route steps", c.position, route.len());
                    route.push(t);
                }
            }
        }
        let herd = to.is_some_and(|t| t[1] == 2.0);
        if let Some((st, k)) = act_at.filter(|&(_, k)| play.ticks == k) {
            let before = (play.state.neopoints, play.state.items.len());
            play.act_start(st);
            let mut kit: Vec<(u16, u32)> = play.state.items.iter().map(|(&i, &n)| (i, n)).collect();
            kit.sort();
            println!("      diagnostic: act start {st} on tick {k}: hero {}, NP {} -> {}, party {} -> {kit:?}, stash {} items and {} NP", play.hero_index, before.0, play.state.neopoints, before.1, play.state.stash.len(), play.state.stash_neopoints);
        }
        for &(f, k) in &level_at {
            if play.ticks == k {
                play.state.set_level(f, true);
                println!("      diagnostic: level flag {f} set on tick {k}");
            }
        }
        // NEOPETS_TRACE_WARP="tick:x,z,y": the hero placed on the ground found below y at (x, z)
        // on that tick, facing kept (diagnostic: reaching ground that is drawn only later).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_WARP") {
            if let Some((t, p)) = v.split_once(':') {
                let n: Vec<f32> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if t.trim().parse::<u64>().ok() == Some(play.ticks) && n.len() == 3 {
                    let y = play.world.ground_at(n[0], n[1], n[2]).unwrap_or(n[2]);
                    let f = play.player.loco.facing;
                    play.player.loco.teleport([n[0], y, n[1]], f);
                    println!("      hero warped to ({:.2}, {y:.2}, {:.2}) on tick {}", n[0], n[1], play.ticks);
                }
            }
        }
        // NEOPETS_TRACE_WALKTO="tick:x,z" (diagnostic): on that tick the hero starts the scripted
        // stick walk toward (x, z), so a wall in the way is met head on (the user's report 279).
        if let Some((k, p)) = crate::envs::var("NEOPETS_TRACE_WALKTO").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(k, p)| Some((k.trim().parse::<u64>().ok()?, p.split_once(',')?))) {
            if let (true, Ok(x), Ok(z)) = (k == play.ticks, p.0.trim().parse::<f32>(), p.1.trim().parse::<f32>()) {
                let y = play.player.loco.position()[1];
                play.hero_walk = Some(([x, y, z], None, f32::MAX));
            }
        }
        // NEOPETS_TRACE_NEARBOSS=d (diagnostic): every tick the hero's x and z are put d units from
        // the primary Gelert Assassin along the line between them, facing it; the hero's state is
        // kept, so swings run on (the user's report 281: swings in its slip).
        if let Some(d) = crate::envs::var("NEOPETS_TRACE_NEARBOSS").ok().and_then(|v| v.trim().parse::<f32>().ok()) {
            let h = play.player.loco.position();
            let pack = play.world.pack;
            if let Some(b) = play.characters.iter().find(|c| c.pack == pack && !c.inactive && c.gelert.as_ref().is_some_and(|g| !g.clone)).map(|c| c.position) {
                let (dx, dz) = (h[0] - b[0], h[2] - b[2]);
                let l = dx.hypot(dz).max(1e-3);
                play.player.loco.body.position[0] = b[0] + dx / l * d;
                play.player.loco.body.position[2] = b[2] + dz / l * d;
                play.player.loco.facing = [-dx / l, 0.0, -dz / l];
                play.player.loco.target = play.player.loco.facing;
            }
        }
        // NEOPETS_BOSS_HP="tick:hp;tick:hp": every boss of the current world set to that health on
        // that tick (diagnostic: reaching the health stages of a fight).
        if let Ok(v) = crate::envs::var("NEOPETS_BOSS_HP") {
            for e in v.split(';') {
                let Some((t, h)) = e.split_once(':') else { continue };
                if let (Ok(t), Ok(h)) = (t.trim().parse::<u64>(), h.trim().parse::<i32>()) {
                    if t == play.ticks {
                        let pack = play.world.pack;
                        for c in play.characters.iter_mut().filter(|c| c.pack == pack && play::Play::is_boss(c)) {
                            c.hp = h;
                        }
                        println!("      boss health set to {h} on tick {t}");
                    }
                }
            }
        }
        // NEOPETS_BOSS_DEFEAT="tick" (or "tick,every" to repeat every 300 ticks after it): the
        // developer menu's defeat of every enemy and boss on that tick; from then on, and with
        // NEOPETS_TRACE_SCENE=n every n ticks from the start, a line of what could hold the
        // player (diagnostic: soft locks after a fight).
        if let Ok(v) = crate::envs::var("NEOPETS_BOSS_DEFEAT") {
            let mut it = v.split(',');
            if let Some(k) = it.next().and_then(|t| t.trim().parse::<u64>().ok()) {
                let every = it.next().is_some_and(|t| t.trim() == "every");
                if play.ticks == k || (every && play.ticks > k && (play.ticks - k) % 300 == 0) {
                    let n = play.diag_defeat_bosses();
                    println!("      DEFEAT on tick {}: {n} acted on", play.ticks);
                }
                if play.ticks >= k && (play.ticks - k) % 120 == 0 {
                    println!("      SCENE {}", play.diag_scene_report());
                }
            }
        }
        // NEOPETS_TRACE_FIGHT="n:what@t;..." (part 55): in the level editor's n-th boss fight of the trace (from 1), t
        // ticks into it, `what` is done: `defeat` (the developer menu's defeat, again every 300 ticks while it runs),
        // `die` (the hero's death, again every 300 ticks), `god` (god mode on) or `mortal` (off), `place x z` (the hero
        // put there), `flag f` (story flag f set) (diagnostic).
        // A fight begun again at once (a Cloud Beast's lost event's `fight`) starts its ticks again.
        let ft = play.fight_ticks();
        if ft.is_some_and(|t| fighting.map_or(true, |was| t < was)) {
            fight_no += 1;
            println!("      FIGHT {fight_no} begins on tick {}: {}", play.ticks, play.fight_report());
        }
        fighting = ft;
        if let (Some(t), Ok(v)) = (ft, crate::envs::var("NEOPETS_TRACE_FIGHT")) {
            for e in v.split(';') {
                let Some((n, rest)) = e.split_once(':') else { continue };
                let Some((what, at)) = rest.rsplit_once('@') else { continue };
                let (Ok(n), Ok(at)) = (n.trim().parse::<u32>(), at.trim().parse::<u32>()) else { continue };
                let mut words = what.split_whitespace();
                let word = words.next().unwrap_or("");
                let repeats = matches!(word, "defeat" | "die");
                if n != fight_no || !(t == at || (repeats && t > at && (t - at) % 300 == 0)) {
                    continue;
                }
                let nums: Vec<f32> = words.filter_map(|w| w.parse().ok()).collect();
                match (word, nums.as_slice()) {
                    ("defeat", _) => {
                        let k = play.diag_defeat_bosses();
                        println!("      FIGHT {n} tick {t}: developer defeat, {k} acted on; {}", play.fight_report());
                    }
                    ("die", _) => {
                        let dead = play.diag_kill_hero();
                        println!("      FIGHT {n} tick {t}: the hero killed ({dead}); hp {}", play.player.hero_hp);
                    }
                    ("god", _) | ("mortal", _) => {
                        play.cheats.god = word == "god";
                        println!("      FIGHT {n} tick {t}: god mode {}", play.cheats.god);
                    }
                    ("place", [x, z]) => {
                        let c = play.player.loco.position()[1] + 6.0;
                        play.place_at(*x, *z, c);
                        println!("      FIGHT {n} tick {t}: the hero placed at {:?}", play.player.loco.position());
                    }
                    ("flag", [f]) => {
                        play.state.set(*f as u16, true);
                        println!("      FIGHT {n} tick {t}: flag {f} set");
                    }
                    _ => println!("      FIGHT {n} tick {t}: {what:?} not understood"),
                }
            }
            if t % 300 == 0 {
                println!("      FIGHT {fight_no} tick {t}: {}", play.fight_report());
            }
        }
        // NEOPETS_TRACE_FACING: each character's heading (atan2(x, z), degrees) on ticks 1 and 120.
        if (play.ticks == 1 || play.ticks == 120) && crate::envs::var_os("NEOPETS_TRACE_FACING").is_some() {
            let h: Vec<String> = play.characters.iter().filter(|c| c.pack == play.world.pack).map(|c| format!("{} {:.0}", c.name, c.facing[0].atan2(c.facing[2]).to_degrees())).collect();
            println!("      FACING tick {}: {}", play.ticks, h.join(", "));
        }
        // NEOPETS_TRACE_BOX=n: the F6 boss box's lines every n ticks.
        if let Some(n) = crate::envs::var("NEOPETS_TRACE_BOX").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) {
            if play.ticks % n == 0 {
                let lines = play.boss_lines();
                if !lines.is_empty() {
                    println!("      BOX tick {}: {}", play.ticks, lines.join(" | "));
                }
            }
        }
        if let Some(n) = crate::envs::var("NEOPETS_TRACE_SCENE").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) {
            if play.ticks % n == 0 {
                println!("      SCENE {}", play.diag_scene_report());
            }
        }
        // NEOPETS_TRACE_DUEL="limit": the duel trace's plan replaces the fight goal and buttons.
        let duel_plan = play.duel_step().filter(|_| crate::envs::var_os("NEOPETS_TRACE_DUEL_PASSIVE").is_none());
        let fight = if play.fight_duel.is_some() { duel_plan.map(|p| (p.goal, p.close)) } else { to.is_some_and(|t| t[1] == 3.0).then(|| play.fight_goal()).flatten() };
        // NEOPETS_TRACE_MICE: while carrying a Miamouse, walk to the cage's middle; otherwise
        // sneak (Square held) up behind the nearest catchable one.
        let cage = mice.then(|| play.cage_goal()).flatten();
        let stalk = if mice && cage.is_none() { play.mouse_goal() } else { None };
        let goal = if let Some(c) = cage {
            Some(c)
        } else if let Some(g) = stalk {
            Some(g)
        } else if herd {
            play.herd_goal()
        } else if let Some((g, close)) = fight {
            // Roberta keeps turning toward her target when close (a slow step) so her shots,
            // which fly along her facing, can reach it.
            (!close || play.hero_index == 1).then_some(g)
        } else {
            route.first().copied().or(to.filter(|t| !t[0].is_nan()))
        };
        if let Some([tx, tz]) = goal.filter(|g| {
            let p = play.player.loco.position();
            (route.len() > 1 && !walk_path) || to.is_some_and(|t| t[0].is_nan()) || (g[0] - p[0]).hypot(g[1] - p[2]) > if walk_path { 1.5 } else { 2.0 }
        }) {
            let p = play.player.loco.position();
            let (f, l) = play.player.camera.rows();
            let (dx, dz) = (tx - p[0], tz - p[2]);
            let len = (dx * dx + dz * dz).sqrt().max(1e-6);
            // Close, Roberta only turns: a slow step while her facing is off the target, none
            // once it is within about 8 degrees.
            let aligned = (dx * play.player.loco.facing[0] + dz * play.player.loco.facing[2]) / (dx * dx + dz * dz).sqrt().max(1e-6) > 0.99;
            let m = if fight.is_some_and(|f| f.1) && play.hero_index == 1 { if aligned { 0.0 } else { 0.15 } } else { 0.7 };
            forward = m * (dx * f[0] + dz * f[2]) / len / (f[0] * f[0] + f[2] * f[2]).sqrt().max(1e-6);
            side = m * (dx * l[0] + dz * l[2]) / len;
        }
        // NEOPETS_TRACE_PUSH="x,z": the stick points straight at the point (no route search),
        // except while climbing onto a block (centred) and on a ladder (pushed up).
        // NEOPETS_TRACE_PUSH_PACK=p: the push only while the hero is in pack p.
        let push_here = crate::envs::var("NEOPETS_TRACE_PUSH_PACK").ok().and_then(|v| v.trim().parse::<u32>().ok()).is_none_or(|k| k == play.world.pack);
        if let Some((x, z)) = crate::envs::var("NEOPETS_TRACE_PUSH").ok().filter(|_| push_here).and_then(|v| { let (a, b) = v.split_once(',')?; Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?)) }) {
            (forward, side) = match play.player.loco.state {
                58 => (0.0, 0.0),
                41 => (1.0, 0.0),
                _ => play.stick_toward(x, z),
            };
        }
        // NEOPETS_TRACE_BLOCK: in the block state the stick points into the held face (centred
        // during the approach), so the hero pushes; the Square prompts are pressed as usual.
        if crate::envs::var_os("NEOPETS_TRACE_BLOCK").is_some() && play.player.loco.state == neopets_sim::hero::BLOCK {
            // NEOPETS_TRACE_BLOCK_MOVE="tick:t;tick:t": from each tick on the stick turns t
            // quarter turns from the held face (0 push, 2 pull, 1 and 3 the side moves; "-"
            // centred).
            let mut turn = Some(0);
            if let Ok(v) = crate::envs::var("NEOPETS_TRACE_BLOCK_MOVE") {
                for e in v.split(';') {
                    let Some((k, t)) = e.trim().split_once(':') else { continue };
                    if k.parse::<u64>().is_ok_and(|k| k <= play.ticks) {
                        turn = t.trim().parse::<i32>().ok();
                    }
                }
            }
            (forward, side) = turn.and_then(|t| play.block_trace_stick_toward(t)).unwrap_or((0.0, 0.0));
        }
        // NEOPETS_TRACE_BLOCK_AT="tick:x,z": block 0 moved to (x, z) (diagnostic).
        if let Some((k, x, z)) = crate::envs::var("NEOPETS_TRACE_BLOCK_AT").ok().and_then(|v| {
            let (k, r) = v.split_once(':')?;
            let (x, z) = r.split_once(',')?;
            Some((k.parse::<u64>().ok()?, x.parse::<f32>().ok()?, z.parse::<f32>().ok()?))
        }) {
            if k == play.ticks {
                println!("      block 0 moved to ({x}, {z}), top {:?}", play.diag_block_at(x, z));
            }
        }
        if play.ticks == 2 && crate::envs::var_os("NEOPETS_TRACE_GATED").is_some() {
            for line in play.gated_walls() {
                println!("      gated wall: {line}");
            }
        }
        // NEOPETS_TRACE_SHOWCASE="tick:id": the item showcase started (diagnostic).
        if let Some((k, id)) = crate::envs::var("NEOPETS_TRACE_SHOWCASE").ok().and_then(|v| {
            let (k, id) = v.split_once(':')?;
            Some((k.parse::<u64>().ok()?, id.parse::<u16>().ok()?))
        }) {
            if k == play.ticks {
                play.diag_showcase(id);
            }
        }
        // NEOPETS_TRACE_REPLACE="tick,slot": the exterior replacement load to eW slot on that
        // tick, as the arena master's yes asks for it (diagnostic).
        if let Some((t, sl)) = crate::envs::var("NEOPETS_TRACE_REPLACE").ok().and_then(|v| { let (a, b) = v.split_once(',')?; Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<usize>().ok()?)) }) {
            if t == play.ticks {
                play.diag_replace_exterior(sl, 0);
            }
        }
        // NEOPETS_TRACE_LOS="tick,name": the world scene parts that cross the line from the
        // drawn camera's eye to the named character's chest on that tick (diagnostic).
        if let Some((t, name)) = crate::envs::var("NEOPETS_TRACE_LOS").ok().and_then(|v| v.split_once(',').map(|(a, b)| (a.trim().parse::<u64>().ok(), b.to_string()))) {
            if t == Some(play.ticks) {
                let (mut eye, fwd, up, focal) = play.view();
                // "@x,y,z,x,y,z": an explicit segment instead of the camera and a character.
                let seg: Vec<f32> = name.strip_prefix('@').map(|r| r.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default();
                let target = if seg.len() == 6 {
                    eye = [seg[0], seg[1], seg[2]];
                    Some([seg[3], seg[4], seg[5]])
                } else {
                    play.characters.iter().find(|c| c.name == name).map(|c| [c.position[0], c.position[1] + 1.5, c.position[2]])
                };
                if let Some(to) = target {
                    let d = [to[0] - eye[0], to[1] - eye[1], to[2] - eye[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                    let angle = ((d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2]) / l).clamp(-1.0, 1.0).acos().to_degrees();
                    println!("      los tick {t:?}: eye {eye:?} forward {fwd:?} up {up:?} focal {focal} to {name} {to:?}, {angle:.0} degrees off the view axis; camera {}", play.status_camera());
                    // The drawn objects whose origin lies nearest the line (objects are not in the
                    // scene model).
                    let mut objs: Vec<(f32, f32, usize, i32, bool)> = (0..play.world.objects.len())
                        .filter_map(|i| {
                            let m = play.object_matrix(play.world.pack, i)?;
                            let o = [m[12], m[13], m[14]];
                            let v = [o[0] - eye[0], o[1] - eye[1], o[2] - eye[2]];
                            let s = ((v[0] * d[0] + v[1] * d[1] + v[2] * d[2]) / (l * l)).clamp(0.0, 1.0);
                            let q = [eye[0] + d[0] * s - o[0], eye[1] + d[1] * s - o[1], eye[2] + d[2] * s - o[2]];
                            let a = play.world.object_anims.get(i);
                            Some(((q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt(), s * l, i, a.map_or(-1, |a| a.state as i32), a.is_some_and(|a| a.scripted)))
                        })
                        .collect();
                    objs.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for (off, along, i, st, scripted) in objs.iter().take(12) {
                        println!("      los object {i}: {off:.1} from the line, {along:.1} along it, state {st}, scripted {scripted}");
                    }
                    let Archive { disc, index } = &mut *archive;
                    let bytes = index.read(disc, play.world.pack).unwrap_or_default();
                    if let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) {
                        if let Ok(Some(m)) = archive_view::world_scene(disc, index, play.world.pack, &bytes, &chain.chunks, false, u32::MAX) {
                            let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                            let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                            let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                            let d = sub(to, eye);
                            for (i, p) in m.parts.iter().enumerate() {
                                let mut hits = 0;
                                for t in p.indices.chunks_exact(3) {
                                    let (a, b, c) = (p.positions[t[0] as usize], p.positions[t[1] as usize], p.positions[t[2] as usize]);
                                    let (e1, e2) = (sub(b, a), sub(c, a));
                                    let h = cross(d, e2);
                                    let det = dot(e1, h);
                                    if det.abs() < 1e-8 {
                                        continue;
                                    }
                                    let s = sub(eye, a);
                                    let u = dot(s, h) / det;
                                    let q = cross(s, e1);
                                    let v = dot(d, q) / det;
                                    let w = dot(e2, q) / det;
                                    if (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&w) {
                                        hits += 1;
                                    }
                                }
                                if hits > 0 {
                                    let n = p.positions.len().max(1) as f32;
                                    let ce = p.positions.iter().fold([0.0f32; 3], |a, q| [a[0] + q[0] / n, a[1] + q[1] / n, a[2] + q[2] / n]);
                                    let alpha = p.colors.iter().map(|c| c[3]).fold(0.0f32, f32::max);
                                    println!("      los part {i}: {hits} hits, {} vertices, centre ({:.1}, {:.1}, {:.1}), texture {:?}, zone {:?}, env {}, cull {:?}, max vertex alpha {alpha:.2}", p.positions.len(), ce[0], ce[1], ce[2], p.texture, p.zone, p.env_map, p.cull);
                                }
                            }
                        }
                    }
                }
            }
        }
        // NEOPETS_TRACE_UNDERFOOT=1: every 30 ticks, the ground entry under the hero: its patch
        // (owner 0 the pack's own, else a placed object), ground kind, surface word and height
        // (diagnostic, for ground that is solid but not drawn).
        if play.ticks % 30 == 0 && crate::envs::var_os("NEOPETS_TRACE_UNDERFOOT").is_some() {
            let h = play.player.loco.position();
            let g = play.world.probe(h[0], h[2], h[1] + neopets_sim::motion::PROBE_CEILING);
            println!("      UNDERFOOT tick {} at ({:.2}, {:.2}, {:.2}): patch {:?} kind {:?} surface {:?} height {:.2}", play.ticks, h[0], h[1], h[2], g.patch, g.kind, g.surface, g.height);
        }
        // NEOPETS_TRACE_OBJON="tick,obj": InitObjOn for that object on that tick (diagnostic).
        if let Some((t, o)) = crate::envs::var("NEOPETS_TRACE_OBJON").ok().and_then(|v| { let (a, b) = v.split_once(',')?; Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<usize>().ok()?)) }) {
            if t == play.ticks {
                play.diag_object_on(o);
            }
        }
        // NEOPETS_TRACE_OBJS="tick,a-b": objects a to b of the current world on that tick: drawn
        // matrix origin, animation state, and the probed ground from 10 above (diagnostic).
        if let Some((t, a, b)) = crate::envs::var("NEOPETS_TRACE_OBJS").ok().and_then(|v| {
            let (t, r) = v.split_once(',')?;
            let (a, b) = r.split_once('-')?;
            Some((t.trim().parse::<u64>().ok()?, a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?))
        }) {
            // Tick 0: every 10 ticks, with the hero's position.
            if t == 0 && play.ticks % 10 == 0 {
                let h = play.player.loco.position();
                println!("      hero tick {}: ({:.2}, {:.2}, {:.2}) ground under {:?}", play.ticks, h[0], h[1], h[2], play.world.ground_at(h[0], h[2], h[1] + 3.0));
            }
            if t == play.ticks {
                let sets = play.world.object_sets();
                for i in a..=b {
                    let m = play.object_matrix(play.world.pack, i);
                    let st = play.world.object_anims.get(i).map(|o| (o.state, o.scripted, o.drawn));
                    let set = sets.iter().find(|(_, o)| *o == i).map(|(id, _)| *id);
                    let g = m.and_then(|m| play.world.ground_at(m[12], m[14], m[13] + 10.0));
                    let walls = m.map_or(0, |m| play.world.object_wall_count(m[12], m[14]));
                    println!("      obj {i}: drawn at {:?}, anim {st:?}, patch set {set:?}, owner pose {}, ground from 10 above {g:?}, object walls in its cell {walls}", m.map(|m| [m[12], m[13], m[14]]), play.world.owner_poses.contains_key(&i));
                }
            }
        }
        // NEOPETS_TRACE_OBJLOC="a-b:n": every n ticks, objects a to b of the current world: script
        // state, clip time, length and speed, and locator 0 (diagnostic).
        if let Some((a, b, n)) = crate::envs::var("NEOPETS_TRACE_OBJLOC").ok().and_then(|v| {
            let (r, n) = v.split_once(':').unwrap_or((v.as_str(), "1"));
            let (a, b) = r.split_once('-')?;
            Some((a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?, n.trim().parse::<u64>().ok()?.max(1)))
        }) {
            if play.ticks % n == 0 {
                for line in play.diag_obj_motion(a, b) {
                    println!("OBJLOC tick {} world {} {line}", play.ticks, play.world.pack);
                }
            }
        }
        // NEOPETS_TRACE_OBJPATH="a-b:n": on tick 0, objects a to b's clip root translation at n + 1
        // even times over the clip (diagnostic).
        if play.ticks == 0 {
            if let Some((a, b, n)) = crate::envs::var("NEOPETS_TRACE_OBJPATH").ok().and_then(|v| {
                let (r, n) = v.split_once(':')?;
                let (a, b) = r.split_once('-')?;
                Some((a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?, n.trim().parse::<usize>().ok()?.max(1)))
            }) {
                for line in play.diag_obj_path(a, b, n) {
                    println!("OBJPATH world {} {line}", play.world.pack);
                }
            }
        }
        // NEOPETS_TRACE_PROBE="tick,x0,z0,x1,z1,step,ceiling": the ground probe on a grid of the
        // current world on that tick: each point's height (or "-" for none) (diagnostic).
        if let Some(v) = crate::envs::var("NEOPETS_TRACE_PROBE").ok().map(|v| v.split(',').filter_map(|t| t.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 7) {
            if v[0] as u64 == play.ticks {
                println!("      probe at ({}, {}) ceiling {}: {:?}; mask {:?}; posed {:?}", v[1], v[2], v[6], play.world.probe(v[1], v[2], v[6]), play.world.collis_mask, play.world.owner_poses.keys().collect::<Vec<_>>());
                for line in play.world.probe_steps(v[1], v[2]) {
                    println!("        {line}");
                }
                let mut z = v[2];
                while z <= v[4] {
                    let mut row = format!("      probe z {z:7.1}:");
                    let mut x = v[1];
                    while x <= v[3] {
                        let h = play.world.ground_at(x, z, v[6]);
                        row.push_str(&h.map_or("      -".to_string(), |h| format!(" {h:6.1}")));
                        x += v[5];
                    }
                    println!("{row}");
                    z += v[5];
                }
            }
        }
        // NEOPETS_TRACE_ZONEMAP="tick,x0,z0,x1,z1,step,y": the zone of the current world's ground
        // entry at each point of a grid on that tick ("." for none, "-" for no entry) (diagnostic).
        if let Some(v) = crate::envs::var("NEOPETS_TRACE_ZONEMAP").ok().map(|v| v.split(',').filter_map(|t| t.trim().parse::<f32>().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 7) {
            if v[0] as u64 == play.ticks {
                let mut z = v[2];
                while z <= v[4] {
                    let mut row = format!("      zonemap z {z:7.1}:");
                    let mut x = v[1];
                    while x <= v[3] {
                        let hit = play.world.probe(x, z, v[6]);
                        row.push_str(&if !hit.found { "  -".to_string() } else { hit.zone.map_or("  .".to_string(), |k| format!(" {k:2}")) });
                        x += v[5];
                    }
                    println!("{row}");
                    z += v[5];
                }
            }
        }
        // NEOPETS_TRACE_BONES="tick,name": that character's posed bones (model space) and its
        // bind pose, on that tick (diagnostic).
        if let Some((t, name)) = crate::envs::var("NEOPETS_TRACE_BONES").ok().and_then(|v| v.split_once(',').map(|(a, b)| (a.trim().parse::<u64>().ok(), b.trim().to_string()))) {
            if t == Some(play.ticks) {
                if let Some(c) = play.characters.iter().find(|c| c.name == name) {
                    let st = c.anim.clip_state();
                    println!("      bones of {name}: action {} progress {:.2}", st.action, st.progress);
                    for (k, f) in c.anim.bone_frames().iter().enumerate() {
                        let rest = c.anim.bones().rest_position.get(k).copied();
                        println!("        bone {k}: parent {:?} posed {:?} rest {:?}", c.anim.bones().parents.get(k), f.t.map(|v| (v * 100.0).round() / 100.0), rest.map(|r| r.map(|v| (v * 100.0).round() / 100.0)));
                    }
                }
            }
        }
        // NEOPETS_TRACE_FACING=name: that character's position, facing angle and clip on every tick (diagnostic).
        if let Ok(name) = crate::envs::var("NEOPETS_TRACE_FACING") {
            for c in play.characters.iter().filter(|c| c.name.contains(&name)) {
                let clip = c.anim.clip_state();
                println!("      FACING {} {:.2} {:.2} {:.1} clip {} world {} current {}", play.ticks, c.position[0], c.position[2], c.facing[2].atan2(c.facing[0]).to_degrees(), clip.action, c.pack, play.world.pack);
                if play.ticks % 200 == 0 {
                    let to = c.townsfolk.as_ref().and_then(|t| t.walk_to);
                    let wk = c.walker.as_ref();
                    let m = wk.and_then(|w| w.mesh).and_then(|i| play.world.navmeshes.get(i));
                    println!("      ROUTE {:?} code {:?}", c.townsfolk.as_ref().and_then(|t| t.patrol.as_ref().map(|p| p.points().to_vec())), c.townsfolk.as_ref().map(|t| t.code));
                    println!("      WALKSTATE {} walk_to {to:?} mesh {:?} arrived {:?} blocked {:?} target in mesh {:?} here in mesh {:?}", play.ticks, wk.map(|w| w.mesh), wk.map(|w| w.arrived), wk.map(|w| w.blocked), to.zip(m).map(|(t, m)| m.locate_full(t)), m.map(|m| m.locate_full(c.position)));
                }
            }
        }
        // NEOPETS_TRACE_CHARS=tick: each character's name, position and activity (diagnostic).
        // NEOPETS_TRACE_CHARS=every:n: the same every n ticks.
        let every = crate::envs::var("NEOPETS_TRACE_CHARS").ok().and_then(|v| v.strip_prefix("every:").and_then(|n| n.parse::<u64>().ok())).filter(|&n| n > 0);
        if crate::envs::var("NEOPETS_TRACE_CHARS").ok().and_then(|v| v.parse::<u64>().ok()) == Some(play.ticks) || every.is_some_and(|n| play.ticks % n == 0) {
            if every.is_some() {
                println!("CHARS tick {} world {}", play.ticks, play.world.pack);
            }
            for c in &play.characters {
                let world = [&play.world].into_iter().chain(play.other.as_ref()).find(|w| w.pack == c.pack);
                let ground = world.and_then(|w| w.ground_at(c.position[0], c.position[2], c.position[1] + 5.0));
                println!("      char {} {:?} entity {:?} at ({:.1}, {:.1}, {:.1}) inactive {} deactivated {} enemy {} ground {:?} fly {}{}", c.name, c.pack, c.entity, c.position[0], c.position[1], c.position[2], c.inactive, c.deactivated, c.enemy.is_some(), ground.map(|g| (g * 10.0).round() / 10.0), c.row.map_or(0, |r| r.can_fly), c.enemy.as_ref().map_or(String::new(), |e| format!(" state {} visible {} dead {} solid {} outer {} seq {}", e.state, e.visible, e.is_dead(), e.collidable(c.ghost.is_some(), c.anim.clip_state().action), e.outer, e.seq)));
            }
        }
        // NEOPETS_TRACE_REPORT=n (diagnostic): every n ticks, the text a bug report writes (not its
        // shadow part), built and dropped, so a panic in it shows in a trace.
        if let Some(n) = crate::envs::var("NEOPETS_TRACE_REPORT").ok().and_then(|v| v.parse::<u64>().ok()).filter(|&n| n > 0) {
            if play.ticks % n == 0 {
                let mut len = 0;
                for part in [play.debug_inspect(), play.scene_status(), play.status(), play.objects_near(), play.placed_summary(), play.debug_nearby(100.0)] {
                    len += part.len();
                }
                let (a, b) = play.recorder.export();
                len += a.len() + b.len() + play.recorder.history_csv().len();
                println!("      report text tick {}: {len} bytes", play.ticks);
            }
        }
        // NEOPETS_TRACE_BLOCKERS=tick: what pushes the hero on that tick (diagnostic).
        if crate::envs::var("NEOPETS_TRACE_BLOCKERS").ok().and_then(|v| v.parse::<u64>().ok()) == Some(play.ticks) {
            for line in play.blockers() {
                println!("      blocker: {line}");
            }
        }
        // NEOPETS_TRACE_LADDER="tick:k:up": the hero put on ladder k, `up` above its base
        // (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_LADDER") {
            let f: Vec<&str> = v.split(':').collect();
            if f.len() == 3 && f[0].parse::<u64>().ok() == Some(play.ticks) {
                play.diag_ladder(f[1].parse().unwrap_or(0), f[2].parse().unwrap_or(0.0));
            }
        }
        // NEOPETS_TRACE_FOLIAGE_AT="x,z": on tick 2, the foliage patches whose box holds the point.
        if play.ticks == 2 {
            if let Some((x, z)) = crate::envs::var("NEOPETS_TRACE_FOLIAGE_AT").ok().as_deref().and_then(|v| v.split_once(',')).and_then(|(a, b)| Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))) {
                for line in play.diag_foliage_at(x, z) {
                    println!("{line}");
                }
            }
        }
        // NEOPETS_TRACE_HURT="tick:damage[,...]": an unblocked hit on the hero on those ticks
        // (diagnostic).
        for g in crate::envs::var("NEOPETS_TRACE_HURT").unwrap_or_default().split(',') {
            if let Some((t, d)) = g.split_once(':') {
                if t.trim().parse::<u64>().ok() == Some(play.ticks) {
                    play.diag_hurt(d.trim().parse().unwrap_or(1.0));
                }
            }
        }
        // NEOPETS_TRACE_WALKERS=1: the characters on a scripted walk with their clips, every 15 ticks (diagnostic).
        if crate::envs::var_os("NEOPETS_TRACE_WALKERS").is_some() && play.ticks % 15 == 0 && !play.walkers().is_empty() {
            println!("      WALKERS tick {}: {:?}", play.ticks, play.walkers());
        }
        // NEOPETS_TRACE_SPRITES=tick: the live sprite particles of the effects on that tick (diagnostic).
        if crate::envs::var("NEOPETS_TRACE_SPRITES").ok().and_then(|v| v.parse::<u64>().ok()) == Some(play.ticks) {
            for (p, group) in play.effects.sprites(&play.effect_table).take(24) {
                println!("      SPRITE group {group} at {:?} spin {:.3} half {:?} node {}", p.position, p.spin, p.half, p.node);
            }
        }
        // NEOPETS_TRACE_LINES="a,b": those lines of the current world's table with their control bytes (diagnostic).
        if play.ticks == 2 {
            if let Ok(v) = crate::envs::var("NEOPETS_TRACE_LINES") {
                for n in v.split(',').filter_map(|t| t.trim().parse::<usize>().ok()) {
                    println!("      LINE {n}: {:?} gives {}", play.world.lines.line(n).map(|l| l.text.clone()), play.world.lines.line(n).is_some_and(|l| l.raw.windows(4).any(|w| w[0] == 1 && w[3] == 0x13)));
                }
            }
        }
        // NEOPETS_TRACE_SAY="tick:line": that line of the current world opens on that tick (diagnostic).
        if let Some((k, n)) = crate::envs::var("NEOPETS_TRACE_SAY").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u16>().ok()?))) {
            if k == play.ticks {
                play.diag_say(n);
            }
        }
        // NEOPETS_TRACE_HELD=id: each change in how many of that item the hero holds (diagnostic).
        if let Some(id) = crate::envs::var("NEOPETS_TRACE_HELD").ok().and_then(|v| v.trim().parse::<u16>().ok()) {
            static LAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let now = play.state.items.get(&id).copied().unwrap_or(0);
            if LAST.swap(now, std::sync::atomic::Ordering::Relaxed) != now {
                println!("      HELD {id}: {now} on tick {} in {}", play.ticks, play.world.pack);
            }
        }
        // NEOPETS_TRACE_PLACE="tick:x,z[,probe[,y]];...": the hero placed there on that tick
        // (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_PLACE") {
            for e in v.split(';') {
                let Some((k, r)) = e.trim().split_once(':') else { continue };
                let n: Vec<f32> = r.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                if k.parse::<u64>().ok() == Some(play.ticks) && n.len() >= 2 {
                    if n.len() >= 4 {
                        // A fourth value: the height itself, with no probe (in the air).
                        play.place_exact([n[0], n[3], n[1]]);
                    } else {
                            play.place_at(n[0], n[1], n.get(2).copied().unwrap_or(1.0e4));
                    }
                }
            }
        }
        // NEOPETS_TRACE_PUT="tick:entity:x,z;...": that entity of the current world put on the ground there on that
        // tick (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_PUT") {
            for e in v.split(';') {
                let mut it = e.trim().splitn(3, ':');
                let (Some(k), Some(ent), Some(r)) = (it.next(), it.next(), it.next()) else { continue };
                let n: Vec<f32> = r.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                if k.parse::<u64>().ok() == Some(play.ticks) && n.len() >= 2 {
                    if let Ok(ent) = ent.trim().parse::<usize>() {
                        play.diag_put_entity(ent, n[0], n[1]);
                    }
                }
            }
        }
        // NEOPETS_TRACE_PENNED=n: every n ticks, the current world's Whinnies and the closest two penned ones (diagnostic,
        // bug report 443).
        if let Some(n) = crate::envs::var("NEOPETS_TRACE_PENNED").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) {
            if play.ticks % n == 0 {
                println!("PENNED tick {} {}", play.ticks, play.diag_whinnies());
            }
        }
        // NEOPETS_TRACE_MORTOGS=n: every n ticks, the current world's Mortog zone and each Mortog's state and horizontal
        // distance from its centre (diagnostic).
        if let Some(n) = crate::envs::var("NEOPETS_TRACE_MORTOGS").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0) {
            if play.ticks % n == 0 {
                println!("MORTOGS tick {} {}", play.ticks, play.diag_mortogs());
            }
        }
        // NEOPETS_TRACE_RECS="a-b": each tick, the states of the current world's trigger records a to b and the
        // positions of the characters the module's Update collides with them (diagnostic).
        if let Some((a, b)) = crate::envs::var("NEOPETS_TRACE_RECS").ok().as_deref().and_then(|v| v.split_once('-')).and_then(|(a, b)| Some((a.trim().parse::<u16>().ok()?, b.trim().parse::<u16>().ok()?))) {
            println!("RECS tick {}: {}", play.ticks, play.diag_records(a, b));
        }
        // NEOPETS_TRACE_BOSSHP="tick:hp;...": the Gelert Assassin's HP set on that tick.
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_BOSSHP") {
            for e in v.split(';') {
                if let Some((k, h)) = e.trim().split_once(':') {
                    if k.parse::<u64>().ok() == Some(play.ticks) {
                        if let Ok(h) = h.parse::<i32>() {
                            play.diag_gelert_hp(h);
                        }
                    }
                }
            }
        }
        // NEOPETS_TRACE_FACE_NAME="name@n": from tick n the hero is turned each tick to face the
        // nearest character of that name in the current world (diagnostic).
        if let Some(name) = crate::envs::var("NEOPETS_TRACE_FACE_NAME").ok().and_then(|v| {
            let (name, from) = v.rsplit_once('@').unwrap_or((v.as_str(), "0"));
            (from.trim().parse::<u64>().ok()? <= play.ticks).then(|| name.to_string())
        }) {
            let h = play.player.loco.position();
            let pack = play.world.pack;
            if let Some(c) = play.characters.iter().filter(|c| c.pack == pack && c.name == name && !c.inactive).min_by(|a, b| {
                let d = |c: &&play::Character| (c.position[0] - h[0]).hypot(c.position[2] - h[2]);
                d(a).total_cmp(&d(b))
            }) {
                let (dx, dz) = (c.position[0] - h[0], c.position[2] - h[2]);
                let l = dx.hypot(dz).max(1e-6);
                play.player.loco.facing = [dx / l, 0.0, dz / l];
            }
        }
        // NEOPETS_TRACE_FAERIE_DRIVE: when the Darkest Faerie's absorb window starts (code 7) the
        // hero is put 10 units west of her, and when she has landed (code 10) on her spot
        // (diagnostic; once per entry of each code).
        if crate::envs::var_os("NEOPETS_TRACE_FAERIE_DRIVE").is_some() {
            let pack = play.world.pack;
            let f = play.characters.iter().find(|c| c.pack == pack && c.faerie.is_some()).map(|c| (c.position, c.faerie.as_ref().map_or(0, |f| f.code)));
            if let Some((at, code)) = f {
                if code != faerie_code {
                    match code {
                        7 => play.place_at(at[0] - 10.0, at[2], at[1] + 6.0),
                        10 => play.place_at(at[0], at[2] + 2.0, at[1] + 6.0),
                        _ => {}
                    }
                    faerie_code = code;
                }
            }
        }
        // NEOPETS_TRACE_SISTERS: the Faerie Sisters' places every 150 ticks (diagnostic).
        if crate::envs::var_os("NEOPETS_TRACE_SISTERS").is_some() && play.ticks % 150 == 0 {
            println!("      SISTERS tick {}: {}", play.ticks, play.sister_places());
        }
        // NEOPETS_TRACE_FRAMES="tick:x,z,r": the frame records of the cell at (x, z) within r of it, with
        // their type, gate, start, face, top, length and height (diagnostic).
        if let Some((k, v)) = crate::envs::var("NEOPETS_TRACE_FRAMES").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().unwrap_or(0), b.split(',').filter_map(|s| s.trim().parse::<f32>().ok()).collect::<Vec<_>>())) {
            if k == play.ticks && v.len() == 3 {
                for line in play.frames_near(v[0], v[1], v[2]) {
                    println!("      {line}");
                }
            }
        }
        // NEOPETS_TRACE_COLLIS="tick:mask": SetWorldCollisMask(mask) on that tick (diagnostic).
        if let Some((k, m)) = crate::envs::var("NEOPETS_TRACE_COLLIS").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u16>().ok()?))) {
            if play.ticks == k {
                play.world.set_collis_mask(m);
            }
        }
        // NEOPETS_TRACE_STATE="save:name@t,load:id@t": a save state named `name`, or the load of
        // state `id`, on those ticks (diagnostic; use NEOPETS_STATES_DIR to keep the player's).
        // "card:name>k" also puts the new state (or the old one with that id) on the emulator's card
        // (NEOPETS_CARD_FILE) as its save k (1 with none).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_STATE") {
            for e in v.split(',') {
                let Some((what, k)) = e.trim().split_once('@') else { continue };
                if k.trim().parse::<u64>().ok() != Some(play.ticks) {
                    continue;
                }
                if let Some(name) = what.strip_prefix("save:") {
                    println!("      save state on tick {}: ready {} {:?} at {:?}", play.ticks, play.state_ready(), save_state(&play, name), play.player.loco.position());
                } else if let Some(name) = what.strip_prefix("card:") {
                    let (name, row) = name.split_once('>').map_or((name, 0), |(n, k)| (n, k.parse::<usize>().map_or(0, |k| k.max(1) - 1)));
                    let old = std::path::Path::new(&format!("{}/{name}.bin", states_dir())).exists();
                    let card = if old { Ok(name.to_string()) } else { save_state(&play, name) }.and_then(|id| emulator::put_state(&id, row, &play.world_keys.1));
                    println!("      state on a card on tick {}: {card:?}, world {} at {:?}, outside {:?}", play.ticks, play.world.pack, play.player.loco.position(), play.outside());
                } else if let Some(r) = what.strip_prefix("load:").and_then(|id| load_state(&mut archive.disc, &archive.index, &play, id)) {
                    match r {
                        Ok(p) => {
                            play = p;
                            println!("      state load on tick {}: world {} hero at {:?} hp {}/{}", play.ticks, play.world.pack, play.player.loco.position(), play.player.hero_hp, play.player.hero_max);
                        }
                        Err(e) => println!("      state load failed: {e}"),
                    }
                }
            }
        }
        // NEOPETS_TRACE_ATMOS: the atmosphere zone output every 120 ticks (diagnostic).
        if crate::envs::var_os("NEOPETS_TRACE_ATMOS").is_some() && play.ticks % 120 == 0 {
            let drawn = play.atmos_out.b[3].round() > 0.0 && !warm_gold(&play.atmos_out);
            println!("      ATMOS out tick {}: {:?} ({} zones) overlay {drawn}", play.ticks, play.atmos_out, play.world.atmos.len());
        }
        // NEOPETS_TRACE_FACE="tick:x,z;...": the hero turned to face (x, z) on that tick
        // (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_FACE") {
            for e in v.split(';') {
                let Some((t, p)) = e.split_once(':') else { continue };
                let n: Vec<f32> = p.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                if t.trim().parse::<u64>().ok() == Some(play.ticks) && n.len() >= 2 {
                    let h = play.player.loco.position();
                    let (dx, dz) = (n[0] - h[0], n[1] - h[2]);
                    let l = dx.hypot(dz).max(1e-6);
                    play.player.loco.facing = [dx / l, 0.0, dz / l];
                }
            }
        }
        // NEOPETS_TRACE_MOTE_AT="tick:word:id;...": a held Mote equipped into Tor's equipment
        // word on that tick (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_MOTE_AT") {
            for e in v.split(';') {
                let n: Vec<u64> = e.split(':').filter_map(|t| t.trim().parse().ok()).collect();
                if let [t, word, id] = n[..] {
                    if t == play.ticks {
                        play.item_command(&menus::Command::EquipMote { word: word as usize, id: id as u16 });
                    }
                }
            }
        }
        // NEOPETS_TRACE_SMASH="tick:k;...": breakable k of the current world broken on that tick
        // (its drop runs; diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_SMASH") {
            for (t, k) in v.split(';').filter_map(|e| e.split_once(':')).filter_map(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<usize>().ok()?))) {
                if t == play.ticks {
                    play.diag_break(k);
                }
            }
        }
        // NEOPETS_TRACE_SLIDE="tick:k:x,z;...": from that tick, block k slides to (x, z) at 0.2
        // units a tick, firing the volumes it touches (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_SLIDE") {
            for e in v.split(';') {
                let parts: Vec<&str> = e.trim().split(':').collect();
                if let [t, k, xz] = parts[..] {
                    if t.parse::<u64>().ok() == Some(play.ticks) {
                        if let (Ok(k), Some((x, z))) = (k.parse::<usize>(), xz.split_once(',')) {
                            if let (Ok(x), Ok(z)) = (x.trim().parse::<f32>(), z.trim().parse::<f32>()) {
                                play.diag_slides.push((k, [x, z]));
                            }
                        }
                    }
                }
            }
        }
        // NEOPETS_TRACE_TOWARD="tick:x,z[;tick:x,z...]": from that tick (until the next one's) the stick points at
        // (x, z), through the camera (diagnostic).
        let now = play.ticks;
        if let Some((k, x, z)) = crate::envs::var("NEOPETS_TRACE_TOWARD").ok().as_deref().and_then(|v| {
            v.split(';')
                .filter_map(|e| {
                    let (k, p) = e.split_once(':')?;
                    let (x, z) = p.split_once(',')?;
                    Some((k.trim().parse::<u64>().ok()?, x.trim().parse::<f32>().ok()?, z.trim().parse::<f32>().ok()?))
                })
                .filter(|e| e.0 <= now)
                .last()
        }) {
            if play.ticks >= k {
                let h = play.player.loco.position();
                let (e, c) = (play.player.camera.eye, play.player.camera.focus);
                let (fx, fz) = (c[0] - e[0], c[2] - e[2]);
                let l = fx.hypot(fz).max(1e-6);
                let (fx, fz) = (fx / l, fz / l);
                let (dx, dz) = (x - h[0], z - h[2]);
                let d = dx.hypot(dz).max(1e-6);
                (forward, side) = ((dx * fx + dz * fz) / d, (dx * fz - dz * fx) / d);
            }
        }
        // NEOPETS_TRACE_STICK="tick:f,s;tick:f,s;...": from each tick on, the raw stick values
        // (forward, side) replace the route's, until the next entry; "tick:-" returns to the
        // route. NEOPETS_TRACE_SQUARE="a,b,...": Square press edges on these ticks.
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_STICK") {
            let mut set: Option<(f32, f32)> = None;
            for e in v.split(';') {
                let Some((k, fs)) = e.trim().split_once(':') else { continue };
                if k.parse::<u64>().is_ok_and(|k| k <= play.ticks) {
                    set = fs.split_once(',').and_then(|(f, s)| Some((f.trim().parse().ok()?, s.trim().parse().ok()?)));
                }
            }
            if let Some(fs) = set {
                (forward, side) = fs;
            }
        }
        // NEOPETS_DEV_WHINNY=tick: the hero put beside the nearest roaming Whinny (Whinny riding).
        if crate::envs::var("NEOPETS_DEV_WHINNY").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(play.ticks) {
            play.diag_beside_whinny();
        }
        // NEOPETS_DEV_SPAWN_WHINNY="t1,t2,...": the developer menu's Spawn a Whinny on those ticks.
        if crate::envs::var("NEOPETS_DEV_SPAWN_WHINNY").is_ok_and(|v| v.split(',').any(|x| x.trim().parse::<u64>().ok() == Some(play.ticks))) {
            println!("      {}", play.dev_spawn_whinny());
        }
        // Around a diagnostic switch the stick rests (the chord needs a standing hero).
        if switch_at.iter().any(|&k| play.ticks + 30 >= k && play.ticks <= k + 60) {
            (forward, side) = (0.0, 0.0);
        }
        // NEOPETS_TRACE_NO="n,m,...": the trace's question boxes n, m, ... (counted from 1) are answered no (Triangle)
        // instead of yes (a level's prize wheel cashed out, docs/EDITOR-ROADMAP.md part 39; diagnostic).
        let say_no = {
            static ASKED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            static WAS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            let asking = play.textbox.asking();
            if asking && !WAS.swap(true, std::sync::atomic::Ordering::Relaxed) {
                ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            } else if !asking {
                WAS.store(false, std::sync::atomic::Ordering::Relaxed);
            }
            let n = ASKED.load(std::sync::atomic::Ordering::Relaxed);
            asking && crate::envs::var("NEOPETS_TRACE_NO").is_ok_and(|v| v.split(',').any(|x| x.trim().parse::<u32>().ok() == Some(n)))
        };
        if say_no && play.ticks % 10 == 5 {
            play.panel_latch.triangle = true;
        }
        let input = neopets_sim::hero::HeroInput {
            forward,
            side,
            // NEOPETS_TRACE_L2: L2 held from tick n, or through ranges (diagnostic; `trace_l2`).
            l2: trace_l2(play.ticks).unwrap_or(false),
            // An open dialogue box gets a Square press every 10 ticks (skip, Next, Finish).
            // With NEOPETS_TRACE_MICE the drop prompt is pressed only inside the cage, and a
            // stalk starts the sneak with one press.
            square_held: stalk.is_some(),
            // NEOPETS_TRACE_CLIMB: the grab-block (10) and stop-climbing (18) prompts are not pressed, so the hero keeps
            // walking into the block.
            // NEOPETS_TRACE_NOAUTO: prompts are not pressed (only NEOPETS_TRACE_SQUARE presses).
            // NEOPETS_TRACE_NOTALK: a talk prompt is not pressed (a swing at a townsfolk stays a swing).
            square: (crate::envs::var_os("NEOPETS_TRACE_NOAUTO").is_none() && !story_order.quiet && play.prompt_shown.is_some() && !(story_order.no_doors && matches!(play.prompt_shown, Some(13 | 26))) && !(mice && play.prompt_shown == Some(28) && !play.hero_in_cage()) && !(matches!(play.prompt_shown, Some(10 | 18)) && crate::envs::var_os("NEOPETS_TRACE_CLIMB").is_some()) && !(play.player.loco.state == neopets_sim::hero::BLOCK && crate::envs::var_os("NEOPETS_TRACE_BLOCK").is_some()))
                || (stalk.is_some() && !matches!(play.player.loco.state, 22 | 40))
                || (play.talk_prompt && crate::envs::var_os("NEOPETS_TRACE_NOTALK").is_none()) || (play.buyable.is_some() && play.ticks % 30 == 0 && crate::envs::var_os("NEOPETS_TRACE_NOAUTO").is_none()) || (play.save_prompt && play.ticks % 10 == 0) || (play.dialogue_open && play.ticks % 10 == 0 && crate::envs::var_os("NEOPETS_COOP_BOX").is_none() && crate::envs::var_os("NEOPETS_TRACE_NOBOX").is_none()),
            // NEOPETS_TRACE_GUARD=n (or "n-m"): the guard is held on every tick from tick n (up to
            // tick m) (diagnostic).
            // NEOPETS_TRACE_GUARD_ORB: the guard is held while one of the Darkest Faerie's
            // projectiles is within 30 units of the hero.
            guard: (guard && fight.is_some_and(|f| f.1))
                || crate::envs::var("NEOPETS_TRACE_GUARD").ok().is_some_and(|v| {
                    let (a, b) = v.split_once('-').unwrap_or((v.as_str(), ""));
                    a.trim().parse::<u64>().is_ok_and(|n| play.ticks >= n) && b.trim().parse::<u64>().map_or(true, |m| play.ticks <= m)
                })
                || (crate::envs::var_os("NEOPETS_TRACE_GUARD_ORB").is_some() && {
                    let h = play.player.loco.position();
                    play.characters.iter().filter_map(|c| c.faerie.as_ref()).flat_map(|f| f.slots.iter().flatten()).any(|s| (0..3).map(|k| (s.position[k] - h[k]).powi(2)).sum::<f32>() < 900.0)
                }),
            // With `--autojump` the trace also presses attack every 120 ticks for 10 ticks.
            attack_held: ((jump || fight.is_some_and(|f| f.1)) && (30..30 + hold).contains(&(play.ticks % 120)))
                || presses.first().is_some_and(|&p| (p..p + 10).contains(&(play.ticks % 120))),
            // A question box gets Circle (yes) every 10 ticks; NEOPETS_TRACE_PRESSES adds press
            // edges at its tick offsets in every 120 (a combo). NEOPETS_TRACE_NOBOX: boxes are read on and questions
            // answered only by NEOPETS_TRACE_SQUARE and NEOPETS_TRACE_ATTACK presses.
            attack: ((jump || fight.is_some_and(|f| f.1)) && play.ticks % 120 == 30) || (play.textbox.asking() && !say_no && play.ticks % 10 == 5 && crate::envs::var_os("NEOPETS_TRACE_NOBOX").is_none()) || (!say_no && presses.contains(&(play.ticks % 120))),
            // On the game-over page the trace taps Cross every 60 ticks.
            // NEOPETS_TRACE_CROSS="a,b,...": Cross press edges on these ticks.
            jump: (jump && play.ticks % 240 == 0 && play.ticks > 0) || (play.death.page.is_some() && play.ticks % 60 == 0) || cross_at.contains(&play.ticks),
            ..Default::default()
        };
        let mut input = input;
        if play.autopilot.is_some() {
            play.autopilot_input(&mut input);
            if play.ticks % 300 == 0 {
                if let Some(l) = play.autopilot_line() {
                    println!("      AUTO tick {} world {}: {l}", play.ticks, play.world.pack);
                }
            }
            // The yardstick (docs/AUTOPLAY.md) every minute.
            if play.ticks % 3600 == 0 && play.ticks > 0 {
                if let Some(r) = play.autopilot_report() {
                    println!("      {r}");
                }
            }
        }
        if let Some(p) = duel_plan {
            input.guard = p.guard;
            input.attack = p.attack;
            input.attack_held = p.attack_held;
            input.jump = p.jump || input.jump;
            input.run = p.run;
        }
        if crate::envs::var("NEOPETS_TRACE_SQUARE").is_ok_and(|v| v.split(',').any(|t| t.trim().parse::<u64>().ok() == Some(play.ticks))) {
            input.square = true;
        }
        // NEOPETS_TRACE_ATTACK=t,t,...: the attack pressed on those ticks (diagnostic).
        if crate::envs::var("NEOPETS_TRACE_ATTACK").is_ok_and(|v| v.split(',').any(|t| t.trim().parse::<u64>().ok() == Some(play.ticks))) {
            input.attack = true;
        }
        // NEOPETS_TRACE_ATTACK_HOLD="n-m": the attack pressed on tick n and held through tick m
        // (the hold and power sub-states; diagnostic).
        if let Some((a, b)) = crate::envs::var("NEOPETS_TRACE_ATTACK_HOLD").ok().and_then(|v| {
            let (a, b) = v.split_once('-')?;
            Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u64>().ok()?))
        }) {
            if (a..=b).contains(&play.ticks) {
                input.attack |= play.ticks == a;
                input.attack_held = true;
            }
        }
        // NEOPETS_TRACE_CIRCLE_HOLD="n-m": Circle held from tick n through tick m (diagnostic; user report 434).
        if let Some((a, b)) = crate::envs::var("NEOPETS_TRACE_CIRCLE_HOLD").ok().and_then(|v| {
            let (a, b) = v.split_once('-')?;
            Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u64>().ok()?))
        }) {
            if (a..=b).contains(&play.ticks) {
                input.circle_held = true;
            }
        }
        input.square |= story_order.square;
        input.jump |= story_order.jump;
        input.attack |= story_order.attack;
        // In a fight below half health the trace drinks: it opens the quick panel, selects the
        // first entry it owns and presses Cross (or closes the panel with Triangle).
        let mut input = input;
        if fight.is_some() && play.player.hero_hp > 0 && play.player.hero_hp < play.player.hero_max / 2 {
            let owned = (0..4).find(|&k| {
                let id = play.quick.entries[k];
                id >= 0 && play.state.items.get(&(id as u16)).is_some_and(|&n| n > 0)
            });
            if !play.quick.open {
                play.panel_latch.up |= play.ticks % 20 == 0;
            } else {
                match owned {
                    Some(k) if play.quick.selection == k => input.jump = true,
                    Some(0) => play.panel_latch.right = true,
                    Some(1) => play.panel_latch.up = true,
                    Some(2) => play.panel_latch.left = true,
                    Some(_) => play.panel_latch.down = true,
                    None => play.panel_latch.triangle = true,
                }
            }
        }
        let mut pad = neopets_sim::camera::CameraPad::default();
        rope_script(&mut play, &mut input, &mut pad);
        // NEOPETS_TRACE_MOUSE="tick:yaw,elevation;...": a mouse look turn (radians) on those ticks
        // (diagnostic).
        for (k, yaw, elevation) in crate::envs::var("NEOPETS_TRACE_MOUSE").unwrap_or_default().split(';').filter_map(|e| {
            let (t, v) = e.split_once(':')?;
            let (a, b) = v.split_once(',')?;
            Some((t.trim().parse::<u64>().ok()?, a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
        }) {
            if k == play.ticks {
                pad.mouse = [yaw, elevation];
            }
        }
        // NEOPETS_TRACE_CAMSTICK="tick:x,y;tick:x,y;...": from each tick on, the right stick's
        // bytes (0 to 255, 128 centred; x 255 right, y 0 up) until the next entry (diagnostic).
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_CAMSTICK") {
            let mut set: Option<(u8, u8)> = None;
            for e in v.split(';') {
                let Some((t, xy)) = e.split_once(':') else { continue };
                let (Some(t), Some((x, y))) = (t.trim().parse::<u64>().ok(), xy.split_once(',')) else { continue };
                if t <= play.ticks {
                    set = x.trim().parse::<u8>().ok().zip(y.trim().parse::<u8>().ok());
                }
            }
            if let Some((x, y)) = set {
                (pad.right_x, pad.right_y) = (x, y);
            }
        }
        // NEOPETS_REPLAY=dir: a bug report's start state, then its input, tick by tick (debug_tools; close, not exact: enemies
        // and scripts are not in the snapshot).
        if let Some(r) = replay.as_mut() {
            r.apply(&mut play, &mut input);
        }
        // Whinny races (play/race.rs): the way in comes with the switch (NEOPETS_WHINNY_RACES here), as in the
        // window's frame.
        play.race_sync();
        play.tick(&input, pad);
        // The worlds whose lines a level's events and wheels show, read as the window's `sync_line_sources` reads them
        // (part 39: a wheel copy's prompts).
        let wanted: Vec<u32> = play.world.line_packs.iter().copied().filter(|p| !play.line_sources.contains_key(p)).collect();
        for p in wanted {
            let table = added_view::line_table(&mut archive.disc, &archive.index, p);
            play.line_sources.insert(p, table.map(std::sync::Arc::new));
        }
        // The user's dig sites' disc sites (part 48), read as the window's `sync_digs` reads them.
        added_view::read_dig_sources(archive, &mut play);
        // The added models' solid parts and the `solid box` things' boxes (part 56), read as the window's `sync_chests`
        // reads them.
        added_view::read_added_solids(archive, &mut play, &mut added_store);
        // A door's go event to one of the editor's own worlds (or the racetrack) is entered in place, as the
        // window's frame enters it.
        if let Some((pack, point)) = play.edit_go.take() {
            if play::quests::is_user_world(pack) {
                play.enter_user_world(pack, Some(point));
                println!("      went through a door to the user's world {pack}, point {point}, on tick {}", play.ticks);
            }
        }
        if let Some(trip) = play.land_trip.take() {
            // (A playtest's bot goes on in the new world.)
            let pilot = playtest.as_ref().and_then(|_| play.autopilot.take());
            match land(&mut archive.disc, &archive.index, &play, trip) {
                Ok(new) => {
                    play = new;
                    if pilot.is_some() {
                        play.autopilot = pilot;
                    }
                    println!("      the user's world {} on the land of world {}, on tick {}", trip.user, trip.base, play.ticks);
                }
                Err(e) => {
                    if pilot.is_some() {
                        play.autopilot = pilot;
                    }
                    println!("      the user's world {} on the land of {} failed: {e}", trip.user, trip.base)
                }
            }
        }
        // A boss piece's fight (part 21; part 55 in the trace): the developer menu's fight in the boss's own arena,
        // with this game waiting in it, as the window's frame makes it; when it is over, this game goes on.
        if let Some(start) = play.fight_start.take() {
            let tick = play.ticks;
            match boss_fight(&mut archive.disc, &archive.index, &play, &start.start) {
                Ok(new) => {
                    let home = std::mem::replace(&mut play, new);
                    play.begin_boss_trip(home, start);
                    if let Ok(second) = archive.disc.reopen() {
                        streamer = Streamer::start(second, archive.index.clone(), play.boot.clone());
                    }
                    println!("      boss fight {} on tick {tick}: {} in {}", start.piece, start.start.name, start.start.pack);
                }
                Err(e) => println!("      boss fight {} failed: {e}", start.start.name),
            }
        }
        if play.boss_trip_over() {
            let tick = play.ticks;
            if let Some(home) = play.end_boss_trip() {
                play = home;
                if let Ok(second) = archive.disc.reopen() {
                    streamer = Streamer::start(second, archive.index.clone(), play.boot.clone());
                }
                println!("      boss fight over on its game's tick {tick}: back in {} on tick {}, hp {}, {}", play.world.pack, play.ticks, play.player.hero_hp, play.last_boss);
            }
        }
        // NEOPETS_TRACE_MOVIES: a trace has no movie player; with this switch the queued movies
        // count as played at once and the hand-off runs (diagnostic).
        if crate::envs::var_os("NEOPETS_TRACE_MOVIES").is_some() && !play.state.movie_queue.is_empty() {
            for m in std::mem::take(&mut play.state.movie_queue) {
                play.state.movies.insert(m);
                println!("      movie {m} played (trace) on tick {}", play.ticks);
            }
            play.after_movies();
        }
        // NEOPETS_COOP=1 (diagnostic): player 2 joins on tick 1 and walks ahead, jumping every 90
        // ticks; its position is printed every 30 ticks (docs/MULTIPLAYER.md step 2).
        if crate::envs::var_os("NEOPETS_COOP").is_some() {
            if play.ticks == 1 {
                // NEOPETS_COOP_APART: the Multiplayer page's Stay together off (diagnostic).
                if crate::envs::var_os("NEOPETS_COOP_APART").is_some() {
                    play.coop_together = false;
                }
                // NEOPETS_COOP_RANGE: the Teleport distance (diagnostic).
                if let Some(r) = crate::envs::var("NEOPETS_COOP_RANGE").ok().and_then(|v| v.trim().parse::<f32>().ok()) {
                    play.coop_range = r;
                }
                // NEOPETS_COOP_NOREVIVE: the Multiplayer page's "Game over" (diagnostic).
                play.coop_revive = crate::envs::var_os("NEOPETS_COOP_NOREVIVE").is_none();
                // NEOPETS_COOP_TOR: player 2 is a second Tor (the Multiplayer page's choice).
                if crate::envs::var_os("NEOPETS_COOP_TOR").is_some() {
                    play.coop_partner = false;
                }
                println!("COOP player 2 joined: {}", play.add_player());
                // NEOPETS_COOP_PLAYERS=n (3 or 4): more players join (no input of their own; the
                // autopilot plays them with NEOPETS_TRACE_AUTO).
                for k in 3..=crate::envs::var("NEOPETS_COOP_PLAYERS").ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(2).min(4) {
                    println!("COOP player {k} joined: {}", play.add_player());
                }
                // NEOPETS_COOP_P1HP=n: player 1 starts with that much health (diagnostic).
                if let Some(h) = crate::envs::var("NEOPETS_COOP_P1HP").ok().and_then(|v| v.parse::<i32>().ok()) {
                    play.player.hero_hp = h;
                }
                // NEOPETS_COOP_HP=n: player 2 starts with that much health (diagnostic).
                if let (Some(h), Some(o)) = (crate::envs::var("NEOPETS_COOP_HP").ok().and_then(|v| v.parse::<i32>().ok()), play.others.first_mut()) {
                    o.hero_hp = h;
                    // 0: player 2 starts down.
                    if h <= 0 {
                        o.down = Some(0);
                        o.loco.state = neopets_sim::hero::DEAD;
                    }
                }
            }
            // NEOPETS_COOP_ATTACK: player 2 stands and attacks every 40 ticks instead (with
            // NEOPETS_TRACE_GOD player 1 is not hit).
            // NEOPETS_COOP_TALK="tick:name": player 2 put in front of that character pressing Square.
            if let Some((t, name)) = crate::envs::var("NEOPETS_COOP_TALK").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().ok(), b.to_string())) {
                if t == Some(play.ticks) {
                    let found = play.diag_p2_talk(&name);
                    println!("COOP talk: player 2 at {name} on tick {}: {found}", play.ticks);
                }
            }
            // NEOPETS_COOP_DROP=tick: the developer coin drop 6 units ahead of player 2 on that tick.
            if crate::envs::var("NEOPETS_COOP_DROP").ok().and_then(|v| v.parse::<u64>().ok()) == Some(play.ticks) && !play.others.is_empty() {
                play.swap_player(0);
                let n = play.dev_drop(160, 6.0);
                play.swap_player(0);
                println!("COOP drop ahead of player 2 on tick {}: {n} world items, NP {}", play.ticks, play.state.neopoints);
            }
            // NEOPETS_COOP_STILL: player 2 stands still.
            // NEOPETS_COOP_WALKFROM=n: player 2 stands until tick n, then walks.
            let wait = crate::envs::var("NEOPETS_COOP_WALKFROM").ok().and_then(|v| v.parse::<u64>().ok()).is_some_and(|n| play.ticks < n);
            let p2 = if wait || crate::envs::var_os("NEOPETS_COOP_STILL").is_some() {
                neopets_sim::hero::HeroInput::default()
            } else if crate::envs::var_os("NEOPETS_COOP_HERD").is_some() && !play.others.is_empty() {
                // NEOPETS_COOP_HERD: player 2 herds as `--trace-to herd` does player 1 (keeps
                // behind the nearest loose Whinny); with NEOPETS_TRACE_STAND player 1 stands. Each
                // Whinny's mode and the penned count every 60 ticks.
                play.swap_player(0);
                let goal = play.herd_goal();
                let p = play.player.loco.position();
                let (f, l) = play.player.camera.rows();
                play.swap_player(0);
                if play.ticks % 60 == 0 {
                    let q = play.others[0].loco.position();
                    let a = play.player.loco.position();
                    let w: Vec<String> = play.characters.iter().filter_map(|c| c.whinny.as_ref().map(|w| format!("{:?} p2 {:.0} p1 {:.0}", w.mode, (c.position[0] - q[0]).hypot(c.position[2] - q[2]), (c.position[0] - a[0]).hypot(c.position[2] - a[2])))).collect();
                    println!("COOP {} herd: penned {} | {}", play.ticks, play.characters.iter().filter(|c| c.whinny.as_ref().is_some_and(|w| w.penned())).count(), w.join(" | "));
                }
                match goal.filter(|g| (g[0] - p[0]).hypot(g[1] - p[2]) > 2.0) {
                    Some([tx, tz]) => {
                        let (dx, dz) = (tx - p[0], tz - p[2]);
                        let len = dx.hypot(dz).max(1e-6);
                        let forward = 0.7 * (dx * f[0] + dz * f[2]) / len / f[0].hypot(f[2]).max(1e-6);
                        let side = 0.7 * (dx * l[0] + dz * l[2]) / len;
                        neopets_sim::hero::HeroInput { forward, side, ..Default::default() }
                    }
                    None => neopets_sim::hero::HeroInput::default(),
                }
            } else if let Some(t) = crate::envs::var("NEOPETS_COOP_POWER").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
                // NEOPETS_COOP_POWER=t: player 2 presses attack on tick t and holds it 80 ticks
                // (a power attack with a Mote in word 2).
                let held = play.ticks >= t && play.ticks < t + 80;
                if play.ticks % 10 == 0 {
                    println!("COOP {} power: p2 attack {:?} mp {:?} | {}", play.ticks, play.others.first().and_then(|o| o.attack.as_ref().map(|a| (a.sub, a.f))), play.others.first().map(|o| o.hero_mp), play.last_mote);
                }
                neopets_sim::hero::HeroInput { attack: play.ticks == t, attack_held: held, ..Default::default() }
            } else if crate::envs::var("NEOPETS_COOP_CLIMB").is_ok_and(|v| v.trim().parse::<u64>().map_or(true, |n| n <= 1 || play.ticks < n)) {
                // NEOPETS_COOP_CLIMB: player 2 pushes the stick forward (no jumps); "=n" (above 1)
                // lets go from tick n.
                neopets_sim::hero::HeroInput { forward: 1.0, ..Default::default() }
            } else if crate::envs::var_os("NEOPETS_COOP_GUARD").is_some() {
                // NEOPETS_COOP_GUARD: player 2 holds the guard button.
                neopets_sim::hero::HeroInput { guard: true, ..Default::default() }
            } else if crate::envs::var_os("NEOPETS_COOP_ATTACK").is_some() {
                // NEOPETS_COOP_TURN=n: first n ticks pushing the stick back (turning player 2 round).
                let turn = crate::envs::var("NEOPETS_COOP_TURN").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
                if play.ticks <= turn {
                    neopets_sim::hero::HeroInput { forward: -1.0, ..Default::default() }
                } else {
                    neopets_sim::hero::HeroInput { attack: play.ticks % 40 == 20, attack_held: play.ticks % 40 >= 20 && play.ticks % 40 < 26, ..Default::default() }
                }
            } else {
                neopets_sim::hero::HeroInput { forward: 1.0, jump: play.ticks % 90 == 45, ..Default::default() }
            };
            let mut p2 = p2;
            // NEOPETS_COOP_SWITCH=t: on tick t the story switches player 1 to the other hero; the
            // heroes of both players are printed every 30 ticks after.
            if let Some(t) = crate::envs::var("NEOPETS_COOP_SWITCH").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
                if play.ticks == t {
                    play.diag_story_switch();
                    println!("COOP switch requested on tick {t}: {}", play.last_swap);
                }
                if play.ticks > t && play.ticks % 30 == 0 {
                    println!("COOP {} heroes: player 1 hero {}, player 2 hero {:?} hp {:?}, swap running {}", play.ticks, play.hero_index, play.others.first().map(|o| o.who), play.others.first().map(|o| (o.hero_hp, o.hero_max)), play.swap.is_some());
                }
            }
            // NEOPETS_COOP_AT="x,z,y@t": player 2 put there on tick t, facing as player 1, and its
            // state printed every 10 ticks after.
            if let Some((at, t)) = crate::envs::var("NEOPETS_COOP_AT").ok().and_then(|v| {
                let (a, t) = v.split_once('@')?;
                let n: Vec<f32> = a.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                Some(([*n.first()?, *n.get(2)?, *n.get(1)?], t.trim().parse::<u64>().ok()?))
            }) {
                let f = play.player.loco.facing;
                if let Some(o) = play.others.first_mut() {
                    if play.ticks == t {
                        o.loco.teleport(at, f);
                    }
                    if play.ticks > t && play.ticks % 10 == 0 {
                        let q = o.loco.position();
                        println!("COOP {} p2 at ({:.2}, {:.2}, {:.2}) state {} ladder {} ledge {} hang {}", play.ticks, q[0], q[1], q[2], o.loco.state, o.ladder.is_some(), o.ledge.is_some(), o.hang.is_some());
                    }
                }
            }
            // NEOPETS_TRACE_COOPGUARD: player 2's state, guard timer and clip every 10 ticks while
            // its guard timer runs (user reports 353 and 354).
            if crate::envs::var_os("NEOPETS_TRACE_COOPGUARD").is_some() && play.ticks % 10 == 0 {
                if let Some(o) = play.others.first().filter(|o| o.guard_timer > 0) {
                    println!("COOPGUARD {} p2 state {} guard timer {} clip {} weapon drawn {}", play.ticks, o.loco.state, o.guard_timer, o.hero.clip_state().action, o.weapon_drawn);
                }
            }
            // NEOPETS_COOP_CHEST="g@t": on tick t player 2 is put at script group g's locator 0
            // (a chest's) with player 1 twenty units back, and presses Square every 20 ticks
            // after; held items and the group's state every 20 ticks.
            if let Some((g, t)) = crate::envs::var("NEOPETS_COOP_CHEST").ok().as_deref().and_then(|v| v.split_once('@')).and_then(|(a, b)| Some((a.trim().parse::<usize>().ok()?, b.trim().parse::<u64>().ok()?))) {
                if play.ticks == t {
                    if let Some((at, d)) = play.diag_group_spot(g) {
                        play.player.loco.teleport([at[0] - d[0] * 20.0, at[1] + 1.0, at[2] - d[2] * 20.0], d);
                        if let Some(o) = play.others.first_mut() {
                            o.loco.teleport([at[0], at[1] + 0.5, at[2]], d);
                        }
                        println!("COOP chest: player 2 put at group {g}'s locator {at:?}");
                    }
                }
                if play.ticks > t && play.ticks % 20 == 0 {
                    p2.square = true;
                    let mut held: Vec<(u16, u32)> = play.state.items.iter().map(|(k, v)| (*k, *v)).collect();
                    held.sort_unstable();
                    println!("COOP {} chest: p2 caption {:?} items {:?} {}", play.ticks, play.others.first().map(|o| o.captions.0), held, play.last_door);
                }
            }
            // NEOPETS_COOP_MENUUSE="t:id": on tick t player 2's item screen uses item id (the
            // item screen's command, run as the menu's player 2), and both players' health then.
            if let Some((t, id)) = crate::envs::var("NEOPETS_COOP_MENUUSE").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u16>().ok()?))) {
                if play.ticks == t {
                    play.menu_player = 1;
                    play.as_menu_player(|p| p.item_command(&menus::Command::UseItem(id)));
                    play.menu_player = 0;
                    println!("COOPMENU {}: player 2's item screen used {id}: p1 hp {} p2 hp {:?}", play.ticks, play.player.hero_hp, play.others.first().map(|o| o.hero_hp));
                }
            }
            // NEOPETS_COOP_DEADLY=t: on tick t player 2 is dropped onto the deadly ground nearest
            // player 1 (within 300), and its place and health every 10 ticks after.
            if let Some(t) = crate::envs::var("NEOPETS_COOP_DEADLY").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
                if play.ticks == t {
                    let a = play.player.loco.position();
                    let spot = play.diag_deadly_near(a[0], a[2], 300.0);
                    println!("COOP deadly: nearest deadly ground {spot:?} (player 1 at {a:?})");
                    if let (Some(at), Some(o)) = (spot, play.others.first_mut()) {
                        let f = o.loco.facing;
                        o.loco.teleport([at[0], at[1] + 1.0, at[2]], f);
                    }
                }
                if play.ticks > t && play.ticks <= t + 120 && play.ticks % 10 == 0 {
                    if let Some(o) = play.others.first() {
                        let q = o.loco.position();
                        println!("COOP {} deadly: p2 at {:?} hp {} probe {} | {}", play.ticks, q.map(|v| v.round()), o.hero_hp, play.diag_probe(q[0], q[2], q[1] + 2.5), play.last_hurt);
                    }
                }
            }
            // NEOPETS_COOP_HURT1=t: player 1 takes a hit of 9,999 on tick t; both players' downs,
            // player 1's state and the game-over page every 20 ticks after.
            if let Some(t) = crate::envs::var("NEOPETS_COOP_HURT1").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
                if play.ticks == t {
                    play.diag_hurt(9999.0);
                }
                if play.ticks > t && play.ticks % 20 == 0 {
                    println!("COOP {} downs: p1 {:?} state {} p2 {:?}; page {:?} flag E {}", play.ticks, play.player.down, play.player.loco.state, play.others.first().map(|o| o.down), play.death.page, play.death.flag_e);
                }
            }
            // NEOPETS_COOP_SQUARE="t[,t...]": player 2 presses Square on those ticks, and its
            // caption is printed then.
            if crate::envs::var("NEOPETS_COOP_SQUARE").is_ok_and(|v| v.split(',').any(|t| t.trim().parse::<u64>().ok() == Some(play.ticks))) {
                p2.square = true;
                println!("COOP {} square: p2 caption {:?}", play.ticks, play.others.first().map(|o| o.captions.0));
            }
            // NEOPETS_COOP_BOX: player 2 presses Square in talk boxes every 10 ticks instead of
            // player 1 (player 2 moves the boxes on).
            if crate::envs::var_os("NEOPETS_COOP_BOX").is_some() && play.dialogue_open && play.ticks % 10 == 5 {
                p2.square = true;
            }
            // NEOPETS_COOP_DOOR="n@t[;n@t...]": on tick t player 2 is put in door plane n of the
            // world then current (player 1 fifteen units back; the planes are listed then) and
            // presses Square every 20 ticks after the first; player 2's caption, the door line and
            // the world every 10 ticks.
            if let Ok(v) = crate::envs::var("NEOPETS_COOP_DOOR") {
                let doors: Vec<(usize, u64)> = v.split(';').filter_map(|e| {
                    let (n, t) = e.split_once('@')?;
                    Some((n.trim().parse().ok()?, t.trim().parse().ok()?))
                }).collect();
                for &(n, t) in &doors {
                    if play.ticks != t {
                        continue;
                    }
                    for (k, pl) in play.world.planes.iter().enumerate() {
                        println!("COOP door plane {k} of {}: at ({:.1}, {:.1}, {:.1}) normal ({:.2}, {:.2}, {:.2}) width {:.1} height {:.1}", play.world.pack, pl.p[0], pl.p[1], pl.p[2], pl.f[0], pl.f[1], pl.f[2], pl.w, pl.h);
                    }
                    if let Some(pl) = play.world.planes.get(n).copied() {
                        let at = [pl.p[0] + pl.d[0] * pl.w * 0.5 + pl.q[0] * 0.5, pl.p[1] + pl.d[1] * pl.w * 0.5 + pl.q[1] * 0.5, pl.p[2] + pl.d[2] * pl.w * 0.5 + pl.q[2] * 0.5];
                        let face = [-pl.f[0], 0.0, -pl.f[2]];
                        play.player.loco.teleport([at[0] + pl.f[0] * 15.0, at[1] + 2.0, at[2] + pl.f[2] * 15.0], face);
                        if let Some(o) = play.others.first_mut() {
                            o.loco.teleport(at, face);
                        }
                        println!("COOP door: player 2 put in door {n} of {} at ({:.1}, {:.1}, {:.1})", play.world.pack, at[0], at[1], at[2]);
                    }
                }
                let first = doors.iter().map(|d| d.1).min().unwrap_or(u64::MAX);
                if play.ticks > first && play.ticks % 20 == 0 {
                    p2.square = true;
                }
                if play.ticks > first && play.ticks % 10 == 0 {
                    let q = play.others.first().map(|o| (o.loco.position(), o.captions.0));
                    let a = play.player.loco.position();
                    println!("COOP {} door: world {} job {:?} p2 {:?} | p1 ({:.1}, {:.1}, {:.1}) | {}", play.ticks, play.world.pack, play.job, q, a[0], a[1], a[2], play.last_door);
                }
            }
            // NEOPETS_COOP_DRINK: below half health player 2 opens its own quick panel, moves to
            // the first entry it owns and presses Cross (as the trace's own drink above).
            if crate::envs::var_os("NEOPETS_COOP_DRINK").is_some() {
                if let Some(o) = play.others.first_mut() {
                    if o.hero_hp > 0 && o.hero_hp < o.hero_max / 2 {
                        let owned = (0..4).find(|&k| {
                            let id = o.quick.entries[k];
                            id >= 0 && play.state.items.get(&(id as u16)).is_some_and(|&n| n > 0)
                        });
                        if !o.quick.open {
                            o.dpad.up |= play.ticks % 20 == 0;
                        } else {
                            match owned {
                                Some(k) if o.quick.selection == k => p2.jump = true,
                                Some(0) => o.dpad.right = true,
                                Some(1) => o.dpad.up = true,
                                Some(2) => o.dpad.left = true,
                                Some(_) => o.dpad.down = true,
                                None => o.dpad.triangle = true,
                            }
                        }
                        if play.ticks % 10 == 0 {
                            println!("COOP {} drink: p2 hp {} panel open {} entries {:?} selection {} owned {:?}; p1 panel open {}", play.ticks, o.hero_hp, o.quick.open, o.quick.entries, o.quick.selection, owned, play.quick.open);
                        }
                    }
                }
            }
            // NEOPETS_TRACE_AUTO with co-op: the autopilot plays player 2 as well (a companion),
            // and players 3 and 4 when they joined.
            let mut p2s: Vec<_> = (0..play.others.len()).map(|k| (if k == 0 { p2 } else { neopets_sim::hero::HeroInput::default() }, neopets_sim::camera::CameraPad::default())).collect();
            play.coop_autopilot(&mut p2s);
            play.coop_step(&p2s);
            // NEOPETS_TRACE_SPREAD (diagnostic): how the autoplay players spread out: each tick,
            // every player's distance to player 1 and between the others, and the ticks two of
            // them went for the same enemy or item; printed every minute and at the end.
            if crate::envs::var_os("NEOPETS_TRACE_SPREAD").is_some() && !play.others.is_empty() {
                let a = play.player.loco.position();
                let flat = |p: [f32; 3], q: [f32; 3]| (p[0] - q[0]).hypot(p[2] - q[2]);
                let pos: Vec<[f32; 3]> = play.others.iter().map(|o| o.loco.position()).collect();
                spread.0 += 1;
                for (k, p) in pos.iter().enumerate() {
                    spread.1 += flat(*p, a) as f64;
                    for q in &pos[k + 1..] {
                        spread.2 += flat(*p, *q) as f64;
                        spread.3 += 1;
                    }
                }
                let targets: Vec<String> = play.autopilot_targets().into_iter().flatten().filter(|t| t.starts_with("Enemy") || t.starts_with("Item")).collect();
                if (1..targets.len()).any(|k| targets[..k].contains(&targets[k])) {
                    spread.4 += 1;
                }
                if play.ticks % 3600 == 0 {
                    let n = spread.0.max(1) as f64;
                    println!("      SPREAD tick {}: mean helper distance to player 1 {:.1}, mean between helpers {:.1}, same enemy or item {:.0} % of ticks | targets {:?}", play.ticks, spread.1 / (n * pos.len() as f64), spread.2 / (spread.3.max(1) as f64), 100.0 * spread.4 as f64 / n, play.autopilot_targets());
                }
            }
            if play.ticks % 30 == 0 {
                if let Some(o) = play.others.first() {
                    let q = o.loco.position();
                    let a = play.player.loco.position();
                    println!("COOP {} p2 ({:.1}, {:.1}, {:.1}) state {} clip {} hp {} down {:?} | p1 ({:.1}, {:.1}, {:.1}) hp {} down {:?} state {} | p2 eye ({:.1}, {:.1}, {:.1}) | p2 line {:?}", play.ticks, q[0], q[1], q[2], o.loco.state, o.hero.clip_state().action, o.hero_hp, o.down, a[0], a[1], a[2], play.player.hero_hp, play.player.down, play.player.loco.state, o.camera.eye[0], o.camera.eye[1], o.camera.eye[2], o.down_line.as_deref().map(String::from_utf8_lossy));
                    let near: Vec<String> = play.characters.iter().filter(|c| c.enemy.is_some() && (c.position[0] - q[0]).hypot(c.position[2] - q[2]) < 15.0).map(|c| format!("{} hp {} at {:.1}", c.name, c.hp, (c.position[0] - q[0]).hypot(c.position[2] - q[2]))).collect();
                    println!("COOP {} enemies near p2: {} | p2 lock {:?} targets {} p1 lock {:?} targets {}", play.ticks, near.join(", "), o.lock, o.targets.records.len(), play.player.lock, play.player.targets.records.len());
                    println!("COOP {} p2 hud c {} g0 {} health {:?} | p1 hud c {} g0 {} health {:?}", play.ticks, o.hud.c, o.hud.g0, o.hud.health, play.hud.c, play.hud.g0, play.hud.health);
                }
            }
        }
        // NEOPETS_TRACE_CHECKSUM: the state checksum after each tick (docs/MULTIPLAYER.md step 1).
        if crate::envs::var_os("NEOPETS_TRACE_CHECKSUM").is_some() {
            println!("CHECKSUM {} {:016x}", play.ticks, play.checksum());
        }
        // Loads go through the same background loader as the window; the trace does not wait.
        for line in streamer.pump(&mut play) {
            println!("      {line}");
        }
        // A replaced exterior's load holds the game: no tick passes until the world is there.
        while play.load_blocks() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            for line in streamer.pump(&mut play) {
                println!("      {line}");
            }
        }
        if let Some((line, at)) = play.message {
            if at == play.ticks {
                let text = play.world.lines.line(line as usize).map(|l| format!("{}: {}", play.talk_partner.as_deref().unwrap_or(&l.speaker), l.text));
                println!("      LevelMsg line {line} on tick {at}: {text:?}");
            }
        }
        let now_scene = play.scene_status();
        if now_scene != scene {
            println!("      scene on tick {}: {now_scene}", play.ticks);
            scene = now_scene;
        }
        let now: Vec<usize> = (0..14).filter(|&i| play.player.statuses.active(i)).collect();
        if now != statuses_shown {
            println!("      hero statuses {now:?} on tick {} (hp {}, mp {})", play.ticks, play.player.hero_hp, play.player.hero_mp);
            statuses_shown = now;
        }
        // NEOPETS_TRACE_BARS (co-op): every 30 ticks each player's monster bar (target, timer).
        if crate::envs::var_os("NEOPETS_TRACE_BARS").is_some() && play.ticks % 30 == 0 {
            let bar = |m: &neopets_sim::hud::MonsterBar| (m.target, m.name.clone(), m.t);
            println!("      BARS tick {}: player 1 {:?} | others {:?}", play.ticks, bar(&play.monster_bar), play.others.iter().map(|o| bar(&o.monster_bar)).collect::<Vec<_>>());
        }
        // NEOPETS_TRACE_CLIPS (co-op): every 10 ticks each player's clip and its progress, with
        // whether a box is open.
        if crate::envs::var_os("NEOPETS_TRACE_CLIPS").is_some() && play.ticks % 10 == 0 {
            let clip = |c: neopets_sim::hero::ClipState| (c.action, (c.progress * 100.0).round() / 100.0);
            let others: Vec<_> = play.others.iter().map(|o| (o.loco.state, clip(o.hero.clip_state()), o.loco.rate)).collect();
            println!("      CLIPS tick {} box {}: player 1 {:?} | others {:?}", play.ticks, play.dialogue_open, (play.player.loco.state, clip(play.player.hero.clip_state()), play.player.loco.rate), others);
        }
        if !play.last_pickup.is_empty() && play.last_pickup != last_pickup {
            last_pickup = play.last_pickup.clone();
            println!("      {last_pickup}");
            // NEOPETS_TRACE_COOPPICK in co-op: whose pickup displays are showing (the popup,
            // the gain line, the full showcase's owner).
            if crate::envs::var_os("NEOPETS_TRACE_COOPPICK").is_some() && !play.others.is_empty() {
                let show = |c: Option<play::Corner>| c.map(|c| (c.id, c.mode));
                let others: Vec<_> = play.others.iter().map(|o| (show(o.corner), o.coin_line)).collect();
                println!("      COOPSHOW tick {}: player 1 popup {:?} line {:?} | others {:?} | showcase owner {:?}", play.ticks, show(play.corner), play.price_lines[0], others, play.showcase.as_ref().map(|s| s.seat));
            }
        }
        if !play.last_hurt.is_empty() && play.last_hurt != last_hurt {
            last_hurt = play.last_hurt.clone();
            println!("      hero {last_hurt} on tick {}", play.ticks);
        }
        if !play.last_hit.is_empty() && play.last_hit != last_hit {
            last_hit = play.last_hit.clone();
            println!("      {last_hit} on tick {}", play.ticks);
        }
        if !play.last_mote.is_empty() && play.last_mote != last_mote {
            last_mote = play.last_mote.clone();
            println!("      {last_mote}");
        }
        if !play.last_status.is_empty() && play.last_status != last_status {
            last_status = play.last_status.clone();
            println!("      {last_status}");
        }
        if !play.last_pet.is_empty() && play.last_pet != last_pet {
            last_pet = play.last_pet.clone();
            println!("      {last_pet}");
        }
        if play.state.flags != flags_seen {
            let on: Vec<u16> = play.state.flags.difference(&flags_seen).copied().collect();
            let off: Vec<u16> = flags_seen.difference(&play.state.flags).copied().collect();
            println!("      flags on {on:?} off {off:?} on tick {}", play.ticks);
            flags_seen = play.state.flags.clone();
        }
        if play.ticks == 2 || (play.ticks % 600 == 0 && play.ticks > 0) {
            let w = &play.world;
            let list: Vec<String> = w.object_anims.iter().enumerate().filter(|(_, o)| o.scripted).map(|(i, o)| format!("{i}:{}{}", o.state, if play.object_matrix(w.pack, i).is_some() { "" } else { " hidden" })).collect();
            let shown = (0..w.objects.len()).filter(|&i| play.object_matrix(w.pack, i).is_some()).count();
            println!("      objects of {} ({} in all, {shown} drawn) on tick {}: scripted [{}]", w.pack, w.objects.len(), play.ticks, list.join(", "));
            println!("      hero lights ({} light-set records): {}", w.lights.len(), play.light_summary());
            let on: Vec<usize> = play.foliage.get(&w.pack).map(|p| p.iter().map(|q| usize::from(q.on)).collect()).unwrap_or_default();
            println!("      placed records on: [{}]", play.placed_summary());
            let off = play.characters.iter().filter(|c| c.inactive && !c.deactivated).count();
            println!("      zones: grid {} row {} key {}; patches on {} of {}; characters {} ({off} cell-off), enemies {:?}", w.zones.as_ref().map_or(0, |g| g.blocks.len()), play.zones.row, play.zones.key, on.iter().sum::<usize>(), on.len(), play.characters.len(), play.characters.iter().filter(|c| c.enemy.is_some()).map(|c| (c.pack, c.name.as_str(), c.inactive)).collect::<Vec<_>>());
        }
        if play.state.timer.visible && play.ticks % 120 == 0 {
            println!("      timer on tick {}: {:.3} s ({}, limit {})", play.ticks, play.state.timer.value, if play.state.timer.up { "up" } else { "down" }, play.state.timer.limit);
        }
        if let Some(o) = play.shake_now.filter(|_| play.ticks % 10 == 0) {
            println!("      shake on tick {}: side {:.4} up {:.4} aim {:?} (amplitude {:.3})", play.ticks, o.side, o.up, o.aim, play.shake.amplitude);
        }
        if !play.last_fx.is_empty() && play.last_fx != last_fx {
            last_fx = play.last_fx.clone();
            println!("      {last_fx}");
        }
        if !play.last_swap.is_empty() && play.last_swap != last_swap {
            last_swap = play.last_swap.clone();
            println!("      {last_swap}");
        }
        // NEOPETS_TRACE_STATUS="code,seconds": the status on the hero at tick 60, and the hero's
        // colour-slot vector every 15 ticks while it is not white.
        if let Some((code, secs)) = crate::envs::var("NEOPETS_TRACE_STATUS").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.trim().parse::<i32>().ok()?, b.trim().parse::<i32>().ok()?))
        }) {
            if play.ticks == 60 {
                play.player.statuses.apply(code, secs);
            }
            if let Some(t) = play.status_tint(None).filter(|_| play.ticks % 15 == 0) {
                println!("      hero tint ({:.3}, {:.3}, {:.3}) on tick {}", t[0], t[1], t[2], play.ticks);
            }
        }
        // NEOPETS_TRACE_SWITCH="tick,...": the chord (L1 held, R1 newly pressed) on those ticks.
        if switch_at.contains(&(play.ticks + 1)) {
            play.l1_latch = true;
            play.r1_latch = true;
        }
        // NEOPETS_TRACE_SWITCHKEY="tick,...": this build's Switch hero input on those ticks.
        if crate::envs::var("NEOPETS_TRACE_SWITCHKEY").unwrap_or_default().split(',').filter_map(|t| t.trim().parse::<u64>().ok()).any(|k| k == play.ticks + 1) {
            play.switch_latch = true;
        }
        if !play.last_summon.is_empty() && play.last_summon != last_summon {
            last_summon = play.last_summon.clone();
            println!("      {last_summon}");
        }
        if !play.last_boss.is_empty() && play.last_boss != last_boss {
            last_boss = play.last_boss.clone();
            println!("      {last_boss}");
        }
        if !play.last_door.is_empty() && play.last_door != last_door {
            last_door = play.last_door.clone();
            println!("      {} on tick {}", last_door, play.ticks);
            // A door trace goes on through door 0 of each world it arrives in, twice more.
            let arrived = last_door.starts_with("landed") || last_door.starts_with("entered") || last_door.contains("into the") || last_door.contains("left the");
            if arrived && to.is_some_and(|t| t[1] == 1.0) && hops < 2 {
                hops += 1;
                route = play.stand_before_door(0).map(|m| vec![m]).unwrap_or_default();
                println!("      hop {hops}: standing before door 0 of {}", play.world.pack);
            }
        }
        let (p, b) = (play.player.loco.position(), &play.player.loco.body);
        println!(
            "{:5} pos ({:9.3} {:8.3} {:9.3}) state {:2} phase {:2} action {:3} gap {:8.3} vy {:7.3} n ({:.2} {:.2} {:.2})",
            play.ticks, p[0], p[1], p[2], play.player.loco.state, play.player.loco.phase, play.player.loco.action(), b.gap, b.velocity[1],
            b.normal[0], b.normal[1], b.normal[2]
        );
        // In state 27: the rope phase, the prompt shown and the held models (reports 286, 287).
        if play.player.loco.state == neopets_sim::rope::STATE {
            let line = play.rope_line().map(|(m, q)| format!(" muzzle {:.2?} end {:.2?}", m, q)).unwrap_or_default();
            println!("      rope phase {:?} prompt {:?} held {:?}{line}", play.player.rope_hero.map(|h| h.phase), play.prompt_shown, play.hero_items().iter().map(|i| i.0).collect::<Vec<_>>());
        }
        // NEOPETS_TRACE_FACING: the facing, the stick target and the body velocity too.
        if crate::envs::var_os("NEOPETS_TRACE_FACING").is_some() {
            println!("      facing {:?} target {:?} velocity {:?} root {:?} camera rows {:?}", play.player.loco.facing, play.player.loco.target, b.velocity, play.player.root_step, play.player.camera.rows()); println!("      eye {:?} focus {:?}", play.player.camera.eye, play.player.camera.focus);
        }
        if play.ticks % 60 == 0 {
            println!("      {}", play.status_camera());
            println!("      {}", play.status_worlds());
        }
        // The trace has no audio side: every slot's block counts as loaded, and the cue
        // requests are printed (one-shot plays only).
        let slots: Vec<u32> = play.sound.slots.iter().flatten().copied().collect();
        play.sound.loaded.extend(slots);
        let requests = play.sound.requests.clone();
        if let Some(v) = voices.as_mut() {
            v.trace_pass(&mut play, archive);
        }
        play.sound.requests.clear();
        let plays: Vec<String> = requests
            .into_iter()
            .filter_map(|r| match r {
                neopets_sim::sound::Request::Play { block, cue, volume, pan, .. } => Some(format!("{block}:{cue} at {volume}{}", pan.map_or(String::new(), |p| format!(" pan {p}")))),
                _ => None,
            })
            .collect();
        if !plays.is_empty() {
            println!("      cues {plays:?} on tick {}", play.ticks);
        }
        let emotes = std::mem::take(&mut play.emote_requests);
        if let Some(&(bank, start, len)) = emotes.first() {
            let Archive { disc, index } = &mut *archive;
            let clip = index.read(disc, bank).ok().and_then(|b| b.get(start as usize * 2048..(start + len) as usize * 2048).map(neopets_data::audio::vag));
            let info = match clip {
                Some(Ok((pcm, name))) => format!("{name:?}, {:.2} s", pcm.seconds()),
                Some(Err(e)) => e,
                None => "out of range".into(),
            };
            println!("      emote clips {emotes:?} on tick {}: {info}", play.ticks);
        }
        if play.dialogue_open && play.ticks % 15 == 0 {
            let partner = play.talk_partner_view();
            println!("      talking: hero main {} | partner {partner:?}", play.player.hero.action());
        }
        let stingers = std::mem::take(&mut play.stinger_requests);
        if !stingers.is_empty() {
            println!("      stingers {stingers:?} on tick {}", play.ticks);
        }
        play.stinger_playing = false;
        if play.save_prompt != save_prompt {
            save_prompt = play.save_prompt;
            println!("      save prompt {} on tick {}", if save_prompt { "shown" } else { "hidden" }, play.ticks);
        }
        if std::mem::take(&mut play.save_open) {
            println!("      save screen opened on tick {}; restart point {:?}", play.ticks, play.restart);
        }
    }
    if playtest.is_some() {
        play.playbot_finish();
        for line in play.playbot_lines() {
            println!("PLAYTEST {line}");
        }
    }
    let mut held: Vec<(u16, u32)> = play.state.items.iter().map(|(k, v)| (*k, *v)).collect();
    held.sort_unstable();
    for line in play.duel_report() {
        println!("{line}");
    }
    if let Some(r) = play.autopilot_report() {
        println!("{r}");
    }
    println!("Held items at the end: {held:?}; {} NP; weapon {:?}, shield {:?}, entries {:?}; weapon drawn {}, shield raised {}, cloak {}", play.state.neopoints, play.weapon, play.shield, play.equipment.entries, play.player.weapon_drawn, play.player.shield_raised, play.wears_cloak(play.hero_index));
    // NEOPETS_TRACE_ITEM_MODELS: the world items left in each pool, and whether each has a model.
    if crate::envs::var_os("NEOPETS_TRACE_ITEM_MODELS").is_some() {
        let mut boot = None;
        for (pack, pool) in &play.pools {
            for it in pool.slots.iter().flatten() {
                let has = matches!(item_model(&mut archive.disc, &archive.index, &mut boot, it.id as u32, *pack), Ok(Some(_)));
                println!("ITEM MODELS world item {} {} in {pack} at ({:.1}, {:.1}, {:.1}) model {has}", it.id, play.item_label(it.id), it.position[0], it.position[1], it.position[2]);
            }
        }
    }
    if save_test {
        let path = "private/saves/trace.bin";
        let mut file = read_save(path).unwrap_or_default();
        // NEOPETS_TRACE_SAVE_SLOT=k: write slot k of the trace file instead of slot 0.
        let k = crate::envs::var("NEOPETS_TRACE_SAVE_SLOT").ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0).min(neopets_sim::save::SLOTS - 1);
        play.write_slot(&mut file.slots[k], &save_date());
        file.slots.swap(0, k);
        let s = &file.slots[0];
        println!(
            "Saved slot 0: keys {:?}, location {:?}, date {:?}, tier {}, wallet {}, pools {:?}, maxima {:?}, motes {:?}, entries {:?}",
            [s.key(0), s.key(1), s.key(2)],
            String::from_utf8_lossy(s.location()),
            String::from_utf8_lossy(s.date()),
            s.tier(),
            s.i32(neopets_sim::save::at::WALLET),
            s.pools(0),
            s.maximum_words(0),
            (0..2).map(|h| (0..3).map(|i| s.mote(h, i)).collect::<Vec<_>>()).collect::<Vec<_>>(),
            s.adds().iter().map(|a| (a.0, a.1, a.3, a.4)).collect::<Vec<_>>()
        );
        file.slots.swap(0, k);
        if let Err(e) = write_save(path, &file) {
            eprintln!("Save failed: {e}");
            std::process::exit(1);
        }
        let mut back = read_save(path).expect("the file just written reads back");
        assert_eq!(back, file);
        back.slots.swap(0, k);
        file.slots.swap(0, k);
        assert_eq!(back, file);
        println!("Before: {}", play.status());
        match load_game(archive, &play, &back.slots[0]) {
            Ok(loaded) => {
                println!("Loaded: {}", loaded.status());
                println!("        {}", loaded.status_worlds());
                let summary = |p: &play::Play| {
                    let mut inv: Vec<_> = p.state.items.iter().map(|(k, v)| (*k, *v)).collect();
                    inv.sort();
                    format!("weapon {:?}, shield {:?}, items {inv:?}, flags {:?}, luck {}, statuses {:?}, restart {:?}, collected {:?}, maps {:?}", p.weapon, p.shield, p.state.flags, p.luck, p.player.statuses.timers, p.restart, p.state.collected, p.state.maps)
                };
                println!("Round trip before: {}", summary(&play));
                println!("Round trip after:  {}", summary(&loaded));
            }
            Err(e) => eprintln!("Load failed: {e}"),
        }
    }
}

/// The movie table and headers (SPEC-0026, SPEC-0008), read once from the disc.
fn setup_movies(mut commands: Commands, archive: Option<ResMut<Archive>>) {
    let Some(mut archive) = archive else { return };
    match movie_view::Movies::load(&mut archive.disc) {
        Ok(m) => commands.insert_resource(m),
        Err(e) => eprintln!("movies: {e}"),
    }
}

/// Bevy's GPU light clustering off (its CPU path instead): with no point lights, spotlights,
/// light probes or decals in the game (see the camera's ClusterConfig), the GPU path still set up
/// buffers and ran its compute passes every frame, about 0.35 ms of setup and 0.18 ms of
/// command recording on the render thread (performance pass of 2026-11-12). The CPU path has
/// nothing to cluster. NEOPETS_GPU_CLUSTERING keeps the GPU path (diagnostic).
fn no_gpu_clustering(settings: Option<ResMut<bevy::light::cluster::GlobalClusterSettings>>) {
    if crate::envs::var_os("NEOPETS_GPU_CLUSTERING").is_some() {
        return;
    }
    if let Some(mut s) = settings {
        s.gpu_clustering = None;
    }
}

fn setup_play(mut commands: Commands, request: Option<Res<PlayRequest>>, archive: Option<ResMut<Archive>>) {
    let (Some(request), Some(mut archive)) = (request, archive) else { return };
    let Archive { disc, index } = &mut *archive;
    // `--flag N` (repeatable): diagnostic story flags set before the start world's Init.
    match play::Play::load_with_flags(disc, index, request.0, PLAY_OUTFIT, &request.4) {
        Ok(mut play) => {
            // SPEC-0021 New game: the starting kit (the Farmer's Clothes in the body entry and
            // the Juppies), as Quit's restart gives it (`Play::load`); the window's first game
            // had none, so a New Game from the title showed no starting clothes (user's report,
            // again). Not with diagnostic story flags (`--flag`), a start somewhere else.
            if request.4.is_empty() {
                play.new_game_kit();
            }
            // `--start x,z[,y]`: diagnostic start point; `--look x,z`: diagnostic start facing.
            if let Some([x, z, c]) = request.5 {
                play.place_at(x, z, c);
            }
            if let Some([x, z]) = request.1 {
                play.face_point(x, z);
            }
            // `--give N`: diagnostic equipment (no inventory yet).
            for &id in &request.2 {
                play.give(id);
            }
            // NEOPETS_TRACE_MOTES="w0,w1,w2" as in the trace: held Motes equipped (diagnostic).
            if let Ok(m) = crate::envs::var("NEOPETS_TRACE_MOTES") {
                for (word, id) in m.split(',').enumerate().filter_map(|(k, t)| Some((k, t.trim().parse::<u16>().ok()?))) {
                    play.item_command(&menus::Command::EquipMote { word, id });
                }
            }
            // NEOPETS_TRACE_PET="type,T" and NEOPETS_TRACE_QUICK=id as in the trace (diagnostic).
            if let Ok(v) = crate::envs::var("NEOPETS_TRACE_PET") {
                let mut it = v.split(',').filter_map(|t| t.trim().parse::<i32>().ok());
                if let (Some(ty), Some(t)) = (it.next(), it.next()) {
                    play.activate_pet(ty, t, t);
                }
            }
            if let Some(id) = crate::envs::var("NEOPETS_TRACE_QUICK").ok().and_then(|v| v.parse::<i32>().ok()) {
                play.quick.marker = id;
            }
            // NEOPETS_TRACE_ROBERTA=1: start as Roberta (diagnostic).
            if crate::envs::var("NEOPETS_TRACE_ROBERTA").is_ok_and(|v| v == "1") {
                play.trace_select_hero(1);
            }
            // NEOPETS_REED_FIELD=1: start on the reed field (the developer menu's test world).
            if crate::envs::var_os("NEOPETS_REED_FIELD").is_some() {
                let line = play.enter_reed_field();
                info!("{line}");
            }
            // The user's campaign (docs/EDITOR-ROADMAP.md part 51): offered on the title; `--campaign` without
            // `--title` starts its new game at once.
            let campaign = play::campaign::read();
            if let (Some(c), true, false) = (campaign.as_ref(), play::campaign::wanted().is_some(), request.3) {
                let line = play.start_campaign(c);
                info!("{line}");
            }
            // The HUD's art: the front-end database and texture sheet of resource 532.
            match index.read(disc, neopets_data::frontend::RESOURCE).and_then(|b| neopets_data::frontend::Frontend::parse(&b)) {
                Ok(f) => {
                    // The front-end flow: the card state with `--title`, else play directly.
                    let mut flow = menus::Flow::new(&f);
                    if !request.3 {
                        flow.set(&f, menus::PLAY);
                        // A direct play start counts as past the title for the music gate.
                        flow.title_seen = true;
                    }
                    // SPEC-0035 section 14.3: the row drawer's words (wrap 0x2DCDA8, pulse
                    // 0x2DCDB4 to 0x2DCDBC, bar width 0x2DCDC0, colours 0x2DCDC8 and 0x2DCDD0).
                    match neopets_data::archive::verified_boot_program(disc).and_then(|b| menus::RowWords::read(&b)) {
                        Ok(w) => flow.rows = w,
                        Err(e) => error!("No row drawer words: {e}"),
                    }
                    // SPEC-0025 Card message records: table 9 of resource 533, the substitution
                    // slots (0: card slot "1"; 1: the needed KB, 106 by the card side's rule) and
                    // the busy hold, trunc(seconds word 0x2DD410 x 60).
                    if let Ok(d) = index.read(disc, neopets_data::design::RESOURCE).and_then(|b| neopets_data::design::DesignTables::parse(&b)) {
                        flow.messages = (0..27).map(|i| d.message(i).unwrap_or_default()).collect();
                    }
                    flow.slots = vec![b"1".to_vec(), b"106".to_vec()];
                    // Part 51: the title's campaign line, the campaign chosen with `--campaign`.
                    flow.campaign_name = campaign.as_ref().map(play::campaign::title_name);
                    flow.campaign_on = flow.campaign_name.is_some() && play::campaign::wanted().is_some();
                    // SPEC-0026 Credits: table 15's rows, the colour table at 0x2DCFA8 (two sets
                    // of 8 words) and the roll's words at 0x2DCF84 to 0x2DCFA0.
                    if let Ok(d) = index.read(disc, neopets_data::design::RESOURCE).and_then(|b| neopets_data::design::DesignTables::parse(&b)) {
                        flow.credit_rows = d.credits();
                    }
                    if let Ok(boot) = neopets_data::archive::verified_boot_program(disc) {
                        if let Ok(c) = neopets_data::archive::boot_u32_table(&boot, 0x002D_CFA8, 16) {
                            flow.credit_colours = c.iter().map(|w| w.to_le_bytes()).collect();
                        }
                        // SPEC-0035 section 14.1: the item screen's 20 grid ids at 0x2DCF28.
                        if let Ok(g) = neopets_data::archive::boot_u32_table(&boot, 0x002D_CF28, 20) {
                            for (k, id) in g.iter().enumerate() {
                                flow.grid_ids[k] = *id as i32;
                            }
                        }
                        if let Ok(w) = neopets_data::archive::boot_u32_table(&boot, 0x002D_CF84, 8) {
                            flow.credit_words = Some(neopets_sim::credits::Words {
                                pitch: f32::from_bits(w[0]),
                                slow: f32::from_bits(w[1]),
                                fast: f32::from_bits(w[2]),
                                drop: -(w[3] as i32),
                                offset: w[4] as i32,
                                fade_top: w[5] as i32,
                                fade_bottom: w[6] as i32,
                                ramp: f32::from_bits(w[7]),
                            });
                        }
                    }
                    if let Ok(w) = neopets_data::archive::verified_boot_program(disc).and_then(|b| neopets_data::archive::boot_u32_table(&b, 0x002D_D410, 1)) {
                        flow.busy_hold = (f32::from_bits(w[0]) * 60.0) as u32;
                    }
                    // SPEC-0051: the quest, treasure and area-name tables, the pulse words and
                    // the two label colours.
                    let (quests, treasures, names, collected_areas) = play.map_tables();
                    flow.map_data = menus::MapData { quests, treasures, names, collected_areas, ..Default::default() };
                    if let Ok(boot) = neopets_data::archive::verified_boot_program(disc) {
                        if let Ok(w) = neopets_data::archive::boot_u32_table(&boot, neopets_sim::mappage::PULSE_WORDS, 8) {
                            flow.map_data.pulse = neopets_sim::mappage::PulseWords::read(&w).unwrap_or_default();
                            flow.map_data.label_colour = w[2].to_le_bytes();
                        }
                        if let Ok(w) = neopets_data::archive::boot_u32_table(&boot, 0x002D_D010, 1) {
                            flow.map_data.name_colour = w[0].to_le_bytes();
                        }
                        // SPEC-0035 section 6.1: the page timer's start and minimum.
                        if let Ok(w) = neopets_data::archive::boot_u32_table(&boot, 0x002D_B2E0, 2) {
                            flow.book_words = (f32::from_bits(w[0]), f32::from_bits(w[1]));
                        }
                        // Rule 5: the block x, y and line-limit words and the text width.
                        if let Ok(w) = neopets_data::archive::boot_u32_table(&boot, neopets_sim::book::PAGE_WORDS, 9) {
                            flow.page_words = neopets_sim::book::PageWords::read(&w);
                        }
                        if let Ok(w) = neopets_data::archive::boot_u32_table(&boot, neopets_sim::book::STYLE_MASKS, 23) {
                            flow.style_masks = w;
                        }
                    }
                    commands.insert_resource(menu_view::Menu::new(flow));
                    if let Some(art) = hud_view::HudArt::new(f) {
                        commands.insert_resource(art);
                    }
                }
                Err(e) => error!("No HUD art: {e}"),
            }
            match disc.reopen() {
                Ok(second) => commands.insert_resource(Streamer::start(second, index.clone(), play.boot.clone())),
                Err(e) => error!("No loader thread, streaming is off: {e}"),
            }
            commands.insert_resource(PlayState { play, skinned: Vec::new(), coloured: None })
        }
        Err(e) => error!("Play mode could not start: {e}"),
    }
}

/// Spawn the hero once, then each frame place it, skin it and keep the camera on it.
#[allow(clippy::too_many_arguments)]
fn play_frame(
    mut commands: Commands,
    play: Option<ResMut<PlayState>>,
    mut heroes: Query<&mut Transform, (With<HeroRoot>, Without<Orbit>)>,
    hero_roots: Query<Entity, With<HeroRoot>>,
    mut cameras: Query<(&mut Orbit, &mut Transform), Without<HeroRoot>>,
    mut projections: Query<&mut Projection>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pass1_materials: ResMut<Assets<pass1::Pass1Material>>,
    mut images: ResMut<Assets<Image>>,
    mut hero_stamp: Local<Option<(u64, bool, usize, usize)>>,
    (skin_assets, mut joint_query, mut hero_joints, menu, mods): (Res<gpu_skin::SkinAssets>, Query<&mut GlobalTransform, With<gpu_skin::SkinJoint>>, Local<Vec<Entity>>, Option<Res<menu_view::Menu>>, Option<Res<mod_manager::Mods>>),
) {
    let _span = crate::perf::span("play_frame");
    let Some(mut state) = play else { return };
    // Whinny riding (play/riding.rs): the Mods page's switch, this run.
    if let Some(m) = mods.as_deref() {
        state.play.whinny_riding = m.whinny_riding_on();
        state.play.whinny_races = m.whinny_races_on();
        state.play.stacked_bars = m.stacked_bars_on();
        state.play.lock_on_mod = m.lock_on_on();
        state.play.play_as = [m.play_as_on() as u8, m.play_as_roberta_on() as u8];
        state.play.play_as_size = m.play_as_item_size();
    }
    // Whinny races (play/race.rs): the way in to the racetrack comes and goes with the switch.
    state.play.race_sync();
    // Play as (play/play_as.rs): the chosen stand-in is loaded, or dropped.
    state.play.play_as_sync();
    // NEOPETS_DEV_SPAWN="tick:region,ordinal" (diagnostic): the developer menu's Spawn a character of that record once
    // the play reaches that tick (the Play as mod's pictures beside the character as its own world draws it).
    {
        static SPAWNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let wanted = crate::envs::var("NEOPETS_DEV_SPAWN").ok().and_then(|v| {
            let (tick, rest) = v.split_once(':')?;
            let (r, o) = rest.split_once(',')?;
            Some((tick.trim().parse::<u64>().ok()?, r.trim().parse::<u32>().ok()?, o.trim().parse::<usize>().ok()?))
        });
        if let Some((tick, r, o)) = wanted.filter(|w| state.play.ticks >= w.0) {
            if !SPAWNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                info!("NEOPETS_DEV_SPAWN: record {o} of region {r} on tick {} (asked for {tick})", state.play.ticks);
                state.play.dev_spawn(r, o);
            }
        }
    }
    // The main menu with nothing behind it (the user's request of 2026-12-07): the hero is not
    // built before a game is under the pages; a quit game's goes.
    if menu.as_deref().is_some_and(|m| !m.flow.game_on) {
        if state.play.spawned {
            for e in &hero_roots {
                commands.entity(e).despawn();
            }
            hero_joints.clear();
            state.play.spawned = false;
        }
        return;
    }
    let mut p = state.play.player.loco.position();
    // On a Whinny the hero is drawn on its back (play/riding.rs).
    p[1] += state.play.ride_lift();
    let f = state.play.player.loco.facing;
    // Characters face +Z in model space (SPEC-0004); turn that onto the facing.
    let rotation = Quat::from_rotation_y(f[0].atan2(f[2]));
    // Multiplayer colours (hero_colour.rs): player 1's Tor in its colour while others play; a
    // change of colour builds the model again.
    let colour = state.play.drawn_colour(None);
    if colour != state.play.p1_colour {
        state.play.p1_colour = colour;
        state.play.spawned = false;
    }
    // Play as (play/play_as.rs): the stand-in coming or going (or a hero switch) builds the model again.
    let stand_in = state.play.stand_in_drawn().is_some();
    if stand_in != state.play.stand_in_shown {
        state.play.stand_in_shown = stand_in;
        state.play.spawned = false;
    }
    if !state.play.spawned {
        state.play.spawned = true;
        info!("hero model built: hero {} ({} parts), colour {colour}{}", state.play.hero_index, state.play.drawn_hero_model().parts.len(), if stand_in { ", as the Play as stand-in" } else { "" });
        // A hero switch re-spawns the hero with the incoming model.
        for e in &hero_roots {
            commands.entity(e).despawn();
        }
        // SPEC-0046 (R-0128): program 6 draws with texture function highlight 2, so its vertex
        // alpha is an additive highlight, never the opacity: every program-6 part of the hero
        // is drawn solid (Roberta's head dome among them, whose base alpha is 0). The additive
        // highlight is drawn by the highlight material (`highlight_materials`).
        {
            for part in state.play.drawn_hero_model_mut().parts.iter_mut().filter(|p| p.program == Some(6) || (!p.colors.is_empty() && p.colors.iter().all(|c| c[3] < 0.5))) {
                for c in &mut part.colors {
                    c[3] = 1.0;
                }
            }
        }
        // NEOPETS_TRACE_HEROTEX (diagnostic): each texture of the hero's model saved as
        // private/shots/herotex_k.png, with its size, its parts and its share of yellow texels.
        if crate::envs::var_os("NEOPETS_TRACE_HEROTEX").is_some() {
            let m = &state.play.player.model;
            for (k, t) in m.textures.iter().enumerate() {
                let parts = m.parts.iter().filter(|p| p.texture == Some(k)).count();
                let mut copy = t.image.rgba.clone();
                let yellow = hero_colour::recolour(&mut copy, 1) as f32 / (t.image.width * t.image.height).max(1) as f32;
                if let Ok(png) = neopets_data::png::encode_rgba(t.image.width, t.image.height, &t.image.rgba) {
                    let _ = std::fs::write(format!("private/shots/herotex_{k}.png"), png);
                }
                info!("hero texture {k}: {}x{}, {parts} parts, {:.0}% yellow, fur {}", t.image.width, t.image.height, yellow * 100.0, hero_colour::fur_texture(&t.image.rgba));
            }
            let tinted = m.parts.iter().enumerate().filter(|(_, p)| p.colors.iter().any(|c| { let k = c[0].max(c[1]).max(c[2]).max(1e-6); c[2] / k < 0.5 && c[1] / k > 0.5 })).map(|(i, p)| (i, p.texture)).collect::<Vec<_>>();
            info!("hero parts with a yellow vertex tint (part, texture): {tinted:?}");
            for (i, p) in m.parts.iter().enumerate() {
                let lo = p.positions.iter().fold([f32::MAX; 3], |a, v| [a[0].min(v[0]), a[1].min(v[1]), a[2].min(v[2])]);
                let hi = p.positions.iter().fold([f32::MIN; 3], |a, v| [a[0].max(v[0]), a[1].max(v[1]), a[2].max(v[2])]);
                let n = p.raw_colors.len().max(1) as u32;
                let avg: Vec<u32> = (0..3).map(|j| p.raw_colors.iter().map(|c| c[j] as u32).sum::<u32>() / n).collect();
                let blue = p.raw_colors.iter().filter(|c| c[2] > c[0] + 40 && c[2] > c[1] + 20).count();
                info!("hero part {i}: texture {:?}, {} vertices, from {:?} to {:?}, mean colour {avg:?}, {blue} blue vertices", p.texture, p.positions.len(), lo.map(|v| (v * 10.0).round() / 10.0), hi.map(|v| (v * 10.0).round() / 10.0));
            }
        }
        state.coloured = (colour != 0).then(|| hero_colour::recoloured(state.play.drawn_hero_model(), colour));
        let coloured = state.coloured.clone();
        let drawn = coloured.as_ref().unwrap_or(state.play.drawn_hero_model());
        let parts = part_assets(drawn, &mut meshes, &mut materials, &mut images);
        // SPEC-0003 How a pass is drawn: two-pass parts' second layer, skinned with pass 0.
        let second = pass1_assets(drawn, &mut meshes, &mut pass1_materials, &mut images);
        let mut skinned = Vec::new();
        // GPU skinning (gpu_skin.rs), as for the world's characters.
        let bones = state.play.drawn_hero_skin().len();
        let gpu = gpu_skin::enabled() && gpu_skin::fits(bones);
        if gpu {
            for (i, mesh) in second.iter().map(|(i, m, _, _)| (*i, m)).chain(parts.iter().map(|(i, m, _)| (*i, m))) {
                // (The recoloured copy: GPU skinning takes its vertex colours from it.)
                let part = &drawn.parts[i];
                if !part.weights.is_empty() {
                    if let Some(mut m) = meshes.get_mut(mesh) {
                        gpu_skin::prepare_mesh(&mut m, part, bones);
                        if gpu_skin::highlighted(part) && !part.env_map {
                            gpu_skin::prepare_highlight(&mut m, part, bones);
                        }
                    }
                }
            }
        }
        let skin = gpu.then(|| skin_assets.bindposes.clone());
        let highlights: std::collections::HashMap<usize, Handle<pass1::Pass1Material>> = highlight_materials(drawn, &mut images, &mut pass1_materials).into_iter().collect();
        let mut joints = Vec::new();
        commands
            .spawn((Transform::from_translation(Vec3::from(p)).with_rotation(rotation), Visibility::Visible, HeroRoot))
            .with_children(|c| {
                if gpu {
                    joints = (0..bones + gpu_skin::DATA_JOINTS + 1).map(|_| c.spawn((GlobalTransform::IDENTITY, gpu_skin::SkinJoint)).id()).collect();
                }
                let skin_of = |joints: &Vec<Entity>| skin.clone().map(|h| (bevy::mesh::skinning::SkinnedMesh { inverse_bindposes: h, joints: joints.clone() }, bevy::camera::visibility::NoFrustumCulling));
                for (i, mesh, material, scroll) in second {
                    let skinned_part = !state.play.drawn_hero_model().parts[i].weights.is_empty();
                    if skinned_part && !gpu {
                        skinned.push((mesh.clone(), i));
                    }
                    let mut e = c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY));
                    if let Some(s) = scroll {
                        e.insert(pass1::Pass1Scroll(s));
                    }
                    if let Some(k) = skin_of(&joints).filter(|_| skinned_part) {
                        e.insert(k);
                    }
                }
                for (i, mesh, material) in parts {
                    let skinned_part = !state.play.drawn_hero_model().parts[i].weights.is_empty();
                    if skinned_part && !gpu {
                        skinned.push((mesh.clone(), i));
                    }
                    let mut e = match highlights.get(&i) {
                        Some(h) => c.spawn((Mesh3d(mesh), MeshMaterial3d(h.clone()), fade_view::PlainLook(material), Transform::IDENTITY)),
                        None => c.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::IDENTITY)),
                    };
                    if let Some(k) = skin_of(&joints).filter(|_| skinned_part) {
                        e.insert(k);
                    }
                }
            });
        state.skinned = skinned;
        *hero_joints = joints;
        *hero_stamp = None;
        // SPEC-0027 Projection: 50.2 degrees vertical (S 512 on 480 lines), near 1.0. The far
        // plane is SPEC-0046's widest (10560) so the sky dome is kept.
        for mut projection in &mut projections {
            *projection = Projection::Perspective(PerspectiveProjection {
                fov: neopets_sim::camera::vertical_fov(),
                near: neopets_sim::camera::NEAR,
                far: 10_560.0,
                ..default()
            });
        }
    }
    for mut t in &mut heroes {
        t.translation = Vec3::from(p);
        t.rotation = rotation;
    }
    // Performance: the hero's skin is rebuilt once per game tick (and when its flash or model
    // changes), not on every drawn frame.
    let stamp = (state.play.ticks + state.play.posed, state.play.player.hero_flash > 0, state.play.hero_index, state.skinned.len());
    let fresh = std::mem::replace(&mut *hero_stamp, Some(stamp)) != Some(stamp);
    let matrices = if fresh { state.play.drawn_hero_skin() } else { Vec::new() };
    let tint = state.play.draw_tint(None, p);
    let lights = state.play.lights(None, p);
    if fresh && !hero_joints.is_empty() {
        let look = gpu_skin::Look { light_rotation: rotation, lights: &lights, tint: tint.unwrap_or([1.0; 3]), slots: if state.play.player.hero_flash > 0 { &play::FLASH_COLOUR } else { state.play.drawn_hero_slots() }, ghost: 1.0, at: [0.0; 3] };
        let root = Transform::from_translation(Vec3::from(p)).with_rotation(rotation).compute_affine();
        for (e, m) in hero_joints.iter().zip(gpu_skin::joint_matrices(&root, &matrices, &look)) {
            if let Ok(mut g) = joint_query.get_mut(*e) {
                set_if(&mut g, m);
            }
        }
    }
    let camera = state.play.view().0;
    for (handle, i) in state.skinned.iter().filter(|_| fresh) {
        let part = &state.coloured.as_ref().unwrap_or(state.play.drawn_hero_model()).parts[*i];
        let (pos, nrm) = character::skin_part(&matrices, &part.positions, &part.normals, &part.weights, &part.bones);
        // (The Play as stand-in keeps its record's colour slots, as in its own world.)
        let flash = Some(if state.play.player.hero_flash > 0 { &play::FLASH_COLOUR } else { state.play.drawn_hero_slots() }).filter(|s| state.play.player.hero_flash > 0 || state.play.stand_in_drawn().is_some() && **s != [[1.0; 3]; 15]);
        let mut colours = tinted(part, relight(part, &nrm, rotation, &lights), tint, flash);
        if let (Some(al), Some(col)) = (highlight_alphas(part, &pos, &nrm, rotation, p, [0.0; 3], camera, &lights), colours.as_mut()) {
            col.iter_mut().zip(al).for_each(|(q, a)| q[3] = a);
        }
        if let Some(mut mesh) = meshes.get_mut(handle) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
            if let Some(c) = colours {
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
            }
        }
    }
    // The play's view: a camera play's track pose, else the follow camera (SPEC-0027). The
    // vertical field of view is 2 atan(240 / focal) on the 480-line screen.
    let (eye, forward, up, focal) = state.play.view();
    for (_, mut transform) in &mut cameras {
        *transform = Transform::from_translation(Vec3::from(eye)).looking_to(Vec3::from(forward), Vec3::from(up));
    }
    let fov = 2.0 * (neopets_sim::camera::SCREEN.1 / (2.0 * focal.max(1.0))).atan();
    for mut projection in &mut projections {
        if let Projection::Perspective(pp) = projection.as_mut() {
            if (pp.fov - fov).abs() > 1e-6 {
                pp.fov = fov;
            }
        }
    }
}

/// The screen effect's full-screen fade and letterbox bars (SPEC-0052 Screen effect, draw step
/// 5: the bars, then the fade on top), above the HUD and the menus.
#[derive(Component)]
pub(crate) struct FadeOverlay;

#[derive(Component)]
pub(crate) struct LetterBar;

fn sync_fade(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    mut overlay: Query<(&mut BackgroundColor, &mut Visibility), With<FadeOverlay>>,
    mut bars: Query<(&mut Node, &mut Visibility), (With<LetterBar>, Without<FadeOverlay>)>,
) {
    let _span = crate::perf::span("sync_fade");
    let Some(state) = play else { return };
    if bars.is_empty() {
        for top in [true, false] {
            let mut node = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Px(0.0), ..default() };
            if top {
                node.top = Val::Px(0.0);
            } else {
                node.bottom = Val::Px(0.0);
            }
            commands.spawn((node, BackgroundColor(Color::BLACK), Visibility::Hidden, GlobalZIndex(4), LetterBar));
        }
    }
    let h = state.play.bars_drawn() / 448.0 * 100.0;
    // Written only on change: a changed node makes Bevy lay out the whole UI again.
    for (mut node, mut vis) in &mut bars {
        if node.height != Val::Percent(h) {
            node.height = Val::Percent(h);
        }
        set_if(&mut vis, if h > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    if overlay.is_empty() {
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            BackgroundColor(Color::NONE),
            Visibility::Hidden,
            // SPEC-0046 frame steps 11 and 12: the HUD (10) and the menus draw on top of the fade and the bars.
            GlobalZIndex(5),
            FadeOverlay,
        ));
        return;
    }
    let f = &state.play.fade;
    for (mut colour, mut vis) in &mut overlay {
        let c = f.colour.map(|v| v as f32 / 255.0);
        // A fade is drawn over the bars' tint; with none, the tint alone.
        let want = if f.opacity() > 0.0 { Color::srgba(c[0], c[1], c[2], f.opacity()) } else { {
            let [r, g, b, a] = state.play.tint;
            Color::srgba(r, g, b, a)
        } };
        set_if(&mut vis, if want.alpha() > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if colour.0 != want {
            colour.0 = want;
        }
    }
}

/// NEOPETS_TRACE_ROPE="k@t" (diagnostic; in a window with NEOPETS_DEV_SCRIPT too): from tick t the
/// aim scan looks straight at aim target k, the right stick is pushed up on tick t (aim mode) and
/// R2 is held from t + 5 to t + 15, with the attack press and hold that come with it (R2 is the
/// attack button; report 278).
fn rope_script(play: &mut play::Play, input: &mut neopets_sim::hero::HeroInput, pad: &mut neopets_sim::camera::CameraPad) {
    let Some((k, t)) = crate::envs::var("NEOPETS_TRACE_ROPE").ok().and_then(|v| {
        let (k, t) = v.split_once('@')?;
        Some((k.trim().parse::<usize>().ok()?, t.trim().parse::<u64>().ok()?))
    }) else {
        return;
    };
    if play.ticks >= t {
        play.rope_aim = Some(k);
    }
    if play.ticks == t {
        pad.right_y = 0;
    }
    let held = (t + 5..t + 15).contains(&play.ticks);
    input.r2_held = held;
    input.attack_held |= held;
    input.attack |= play.ticks == t + 5;
}

/// The window's dev script (NEOPETS_DEV_SCRIPT): the trace's stick (raw forward and side, from
/// each listed tick on), facing (turned toward a point on a listed tick), Cross and Square press
/// (on listed ticks) scripts, applied to this tick's input.
/// NEOPETS_TRACE_L2 (diagnostic): "n", L2 held from tick n on; or "a-b,c-d", held through each
/// range (the Strafe lock-on mod's checks let go and press again). None when unset.
/// NEOPETS_TRACE_SELF's lines (diagnostic, the multiplayer sweep): "SELF role tick T world W np N items I flags F" and one
/// "P<i>" line for each player (play.rs `diag_player`).
fn trace_self(play: &play::Play, role: &str) {
    let s = &play.state;
    let items: u32 = s.items.values().sum();
    let flags = s.flags.len();
    // `box`: a box drawn in this window (another window's talk is not, report 448); `holds`: whether it holds players 1
    // and 2; `bars`: the film bars drawn here, in lines of the 448.
    let holds = play.diag_holds();
    println!(
        "SELF {role} tick {} world {} np {} items {items} flags {flags} box {} show {:?} holds {}{} bars {:.0}",
        play.ticks,
        play.world.pack,
        s.neopoints,
        (play.textbox.open && !play.talk_elsewhere()) as u8,
        play.showcase_item().map(|s| s.0),
        holds.0 as u8,
        holds.1 as u8,
        play.bars_drawn()
    );
    for i in 0..=play.others.len() {
        if let Some(l) = play.diag_player(i) {
            println!("SELF {role} tick {} P{} {l}", play.ticks, i + 1);
        }
    }
    // With NEOPETS_TRACE_ITEMSIZE too: the current world's dropped items, each as id:drawn size/full size (bug report 462).
    if crate::envs::var_os("NEOPETS_TRACE_ITEMSIZE").is_some() {
        let sizes: Vec<String> = play.pools.get(&play.world.pack).map(|pool| pool.slots.iter().flatten().map(|it| format!("{}:{:.2}/{:.2}", it.id, it.drawn_scale(), it.s1)).collect()).unwrap_or_default();
        println!("ITEMSIZE {role} tick {}: {}", play.ticks, sizes.join(" "));
    }
    // With NEOPETS_TRACE_CHARS="every:m" too (m a multiple of n), every m ticks each character of the world, as the
    // headless trace prints them (the sweep compares the enemies a joiner draws with the host's).
    if let Some(m) = crate::envs::var("NEOPETS_TRACE_CHARS").ok().and_then(|v| v.strip_prefix("every:").and_then(|n| n.trim().parse::<u64>().ok())).filter(|&m| m > 0) {
        if play.ticks % m == 0 {
            println!("CHARS tick {} world {}", play.ticks, play.world.pack);
            for c in play.characters.iter().filter(|c| c.pack == play.world.pack) {
                println!(
                    "      char {} {} entity {:?} at ({:.1}, {:.1}, {:.1}) inactive {} deactivated {} enemy {}{}",
                    c.name, c.pack, c.entity, c.position[0], c.position[1], c.position[2], c.inactive, c.deactivated, c.enemy.is_some(),
                    c.enemy.as_ref().map_or(String::new(), |e| format!(" state {} visible {} dead {} aims P{}", e.state, e.visible, e.is_dead(), c.aims + 1))
                );
            }
        }
    }
}

fn trace_l2(t: u64) -> Option<bool> {
    let v = crate::envs::var("NEOPETS_TRACE_L2").ok()?;
    let v = v.trim();
    if !v.contains(['-', ',']) {
        return v.parse::<u64>().ok().map(|n| t >= n);
    }
    Some(v.split(',').filter_map(|r| r.trim().split_once('-')).any(|(a, b)| a.trim().parse::<u64>().is_ok_and(|a| t >= a) && b.trim().parse::<u64>().is_ok_and(|b| t <= b)))
}

fn dev_script(play: &mut play::Play, input: &mut neopets_sim::hero::HeroInput) {
    let t = play.ticks;
    // NEOPETS_TRACE_RUN="a-b" (diagnostic, bug report 442): the run button (R1) held from play tick a to b.
    if let Some((a, b)) = crate::envs::var("NEOPETS_TRACE_RUN").ok().as_deref().and_then(|v| v.split_once('-')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u64>().ok()?))) {
        if (a..=b).contains(&t) {
            input.run = true;
        }
    }
    if let Some(held) = trace_l2(t) {
        input.l2 = held;
    }
    // NEOPETS_DEV_MASK="tick:word;...": the current world's display word set on those ticks, as
    // the prize wheel's mask writes do (diagnostic, user report 176).
    for (k, word) in crate::envs::var("NEOPETS_DEV_MASK").unwrap_or_default().split(';').filter_map(|e| e.split_once(':')).filter_map(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u32>().ok()?))) {
        if k == t {
            let pack = play.world.pack;
            play.display_mask.insert(pack, word);
        }
    }
    // NEOPETS_DEV_WHINNY=tick: the hero put beside the nearest roaming Whinny, facing it, for
    // Whinny riding's pictures (with NEOPETS_WHINNY_RIDING and NEOPETS_TRACE_SQUARE).
    if crate::envs::var("NEOPETS_DEV_WHINNY").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(t) {
        play.diag_beside_whinny();
    }
    // NEOPETS_DEV_SPAWN_WHINNY="t1,t2,...": the developer menu's Spawn a Whinny on those ticks.
    if crate::envs::var("NEOPETS_DEV_SPAWN_WHINNY").is_ok_and(|v| v.split(',').any(|x| x.trim().parse::<u64>().ok() == Some(t))) {
        info!("{}", play.dev_spawn_whinny());
    }
    // NEOPETS_DEV_CARRY=tick: the hero picks up the first Miamouse, for a picture.
    if crate::envs::var("NEOPETS_DEV_CARRY").ok().and_then(|v| v.trim().parse::<u64>().ok()) == Some(t) {
        play.diag_pick_up();
    }
    // NEOPETS_DEV_OBJEND="tick:a,b,...": those objects of the current world put at the end of their animation (diagnostic).
    if let Some((k, objs)) = crate::envs::var("NEOPETS_DEV_OBJEND").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().unwrap_or(0), b.split(',').filter_map(|s| s.trim().parse::<usize>().ok()).collect::<Vec<_>>())) {
        if k == t {
            let acts: Vec<neopets_sim::level::Action> = objs.into_iter().map(|obj| neopets_sim::level::Action::InitObjOn { obj, end: true }).collect();
            play.apply(&acts);
        }
    }
    // NEOPETS_DEV_HP="tick:hp:max": the hero's health and maximum on that tick, for a picture of the bar.
    if let Some(v) = crate::envs::var("NEOPETS_DEV_HP").ok() {
        let n: Vec<i32> = v.split(':').filter_map(|s| s.trim().parse().ok()).collect();
        if n.len() == 3 && n[0] as u64 == t {
            play.player.hero_max = n[2];
            play.player.hero_hp = n[1];
        }
    }
    // NEOPETS_DEV_ITEM="tick:id": that item placed ahead of the hero, for a picture.
    if let Some((k, id)) = crate::envs::var("NEOPETS_DEV_ITEM").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.trim().parse::<u64>().ok()?, b.trim().parse::<u16>().ok()?))) {
        if k == t {
            play.diag_place_item(id);
        }
    }
    // NEOPETS_TRACE_PLACE="tick:x,z[,probe[,y]][;...]": the hero placed there, as in the trace
    // (a fourth value: that height itself, in the air).
    for e in crate::envs::var("NEOPETS_TRACE_PLACE").unwrap_or_default().split(';') {
        let Some((k, r)) = e.trim().split_once(':') else { continue };
        let n: Vec<f32> = r.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        if k.parse::<u64>().ok() == Some(t) && n.len() >= 4 {
            play.place_exact([n[0], n[3], n[1]]);
        } else if k.parse::<u64>().ok() == Some(t) && n.len() >= 2 {
            play.place_at(n[0], n[1], n.get(2).copied().unwrap_or(1.0e4));
        }
    }
    // NEOPETS_DEV_ATTACK="from:to": the attack pressed on that tick and held to the other, with _CHEATS, _GIVE,
    // _MOTE_AT, _ROBERTA and _CEILING as in the trace, so a move can be pictured (diagnostic).
    if let Some((a, b)) = crate::envs::var("NEOPETS_DEV_ATTACK").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?))) {
        input.attack = t == a;
        input.attack_held = (a..=b).contains(&t);
    }
    if t == 5 {
        if let Ok(v) = crate::envs::var("NEOPETS_TRACE_CHEATS") {
            play.cheats = play::Cheats { god: v.contains("god"), magic: v.contains("magic"), charge: v.contains("charge"), noclip: v.contains("noclip"), fly: v.contains("fly"), haste: play.cheats.haste, swarm: v.contains("swarm"), spin: v.contains("spin"), one_hit: v.contains("onehit") };
        }
        if let Some(k) = crate::envs::var("NEOPETS_TRACE_HASTE").ok().and_then(|v| v.parse::<u8>().ok()) {
            play.cheats.haste = k;
        }
        if crate::envs::var("NEOPETS_TRACE_ROBERTA").is_ok_and(|v| v == "1") {
            play.trace_select_hero(1);
        }
    }
    for g in crate::envs::var("NEOPETS_TRACE_GIVE").unwrap_or_default().split(',') {
        let n: Vec<i64> = g.split(':').filter_map(|x| x.trim().parse().ok()).collect();
        if let [k, id, count] = n[..] {
            if k as u64 == t {
                play.diag_give(id as u16, count as i32);
            }
        }
    }
    for e in crate::envs::var("NEOPETS_TRACE_MOTE_AT").unwrap_or_default().split(';') {
        let n: Vec<u64> = e.split(':').filter_map(|x| x.trim().parse().ok()).collect();
        if let [k, word, id] = n[..] {
            if k == t {
                play.item_command(&menus::Command::EquipMote { word: word as usize, id: id as u16 });
            }
        }
    }
    // NEOPETS_TRACE_USE="tick:id[,...]": the item use step on those ticks, as in the trace (to equip a weapon).
    for g in crate::envs::var("NEOPETS_TRACE_USE").unwrap_or_default().split(',') {
        let n: Vec<u64> = g.split(':').filter_map(|x| x.trim().parse().ok()).collect();
        if let [k, id] = n[..] {
            if k == t {
                play.diag_use(id as u16);
            }
        }
    }
    if let Some((k, c)) = crate::envs::var("NEOPETS_TRACE_CEILING").ok().as_deref().and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<usize>().ok()?))) {
        if k == t {
            play.diag_ceiling(c);
        }
    }
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_STICK") {
        let mut set = None;
        for e in v.split(';') {
            let Some((k, fs)) = e.trim().split_once(':') else { continue };
            if k.parse::<u64>().is_ok_and(|k| k <= t) {
                set = fs.split_once(',').and_then(|(f, s)| Some((f.trim().parse::<f32>().ok()?, s.trim().parse::<f32>().ok()?)));
            }
        }
        if let Some((f, s)) = set {
            input.forward = f / 87.5;
            input.side = s / 87.5;
        }
    }
    if let Ok(v) = crate::envs::var("NEOPETS_TRACE_FACE") {
        for e in v.split(';') {
            let Some((k, p)) = e.split_once(':') else { continue };
            let n: Vec<f32> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if k.trim().parse::<u64>().ok() == Some(t) && n.len() >= 2 {
                let h = play.player.loco.position();
                let (dx, dz) = (n[0] - h[0], n[1] - h[2]);
                let l = dx.hypot(dz).max(1e-6);
                play.player.loco.facing = [dx / l, 0.0, dz / l];
            }
        }
    }
    if crate::envs::var("NEOPETS_TRACE_CROSS").is_ok_and(|v| v.split(',').any(|x| x.trim().parse::<u64>().ok() == Some(t))) {
        input.jump = true;
    }
    if crate::envs::var("NEOPETS_TRACE_SQUARE").is_ok_and(|v| v.split(',').any(|x| x.trim().parse::<u64>().ok() == Some(t))) {
        input.square = true;
    }
}

#[cfg(test)]
mod flip_tests {
    use super::*;

    #[test]
    fn a_flipbook_sheet_is_cut_into_repeating_cells_row_by_row() {
        // A 4 x 2 sheet of 2 columns by 2 rows: each 2 x 1 cell holds its own number in red.
        let (w, h) = (4u32, 2u32);
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let cell = (y * 2 + x / 2) as u8;
                let at = ((y * w + x) * 4) as usize;
                rgba[at..at + 4].copy_from_slice(&[cell * 50, 0, 0, 255]);
            }
        }
        let mut images = Assets::<Image>::default();
        let sheet = images.add(rgba_image(w, h, rgba));
        let fb = neopets_data::material::Flipbook { count: 4, rows: 2, cols: 2, divisor: 1, width: w, height: h };
        let cells = flip_cells(&mut images, &sheet, fb);
        assert_eq!(cells.len(), 4);
        for (k, c) in cells.iter().enumerate() {
            let img = images.get(c).unwrap();
            assert_eq!((img.width(), img.height()), (2, 1));
            let data = img.data.as_ref().unwrap();
            // The base level's two texels are the cell's colour.
            assert_eq!((data[0], data[4]), (k as u8 * 50, k as u8 * 50));
        }
    }
}

/// SPEC-0031's pause and unpause cues for this frame's page: 148 when the pause page or an item
/// screen comes up, 149 back in play from the pause page; `shown` is whether a page was up on the
/// last frame, frozen or not (user reports 346 to 348: a co-op player's page with the game
/// playing on started 148 again every tick).
fn page_cue(current: usize, shown: bool, from_pause: bool) -> Option<i32> {
    if (current == menus::PAUSE || (3..=8).contains(&current)) && !shown {
        Some(148)
    } else if current == menus::PLAY && shown && from_pause {
        Some(149)
    } else {
        None
    }
}

#[cfg(test)]
mod layer_blend_tests {
    use super::*;
    use neopets_data::model::{ModelData, ModelTexture};

    /// Bug reports 408 and 409: a part whose texture alpha times vertex alpha never reaches the alpha test's 120 of 128 is
    /// only a blended layer; one that reaches it somewhere, an additive one and an untextured one are not.
    #[test]
    fn a_part_that_never_passes_the_alpha_test_is_a_blended_layer() {
        let texture = |alphas: &[u8]| ModelTexture { image: neopets_data::texture::Image { width: alphas.len() as u32, height: 1, rgba: alphas.iter().flat_map(|&a| [200, 150, 250, a]).collect() }, repeat_u: true, repeat_v: true };
        let model = ModelData { textures: vec![texture(&[54, 202]), texture(&[255, 255])], ..ModelData::default() };
        let part = |t: Option<usize>, vertex: f32, alpha: Option<u64>| neopets_data::model::MeshPart { texture: t, colors: vec![[1.0, 1.0, 1.0, vertex]; 3], indices: vec![0, 1, 2], alpha, ..crate::placeholder::part() };
        // Texture alpha at most 202 / 255 and vertex alpha 0.5: at most 0.4 (1299's purple clouds).
        assert!(only_blended(&model, &part(Some(0), 0.5, Some(0x44))));
        // A solid texture at half vertex alpha: 0.5 at most, still below 120 / 128.
        assert!(only_blended(&model, &part(Some(1), 0.5, Some(0x44))));
        // A solid texture at full vertex alpha passes the test: not a layer.
        assert!(!only_blended(&model, &part(Some(1), 1.0, Some(0x44))));
        // An additive part (Cs x As + Cd) keeps its own material, and an untextured part has no texture alpha.
        assert!(!only_blended(&model, &part(Some(0), 0.5, Some(0x48))));
        assert!(!only_blended(&model, &part(None, 0.5, Some(0x44))));
    }
}

#[cfg(test)]
mod page_cue_tests {
    use super::*;

    #[test]
    fn the_pause_cue_plays_once_per_opening() {
        // Opening an item screen: 148 on the first frame only, live page or not.
        assert_eq!(page_cue(3, false, false), Some(148));
        assert_eq!(page_cue(3, true, false), None);
        assert_eq!(page_cue(menus::PAUSE, false, false), Some(148));
        // Back in play from the pause page: 149 once.
        assert_eq!(page_cue(menus::PLAY, true, true), Some(149));
        assert_eq!(page_cue(menus::PLAY, false, true), None);
        assert_eq!(page_cue(menus::PLAY, true, false), None);
    }
}
