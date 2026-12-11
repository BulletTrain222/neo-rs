//! `--level-interior OUTSIDE DOOR [like PACK] [size W D H] [kit PACK] [into WORLD] [name "NAME"] [--dry] [--json]`, the
//! MCP server's `world_interior` and a script's `interior` (docs/EDITOR-ROADMAP.md part 104; this build's own tool):
//! an interior made for a door piece of one of the user's worlds, all or none.
//!
//! - **Its size**: `size` when given, else a game interior's (`like`, measured from its scenery), else the house the
//!   door belongs to (its floor or its model behind the door, `neopets_sim::level_house::measure_house`, with the
//!   catalogue's sizes), else 16 by 12 by 8; held to 10 to 80 across and 7 to 16 high.
//! - **Its look**: a building kit's walls round it (rows of them up to its ceiling), its floor stretched over it and
//!   turned over as a ceiling (part 56): `kit`'s, else `like`'s when the catalogue has one, else the first world's of the
//!   catalogue with a wall and a floor; its wall the widest panel a storey tall (3 to 12 high, at most about a third as
//!   thick as it is long; small panels are windows and screens more often), else its first panel, else its first wall;
//!   its floor its first. Lit as the game's interiors are lit where it can tell: a dim warm `ambient` and soft warm
//!   lamps under its ceiling (part 52), and `like`'s `light` and `haze` when the catalogue has them (the game's
//!   interiors that have a haze give it a warm tint).
//! - **Its ways**: the door out in a gap of its front wall (`exit`, with an invisible wall behind it), the point
//!   "Entry" 5 inside it facing in, and its start there; the outside door sent to that point, and a point 5 out from
//!   the door on the side away from the house ("Back from NAME"), which the door out goes to. In play the hero comes
//!   back out at the door he went in by (play/houses.rs), so several doors may share one interior: `into WORLD` sends
//!   the door to an interior made already instead of making one.
//!
//! The interior's file is written first, then the outside's (a version of it kept first); when the outside can't be
//! written or the check finds an error in either, the interior's file is taken away and the outside put back.

use crate::level_editor::{has_level, keep_version, land_path, path, received};
use crate::level_tools::shown;
use neopets_sim::level_edit::{self as le, Action, Edits, Piece, Place, Thing};
use neopets_sim::level_house::{self as lh, House, Interior};
use neopets_sim::level_layout::{Kit, KitPart};
use serde_json::{json, Value as J};

type V3 = [f32; 3];

const USAGE: &str = "--level-interior OUTSIDE DOOR [like PACK] [size W D H] [kit PACK] [into WORLD] [name \"NAME\"] [--dry] [--json] (docs/LEVEL-AI.md, Houses you can enter)";

/// What is asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Ask {
    pub outside: u32,
    pub door: u32,
    pub like: Option<u32>,
    pub size: Option<V3>,
    pub kit: Option<u32>,
    pub into: Option<u32>,
    pub name: Option<String>,
    pub dry: bool,
}

fn fail(error: impl Into<String>, fix: impl Into<String>) -> J {
    json!({"error": error.into(), "fix": fix.into()})
}

/// Words split at spaces, a double-quoted run kept as one (its quotes taken off).
fn split_words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in text.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                any = false;
            }
            c => cur.push(c),
        }
    }
    if any || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The ask from its words (`OUTSIDE DOOR [like PACK] [size W D H] [kit PACK] [into WORLD] [name NAME] [--dry]`); with
