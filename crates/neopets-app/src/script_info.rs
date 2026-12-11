//! An editable copy of a world of the game (docs/EDITOR-ROADMAP.md part 102; this build's own, for the user and AIs, not
//! the game's): `--level-copy PACK [WORLD] [--import]` makes one (a world of the user's on world PACK's land that keeps
//! the land's own level script, `base PACK script`), and `--level-script-info WORLD [--json]` lists that script (its
//! triggers, the characters and placed objects it acts on, its story flags and its doors) with what of it the user
//! switched off or stands in for; `--level-check` warns where the user's changes and the script clash (`problems`).
//! The MCP server's `world_copy` and `script_info`, the level scripts' `world copy` and `scriptinfo`, and the editor's
//! menus do the same.
//!
//! The script is this build's own (`neopets_sim::level`, written from the specs); what it does is found by running it
//! (`neopets_sim::land_script::probe`). What it acts on is named from the land as the game loads it (`Play::load`: its
//! entity table, its characters' records, its placed objects, its trigger volumes, its lines and its doors).

use crate::level_tools as lt;
use crate::play::Play;
use neopets_sim::land_script::{self as ls, Hook, HookUse, Probe};
use neopets_sim::level_edit::{self as le, Edits, Piece, Thing};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// A character of the land the script can act on: its entity id, region and record, the record's name and place.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Character {
    pub entity: usize,
    pub region: u32,
    pub record: u32,
    pub name: String,
    pub at: [f32; 3],
}

/// A world of the disc's script, and what it acts on.
pub(crate) struct LandScript {
    pub pack: u32,
    pub area: String,
    pub probe: Probe,
    /// The trigger volumes (each with the index of the trigger it fires).
    pub volumes: Vec<neopets_sim::trigger::Volume>,
    pub characters: Vec<Character>,
    /// The placed objects' places, by index (None: no object there).
    pub objects: Vec<Option<[f32; 3]>>,
    /// The lines of its text: speaker and words.
    pub lines: Vec<(String, String)>,
    /// Its doors (teleport planes): number, place, and whether its script decides where it goes.
    pub doors: Vec<(usize, [f32; 3], bool)>,
}

/// The scripts read in this run, by world.
static KEPT: Mutex<BTreeMap<u32, Arc<LandScript>>> = Mutex::new(BTreeMap::new());

/// World `pack`'s script (a world of the disc), read from the disc and run once a run.
pub(crate) fn read(pack: u32) -> Result<Arc<LandScript>, String> {
    if let Some(s) = KEPT.lock().map_err(|e| e.to_string())?.get(&pack) {
        return Ok(s.clone());
    }
    if crate::play::quests::is_user_world(pack) {
        return Err(format!("world {pack} is one of the user's, which has no script of the game's"));
    }
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let iso = neopets_data::iso_path(&root, None)?;
    let mut disc = neopets_data::Disc::open(&iso)?;
    disc.verify_neopets()?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
    let mut archive = crate::Archive { disc, index };
    let play = {
        let crate::Archive { disc, index } = &mut archive;
        Play::load(disc, index, pack, crate::PLAY_OUTFIT)?
    };
    let area = play.world.map_area.and_then(|m| play.area_name(m)).unwrap_or_else(|| format!("world {pack}"));
    let registered: Vec<(u16, u8)> = play.world.routines.iter().map(|(&i, &r)| (i, r)).collect();
    let probe = ls::probe(pack, &registered, ls::SAMPLES);
    let mut records: BTreeMap<u32, Vec<neopets_data::region::Placement>> = BTreeMap::new();
    let mut characters = Vec::new();
    for (entity, &(j, o)) in play.world.entity_table().iter().enumerate() {
        let region = if j == 0xFF { pack } else { pack + 1 + u32::from(j) };
        let list = records.entry(region).or_insert_with(|| crate::play::query::region_placements(&mut archive, region).unwrap_or_default());
        if let Some(pl) = list.iter().find(|p| p.ordinal == usize::from(o)) {
            characters.push(Character { entity, region, record: u32::from(o), name: pl.name.trim().to_string(), at: pl.position });
        }
    }
    let objects = play.world.objects.iter().map(|o| o.as_ref().map(|o| [o.rest[12], o.rest[13], o.rest[14]])).collect();
    let lines = (0..play.world.lines.len()).map(|i| play.world.lines.line(i).map(|l| (l.speaker, l.text)).unwrap_or_default()).collect();
    let doors = play.world.planes.iter().enumerate().map(|(n, p)| (n, p.p, neopets_sim::level::teleport_context(pack, n).is_some())).collect();
    let s = Arc::new(LandScript { pack, area, probe, volumes: play.world.script_volumes().to_vec(), characters, objects, lines, doors });
    KEPT.lock().map_err(|e| e.to_string())?.insert(pack, s.clone());
    Ok(s)
}

/// The lands being read for the editor, and those that couldn't be (with why).
static READING: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());
static UNREAD: Mutex<BTreeMap<u32, String>> = Mutex::new(BTreeMap::new());

/// World `pack`'s script for the editor's Inspector: read on a thread of its own the first time it is asked for (None
/// until it is there), then kept.
pub(crate) fn read_soon(pack: u32) -> Option<Result<Arc<LandScript>, String>> {
    if let Some(s) = KEPT.lock().ok()?.get(&pack) {
        return Some(Ok(s.clone()));
    }
    if let Some(e) = UNREAD.lock().ok()?.get(&pack) {
        return Some(Err(e.clone()));
    }
    if READING.lock().ok()?.insert(pack) {
        std::thread::spawn(move || {
            if let Err(e) = read(pack) {
                if let Ok(mut u) = UNREAD.lock() {
                    u.insert(pack, e);
                }
            }
            if let Ok(mut r) = READING.lock() {
                r.remove(&pack);
            }
        });
    }
    None
}