/// `editing`, `DOOR ...` alone is a door of that world (a script's).
pub(crate) fn read_words(words: &[String], editing: Option<u32>) -> Result<Ask, J> {
    let mut ask = Ask::default();
    let mut nums = Vec::new();
    let mut i = 0;
    let number = |w: Option<&String>, what: &str| -> Result<f32, J> { w.and_then(|w| w.parse::<f32>().ok()).ok_or_else(|| fail(format!("{what} needs a number"), USAGE)) };
    let whole = |w: Option<&String>, what: &str| -> Result<u32, J> { w.and_then(|w| w.parse::<u32>().ok()).ok_or_else(|| fail(format!("{what} needs a world's number"), USAGE)) };
    while i < words.len() {
        let w = words[i].as_str();
        match w {
            "--dry" => ask.dry = true,
            "--json" => {}
            "like" => {
                ask.like = Some(whole(words.get(i + 1), "like")?);
                i += 1;
            }
            "kit" => {
                ask.kit = Some(whole(words.get(i + 1), "kit")?);
                i += 1;
            }
            "into" => {
                ask.into = Some(whole(words.get(i + 1), "into")?);
                i += 1;
            }
            "size" => {
                ask.size = Some([number(words.get(i + 1), "size")?, number(words.get(i + 2), "size")?, number(words.get(i + 3), "size")?]);
                i += 3;
            }
            "name" => {
                let n = words.get(i + 1).filter(|n| !n.trim().is_empty()).ok_or_else(|| fail("name needs the interior's name", USAGE))?;
                ask.name = Some(n.clone());
                i += 1;
            }
            w => match w.parse::<u32>() {
                Ok(n) if nums.len() < 2 => nums.push(n),
                _ => return Err(fail(format!("\"{w}\" isn't one of the words --level-interior takes"), USAGE)),
            },
        }
        i += 1;
    }
    match (nums.as_slice(), editing) {
        ([o, d], _) => (ask.outside, ask.door) = (*o, *d),
        ([d], Some(e)) => (ask.outside, ask.door) = (e, *d),
        _ => return Err(fail("--level-interior needs the outside world's number and its door's id", USAGE)),
    }
    Ok(ask)
}

/// `--level-interior ...`: the answer, one JSON line (`interior`). Exit code 0 when it went in (or would, `--dry`), 1
/// when it didn't, 2 when the words can't be read.
pub(crate) fn cli(rest: &[String]) -> i32 {
    use std::io::Write as _;
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{v}");
    };
    let ask = match read_words(rest, None) {
        Ok(a) => a,
        Err(e) => {
            say(&e);
            return 2;
        }
    };
    let a = interior(&ask);
    say(&a);
    i32::from(a.get("ok").and_then(J::as_bool) != Some(true))
}

/// A level script's `interior OUTSIDE DOOR ...` (or `interior DOOR ...`, a door of the world being edited): its answer,
/// a line of JSON.
pub(crate) fn script(text: &str, editing: u32) -> String {
    match read_words(&split_words(text), Some(editing)) {
        Ok(a) => interior(&a),
        Err(e) => e,
    }
    .to_string()
}

/// The MCP server's `world_interior`: `{"world": OUTSIDE, "door": ID, "like"?, "size"?: [w, d, h], "kit"?, "into"?,
/// "name"?, "dry"?}`.
pub(crate) fn from_json(v: &J) -> Result<Ask, J> {
    let fix = "give {\"world\": OUTSIDE, \"door\": ID} and any of \"like\": PACK, \"size\": [w, d, h], \"kit\": PACK, \"into\": WORLD, \"name\": \"NAME\", \"dry\": true";
    if let Some(k) = v.as_object().and_then(|o| o.keys().find(|k| !["world", "door", "like", "size", "kit", "into", "name", "dry"].contains(&k.as_str()))) {
        return Err(fail(format!("\"{k}\" isn't one of world_interior's keys"), fix));
    }
    let n = |k: &str| -> Result<Option<u32>, J> {
        match v.get(k) {
            None | Some(J::Null) => Ok(None),
            Some(x) => x.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| fail(format!("\"{k}\" isn't a whole number"), fix)),
        }
    };
    let size = match v.get("size") {
        None | Some(J::Null) => None,
        Some(J::Array(a)) if a.len() == 3 && a.iter().all(J::is_number) => Some([0, 1, 2].map(|k| a[k].as_f64().unwrap_or(0.0) as f32)),
        Some(_) => return Err(fail("\"size\" isn't [w, d, h]", fix)),
    };
    Ok(Ask {
        outside: n("world")?.ok_or_else(|| fail("world_interior needs \"world\": the outside world's number", fix))?,
        door: n("door")?.ok_or_else(|| fail("world_interior needs \"door\": the id of the door piece the house is entered by", fix))?,
        like: n("like")?,
        size,
        kit: n("kit")?,
        into: n("into")?,
        name: v.get("name").and_then(J::as_str).map(str::to_string),
        dry: v.get("dry").and_then(J::as_bool).unwrap_or(false),
    })
}

/// A size from the catalogue's `about W x H x D` on a line.
fn about(w: &[&str]) -> Option<V3> {
    let i = w.iter().position(|x| *x == "about")?;
    let n = |k: usize| w.get(i + k).and_then(|x| x.trim_end_matches(',').parse::<f32>().ok());
    Some([n(1)?, n(3)?, n(5)?])
}

/// A disc thing's size at size 1, from the catalogue's `model` and `kit` lines.
pub(crate) fn catalog_size(lines: &[String], thing: &Thing) -> Option<V3> {
    lines.iter().find_map(|l| {
        let w: Vec<&str> = l.split_whitespace().collect();
        let n = |k: usize| w.get(k).and_then(|x| x.parse::<u32>().ok());
        let ours = match (thing, w.first().copied()) {
            (&Thing::Model { pack, object }, Some("model")) => n(1) == Some(pack) && n(2) == Some(object),
            (&Thing::Model { pack, object }, Some("kit")) => n(1) == Some(pack) && w.get(3) == Some(&"model") && n(4) == Some(object),
            (&Thing::Scenery { pack, tree, leaf, piece }, Some("kit")) => n(1) == Some(pack) && w.get(3) == Some(&"scenery") && n(4) == Some(tree) && n(5) == Some(leaf) && n(6) == Some(piece),
            _ => false,
        };
        if ours { about(&w) } else { None }
    })
}

/// A world's kit pieces from the catalogue (`kit PACK KIND scenery|model ... about W x H x D`), most used first.
fn kit_parts(lines: &[String], pack: u32) -> Vec<(String, KitPart)> {
    lines
        .iter()
        .filter_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w.first() != Some(&"kit") || w.get(1).and_then(|x| x.parse::<u32>().ok()) != Some(pack) {
                return None;
            }
            let n = |k: usize| w.get(k).and_then(|x| x.parse::<u32>().ok());
            let thing = match w.get(3) {
                Some(&"scenery") => Thing::Scenery { pack, tree: n(4)?, leaf: n(5)?, piece: n(6)? },
                Some(&"model") => Thing::Model { pack, object: n(4)? },
                _ => return None,
            };
            Some((w.get(2)?.to_string(), KitPart { thing, size: about(&w)? }))
        })
        .collect()
}