/// The Inspector's few lines on the land's script under its Script row (the listing in short): its triggers by routine,
/// the characters and objects it acts on, its story flags, and what the user switched off or stands in for.
pub(crate) fn editor_lines(s: &LandScript, world: u32, edits: &Edits) -> Vec<String> {
    let ch = Changes::of(Some(edits));
    let p = &s.probe;
    let mut out = vec![format!("{} triggers, {} characters, {} story flags ({} lists all):", p.triggers.len(), s.characters.len(), p.flags().len(), format_args!("--level-script-info {world}"))];
    let mut by_routine: BTreeMap<u8, Vec<u16>> = BTreeMap::new();
    for (&i, &r) in &p.triggers {
        by_routine.entry(r).or_default().push(i);
    }
    for (r, list) in by_routine {
        let does = p.hooks.iter().find(|h| matches!(h.hook, Hook::Trigger { routine, .. } if routine == r)).map(|h| s.does(h)).unwrap_or_default();
        let does: String = does.chars().take(70).collect();
        out.push(format!("Trigger {}: {does}", and_list(list)));
    }
    let named: Vec<String> = s.characters.iter().filter(|c| !s.used_by_entity(c.entity).is_empty()).map(|c| s.who(c.entity)).collect();
    if !named.is_empty() {
        out.push(format!("Characters: {}", and_list(named)));
    }
    let objects: BTreeSet<usize> = p.hooks.iter().flat_map(|h| h.objects.keys().copied()).collect();
    if !objects.is_empty() {
        out.push(format!("Objects: {}", and_list(objects)));
    }
    let reads: BTreeSet<u16> = p.hooks.iter().flat_map(|h| h.reads.iter().copied()).collect();
    let sets: BTreeSet<u16> = p.hooks.iter().flat_map(|h| h.sets.iter().copied()).collect();
    out.push(format!("Flags read: {}; set: {}", and_list(reads), and_list(sets)));
    let mut off: Vec<String> = ch.off.triggers.iter().map(|t| format!("trigger {t}")).collect();
    off.extend(ch.off.characters.iter().map(|(r, o)| s.record(*r, *o).map_or(format!("character {r} {o}"), |c| s.who(c.entity))));
    if !off.is_empty() {
        out.push(format!("Switched off: {}", and_list(off)));
    }
    let taken: Vec<String> = ch.taken.iter().filter_map(|((r, o), id)| Some(format!("{} by {id}", s.who(s.record(*r, *o)?.entity)))).collect();
    if !taken.is_empty() {
        out.push(format!("Stood in for: {}", and_list(taken)));
    }
    out
}

/// The middle of a trigger volume, its shape's word and its size (a radius, or a box's extents).
fn volume_place(v: &neopets_sim::trigger::Volume) -> ([f32; 3], &'static str, Vec<f32>) {
    use neopets_sim::trigger::Shape;
    let r = |x: f32| ((f64::from(x) * 100.0).round() / 100.0) as f32;
    match v.shape {
        Shape::Sphere { centre, radius } => (centre, "sphere", vec![r(radius)]),
        Shape::Cylinder { base, axis, length, radius } => ([0, 1, 2].map(|k| base[k] + axis[k] * length / 2.0), "cylinder", vec![r(radius), r(length)]),
        Shape::Rectangle { origin, axes, extents } => {
            let e = [extents[0], extents[1], extents[2].max(0.0)];
            ([0, 1, 2].map(|k| origin[k] + (0..3).map(|a| axes[a][k] * e[a] / 2.0).sum::<f32>()), "box", e.iter().map(|x| r(x.abs())).collect())
        }
    }
}

fn round3(p: [f32; 3]) -> Value {
    json!(p.map(|v| (f64::from(v) * 100.0).round() / 100.0))
}