/// The interior's kit: world `want`'s (else the first world's of the catalogue with a wall and a floor): its most used
/// wall that is at most about a third as thick as it is long and 2 high, else its first; its most used floor.
fn pick_kit(lines: &[String], want: Option<u32>) -> Result<(u32, Kit), (String, String)> {
    let pack = match want {
        Some(p) => p,
        None => {
            let worlds: Vec<u32> = lines.iter().filter_map(|l| l.strip_prefix("kit ")?.split_whitespace().next()?.parse().ok()).collect();
            let mut seen = std::collections::BTreeSet::new();
            worlds
                .into_iter()
                .filter(|p| seen.insert(*p))
                .find(|&p| {
                    let parts = kit_parts(lines, p);
                    parts.iter().any(|(k, _)| k == "wall") && parts.iter().any(|(k, _)| k == "floor")
                })
                .ok_or(("the catalogue has no kit with a wall and a floor".to_string(), "--level-catalog makes the catalogue from the disc; give kit PACK".to_string()))?
        }
    };
    let parts = kit_parts(lines, pack);
    let walls: Vec<&KitPart> = parts.iter().filter(|(k, _)| k == "wall").map(|(_, p)| p).collect();
    let panel = |p: &&KitPart| {
        let (long, thin) = (p.size[0].max(p.size[2]), p.size[0].min(p.size[2]));
        thin <= 0.35 * long && p.size[1] >= 2.0
    };
    // The widest panel a storey tall (3 to 12 high): small panels are windows and screens more often than walls, and a
    // wide one makes the fewest pieces. Else the first panel, else the first wall.
    let storey = walls.iter().filter(|p| panel(p) && (3.0..=12.0).contains(&p.size[1])).max_by(|a, b| a.size[0].max(a.size[2]).total_cmp(&b.size[0].max(b.size[2])));
    let wall = storey.or(walls.iter().find(|p| panel(p))).or(walls.first()).map(|p| (*p).clone()).ok_or_else(|| (format!("world {pack}'s kit has no wall"), "--level-catalog kits lists each world's kit; give kit PACK".to_string()))?;
    let floor = parts.iter().find(|(k, _)| k == "floor").map(|(_, p)| p.clone()).ok_or_else(|| (format!("world {pack}'s kit has no floor"), "--level-catalog kits lists each world's kit; give kit PACK".to_string()))?;
    Ok((pack, Kit { wall, floor: Some(floor), roof: None }))
}

/// What the build can read of a game interior (`like`): its size (its scenery's, `level_house::size_of_scenery`) and
/// whether the game makes it an interior (SPEC-0006 World kinds).
struct Like {
    size: Option<V3>,
    interior: bool,
}

fn read_like(pack: u32) -> Result<Like, String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let iso = neopets_data::iso_path(&root, None)?;
    let mut disc = neopets_data::Disc::open(&iso)?;
    disc.verify_neopets()?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
    let bytes = index.read(&mut disc, pack)?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
    let travel = neopets_data::travel::BootTravel::from_disc(&mut disc)?;
    let interior = travel.kind(pack, &bytes, &chain.chunks) == neopets_data::travel::Kind::Interior;
    let size = match crate::archive_view::world_scene(&mut disc, &index, pack, &bytes, &chain.chunks, false, 0)? {
        Some(m) => {
            let scene = crate::level_editor::SceneModel::new(m);
            let boxes: Vec<(V3, V3)> = scene.pieces().0.iter().map(|q| ([q.lo.x, q.lo.y, q.lo.z], [q.hi.x, q.hi.y, q.hi.z])).collect();
            lh::size_of_scenery(&boxes)
        }
        None => None,
    };
    Ok(Like { size, interior })
}

/// A number to two places (as f64, so 21.9 prints as 21.9).
fn two(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}

fn at(p: V3) -> J {
    json!([two(p[0]), two(p[1]), two(p[2])])
}

/// The interior made (or the door sent into one made already, `into`): one JSON line, `{"ok": true, "outside", "door",
/// "interior", "made", "entry", "back", "size", "size_from", "house", "kit", "like", "light", "haze", "lamps",
/// "pieces", "files", "version", "dry", "written", "errors", "warnings", "notes"}`, or `{"error", "fix"}` and nothing
/// written.
pub(crate) fn interior(ask: &Ask) -> J {
    match run(ask) {
        Ok(v) => v,
        Err(e) => e,
    }
}

fn run(ask: &Ask) -> Result<J, J> {
    use crate::play::quests::is_user_world;
    let o = ask.outside;
    if !is_user_world(o) || o == crate::play::race::RACE_WORLD {
        return Err(fail(format!("world {o} isn't one of the user's (91000 to 91999)"), "give the user's world the house stands in (--level-new \"NAME\" makes one)"));
    }
    if received().is_some() {
        return Err(fail("this computer is in the host's game, whose levels are the host's", "make the interior on the host's computer"));
    }
    let file = path(o);
    let text = std::fs::read_to_string(&file).map_err(|e| fail(format!("world {o} has no level file ({}: {e})", shown(&file)), "--level-new \"NAME\" makes one, and prints its number"))?;
    let (old, errors) = Edits::parse(&text);
    if !errors.is_empty() {
        return Err(fail(format!("world {o}'s file has lines that don't read (line {})", errors[0].line), format!("put them right first (--level-check {o})")));
    }
    let door = match old.pieces.get(&ask.door) {
        Some(Piece::Door(d)) => d.clone(),
        Some(p) => return Err(fail(format!("piece {} of world {o} is a {}, not a door", ask.door, le::piece_word(p)), "give the id of a door piece (door ID go ... at X Y Z)")),
        None => return Err(fail(format!("world {o} has no piece {}", ask.door), "give the id of the door piece the house is entered by; add one first (door ID go WORLD 0 at X Y Z turn YAW 0 0 size 3 4 1)")),
    };
    let outside_level = old.level.clone().unwrap_or_default();
    if outside_level.interior {
        return Err(fail(format!("world {o} is an interior itself"), "give the door of a world that isn't one (its houses' doors)"));
    }
    let mut notes: Vec<String> = Vec::new();
    // The catalogue: the things' sizes, the kits, the game interiors' light and haze.
    let lines = crate::level_tools::catalog_lines().unwrap_or_else(|e| {
        notes.push(format!("the catalogue couldn't be read ({e}): the house is measured by its solids only"));
        Vec::new()
    });
    let prints = lh::footprints(&old, &mut |t| catalog_size(&lines, t));
    let house: Option<House> = lh::measure_house(&door.place, &prints);
    // The side of the door away from the house is outside (its front when no house is found: the game's doors face
    // out, SPEC-0006 Hero placement).
    let out_side: i8 = house.map_or(1, |h| -h.inward);
    let (back_at, back_f) = lh::door_landing(&door.place, out_side);

    // `into`: the door sent to an interior made already.
    if let Some(w) = ask.into {
        if !is_user_world(w) || !has_level(w) {
            return Err(fail(format!("world {w} isn't one of the user's worlds with a level file"), "give an interior made already (--level-interior OUTSIDE DOOR makes one)"));
        }
        let (ie, _) = Edits::parse(&std::fs::read_to_string(path(w)).unwrap_or_default());
        if !ie.level.as_ref().is_some_and(|l| l.interior) {
            return Err(fail(format!("world {w} isn't an interior (it has no interior line)"), format!("make it one (--level-op {w} set interior) or leave into out to make a new interior")));
        }
        let entry = entry_of(&ie).ok_or_else(|| fail(format!("interior {w} has no point named \"Entry\" and no point at all"), format!("add a point inside its way out and name it Entry (point ID at X Y Z, name ID \"Entry\") in world {w}")))?;
        let mut new = old.clone();
        new.pieces.insert(ask.door, Piece::Door(le::Door { to: Action::Go { pack: w, point: entry }, ..door.clone() }));
        let out_text = neopets_sim::level_ops::patch(&text, &old, &new);
        let mut v = json!({"ok": true, "outside": o, "door": ask.door, "interior": w, "made": false, "entry": entry, "dry": ask.dry, "written": false, "notes": notes});
        if ask.dry {
            return Ok(v);
        }
        let version = write_outside(o, &text, &out_text, None)?;
        let (errors, warnings) = checked(&[(o, &out_text)]);
        if errors > 0 {
            let _ = crate::level_op::write(&file, &text);
            return Err(fail(format!("world {o} would have {errors} errors after the door was sent into world {w}, so nothing was changed"), format!("--level-check {o} after sending the door by hand shows them")));
        }
        v["written"] = json!(true);
        v["files"] = json!([shown(&file)]);
        v["version"] = json!(version.as_deref().map(shown));
        v["errors"] = json!(errors);
        v["warnings"] = json!(warnings);
        return Ok(v);
    }

    // The new interior's number.
    let pack = crate::level_tools::free_world().ok_or_else(|| fail(format!("all {} of the user's worlds are made", crate::play::quests::USER_WORLD_COUNT), "take away a world that isn't wanted"))?;
    // `like`: a game interior's size, light, haze and kit.
    let like = match ask.like {
        Some(p) => {
            if !has_line(&lines, "world", p) && !lines.is_empty() {
                return Err(fail(format!("world {p} isn't a world of the disc"), "give like a game interior's number (--level-catalog world)"));
            }
            match read_like(p) {
                Ok(l) => {
                    if !l.interior {
                        notes.push(format!("world {p} isn't one of the game's interiors (SPEC-0006 World kinds); its size and look are taken all the same"));
                    }
                    if l.size.is_none() {
                        notes.push(format!("world {p}'s scenery couldn't be measured: its size isn't taken"));
                    }
                    Some((p, l))
                }
                Err(e) => {
                    notes.push(format!("world {p} couldn't be read from the disc ({e}): its size isn't taken"));
                    Some((p, Like { size: None, interior: false }))
                }
            }
        }
        None => None,
    };
    let light = like.as_ref().map(|(p, _)| *p).filter(|&p| has_line(&lines, "light", p));
    let haze = like.as_ref().map(|(p, _)| *p).filter(|&p| has_line(&lines, "haze", p));
    let (size, size_from) = lh::interior_size(ask.size, like.as_ref().and_then(|(_, l)| l.size), house.as_ref());
    // The kit: `kit`, else `like`'s when it has one, else the catalogue's first.
    let kit_want = ask.kit.or_else(|| like.as_ref().map(|(p, _)| *p).filter(|&p| {
        let parts = kit_parts(&lines, p);
        parts.iter().any(|(k, _)| k == "wall") && parts.iter().any(|(k, _)| k == "floor")
    }));
    let (kit_pack, kit) = pick_kit(&lines, kit_want).map_err(|(e, f)| fail(e, f))?;
    // The outside's back point, and the interior.
    let back = old.next_id();
    let room = Interior { size, along: house.map_or(0.0, |h| h.along), kit, outside: o, back, ceiling: true };
    let name = ask.name.clone().unwrap_or_else(|| {
        let door_name = old.names.get(&ask.door).cloned();
        door_name.map_or_else(|| format!("Inside {}, door {}", if outside_level.name.is_empty() { format!("world {o}") } else { outside_level.name.clone() }, ask.door), |n| format!("Inside {n}"))
    });
    let mut in_text = format!("{}\n{}", le::HEADER, room.settings(&name, light, haze));
    let (mut entry, mut way_out, mut lamps, mut pieces) = (0, 0, 0, 0);
    for (k, (part, l)) in room.lines().iter().enumerate() {
        let id = k as u32 + 1;
        in_text.push_str(&l.replacen(" _ ", &format!(" {id} "), 1));
        in_text.push('\n');
        pieces += 1;
        match part {
            lh::Part::Entry => entry = id,
            lh::Part::WayOut => way_out = id,
            lh::Part::Lamp => lamps += 1,
            _ => {}
        }
    }
    in_text.push_str(&format!("name {entry} \"Entry\"\nname {way_out} \"Way out\"\n"));
    let (ie, errs) = Edits::parse(&in_text);
    if let Some(e) = errs.first() {
        return Err(fail(format!("the interior's line {} didn't read: {}", e.line, e.message), "this is the tool's fault: tell the developer"));
    }
    debug_assert!(ie.level.as_ref().is_some_and(|l| l.interior));
    // The outside: the door sent in, and the point it comes back to.
    let mut new = old.clone();
    new.pieces.insert(ask.door, Piece::Door(le::Door { to: Action::Go { pack, point: entry }, ..door.clone() }));
    new.pieces.insert(back, Piece::Point(le::Point { place: Place { at: back_at, turn: [lh::yaw_of(back_f), 0.0, 0.0], size: [1.0; 3] }, sound: None }));
    new.names.insert(back, format!("Back from {name}"));
    let out_text = neopets_sim::level_ops::patch(&text, &old, &new);
    let mut v = json!({
        "ok": true, "outside": o, "door": ask.door, "interior": pack, "made": true, "entry": entry, "way_out": way_out, "back": back,
        "back_at": at(back_at), "size": at(size), "size_from": size_from,
        "house": house.map(|h| json!({"id": h.id, "width": two(h.width), "depth": two(h.depth), "height": two(h.height)})),
        "kit": kit_pack, "like": ask.like, "light": light, "haze": haze, "lamps": lamps, "pieces": pieces, "dry": ask.dry, "written": false,
    });
    if ask.dry {
        v["notes"] = json!(notes);
        return Ok(v);
    }
    // All or none: the interior first, then the outside.
    let in_file = path(pack);
    crate::level_op::write(&in_file, &in_text).map_err(|e| fail(format!("{}: {e}; nothing was written", shown(&in_file)), "try again (another program may hold the folder)"))?;
    let version = match write_outside(o, &text, &out_text, Some(&in_file)) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let (errors, warnings) = checked(&[(pack, &in_text), (o, &out_text)]);
    if errors > 0 {
        let _ = crate::level_op::write(&file, &text);
        let _ = std::fs::remove_file(&in_file);
        return Err(fail(format!("the check found {errors} errors in the interior or world {o} after the change, so it was undone"), format!("--level-interior {o} {} --dry shows what it would make; --level-check {o} shows the outside's problems", ask.door)));
    }
    v["written"] = json!(true);
    v["files"] = json!([shown(&in_file), shown(&file)]);
    v["version"] = json!(version.as_deref().map(shown));
    v["errors"] = json!(errors);
    v["warnings"] = json!(warnings);
    v["notes"] = json!(notes);
    Ok(v)
}