/// A list of numbers in words: "3, 4 and 7".
fn and_list<T: std::fmt::Display>(items: impl IntoIterator<Item = T>) -> String {
    let v: Vec<String> = items.into_iter().map(|x| x.to_string()).collect();
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

impl LandScript {
    /// The character of entity `e`, if the land has one there.
    pub fn character(&self, e: usize) -> Option<&Character> {
        self.characters.iter().find(|c| c.entity == e)
    }

    /// A character by its region and record.
    pub fn record(&self, region: u32, record: u32) -> Option<&Character> {
        self.characters.iter().find(|c| c.region == region && c.record == record)
    }

    /// A character in words: "Heermedjet (entity 1)".
    fn who(&self, e: usize) -> String {
        match self.character(e).map(|c| c.name.as_str()).filter(|n| !n.is_empty()) {
            Some(n) => format!("{n} (entity {e})"),
            None => format!("entity {e}"),
        }
    }

    /// What a hook does, in words.
    pub fn does(&self, u: &HookUse) -> String {
        let mut parts = Vec::new();
        if !u.sets.is_empty() {
            parts.push(format!("sets flag {}", and_list(&u.sets)));
        }
        if !u.clears.is_empty() {
            parts.push(format!("clears flag {}", and_list(&u.clears)));
        }
        for how in ["talks with", "walks", "moves", "plays", "holds", "switches off", "switches on", "sets its ways", "uses"] {
            let key = if how == "talks with" { "talks" } else { how };
            let es: Vec<String> = u.entities.iter().filter(|(_, h)| h.contains(key)).map(|(e, _)| self.who(*e)).collect();
            if !es.is_empty() {
                let what = if how == "sets its ways" { "sets the ways of" } else { how };
                parts.push(format!("{what} {}", and_list(es)));
            }
        }
        for how in ["shows", "hides", "plays", "moves", "colours", "uses"] {
            let os: Vec<usize> = u.objects.iter().filter(|(_, h)| h.contains(how)).map(|(o, _)| *o).collect();
            if !os.is_empty() {
                parts.push(format!("{how} object {}", and_list(os)));
            }
        }
        if !u.lines.is_empty() {
            parts.push(format!("shows {} line{}", u.lines.len(), if u.lines.len() == 1 { "" } else { "s" }));
        }
        if !u.hero_to.is_empty() {
            parts.push(format!("puts the hero at entry {}", and_list(&u.hero_to)));
        }
        if !u.regions.is_empty() {
            parts.push(format!("loads region {}", and_list(&u.regions)));
        }
        if !u.items.is_empty() {
            parts.push(format!("gives or takes item {}", and_list(&u.items)));
        }
        if !u.movies.is_empty() {
            parts.push(format!("plays movie {}", and_list(&u.movies)));
        }
        if !u.prompts.is_empty() {
            parts.push("asks for Square".into());
        }
        if u.scene {
            parts.push("stages a scene".into());
        }
        if parts.is_empty() {
            parts.push("nothing the samples saw".into());
        }
        parts.join(", ")
    }

    /// Lines of the land's text: number and words (the first `most`).
    fn line_list(&self, lines: &BTreeSet<u16>, most: usize) -> Value {
        json!(lines
            .iter()
            .take(most)
            .map(|&l| {
                let (speaker, text) = self.lines.get(usize::from(l)).cloned().unwrap_or_default();
                let text: String = text.chars().take(100).collect();
                if speaker.trim().is_empty() {
                    json!({"line": l, "text": text})
                } else {
                    json!({"line": l, "speaker": speaker.trim(), "text": text})
                }
            })
            .collect::<Vec<_>>())
    }

    /// The hooks that act on character `e`, each with how.
    fn used_by_entity(&self, e: usize) -> Vec<Value> {
        self.probe
            .hooks
            .iter()
            .filter_map(|h| {
                let how: Vec<&str> = match h.hook {
                    Hook::Talk { routine } if self.probe.talkers.get(&routine).is_some_and(|es| es.contains(&e)) => vec!["its talk"],
                    _ => h.entities.get(&e)?.iter().copied().collect(),
                };
                Some(json!({"by": h.hook.words(), "how": how}))
            })
            .collect()
    }

    fn used_by_object(&self, o: usize) -> Vec<Value> {
        self.probe.hooks.iter().filter_map(|h| Some(json!({"by": h.hook.words(), "how": h.objects.get(&o)?.iter().collect::<Vec<_>>()}))).collect()
    }
}

/// What the user changed of the land's script: whether it is kept, the triggers and characters switched off, and the
/// pieces that stand in for the land's characters (region and record to the piece's id).
#[derive(Default)]
struct Changes {
    kept: bool,
    off: le::ScriptOff,
    taken: BTreeMap<(u32, u32), u32>,
    hidden: BTreeSet<usize>,
    moved: BTreeSet<usize>,
}

impl Changes {
    fn of(edits: Option<&Edits>) -> Changes {
        let Some(edits) = edits else { return Changes { kept: true, ..Changes::default() } };
        let level = edits.level.as_ref();
        Changes {
            kept: level.is_some_and(|l| l.keep_script),
            off: level.map(|l| l.script_off.clone()).unwrap_or_default(),
            taken: edits
                .pieces
                .iter()
                .filter_map(|(&id, p)| match p {
                    Piece::Added(a) if a.own => match a.thing {
                        Thing::Character { region, ordinal } => Some(((region, ordinal), id)),
                        _ => None,
                    },
                    _ => None,
                })
                .collect(),
            hidden: edits.objects.iter().filter(|(_, e)| e.hidden).map(|(&o, _)| o as usize).collect(),
            moved: edits.objects.iter().filter(|(_, e)| e.place.is_some()).map(|(&o, _)| o as usize).collect(),
        }
    }
}

/// `--level-script-info WORLD` (and the MCP server's `script_info`): world WORLD's land's script, one JSON object a
/// line. WORLD is one of the user's worlds on a disc world's land (what of the script it keeps, switches off and
/// stands in for is said) or a world of the disc itself.
pub(crate) fn info(world: u32) -> Vec<Value> {
    let error = |e: String, fix: &str| vec![json!({"error": e, "fix": fix})];
    let user = crate::play::quests::is_user_world(world);
    let edits = if user {
        if !crate::level_editor::has_level(world) {
            return error(format!("world {world} has no level file ({})", lt::shown(&crate::level_editor::path(world))), "give one of your worlds (--level-catalog userworld) or a world of the disc");
        }
        Some(crate::level_editor::stored(world))
    } else {
        None
    };
    let land = match edits.as_ref().map(|e| e.level.as_ref().and_then(|l| l.base)) {
        None => world,
        Some(Some(b)) => b,
        Some(None) => return error(format!("world {world} isn't built on a world of the game, so it has no game script"), "make an editable copy of a world of the game: --level-copy PACK"),
    };
    match read(land) {
        Ok(s) => listing(&s, world, edits.as_ref()),
        Err(e) => error(format!("world {land}'s script couldn't be read: {e}"), "check the ISO's path in private/iso-path.txt and that it is a world of the disc (--level-catalog world)"),
    }
}

/// The listing of `s` for world `world` with its file's `edits` (None: the disc world itself).
pub(crate) fn listing(s: &LandScript, world: u32, edits: Option<&Edits>) -> Vec<Value> {
    let ch = Changes::of(edits);
    let p = &s.probe;
    let used_objects: BTreeSet<usize> = p.hooks.iter().flat_map(|h| h.objects.keys().copied()).collect();
    let flags = p.flags();
    let mut out = vec![json!({
        "world": world,
        "land": s.pack,
        "area": s.area,
        "kept": ch.kept,
        "samples": p.samples,
        "triggers": p.triggers.len(),
        "characters": s.characters.len(),
        "objects": used_objects.len(),
        "flags": flags.len(),
        "doors": s.doors.len(),
        "found": format!("what running the land's script with {} sets of story flags found: a flag it reads only in a state those don't make isn't listed", p.samples),
    })];
    for h in &p.hooks {
        let common = |v: &mut Value| {
            v["does"] = json!(s.does(h));
            v["reads"] = json!(h.reads);
            v["sets"] = json!(h.sets);
            v["clears"] = json!(h.clears);
            v["characters"] = json!(h.entities.keys().collect::<Vec<_>>());
            v["objects"] = json!(h.objects.keys().collect::<Vec<_>>());
            v["lines"] = s.line_list(&h.lines, 4);
            v["scene"] = json!(h.scene);
        };
        match h.hook {
            Hook::Trigger { index, routine } => {
                let mut v = json!({"trigger": index, "routine": routine});
                if let Some(vol) = s.volumes.iter().find(|v| v.index == index) {
                    let (at, shape, size) = volume_place(vol);
                    v["at"] = round3(at);
                    v["shape"] = json!(shape);
                    v["size"] = json!(size);
                }
                common(&mut v);
                v["hero_to"] = json!(h.hero_to);
                v["off"] = json!(ch.off.triggers.contains(&u32::from(index)));
                out.push(v);
            }
            Hook::Talk { .. } => {}
            Hook::Door { door } => {
                let mut v = json!({"door": door});
                if let Some(d) = s.doors.iter().find(|d| d.0 == door) {
                    v["at"] = round3(d.1);
                }
                common(&mut v);
                out.push(v);
            }
            _ => {
                let mut v = json!({"hook": h.hook.words()});
                common(&mut v);
                out.push(v);
            }
        }
    }
    for c in &s.characters {
        let talk = p.talk_routine(c.entity);
        let says = talk.and_then(|r| p.hooks.iter().find(|h| h.hook == Hook::Talk { routine: r })).map_or(json!([]), |h| s.line_list(&h.lines, 3));
        out.push(json!({
            "character": c.entity,
            "region": c.region,
            "record": c.record,
            "name": c.name,
            "at": round3(c.at),
            "talk": talk,
            "says": says,
            "used_by": s.used_by_entity(c.entity),
            "off": ch.off.characters.contains(&(c.region, c.record)),
            "taken_by": ch.taken.get(&(c.region, c.record)),
        }));
    }
    for &o in &used_objects {
        out.push(json!({
            "object": o,
            "at": s.objects.get(o).copied().flatten().map_or(Value::Null, round3),
            "used_by": s.used_by_object(o),
            "hidden": ch.hidden.contains(&o),
            "moved": ch.moved.contains(&o),
        }));
    }
    for f in flags {
        let (read, set, cleared) = p.flag_uses(f);
        let words = |hs: Vec<Hook>| hs.iter().map(Hook::words).collect::<Vec<_>>();
        out.push(json!({"flag": f, "read_by": words(read), "set_by": words(set), "cleared_by": words(cleared)}));
    }
    out
}

/// A line of the listing in words (`--level-script-info` without `--json`).
pub(crate) fn said(v: &Value) -> String {
    let n = |k: &str| v[k].as_u64().map_or("?".to_string(), |x| x.to_string());
    let list = |k: &str| v[k].as_array().map(|a| and_list(a.iter().map(|x| x.to_string()))).unwrap_or_default();
    // (A whole number without its ".0".)
    let at = |k: &str| v[k].as_array().map(|a| a.iter().map(|x| x.as_f64().map_or_else(|| x.to_string(), |f| format!("{f}"))).collect::<Vec<_>>().join(" ")).unwrap_or_default();
    // (What it sets and clears is in its does already.)
    let flags = || if v["reads"].as_array().is_some_and(|a| !a.is_empty()) { format!("; reads flag {}", list("reads")) } else { String::new() };
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        return format!("error: {e} (fix: {})", v["fix"].as_str().unwrap_or(""));
    }
    if v.get("land").is_some() {
        let kept = if v["kept"] == json!(true) { "kept" } else { "not kept (its world has base PACK without script)" };
        return format!(
            "World {}: the script of world {} ({}), {kept}: {} triggers, {} characters, {} placed objects it acts on, {} story flags, {} doors ({})",
            n("world"),
            n("land"),
            v["area"].as_str().unwrap_or(""),
            n("triggers"),
            n("characters"),
            n("objects"),
            n("flags"),
            n("doors"),
            v["found"].as_str().unwrap_or("")
        );
    }
    if v.get("trigger").is_some() {
        let off = if v["off"] == json!(true) { " (switched off)" } else { "" };
        return format!("trigger {}{off}, routine {}, {} at {}: {}{}", n("trigger"), n("routine"), v["shape"].as_str().unwrap_or("?"), at("at"), v["does"].as_str().unwrap_or(""), flags());
    }
    if v.get("door").is_some() {
        return format!("door {} at {}: {}{}", n("door"), at("at"), v["does"].as_str().unwrap_or(""), flags());
    }
    if v.get("hook").is_some() {
        return format!("{}: {}{}", v["hook"].as_str().unwrap_or(""), v["does"].as_str().unwrap_or(""), flags());
    }
    if v.get("character").is_some() {
        let name = v["name"].as_str().filter(|s| !s.is_empty()).unwrap_or("(no name)");
        let talk = v["talk"].as_u64().map_or(String::new(), |r| format!(", talks by routine {r}"));
        let by: Vec<String> = v["used_by"].as_array().map(|a| a.iter().filter_map(|u| u["by"].as_str().map(str::to_string)).filter(|b| !b.starts_with("talk ")).collect()).unwrap_or_default();
        let by = if by.is_empty() { String::new() } else { format!(", used by {}", and_list(by)) };
        let state = match (v["off"] == json!(true), v["taken_by"].as_u64()) {
            (true, _) => " (switched off)".to_string(),
            (_, Some(id)) => format!(" (piece {id} of yours stands in for it)"),
            _ => String::new(),
        };
        return format!("character {} {name}, region {} record {}, at {}{talk}{by}{state}", n("character"), n("region"), n("record"), at("at"));
    }
    if v.get("object").is_some() {
        let by: Vec<String> = v["used_by"].as_array().map(|a| a.iter().map(|u| format!("{} ({})", u["by"].as_str().unwrap_or(""), u["how"].as_array().map(|h| h.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default())).collect()).unwrap_or_default();
        let hidden = if v["hidden"] == json!(true) { " (hidden by you)" } else { "" };
        return format!("object {} at {}: {}{hidden}", n("object"), at("at"), and_list(by));
    }
    if v.get("flag").is_some() {
        let part = |k: &str, w: &str| v[k].as_array().filter(|a| !a.is_empty()).map(|a| format!("{w} {}", and_list(a.iter().filter_map(Value::as_str))));
        let parts: Vec<String> = [part("read_by", "read by"), part("set_by", "set by"), part("cleared_by", "cleared by")].into_iter().flatten().collect();
        return format!("flag {}: {}", n("flag"), parts.join("; "));
    }
    v.to_string()
}

/// `--level-script-info WORLD [--json]`.
pub(crate) fn command(rest: &[String]) -> i32 {
    let json = rest.iter().any(|a| a == "--json");
    let Some(world) = rest.iter().find(|a| !a.starts_with("--")).and_then(|w| w.parse::<u32>().ok()) else {
        let v = json!({"error": "--level-script-info needs a world's number", "fix": "--level-script-info WORLD [--json]: one of your worlds on a disc world's land, or a world of the disc"});
        if json {
            println!("{v}");
        } else {
            eprintln!("{}", said(&v));
        }
        return 2;
    };
    let out = info(world);
    for v in &out {
        if json {
            println!("{v}");
        } else {
            println!("{}", said(v));
        }
    }
    i32::from(out.first().is_some_and(|v| v.get("error").is_some()))
}

/// What the user's world's file does against its land's script, for `--level-check`: each a line, a warning and its
/// fix. Only for a world that keeps the script (`base PACK script`).
pub(crate) fn problems(s: &LandScript, edits: &Edits, text: &str, world: u32) -> Vec<(usize, String, Option<String>)> {
    let mut out = Vec::new();
    let ch = Changes::of(Some(edits));
    if !ch.kept {
        return out;
    }
    let p = &s.probe;
    let lines = le::piece_lines(text);
    let line_of = |words: &[&str]| text.lines().position(|l| l.split_whitespace().take(words.len()).eq(words.iter().copied())).map_or(0, |i| i + 1);
    let info = format!("--level-script-info {world}");
    // What it switches off.
    for &t in &ch.off.triggers {
        let line = line_of(&["script", "trigger", &t.to_string()]);
        if u16::try_from(t).ok().and_then(|t| p.triggers.get(&t)).is_none() {
            out.push((line, format!("the land's script has no trigger {t} to switch off"), Some(format!("its triggers are {} ({info})", and_list(p.triggers.keys())))));
        }
    }
    for &(region, record) in &ch.off.characters {
        let line = line_of(&["script", "character", &region.to_string(), &record.to_string()]);
        let Some(c) = s.record(region, record) else {
            out.push((line, format!("the land has no character of region {region} record {record} its script acts on"), Some(format!("its characters are listed by {info}"))));
            continue;
        };
        let by: Vec<String> = p.hooks.iter().filter(|h| h.entities.contains_key(&c.entity) && !matches!(h.hook, Hook::Talk { .. })).map(|h| h.hook.words()).collect();
        if !by.is_empty() {
            out.push((
                line,
                format!("the land's script uses {} ({}): switched off, what those do with it is lost", s.who(c.entity), and_list(&by)),
                Some(format!("stand a character of yours in for it instead (character {region} {record} at X Y Z own), which the script still drives, or switch those off too")),
            ));
        }
    }
    // The characters of the user's that stand in for the land's own.
    let mut seen: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for (&id, piece) in &edits.pieces {
        let Piece::Added(a) = piece else { continue };
        let Thing::Character { region, ordinal } = a.thing else { continue };
        let Some(c) = s.record(region, ordinal) else { continue };
        let line = lines.get(&id).copied().unwrap_or(0);
        if !a.own {
            out.push((
                line,
                format!("{} is one of the land's own characters, which the land's script brings in too: without own, yours is a second one that the script doesn't reach", s.who(c.entity)),
                Some("end its line with own to stand in for the land's (its talk and the script's moves then reach yours)".into()),
            ));
            continue;
        }
        if let Some(first) = seen.insert((region, ordinal), id) {
            out.push((line, format!("characters {first} and {id} both stand in for the land's {}: the land's script reaches only one", s.who(c.entity)), Some("take one of them out, or make one another character".into())));
            continue;
        }
        let movers: Vec<String> = p.hooks.iter().filter(|h| h.moves(c.entity)).map(|h| h.hook.words()).collect();
        let d = (0..3).map(|k| (a.place.at[k] - c.at[k]).powi(2)).sum::<f32>().sqrt();
        let off: Vec<String> = p.hooks.iter().filter(|h| h.moves(c.entity)).filter_map(|h| match h.hook {
            Hook::Trigger { index, .. } if !ch.off.triggers.contains(&u32::from(index)) => Some(index.to_string()),
            _ => None,
        }).collect();
        if a.own && d > 2.0 && !movers.is_empty() {
            let fix = if off.is_empty() {
                format!("put it back near its own place {:.1} {:.1} {:.1}", c.at[0], c.at[1], c.at[2])
            } else {
                format!("put it back near its own place {:.1} {:.1} {:.1}, or switch off what moves it (script trigger {} off)", c.at[0], c.at[1], c.at[2], off[0])
            };
            out.push((line, format!("the land's script moves {} ({}): it stands where you put it, but while the script moves it the script wins and it goes where the game's story takes it", s.who(c.entity), and_list(&movers)), Some(fix)));
        }
    }
    // The placed objects the user hid or moved that the script uses.
    for (&o, e) in &edits.objects {
        let o = o as usize;
        let by: Vec<String> = p.object_hooks(o).iter().map(|h| h.hook.words()).collect();
        if by.is_empty() {
            continue;
        }
        let line = line_of(&["object", &o.to_string()]);
        if e.hidden {
            out.push((line, format!("the land's script uses object {o} ({}): hidden here, it stays hidden whatever the script does (your hide wins)", and_list(&by)), Some("take out hide to let the script show it, or switch off what uses it".into())));
        } else if e.place.is_some() && p.object_hooks(o).iter().any(|h| h.objects.get(&o).is_some_and(|how| how.contains("moves"))) {
            out.push((line, format!("the land's script moves object {o} ({}): it starts where you put it, but the script's moves take it from there", and_list(&by)), Some("put it back, or switch off what moves it".into())));
        }
    }
    // The user's event areas where the land's triggers are.
    for (&id, piece) in &edits.pieces {
        let Piece::Event(ev) = piece else { continue };
        if !ev.trigger.has_area() {
            continue;
        }
        let line = lines.get(&id).copied().unwrap_or(0);
        let [w, _, d] = ev.place.size;
        let axes = ev.place.axes();
        let points: Vec<[f32; 3]> = [(-0.5f32, -0.5f32), (-0.5, 0.0), (-0.5, 0.5), (0.0, -0.5), (0.0, 0.0), (0.0, 0.5), (0.5, -0.5), (0.5, 0.0), (0.5, 0.5)]
            .iter()
            .map(|&(u, v)| [0, 1, 2].map(|k| ev.place.at[k] + axes[0][k] * u * w + axes[2][k] * v * d))
            .collect();
        let mut hit = BTreeSet::new();
        for vol in &s.volumes {
            let Some(&routine) = p.triggers.get(&vol.index) else { continue };
            // Only a trigger the player sees run: one that only loads a zone's regions or sets flags runs beside
            // the user's event without the two meeting.
            if ch.off.triggers.contains(&u32::from(vol.index)) || !p.trigger(vol.index).is_some_and(|h| h.active() && shown_in_play(h)) {
                continue;
            }
            let (centre, _, _) = volume_place(vol);
            if points.iter().any(|q| vol.hero_touches(*q)) || ev.contains(centre) {
                hit.insert((vol.index, routine));
            }
        }
        for (index, _) in hit {
            let does = p.trigger(index).map(|h| s.does(h)).unwrap_or_default();
            out.push((
                line,
                format!("this event's area is where the land's trigger {index} is ({does}): when the hero walks in, both run, the land's first"),
                Some(format!("switch the land's off (script trigger {index} off) to let yours alone run, or move the area")),
            ));
        }
    }
    out
}

/// Whether what a hook does is seen in play: lines, a Square prompt, a scene, the hero moved, a movie, items.
fn shown_in_play(h: &HookUse) -> bool {
    !h.lines.is_empty() || !h.prompts.is_empty() || h.scene || !h.hero_to.is_empty() || !h.movies.is_empty() || !h.items.is_empty()
}

/// What a copy made: its line of `--level-copy` and the MCP server's `world_copy`.
fn made(world: u32, land: u32) -> Value {
    let edits = crate::level_editor::stored(world);
    let count = |f: fn(&Piece) -> bool| edits.pieces.values().filter(|p| f(p)).count();
    json!({
        "world": world,
        "land": land,
        "name": edits.level.as_ref().map(|l| l.name.clone()).unwrap_or_default(),
        "file": lt::shown(&crate::level_editor::path(world)),
        "kept": edits.level.as_ref().is_some_and(|l| l.keep_script),
        "pieces": edits.pieces.len(),
        "characters": count(|p| matches!(p, Piece::Added(le::Added { thing: Thing::Character { .. }, .. }))),
        "points": count(|p| matches!(p, Piece::Point(_))),
    })
}

/// The level script that makes the copy in the game, hidden (with `import`: the land's characters given time to come
/// and brought in as pieces).
pub(crate) fn copy_script(land: u32, world: u32, import: bool) -> String {
    let wait = if import { 10 } else { 2 };
    format!("world warp {land}\nwait {wait}\neditor\nworld copy {world}{}\nwait 3\nquit\n", if import { " import" } else { "" })
}

/// `--level-copy PACK [WORLD] [--import]` (and the MCP server's `world_copy`): a new world of the user's, WORLD or the
/// first free, an editable copy of world PACK of the disc. Without `import` it is written straight away (the land and
/// its script, its start the land's first entry); with it the game runs hidden for about 20 seconds and the land's own
/// characters come in as pieces that stand in for them. Returns `made`'s line, or `{error, fix}`.
pub(crate) fn copy(land: u32, world: Option<u32>, import: bool, show: bool) -> Value {
    use crate::play::quests::{is_user_world, USER_WORLDS, USER_WORLD_COUNT};
    let error = |e: String, fix: &str| json!({"error": e, "fix": fix});
    if is_user_world(land) {
        return error(format!("world {land} is one of the user's; a copy is made of a world of the disc"), "give a world of the disc (--level-catalog world), e.g. 1023 for Meridell Village");
    }
    let world = match world {
        Some(w) if !is_user_world(w) => return error(format!("{w} isn't one of the user's worlds"), &format!("give a number from {USER_WORLDS} to {}, or none for the first free", USER_WORLDS + USER_WORLD_COUNT - 1)),
        Some(w) if crate::level_editor::path(w).exists() => return error(format!("world {w} is made already"), "give another number, or none for the first free"),
        Some(w) => w,
        None => match lt::free_world() {
            Some(w) => w,
            None => return error("all the user's worlds are made".into(), "remove a world you don't need"),
        },
    };
    if import {
        let done = lt::run_script_captured(&copy_script(land, world, true), show, Some(std::time::Duration::from_secs(180)));
        if !crate::level_editor::path(world).exists() {
            let why = match done {
                Ok(d) => format!("the run ended with {}", d.exit),
                Err(e) => e,
            };
            return error(format!("world {land} couldn't be copied ({why})"), "see that it is a world of the disc with a land (--level-catalog world) and that the game runs here");
        }
        return made(world, land);
    }
    let root = match std::env::current_dir() {
        Ok(r) => r,
        Err(e) => return error(e.to_string(), "run it from the game's folder"),
    };
    let loaded = (|| -> Result<Play, String> {
        let iso = neopets_data::iso_path(&root, None)?;
        let mut disc = neopets_data::Disc::open(&iso)?;
        disc.verify_neopets()?;
        let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
        Play::load(&mut disc, &index, land, crate::PLAY_OUTFIT)
    })();
    let play = match loaded {
        Ok(p) => p,
        Err(e) => return error(format!("world {land} couldn't be loaded: {e}"), "check the ISO's path in private/iso-path.txt and that it is a world of the disc (--level-catalog world)"),
    };
    let mut edits = crate::level_editor::land_world_edits(&play, world, land, Vec::new());
    crate::level_editor::make_copy(&mut edits, &play, land);
    if let Err(e) = crate::level_editor::save(world, &edits) {
        return error(format!("the copy couldn't be saved: {e}"), "see that the levels folder can be written");
    }
    made(world, land)
}

/// `--level-copy PACK [WORLD] [--import] [--show] [--json]`.
pub(crate) fn copy_command(rest: &[String]) -> i32 {
    let json = rest.iter().any(|a| a == "--json");
    let numbers: Vec<u32> = rest.iter().filter(|a| !a.starts_with("--")).filter_map(|w| w.parse().ok()).collect();
    let v = match numbers.first() {
        Some(&land) => copy(land, numbers.get(1).copied(), rest.iter().any(|a| a == "--import"), rest.iter().any(|a| a == "--show")),
        None => json!({"error": "--level-copy needs the world of the disc to copy", "fix": "--level-copy PACK [WORLD] [--import] [--json], e.g. --level-copy 1023 --import"}),
    };
    if json {
        println!("{v}");
    } else if let Some(e) = v.get("error").and_then(Value::as_str) {
        eprintln!("{e} ({})", v["fix"].as_str().unwrap_or(""));
    } else {
        println!(
            "{} {} \"{}\", a copy of world {} with its script, {} pieces ({} characters, {} points)",
            v["world"],
            v["file"].as_str().unwrap_or(""),
            v["name"].as_str().unwrap_or(""),
            v["land"],
            v["pieces"],
            v["characters"],
            v["points"]
        );
    }
    i32::from(v.get("error").is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A land of synthetic parts around this build's own script for Meridell Village (no disc): two characters at the
    /// entities its chase uses, its chase trigger's volume, and an object.
    fn village() -> LandScript {
        let probe = ls::probe(1023, &[], 4);
        let volume = neopets_sim::trigger::Volume {
            kind: 1,
            flags: 0,
            mask: 0,
            index: 17,
            surface: 0,
            shape: neopets_sim::trigger::Shape::Sphere { centre: [10.0, 0.0, 10.0], radius: 3.0 },
        };
        LandScript {
            pack: 1023,
            area: "Test Village".into(),
            probe,
            volumes: vec![volume],
            characters: vec![
                Character { entity: 0, region: 1023, record: 5, name: "Runner".into(), at: [0.0, 0.0, 0.0] },
                Character { entity: 1, region: 1023, record: 6, name: "Walker".into(), at: [1.0, 0.0, 1.0] },
                Character { entity: 69, region: 1023, record: 40, name: "Talker".into(), at: [5.0, 0.0, 5.0] },
            ],
            objects: vec![Some([0.0; 3]); 8],
            lines: vec![("Talker".into(), "Hello there".into()); 3000],
            doors: Vec::new(),
        }
    }

    #[test]
    fn the_listing_says_what_the_script_does_and_what_the_user_changed() {
        let s = village();
        let text = "neo-rs level 1\nname \"Copy\"\nbase 1023 script\nscript trigger 17 off\nscript character 1023 6 off\nadd 1 character 1023 40 at 6 0 6 own\nobject 4 hide\n";
        let (edits, problems) = le::check(text, 91000, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
        let out = listing(&s, 91000, Some(&edits));
        assert_eq!(out[0]["land"], json!(1023));
        assert_eq!(out[0]["kept"], json!(true));
        let chase = out.iter().find(|v| v["trigger"] == json!(17)).unwrap();
        assert_eq!(chase["off"], json!(true));
        assert_eq!(chase["shape"], json!("sphere"));
        assert!(chase["reads"].as_array().unwrap().contains(&json!(127)));
        assert!(chase["does"].as_str().unwrap().contains("Walker (entity 1)"), "{}", chase["does"]);
        let walker = out.iter().find(|v| v["character"] == json!(1)).unwrap();
        assert_eq!(walker["off"], json!(true));
        let talker = out.iter().find(|v| v["character"] == json!(69)).unwrap();
        assert_eq!(talker["taken_by"], json!(1));
        assert!(talker["talk"].is_u64() && !talker["says"].as_array().unwrap().is_empty());
        let obj = out.iter().find(|v| v["object"] == json!(4)).unwrap();
        assert_eq!(obj["hidden"], json!(true));
        assert!(out.iter().any(|v| v["flag"] == json!(127)));
        // In words.
        assert!(said(&out[0]).starts_with("World 91000: the script of world 1023 (Test Village), kept"));
        assert!(said(chase).starts_with("trigger 17 (switched off), routine 6, sphere at 10 0 10"), "{}", said(chase));
        assert!(said(talker).contains("piece 1 of yours stands in for it"));
        // The Inspector's short list.
        let short = editor_lines(&s, 91000, &edits);
        assert!(short[0].contains("--level-script-info 91000"), "{short:?}");
        assert!(short.iter().any(|l| l.starts_with("Switched off: trigger 17 and Walker (entity 1)")), "{short:?}");
        assert!(short.iter().any(|l| l.starts_with("Stood in for: Talker (entity 69) by 1")), "{short:?}");
    }

    #[test]
    fn the_check_warns_where_the_users_changes_and_the_script_clash() {
        let s = village();
        let text = "neo-rs level 1\nname \"Copy\"\nbase 1023 script\nscript trigger 99 off\nscript character 1023 5 off\nadd 1 character 1023 6 at 40 0 40 own\nadd 2 character 1023 40 at 6 0 6\nobject 4 hide\nevent 3 box at 10 0 10 size 4 3 4 once do text \"Mine\"\n";
        let (edits, problems) = le::check(text, 91000, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
        let found = problems_of(&s, &edits, text);
        let has = |line: usize, words: &str| found.iter().any(|(l, m, _)| *l == line && m.contains(words));
        assert!(has(4, "no trigger 99"), "{found:?}");
        assert!(has(5, "switched off, what those do with it is lost"), "{found:?}");
        assert!(has(6, "the script wins"), "{found:?}");
        assert!(has(7, "without own, yours is a second one"), "{found:?}");
        assert!(has(8, "your hide wins"), "{found:?}");
        assert!(has(9, "trigger 17"), "{found:?}");
        // The fixes say what to write.
        assert!(found.iter().any(|(_, _, f)| f.as_deref() == Some("switch the land's off (script trigger 17 off) to let yours alone run, or move the area")));
        // A world that doesn't keep the script has none of these.
        let plain = text.replace("base 1023 script\nscript trigger 99 off\nscript character 1023 5 off\n", "base 1023\n");
        assert_ne!(plain, text);
        let (edits, _) = le::check(&plain, 91000, true);
        assert!(problems_of(&s, &edits, &plain).is_empty());
    }

    fn problems_of(s: &LandScript, edits: &Edits, text: &str) -> Vec<(usize, String, Option<String>)> {
        problems(s, edits, text, 91000)
    }

    #[test]
    fn the_copy_script_warps_copies_and_quits() {
        assert_eq!(copy_script(1023, 91000, true), "world warp 1023\nwait 10\neditor\nworld copy 91000 import\nwait 3\nquit\n");
        assert!(copy_script(1023, 91001, false).contains("world copy 91001\n"));
    }
}