/// Whether the catalogue has a `KIND PACK ...` line.
fn has_line(lines: &[String], kind: &str, pack: u32) -> bool {
    let key = format!("{kind} {pack} ");
    lines.iter().any(|l| l.starts_with(&key))
}

/// The point a door into interior `e` goes to: its point named "Entry", else its lowest-numbered point.
fn entry_of(e: &Edits) -> Option<u32> {
    let points = || e.pieces.iter().filter(|(_, p)| matches!(p, Piece::Point(_))).map(|(&id, _)| id);
    points().find(|id| e.names.get(id).is_some_and(|n| n == "Entry")).or_else(|| points().next())
}

/// The outside written (a version kept first). On failure the interior's file `made` is taken away.
fn write_outside(o: u32, before: &str, text: &str, made: Option<&std::path::Path>) -> Result<Option<std::path::PathBuf>, J> {
    let file = path(o);
    let undo = || {
        if let Some(f) = made {
            let _ = std::fs::remove_file(f);
        }
    };
    if std::fs::read_to_string(&file).ok().as_deref() != Some(before) {
        undo();
        return Err(fail(format!("world {o}'s file changed while the interior was made (another program writing it); nothing was written"), "send it again"));
    }
    let land = std::fs::read(land_path(o)).ok();
    let version = match keep_version(o, &(before.to_string(), land), false) {
        Ok(v) => v,
        Err(e) => {
            undo();
            return Err(fail(format!("a version of world {o} couldn't be kept ({e}), so nothing was written"), "check the levels folder's versions folder"));
        }
    };
    if let Err(e) = crate::level_op::write(&file, text) {
        undo();
        return Err(fail(format!("{}: {e}; nothing was written", shown(&file)), "try again (another program may hold the file)"));
    }
    Ok(version)
}

/// The errors and warnings of the files as written, by the level checker and the catalogue's check (which reads the
/// other worlds' files: the doors' points, the joins).
fn checked(files: &[(u32, &String)]) -> (usize, usize) {
    let kept = crate::level_tools::kept_catalog_check();
    let (mut errors, mut warnings) = (0, 0);
    for &(pack, text) in files {
        let (e, mut problems) = le::check(text, pack, true);
        if let Some(f) = kept.as_ref() {
            problems.extend(f(text, &e, pack));
        }
        errors += problems.iter().filter(|p| p.error).count();
        warnings += problems.iter().filter(|p| !p.error).count();
    }
    (errors, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        split_words(s)
    }

    #[test]
    fn the_words_read_as_the_command_line_and_a_script_give_them() {
        let a = read_words(&words("91000 5 like 1140 size 20 12 8 kit 684 name \"Mo's house\" --dry"), None).unwrap();
        assert_eq!((a.outside, a.door, a.like, a.kit, a.size, a.dry), (91000, 5, Some(1140), Some(684), Some([20.0, 12.0, 8.0]), true));
        assert_eq!(a.name.as_deref(), Some("Mo's house"));
        // A script's door of the world being edited.
        let b = read_words(&words("7 into 91003"), Some(91002)).unwrap();
        assert_eq!((b.outside, b.door, b.into), (91002, 7, Some(91003)));
        assert!(read_words(&words("91000"), None).is_err());
        assert!(read_words(&words("91000 5 roof 3"), None).is_err());
        assert!(read_words(&words("91000 5 size 3 4"), None).is_err());
        let j = from_json(&json!({"world": 91000, "door": 5, "size": [10, 9, 8], "dry": true})).unwrap();
        assert_eq!((j.outside, j.door, j.size, j.dry), (91000, 5, Some([10.0, 9.0, 8.0]), true));
        assert!(from_json(&json!({"world": 91000})).is_err());
        assert!(from_json(&json!({"world": 91000, "door": 5, "colour": 3})).is_err());
    }

    #[test]
    fn the_catalogues_kits_and_sizes() {
        // Synthetic catalogue lines (not the disc's).
        let lines: Vec<String> = [
            "world 7 World 7",
            "model 7 2 about 8.0 x 10.0 x 12.0 solid (World 7)",
            "kit 7 wall scenery 0 100 6 about 2.9 x 3.3 x 0.4, 12 there (World 7)",
            "kit 7 wall scenery 0 100 3 about 1.6 x 10.1 x 12.2, 4 there (World 7)",
            "kit 7 wall scenery 0 100 4 about 5.0 x 4.0 x 5.0, 2 there (World 7)",
            "kit 7 floor scenery 0 200 1 about 7.0 x 0.4 x 3.0, 3 there (World 7)",
            "kit 9 wall scenery 0 300 0 about 3.0 x 3.0 x 2.5, 9 there (World 9)",
            "kit 9 wall scenery 0 300 1 about 3.0 x 3.0 x 0.4, 1 there (World 9)",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(catalog_size(&lines, &Thing::Model { pack: 7, object: 2 }), Some([8.0, 10.0, 12.0]));
        assert_eq!(catalog_size(&lines, &Thing::Scenery { pack: 7, tree: 0, leaf: 200, piece: 1 }), Some([7.0, 0.4, 3.0]));
        assert_eq!(catalog_size(&lines, &Thing::Model { pack: 7, object: 3 }), None);
        // World 7 has a wall and a floor (9 has no floor): its widest storey-tall panel (not the small one used more) is
        // long along z.
        let (p, k) = pick_kit(&lines, None).unwrap();
        assert_eq!(p, 7);
        assert_eq!(k.wall.size, [1.6, 10.1, 12.2]);
        assert_eq!(k.floor.as_ref().map(|f| f.size), Some([7.0, 0.4, 3.0]));
        assert!(pick_kit(&lines, Some(9)).is_err());
        assert!(pick_kit(&lines, Some(8)).is_err());
        // The interior laid with it turns that wall a quarter more and stretches it along z.
        let room = Interior { size: [20.0, 12.0, 10.0], along: 0.0, kit: k, outside: 91000, back: 3, ceiling: true };
        let walls: Vec<String> = room.lines().into_iter().filter(|(p, _)| *p == lh::Part::Wall).map(|(_, l)| l).collect();
        assert!(walls.iter().any(|l| l.contains("turn 90 0 0") && l.contains("size 1 ")), "{walls:?}");
        assert!(walls.iter().any(|l| l.contains("turn 180 0 0")), "{walls:?}");
    }
}
