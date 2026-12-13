//! Changes as operations (docs/EDITOR-ROADMAP.md part 67; this build's own, for AIs and scripts, not the game's):
//! `--level-op WORLD [FILE.json|-]` and the level scripts' `op {JSON}` change a world by typed operations
//! (docs/LEVEL-AI.md, "Changing a world by operations") instead of its file being written whole. The operations
//! themselves are `neopets_sim::level_ops`; here are their JSON, the file, its versions and the answers.
//!
//! A batch is all or none: each operation is checked as it comes (the line read back, `level_edit::check`, and the
//! disc's things against the catalogue the levels folder keeps, when it has one), and the file is written only when
//! every one goes in, once, through a temporary file, after a version of it is kept as File > Save keeps them (part 64),
//! so that the editor, which reads the file again when it changes, takes the batch as one undo step.
//!
//! An `add`, a `move` or a `turn` may carry a `"place"` (part 79, docs/LEVEL-AI.md "Put it by something"): the piece put
//! by relation (in front of a piece, against a wall, in a ring, along a path, facing something), worked out against the
//! world's ground (`play::place::WorldGround`, the world loaded headless when the batch has one) and then done as an
//! ordinary operation. `--level-place WORLD ...` and a script's `place ...` answer where things would go without
//! writing (a dry run).

use crate::level_editor::{folder, keep_version, land_path, path, received};
use crate::play::place::{self as pl, WorldGround};
use crate::play::query::View;
use neopets_sim::level_edit::Edits;
use neopets_sim::level_ops::{self as ops, Op, Target, Value};
use neopets_sim::level_place::Ground;
use serde_json::{json, Map, Value as J};

/// Why a batch or an operation can't be read or done, and how to put it right.
type Why = (String, String);

fn why(error: impl Into<String>, fix: impl Into<String>) -> Why {
    (error.into(), fix.into())
}

/// The keys every operation may have besides its own fields (`place`: put by relation, part 79).
const META: [&str; 4] = ["op", "allow_disc", "world", "place"];

/// The answers of a batch of operations on world `world`: `input` is one operation (an object with "op"), a list of
/// them, or `{"ops": [...], "allow_disc": true}`. One answer for each operation (`{"ok": true, "op": NAME, ...}`, or
/// `{"error", "fix", "op": INDEX}`), then a summary (`{"summary": true, "ok", "written", ...}`). For the MCP server
/// (part 66), which calls it in-process. Operations with a `"place"` load the world (some seconds) to place them.
pub fn apply_ops(world: u32, input: &J) -> Vec<J> {
    batch(world, input, false, None)
}

/// A batch tried without writing (part 79's dry run: where each piece would go), its answers as `apply_ops`'s, each
/// `"written": false`, the summary `"dry": true`. `ground`: the world's (else it is loaded when an operation has a
/// `"place"`).
pub fn place_ops(world: u32, input: &J, ground: Option<&mut dyn Ground>) -> Vec<J> {
    batch(world, input, true, ground)
}

/// `apply_ops`, with the world's ground given (a live game's, the MCP server's kept world), and as a dry run.
pub fn apply_ops_on(world: u32, input: &J, ground: Option<&mut dyn Ground>) -> Vec<J> {
    batch(world, input, false, ground)
}

fn batch(world: u32, input: &J, dry: bool, ground: Option<&mut dyn Ground>) -> Vec<J> {
    let (list, allow_disc) = match split(input) {
        Ok(x) => x,
        Err((error, fix)) => return refused(world, error, fix, 0),
    };
    let user = crate::play::quests::is_user_world(world);
    if !user && !allow_disc {
        return refused(
            world,
            format!("world {world} isn't one of the user's (91000 to 91999)"),
            "give one of the user's worlds (--level-new \"NAME\" makes one), or \"allow_disc\": true to change the file of changes to a world of the disc",
            list.len(),
        );
    }
    if world == crate::play::race::RACE_WORLD {
        return refused(world, "the Whinny races' racetrack is built in code", "change it in the editor", list.len());
    }
    if received().is_some() {
        return refused(world, "this computer is in the host's game, whose levels are the host's", "change the world on the host's computer", list.len());
    }
    // Each operation read from its JSON first: one that can't be read stops the batch before anything is tried.
    let mut read: Vec<(String, Op)> = Vec::new();
    let mut bad: Vec<(usize, Why)> = Vec::new();
    for (i, o) in list.iter().enumerate() {
        match to_op(o) {
            Ok(x) => read.push(x),
            Err(w) => bad.push((i, w)),
        }
    }
    if !bad.is_empty() {
        let mut out: Vec<J> = (0..list.len())
            .map(|i| match bad.iter().find(|(k, _)| *k == i) {
                Some((_, (error, fix))) => json!({"error": error, "fix": fix, "op": i}),
                None => json!({"error": "not tried: the batch has an operation that can't be read, and a batch is all or none", "fix": "put that operation right and send the whole batch again", "op": i}),
            })
            .collect();
        out.push(summary(world, false, list.len(), false, None, None, None));
        return out;
    }
    let file = path(world);
    let more = crate::level_tools::kept_catalog_check();
    let check = |t: &str, e: &Edits| more.as_ref().map_or_else(Vec::new, |f| f(t, e, world));
    let op_list: Vec<Op> = read.iter().map(|(_, o)| o.clone()).collect();
    // Part 79: a batch that places by relation needs the world's ground: loaded here (headless, as --level-query loads
    // it) when the caller has none.
    let placing = op_list.iter().any(|o| matches!(o, Op::Place { .. }));
    let loaded = match (placing, ground.is_some()) {
        (true, false) => match crate::play::query::load(world) {
            Ok(s) => Some(s),
            Err(e) => {
                let said = |k: &str| e[k].as_str().unwrap_or("").to_string();
                return refused(world, format!("the batch places by relation, and {}", said("error")), said("fix"), list.len());
            }
        },
        _ => None,
    };
    let view = loaded.as_ref().map(|s| View::of(&s.play));
    // Part 74's map of where the hero can go, made from where he is put as the world loads.
    let mut own = view.as_ref().zip(loaded.as_ref()).map(|(v, s)| WorldGround::new(v).reach_from(world, s.play.player.loco.position()));
    let mut ground: Option<&mut dyn Ground> = match ground {
        Some(g) => Some(g),
        None => own.as_mut().map(|g| g as &mut dyn Ground),
    };
    // Another program (the editor, a text editor) may write the file while the batch runs: then it runs again on
    // what that wrote.
    for _ in 0..3 {
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !user => String::new(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return refused(world, format!("there is no world {world} of the user's (no {})", shown(&file)), "--level-new \"NAME\" makes one, and prints its number", list.len());
            }
            Err(e) => return refused(world, format!("{}: {e}", shown(&file)), "check the levels folder", list.len()),
        };
        let out = ops::run_with(&text, world, user, &op_list, &check, ground.as_mut().map(|g| &mut **g as &mut dyn Ground));
        let changed = out.ok && out.text != text;
        let mut version = None;
        if changed && !dry {
            if std::fs::read_to_string(&file).unwrap_or_default() != text {
                continue;
            }
            // Part 64's versions: the world as it was before the batch (File > Revert to saved and the Project's
            // Saved versions bring it back).
            if !text.is_empty() {
                match keep_version(world, &(text.clone(), std::fs::read(land_path(world)).ok()), false) {
                    Ok(v) => version = v,
                    Err(e) => return refused(world, format!("a version of the world couldn't be kept ({e}), so nothing was written"), "check the levels folder's versions folder", list.len()),
                }
            }
            if let Err(e) = write(&file, &out.text) {
                return refused(world, format!("{}: {e}; nothing was written", shown(&file)), "try again (another program may hold the file)", list.len());
            }
        }
        let mut answers: Vec<J> = Vec::new();
        for (i, ((name, op), got)) in read.iter().zip(&out.answers).enumerate() {
            answers.push(match got {
                Ok(d) => done(name, op, d, out.ok && !dry),
                Err(f) => json!({"error": f.error, "fix": f.fix, "op": i}),
            });
        }
        let failed = out.answers.len().saturating_sub(1);
        for i in out.answers.len()..list.len() {
            answers.push(json!({"error": format!("not tried: operation {failed} failed, and a batch is all or none"), "fix": format!("put operation {failed} right and send the whole batch again"), "op": i}));
        }
        let errors = out.problems.iter().filter(|p| p.error).count();
        let mut s = summary(world, out.ok, list.len(), changed && !dry, Some(file.as_path()), version.as_deref(), Some((errors, out.problems.len() - errors)));
        if dry {
            s["dry"] = json!(true);
        }
        answers.push(s);
        return answers;
    }
    refused(world, "the file kept changing while the batch ran (another program writing it)", "send the batch again once the other program is done", list.len())
}

/// The file written whole at once: through a temporary file, renamed over it (tried again for a moment while another
/// program has it open).
pub(crate) fn write(file: &std::path::Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(folder()).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("optmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    let mut last = String::new();
    for _ in 0..20 {
        match std::fs::rename(&tmp, file) {
            Ok(()) => return Ok(()),
            Err(e) => last = e.to_string(),
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _ = std::fs::remove_file(&tmp);
    Err(last)
}

/// A file's name as the tools print it.
fn shown(file: &std::path::Path) -> String {
    file.display().to_string().replace('\\', "/")
}

/// The batch's summary line.
fn summary(world: u32, ok: bool, n: usize, written: bool, file: Option<&std::path::Path>, version: Option<&std::path::Path>, problems: Option<(usize, usize)>) -> J {
    let mut s = json!({"summary": true, "ok": ok, "world": world, "ops": n, "written": written});
    if let Some(f) = file {
        s["file"] = json!(shown(f));
    }
    if let Some(v) = version {
        s["version"] = json!(shown(v));
    }
    if let Some((e, w)) = problems {
        s["errors"] = json!(e);
        s["warnings"] = json!(w);
    }
    s
}

/// A batch refused whole: why, and the summary.
fn refused(world: u32, error: impl Into<String>, fix: impl Into<String>, n: usize) -> Vec<J> {
    vec![json!({"error": error.into(), "fix": fix.into()}), summary(world, false, n, false, None, None, None)]
}

/// An operation's answer.
fn done(name: &str, op: &Op, d: &ops::Done, kept: bool) -> J {
    let mut m = Map::new();
    m.insert("ok".into(), json!(true));
    m.insert("op".into(), json!(name));
    if let Some(id) = d.id {
        m.insert("id".into(), json!(id));
    }
    if let Some(n) = d.sub {
        let key = match op {
            Op::Set { target: Target::Step(..), .. } | Op::AddStep { .. } => "step",
            _ => "node",
        };
        m.insert(key.into(), json!(n));
    }
    if let Some(i) = d.index {
        m.insert("at".into(), json!(i));
    }
    if !d.line.is_empty() {
        m.insert("line".into(), json!(d.line));
    }
    if !d.placed.is_empty() {
        if d.placed.len() > 1 {
            m.insert("ids".into(), json!(d.placed.iter().map(|p| p.id).collect::<Vec<_>>()));
        }
        m.insert("placed".into(), J::Array(d.placed.iter().map(pl::placed_json).collect()));
    }
    if !d.warnings.is_empty() {
        m.insert("warnings".into(), json!(d.warnings));
    }
    if !kept {
        m.insert("written".into(), json!(false));
    }
    J::Object(m)
}

/// The operations of a batch, and whether it may change a world of the disc.
pub(crate) fn split(input: &J) -> Result<(Vec<J>, bool), Why> {
    let (list, outer) = match input {
        J::Array(a) => (a.clone(), None),
        J::Object(o) if o.contains_key("ops") => match &o["ops"] {
            J::Array(a) => (a.clone(), Some(o)),
            _ => return Err(why("\"ops\" isn't a list", "give \"ops\": [ {\"op\": ...}, ... ]")),
        },
        J::Object(_) => (vec![input.clone()], None),
        _ => return Err(why("the batch isn't an operation or a list of them", "give {\"op\": \"add\", ...} or a list [ {...}, {...} ]")),
    };
    if list.is_empty() {
        return Err(why("the batch has no operations", "give at least one {\"op\": ...}"));
    }
    let flag = |o: &J| o.get("allow_disc").and_then(J::as_bool) == Some(true);
    let allow = outer.is_some_and(|o| o.get("allow_disc").and_then(J::as_bool) == Some(true)) || list.iter().any(flag);
    Ok((list, allow))
}

/// A number as the file writes it (a whole number without its ".0").
fn num_text(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    let f = n.as_f64().unwrap_or(0.0);
    if f.fract() == 0.0 && f.abs() < 1e15 { format!("{}", f as i64) } else { format!("{f}") }
}

/// A JSON scalar as the file's words: a number as it is, a string as its words (several words, or one with a quote,
/// written quoted when `quote_text`).
fn word(v: &J, quote_text: bool) -> Result<String, String> {
    match v {
        J::Number(n) => Ok(num_text(n)),
        J::String(s) if quote_text && (s.split_whitespace().count() != 1 || s.contains('"')) => Ok(ops::quote(s)),
        J::String(s) => Ok(s.clone()),
        J::Bool(b) => Ok(b.to_string()),
        _ => Err(format!("{v} isn't a word or a number")),
    }
}

/// A list's words, one after another (its text quoted).
fn words_of(a: &[J]) -> Result<String, String> {
    a.iter().map(|x| word(x, true)).collect::<Result<Vec<_>, _>>().map(|w| w.join(" "))
}

/// A field's value from its JSON: null takes it away, true and false turn a word on and off, a number or a string is
/// its words, a list of numbers and words its words, a list of lists (or of several words each) the field written once
/// for each; `do`'s list is its actions (`;` between them) and `if`'s its tests (`and` between them).
fn value(field: &str, v: &J) -> Result<Value, String> {
    Ok(match v {
        J::Null => Value::Remove,
        J::Bool(b) => Value::Flag(*b),
        J::Number(n) => Value::Words(num_text(n)),
        J::String(s) => Value::Text(s.clone()),
        J::Array(a) => {
            let sep = match field {
                "do" => Some("; "),
                "if" => Some(" and "),
                _ => None,
            };
            if let Some(sep) = sep {
                let parts: Vec<String> = a.iter().map(|x| if let J::Array(b) = x { words_of(b) } else { word(x, false) }).collect::<Result<_, _>>()?;
                return Ok(Value::Words(parts.join(sep)));
            }
            if a.iter().any(|x| x.is_array() || x.as_str().is_some_and(|s| s.split_whitespace().count() != 1)) {
                Value::Each(a.iter().map(|x| value(field, x)).collect::<Result<_, _>>()?)
            } else {
                Value::Words(words_of(a)?)
            }
        }
        J::Object(_) => return Err(format!("{field}'s value is an object: give its words, a number, a list, true, false or null")),
    })
}

/// The words of a value given as the file's words (a list's quoted where they are text).
fn words_value(v: &J) -> Result<Value, String> {
    match v {
        J::Array(a) => Ok(Value::Words(words_of(a)?)),
        J::String(s) => Ok(Value::Text(s.clone())),
        _ => value("", v),
    }
}

fn get_id(o: &J, key: &str) -> Result<Option<u32>, Why> {
    match o.get(key) {
        None | Some(J::Null) => Ok(None),
        Some(J::String(s)) if s == "_" => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| why(format!("\"{key}\": {v} isn't a whole number"), format!("give \"{key}\" as a number"))),
    }
}

fn need_id(o: &J, key: &str, what: &str) -> Result<u32, Why> {
    get_id(o, key)?.ok_or_else(|| why(format!("the operation needs \"{key}\": {what}"), format!("give \"{key}\": N")))
}

/// An add's whole line with the "name" given beside it as its name in the Hierarchy (`name ID "..."` after it, the id
/// as the line gives it). Before, a name given beside a line was dropped (the user's report, 2026-12-12). A quest's name
/// is its line's own words, and a line that names its piece itself keeps its own.
fn line_named(line: &str, name: Option<&str>) -> String {
    let mut words = line.split_whitespace();
    let (kind, id) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    match name {
        Some(n) if kind != "quest" && (id == "_" || id.parse::<u32>().is_ok()) && !line.lines().skip(1).any(|l| l.trim_start().starts_with("name ")) => {
            format!("{line}\nname {id} {}", ops::quote(n))
        }
        _ => line.to_string(),
    }
}

fn get_str<'a>(o: &'a J, key: &str) -> Result<Option<&'a str>, Why> {
    match o.get(key) {
        None | Some(J::Null) => Ok(None),
        Some(J::String(s)) => Ok(Some(s)),
        Some(v) => Err(why(format!("\"{key}\": {v} isn't text"), format!("give \"{key}\" as a string"))),
    }
}

fn three(o: &J, key: &str) -> Result<Option<[f32; 3]>, Why> {
    match o.get(key) {
        None | Some(J::Null) => Ok(None),
        Some(J::Array(a)) if a.len() == 3 && a.iter().all(J::is_number) => {
            let n: Vec<f32> = a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect();
            Ok(Some([n[0], n[1], n[2]]))
        }
        Some(v) => Err(why(format!("\"{key}\": {v} isn't three numbers"), format!("give \"{key}\": [x, y, z]"))),
    }
}

/// Words given as a string, or a list joined with `sep` (actions with `; `, tests with ` and `).
fn joined(v: &J, sep: &str) -> Result<String, Why> {
    match v {
        J::String(s) => Ok(s.clone()),
        J::Array(a) => a.iter().map(|x| if let J::Array(b) = x { words_of(b) } else { word(x, false) }).collect::<Result<Vec<_>, _>>().map(|w| w.join(sep)).map_err(|e| why(e, "give the words as a string, or a list of strings")),
        _ => word(v, false).map_err(|e| why(e, "give the words as a string, or a list of strings")),
    }
}

/// A list of rewards (or the like): one string, a list of strings, or a list of lists of words.
fn each_words(v: &J) -> Result<Vec<String>, Why> {
    let bad = |e: String| why(e, "give them as \"money 50\", or a list [\"money 50\", \"item 12 2\"]");
    match v {
        J::Null => Ok(Vec::new()),
        J::Array(a) if a.iter().any(|x| x.is_array() || x.as_str().is_some_and(|s| s.split_whitespace().count() != 1)) => {
            a.iter().map(|x| if let J::Array(b) = x { words_of(b) } else { word(x, false) }.map_err(bad)).collect()
        }
        J::Array(a) => Ok(vec![words_of(a).map_err(bad)?]),
        _ => Ok(vec![word(v, false).map_err(bad)?]),
    }
}

/// The words after an id of a place's fields given as `at`, `turn` and `size`.
fn place_words(o: &J) -> Result<String, Why> {
    let mut s = String::new();
    for k in ["at", "turn", "size"] {
        if let Some(v) = three(o, k)? {
            s.push_str(&format!(" {k} {} {} {}", v[0], v[1], v[2]));
        }
    }
    Ok(s)
}

/// A step's words after `step QUEST N`: `"TEXT" [marker ID] [reward ...]...`, from a string (the text) or an object.
fn step_words(v: &J) -> Result<String, Why> {
    let (text, marker, rewards) = match v {
        J::String(s) => (s.clone(), None, Vec::new()),
        J::Object(_) => (
            get_str(v, "text")?.ok_or_else(|| why("a step needs its \"text\"", "give \"text\": \"what to do\""))?.to_string(),
            get_id(v, "marker")?,
            v.get("reward").or_else(|| v.get("rewards")).map(each_words).transpose()?.unwrap_or_default(),
        ),
        _ => return Err(why(format!("the step {v} isn't text or an object"), "give a step as \"what to do\" or {\"text\": ..., \"marker\": ID, \"reward\": ...}")),
    };
    let mut s = ops::quote(&text);
    if let Some(m) = marker {
        s.push_str(&format!(" marker {m}"));
    }
    for r in rewards {
        s.push_str(&format!(" reward {r}"));
    }
    Ok(s)
}

/// A field's value that can't be read, with how to give it.
fn bad_value(field: &str) -> impl Fn(String) -> Why + '_ {
    move |e| why(e, format!("give \"{field}\" as the file writes it after its keyword (a number, words, a list, true, false or null)"))
}

/// An operation read from its JSON object: its name and the operation.
pub(crate) fn to_op(o: &J) -> Result<(String, Op), Why> {
    let J::Object(map) = o else { return Err(why(format!("{o} isn't an operation"), "give an object with \"op\": add, set, move, turn, delete, add_event, add_action, add_quest, add_step, add_node or rename")) };
    let name = get_str(o, "op")?.ok_or_else(|| why("the operation has no \"op\"", "give \"op\": add, set, move, turn, delete, add_event, add_action, add_quest, add_step, add_node or rename"))?.to_string();
    // Part 79: put by relation.
    let place = o.get("place").filter(|v| !v.is_null()).map(pl::relation).transpose()?;
    let op = match name.as_str() {
        "add" => {
            if let Some(line) = get_str(o, "line")? {
                Op::AddLine { text: line_named(line, get_str(o, "name")?), id: get_id(o, "id")? }
            } else {
                let kind = get_str(o, "kind")?.ok_or_else(|| why("an add needs \"kind\" (or the piece's whole \"line\")", "give \"kind\": \"character\" (model, item, scenery, point, solid, event, ...) or \"line\": \"point _ at 1 0 2\""))?.trim().to_string();
                let k0 = kind.split_whitespace().next().unwrap_or("").to_string();
                let quest = k0 == "quest";
                let what_key = if o.get("what").is_some() { "what" } else { k0.as_str() };
                let what = match o.get(what_key) {
                    Some(v) => Some(words_value(v).map_err(bad_value(what_key))?),
                    None if quest => get_str(o, "name")?.map(|n| Value::Text(n.to_string())),
                    None => None,
                };
                // A quest's name is its line's own words; any other piece's its name in the Hierarchy.
                let mut fields = Vec::new();
                for (k, v) in map {
                    if META.contains(&k.as_str()) || matches!(k.as_str(), "kind" | "id" | "what" | "name") || *k == k0 {
                        continue;
                    }
                    fields.push((k.clone(), value(k, v).map_err(bad_value(k))?));
                }
                let name = if quest { None } else { get_str(o, "name")?.map(str::to_string) };
                Op::Add { kind, id: get_id(o, "id")?, what, fields, name }
            }
        }
        "add_quest" => {
            if let Some(line) = get_str(o, "line")? {
                Op::AddLine { text: line.to_string(), id: get_id(o, "id")? }
            } else {
                let qname = get_str(o, "name")?.ok_or_else(|| why("a quest needs its \"name\"", "give \"name\": \"Apples\""))?;
                let mut line = format!("quest _ {}", ops::quote(qname));
                if o.get("side").and_then(J::as_bool) == Some(true) {
                    line.push_str(" side");
                }
                if let Some(a) = get_str(o, "about")? {
                    line.push_str(&format!(" about {}", ops::quote(a)));
                }
                for r in o.get("reward").or_else(|| o.get("rewards")).map(each_words).transpose()?.unwrap_or_default() {
                    line.push_str(&format!(" reward {r}"));
                }
                line.push_str(&place_words(o)?);
                let steps: Vec<J> = match o.get("steps") {
                    None | Some(J::Null) => Vec::new(),
                    Some(J::Array(a)) => a.clone(),
                    Some(v) => vec![v.clone()],
                };
                for (n, s) in steps.iter().enumerate() {
                    line.push_str(&format!("\nstep _ {} {}", n + 1, step_words(s)?));
                }
                Op::AddLine { text: line, id: get_id(o, "id")? }
            }
        }
        "set" => {
            let id = get_id(o, "id")?;
            let target = match (id, get_id(o, "step")?, get_id(o, "node")?) {
                (None, None, None) => Target::World,
                (Some(id), None, None) => Target::Piece(id),
                (Some(id), Some(s), None) => Target::Step(id, s),
                (Some(id), None, Some(n)) => Target::Node(id, n),
                (None, _, _) => return Err(why("a step's or a node's set needs its quest's or talk's \"id\"", "give \"id\": the quest's or the talk's id")),
                _ => return Err(why("a set changes a step or a node, not both", "give \"step\" or \"node\"")),
            };
            let (field, v) = match (get_str(o, "field")?, o.get("value")) {
                (Some(f), Some(v)) => (f.to_string(), v.clone()),
                (Some(f), None) => return Err(why(format!("the set of {f} has no \"value\""), "give \"value\": its words (null takes it away)")),
                (None, _) => {
                    let rest: Vec<(&String, &J)> = map.iter().filter(|(k, _)| !META.contains(&k.as_str()) && !matches!(k.as_str(), "id" | "step" | "node")).collect();
                    match rest.as_slice() {
                        [(k, v)] => ((*k).clone(), (*v).clone()),
                        _ => return Err(why("a set needs \"field\" and \"value\" (or one field by its keyword)", "give \"field\": \"walks\", \"value\": 3, or \"walks\": 3")),
                    }
                }
            };
            let value = value(&field, &v).map_err(bad_value(&field))?;
            Op::Set { target, field, value }
        }
        "move" => {
            let (to, by) = (three(o, "to")?, three(o, "by")?);
            if to.is_none() && by.is_none() && place.is_none() {
                return Err(why("a move needs \"to\" or \"by\" (or \"place\")", "give \"to\": [x, y, z], \"by\": [dx, dy, dz], or \"place\": {\"near\": ID, \"side\": \"front\"}"));
            }
            Op::Move { id: need_id(o, "id", "the piece to move")?, to, by }
        }
        "turn" => {
            let num = |k: &str| -> Result<Option<f32>, Why> {
                match o.get(k) {
                    None | Some(J::Null) => Ok(None),
                    Some(v) => v.as_f64().map(|f| Some(f as f32)).ok_or_else(|| why(format!("\"{k}\": {v} isn't a number"), format!("give \"{k}\" in degrees"))),
                }
            };
            let mut to = [num("yaw")?, num("pitch")?, num("roll")?];
            if let Some(t) = three(o, "to")? {
                to = [Some(t[0]), Some(t[1]), Some(t[2])];
            }
            let by = match o.get("by") {
                None | Some(J::Null) => [0.0; 3],
                Some(J::Number(n)) => [n.as_f64().unwrap_or(0.0) as f32, 0.0, 0.0],
                Some(_) => three(o, "by")?.unwrap_or([0.0; 3]),
            };
            if to.iter().all(Option::is_none) && by == [0.0; 3] && place.is_none() {
                return Err(why("a turn needs \"yaw\" (or \"pitch\", \"roll\", \"to\") or \"by\"", "give \"yaw\": 90 (degrees), or \"by\": 45 (added to its yaw)"));
            }
            Op::Turn { id: need_id(o, "id", "the piece to turn")?, to, by }
        }
        "delete" => Op::Delete { id: need_id(o, "id", "the piece to delete")?, strict: o.get("strict").and_then(J::as_bool).unwrap_or(false) },
        "add_event" => {
            let id = get_id(o, "id")?;
            match get_str(o, "line")?.or(get_str(o, "text")?) {
                Some(l) if l.trim_start().starts_with("event ") => Op::AddLine { text: l.to_string(), id },
                Some(l) => Op::AddEvent { id, text: l.to_string() },
                None => {
                    let trigger = joined(o.get("trigger").ok_or_else(|| why("an event needs its \"trigger\" (or its \"line\")", "give \"trigger\": \"talk 3\" (box, enter, pickup 4, ...)"))?, " ")?;
                    let mut text = trigger;
                    if let Some(s) = get_str(o, "shape")? {
                        text.push_str(&format!(" {s}"));
                    }
                    text.push_str(&place_words(o)?);
                    match o.get("once") {
                        Some(J::Bool(true)) => text.push_str(" once"),
                        Some(J::String(s)) if s == "ever" => text.push_str(" once ever"),
                        None | Some(J::Null | J::Bool(false)) => {}
                        Some(v) => return Err(why(format!("\"once\": {v}"), "give \"once\": true, or \"ever\" for once ever")),
                    }
                    if let Some(t) = o.get("if") {
                        text.push_str(&format!(" if {}", joined(t, " and ")?));
                    }
                    if let Some(d) = o.get("do") {
                        text.push_str(&format!(" do {}", joined(d, "; ")?));
                    }
                    Op::AddEvent { id, text }
                }
            }
        }
        "add_action" => {
            let a = o.get("action").or_else(|| o.get("do")).ok_or_else(|| why("add_action needs its \"action\"", "give \"action\": \"give 12 1\" (several with ; between them, or a list)"))?;
            let at = match o.get("at") {
                None | Some(J::Null) => None,
                Some(v) => Some(v.as_u64().map(|n| n as usize).ok_or_else(|| why(format!("\"at\": {v} isn't a whole number"), "give \"at\": 0 for first; leave it out for the end"))?),
            };
            Op::AddAction { id: need_id(o, "id", "the event's (or the talk's) id")?, node: get_id(o, "node")?, text: joined(a, "; ")?, at }
        }
        "add_step" => {
            let text = match get_str(o, "line")? {
                Some(l) => l.to_string(),
                None => step_words(o)?,
            };
            Op::AddStep { id: need_id(o, "id", "the quest's id")?, n: get_id(o, "step")?, text }
        }
        "add_node" => {
            let text = match get_str(o, "line")? {
                Some(l) => l.to_string(),
                None => {
                    let speaker = match get_str(o, "speaker")? {
                        Some(s @ ("hero" | "none")) => s.to_string(),
                        Some(s) => ops::quote(s),
                        None => return Err(why("a node needs its \"speaker\" (hero, none or a name) and \"text\" (or its \"line\")", "give \"speaker\": \"Lucy\", \"text\": \"Hello!\"")),
                    };
                    let words = get_str(o, "text")?.ok_or_else(|| why("a node needs its \"text\"", "give \"text\": the line (\"\" for none)"))?;
                    let mut s = format!("{speaker} {}", ops::quote(words));
                    for k in ["emote", "hero"] {
                        if let Some(v) = o.get(k).filter(|v| !v.is_null()) {
                            s.push_str(&format!(" {k} {}", word(v, true).map_err(|e| why(e, format!("give \"{k}\" as a number")))?));
                        }
                    }
                    if let Some(n) = get_id(o, "then")? {
                        s.push_str(&format!(" then {n}"));
                    }
                    if let Some(J::Array(asks)) = o.get("ask") {
                        s.push_str(" ask");
                        for a in asks {
                            let (t, n) = match a {
                                J::Array(p) if p.len() == 2 => (p[0].as_str(), p[1].as_u64()),
                                J::Object(_) => (a.get("text").and_then(J::as_str), a.get("node").and_then(J::as_u64)),
                                _ => (None, None),
                            };
                            let (Some(t), Some(n)) = (t, n) else { return Err(why(format!("the choice {a} isn't words and a node"), "give \"ask\": [[\"Yes\", 2], [\"No\", 0]]")) };
                            s.push_str(&format!(" {} {n}", ops::quote(t)));
                        }
                    }
                    if let Some(d) = o.get("do") {
                        s.push_str(&format!(" do {}", joined(d, "; ")?));
                    }
                    s
                }
            };
            Op::AddNode { id: need_id(o, "id", "the talk's id")?, n: get_id(o, "node")?, text }
        }
        "rename" => {
            let name = match o.get("name") {
                Some(J::String(s)) => Some(s.clone()),
                None | Some(J::Null) => None,
                Some(v) => return Err(why(format!("\"name\": {v} isn't text"), "give \"name\": \"Lucy\" (null takes a piece's away)")),
            };
            Op::Rename { id: need_id(o, "id", "the piece (or group) to rename")?, name }
        }
        other => return Err(why(format!("\"{other}\" isn't an operation"), "the operations are add, set, move, turn, delete, add_event, add_action, add_quest, add_step, add_node and rename")),
    };
    let op = match place {
        None => op,
        Some(how) if matches!(name.as_str(), "add" | "move" | "turn") => Op::Place { op: Box::new(op), how },
        Some(_) => return Err(why(format!("\"place\" goes with add, move or turn, not {name}"), "give the piece's place with at, or put it by something with a move's \"place\" afterwards")),
    };
    Ok((name, op))
}

/// `--level-op WORLD [FILE.json|-] [--propose [--about WORDS]]`: a batch of operations from a file (or standard input)
/// on a world; one JSON line for each operation, then the summary. Exit code 0 when the batch went in, 1 when it
/// didn't, 2 when it can't be read. With `--propose` (part 85, proposal.rs) the batch is kept as a proposal beside the
/// level for the person to accept or reject in the editor, nothing written into the level.
pub(crate) fn run(rest: &[String]) -> i32 {
    use std::io::{Read as _, Write as _};
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{v}");
    };
    // Part 85: --propose, and --about's words (what the proposal is for).
    let propose = rest.iter().any(|a| a == "--propose");
    let about = rest.iter().position(|a| a == "--about").and_then(|i| rest.get(i + 1)).cloned();
    let rest: Vec<String> = rest.iter().enumerate().filter(|(i, a)| *a != "--propose" && *a != "--about" && !(*i > 0 && rest[i - 1] == "--about")).map(|(_, a)| a.clone()).collect();
    let rest = rest.as_slice();
    let Some(world) = rest.first().and_then(|w| w.parse::<u32>().ok()) else {
        say(&json!({"error": "--level-op needs a world's number", "fix": "--level-op WORLD [FILE.json|-] (the operations from the file, or standard input)"}));
        return 2;
    };
    let text = match rest.get(1).map(String::as_str) {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).map(|_| s).map_err(|e| format!("standard input: {e}"))
        }
        Some(f) => std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}")),
    };
    let input = match text.and_then(|t| serde_json::from_str::<J>(&t).map_err(|e| format!("the operations aren't JSON: {e}"))) {
        Ok(v) => v,
        Err(e) => {
            say(&json!({"error": e, "fix": "give one operation object, or a list of them, as JSON (docs/LEVEL-AI.md, \"Changing a world by operations\")"}));
            return 2;
        }
    };
    let answers = if propose { crate::proposal::propose(world, &input, None, "cli", about.as_deref(), true) } else { apply_ops(world, &input) };
    for a in &answers {
        say(a);
    }
    i32::from(answers.last().and_then(|s| s.get("ok")).and_then(J::as_bool) != Some(true))
}

/// A level script's `op {JSON}` (docs/LEVEL-AI.md, Scripts): the batch on the world given in it as "world", or on
/// the one being edited (`play`'s). Its answers, each a line of JSON. An operation placed by relation (part 79) reads
/// the ground of the world being played, as the game has it now.
pub(crate) fn script_op(text: &str, play: &crate::play::Play) -> Vec<String> {
    let answers = match serde_json::from_str::<J>(text) {
        Ok(v) => {
            let world = v.get("world").and_then(J::as_u64).and_then(|w| u32::try_from(w).ok()).unwrap_or(play.edit_pack());
            live_ground(play, world, |g| apply_ops_on(world, &v, g))
        }
        Err(e) => vec![json!({"error": format!("the operations aren't JSON: {e}"), "fix": "write op then one operation object, or a list of them, as JSON, on one line"})],
    };
    answers.iter().map(J::to_string).collect()
}

/// A level script's `place WORDS` or `place {JSON}` (part 79): where the placement would put its pieces in the world
/// being played (its ground as the game has it now), nothing written. Its answers, each a line of JSON.
pub(crate) fn script_place(text: &str, play: &crate::play::Play) -> Vec<String> {
    let answers = match place_input(text) {
        Ok(v) => {
            let world = v.get("world").and_then(J::as_u64).and_then(|w| u32::try_from(w).ok()).unwrap_or(play.edit_pack());
            live_ground(play, world, |g| place_ops(world, &v, g))
        }
        Err((error, fix)) => vec![json!({"error": error, "fix": fix})],
    };
    answers.iter().map(J::to_string).collect()
}

/// `f` with the ground of the world being played when the batch is on it (else None: the batch loads its world).
pub(crate) fn live_ground(play: &crate::play::Play, world: u32, f: impl FnOnce(Option<&mut dyn Ground>) -> Vec<J>) -> Vec<J> {
    if world != play.edit_pack() {
        return f(None);
    }
    let view = View::of(play);
    let mut g = WorldGround::new(&view).reach_from(world, play.player.loco.position());
    f(Some(&mut g))
}

/// A placement as given to `--level-place` or a script's `place`: JSON (an operation or a list of them, or `{"ops":
/// [...]}`; an object without "op" is an add when it has "kind" or "line", else a move of its "id"), or words
/// (`play::place::WORDS`).
fn place_input(text: &str) -> Result<J, Why> {
    let t = text.trim();
    if !(t.starts_with('{') || t.starts_with('[')) {
        return pl::words_op(&pl::split_words(t));
    }
    let v = serde_json::from_str::<J>(t).map_err(|e| why(format!("the placement isn't JSON: {e}"), format!("give an operation with \"place\" as JSON, or the placement in words: {}", pl::WORDS)))?;
    Ok(bare_ops(v))
}

/// Operations given bare (an object without "op", as a placement may be): an add when it has "kind" or "line", else a
/// move of its "id".
pub(crate) fn bare_ops(v: J) -> J {
    let bare = |o: J| match o {
        J::Object(mut m) if !m.contains_key("op") => {
            let op = if m.contains_key("kind") || m.contains_key("line") { "add" } else { "move" };
            m.insert("op".into(), json!(op));
            J::Object(m)
        }
        o => o,
    };
    match v {
        J::Array(a) => J::Array(a.into_iter().map(bare).collect()),
        J::Object(mut m) if m.contains_key("ops") => {
            if let Some(J::Array(a)) = m.remove("ops") {
                m.insert("ops".into(), J::Array(a.into_iter().map(bare).collect()));
            }
            J::Object(m)
        }
        o => bare(o),
    }
}

/// An answer of `--level-place` in a line for people.
fn said(v: &J) -> String {
    let n = |v: &J| v.as_f64().map_or("?".to_string(), |x| format!("{x}"));
    let p = |v: &J| v.as_array().map_or("?".to_string(), |a| a.iter().map(n).collect::<Vec<_>>().join(" "));
    if let Some(e) = v.get("error").and_then(J::as_str) {
        return format!("error: {e} (fix: {})", v["fix"].as_str().unwrap_or(""));
    }
    if v.get("summary").is_some() {
        let ok = v["ok"] == json!(true);
        return format!("{}: {} operation(s), {}", if ok { "it would all go in" } else { "refused" }, n(&v["ops"]), if v["written"] == json!(true) { "written" } else { "nothing written" });
    }
    let mut out: Vec<String> = v["placed"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|q| {
                    let mut s = format!("piece {} at {} turn {}", q["id"], p(&q["at"]), n(&q["turn"][0]));
                    for (k, word) in [("facing", "facing"), ("against", "against")] {
                        if let Some(t) = q.get(k).and_then(J::as_str) {
                            s.push_str(&format!(", {word} {t}"));
                        }
                    }
                    if let Some(on) = q.get("on") {
                        s.push_str(&format!(", on piece {on}"));
                    }
                    if let Some(m) = q.get("moved") {
                        s.push_str(&format!(" (moved {} from {}: {})", n(&m["distance"]), p(&m["asked"]), m["why"].as_str().unwrap_or("")));
                    }
                    if q.get("reaches") == Some(&json!(false)) {
                        s.push_str(", where the hero can't get to");
                    }
                    s
                })
                .collect()
        })
        .unwrap_or_default();
    if out.is_empty() {
        out.push(format!("{} piece {}", v["op"].as_str().unwrap_or("done"), v["id"]));
    }
    out.join("\n")
}

/// `--level-place WORLD FILE.json|-|JSON|WORDS... [--json]` (part 79): where a placement (or a batch of operations
/// with places) would put its pieces in a world, nothing written: each operation's answer, then the summary (`"dry":
/// true`). With `--json` each a JSON line and nothing else on standard output; without, sentences. Exit code 0 when it
/// would all go in, 1 when not, 2 when it can't be read.
pub(crate) fn place_cli(rest: &[String]) -> i32 {
    use std::io::{Read as _, Write as _};
    let json_out = rest.iter().any(|a| a == "--json");
    let words: Vec<&String> = rest.iter().filter(|a| *a != "--json").collect();
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{}", if json_out { v.to_string() } else { said(v) });
    };
    let usage = format!("--level-place WORLD FILE.json|-|JSON|WORDS... [--json]; the words: {}", pl::WORDS);
    let Some(world) = words.first().and_then(|w| w.parse::<u32>().ok()) else {
        say(&json!({"error": "--level-place needs a world's number", "fix": usage}));
        return 2;
    };
    let text = match words.get(1).map(|w| w.as_str()) {
        None => {
            say(&json!({"error": "--level-place needs what to place after the world", "fix": usage}));
            return 2;
        }
        Some("-") => {
            let mut s = String::new();
            match std::io::stdin().read_to_string(&mut s) {
                Ok(_) => s,
                Err(e) => {
                    say(&json!({"error": format!("standard input: {e}"), "fix": usage}));
                    return 2;
                }
            }
        }
        Some(f) if words.len() == 2 && f.ends_with(".json") => match std::fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                say(&json!({"error": format!("{f}: {e}"), "fix": usage}));
                return 2;
            }
        },
        // Words (a word with spaces in it was quoted).
        Some(_) => words[1..].iter().map(|w| if w.contains(' ') && !w.trim_start().starts_with(['{', '[']) { format!("\"{w}\"") } else { w.to_string() }).collect::<Vec<_>>().join(" "),
    };
    let input = match place_input(&text) {
        Ok(v) => v,
        Err((error, fix)) => {
            say(&json!({"error": error, "fix": fix}));
            return 2;
        }
    };
    let answers = place_ops(world, &input, None);
    for a in &answers {
        say(a);
    }
    i32::from(answers.last().and_then(|s| s.get("ok")).and_then(J::as_bool) != Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(v: J) -> Op {
        to_op(&v).unwrap().1
    }

    #[test]
    fn json_reads_as_the_operations() {
        assert_eq!(op(json!({"op": "move", "id": 3, "by": [1, 0, -2.5]})), Op::Move { id: 3, to: None, by: Some([1.0, 0.0, -2.5]) });
        assert_eq!(op(json!({"op": "turn", "id": 3, "yaw": 90})), Op::Turn { id: 3, to: [Some(90.0), None, None], by: [0.0; 3] });
        assert_eq!(op(json!({"op": "turn", "id": 3, "by": 45})), Op::Turn { id: 3, to: [None; 3], by: [45.0, 0.0, 0.0] });
        assert_eq!(op(json!({"op": "set", "id": 1, "walks": 3})), Op::Set { target: Target::Piece(1), field: "walks".into(), value: Value::Words("3".into()) });
        assert_eq!(op(json!({"op": "set", "id": 1, "field": "hide", "value": false})), Op::Set { target: Target::Piece(1), field: "hide".into(), value: Value::Flag(false) });
        assert_eq!(op(json!({"op": "set", "field": "music", "value": null})), Op::Set { target: Target::World, field: "music".into(), value: Value::Remove });
        assert_eq!(op(json!({"op": "set", "id": 6, "step": 2, "reward": ["money 50", ["item", 12, 2]]})), Op::Set { target: Target::Step(6, 2), field: "reward".into(), value: Value::Each(vec![Value::Text("money 50".into()), Value::Words("item 12 2".into())]) });
        assert_eq!(op(json!({"op": "set", "id": 4, "do": ["text \"Hi\"", "heal"]})), Op::Set { target: Target::Piece(4), field: "do".into(), value: Value::Words("text \"Hi\"; heal".into()) });
        // A character: its numbers by its kind's keyword, its place, a flag, its name.
        let Op::Add { kind, what, fields, name, .. } = op(json!({"op": "add", "kind": "character", "character": [910, 3], "at": [1, 0, 2], "own": true, "name": "Tom"})) else { panic!() };
        assert_eq!((kind.as_str(), what, name.as_deref()), ("character", Some(Value::Words("910 3".into())), Some("Tom")));
        assert_eq!(fields, vec![("at".to_string(), Value::Words("1 0 2".into())), ("own".to_string(), Value::Flag(true))]);
        // A mapicon's label quoted among its words.
        let Op::Add { what, .. } = op(json!({"op": "add", "kind": "mapicon", "what": ["main", "The well"]})) else { panic!() };
        assert_eq!(what, Some(Value::Words("main \"The well\"".into())));
        // A quest with its steps, as its lines.
        assert_eq!(
            op(json!({"op": "add_quest", "name": "Apples", "side": true, "reward": "money 50", "steps": ["Find 3 apples", {"text": "Bring them", "marker": 1}]})),
            Op::AddLine { text: "quest _ \"Apples\" side reward money 50\nstep _ 1 \"Find 3 apples\"\nstep _ 2 \"Bring them\" marker 1".into(), id: None }
        );
        assert_eq!(op(json!({"op": "add_event", "trigger": "talk 1", "once": true, "do": ["text \"Hi\"", "flag 300 on"]})), Op::AddEvent { id: None, text: "talk 1 once do text \"Hi\"; flag 300 on".into() });
        assert_eq!(
            op(json!({"op": "add_node", "id": 8, "speaker": "Lucy", "text": "Help?", "ask": [["Yes", 2], ["No", 0]]})),
            Op::AddNode { id: 8, n: None, text: "\"Lucy\" \"Help?\" ask \"Yes\" 2 \"No\" 0".into() }
        );
        // A name beside a whole line names the piece (it was dropped: the user's report, 2026-12-12).
        assert_eq!(
            op(json!({"op": "add", "line": "add 510 character 926 0 at 1 0 2", "name": "Dad"})),
            Op::AddLine { text: "add 510 character 926 0 at 1 0 2\nname 510 \"Dad\"".into(), id: None }
        );
        assert_eq!(line_named("solid _ box at 0 0 0", Some("Wall")), "solid _ box at 0 0 0\nname _ \"Wall\"");
        assert_eq!(line_named("quest _ \"Apples\"", Some("Pears")), "quest _ \"Apples\"");
        assert_eq!(line_named("point 3 at 0 0 0\nname 3 \"Gate\"", Some("Door")), "point 3 at 0 0 0\nname 3 \"Gate\"");
        // Part 79: placed by relation; a move or a turn with a place needs nothing else; place goes with add, move, turn.
        let Op::Place { op: inner, how } = op(json!({"op": "add", "line": "lamp _", "place": {"ring": 8, "round": 1, "radius": 6, "facing": "out"}})) else { panic!() };
        assert_eq!((*inner, how.facing), (Op::AddLine { text: "lamp _".into(), id: None }, Some(neopets_sim::level_place::Facing::Out)));
        let Op::Add { fields, .. } = (match op(json!({"op": "add", "kind": "lamp", "at": [1, 0, 2], "place": {"near": 3}})) {
            Op::Place { op, .. } => *op,
            o => o,
        }) else {
            panic!()
        };
        assert_eq!(fields, vec![("at".to_string(), Value::Words("1 0 2".into()))], "place isn't a field");
        assert!(matches!(op(json!({"op": "move", "id": 4, "place": {"wall": true}})), Op::Place { op, .. } if *op == Op::Move { id: 4, to: None, by: None }));
        assert!(matches!(op(json!({"op": "turn", "id": 4, "place": {"facing": "start"}})), Op::Place { op, .. } if *op == Op::Turn { id: 4, to: [None; 3], by: [0.0; 3] }));
        for bad in [json!({"op": "delete", "id": 1, "place": {"near": 2}}), json!({"op": "move", "id": 1, "place": {"near": 2, "wall": true}}), json!({"op": "add", "kind": "lamp", "place": {"ring": 0, "round": 1, "radius": 6}})] {
            let (e, f) = to_op(&bad).unwrap_err();
            assert!(!e.is_empty() && !f.is_empty(), "{bad}");
        }
        assert_eq!(place_input("{\"kind\": \"lamp\", \"place\": {\"near\": 2}}").unwrap()["op"], json!("add"));
        assert_eq!(place_input("[{\"id\": 4, \"place\": {\"wall\": true}}]").unwrap()[0]["op"], json!("move"));
        assert_eq!(place_input("lamp near 2 left").unwrap(), json!({"op": "add", "kind": "lamp", "place": {"near": 2, "side": "left"}}));
        // What can't be read says why and how.
        for bad in [json!({"op": "fly"}), json!({"op": "move", "id": 1}), json!({"op": "set", "id": 1}), json!({"op": "add"}), json!({"id": 1}), json!({"op": "move", "id": -1, "to": [0, 0, 0]})] {
            let (e, f) = to_op(&bad).unwrap_err();
            assert!(!e.is_empty() && !f.is_empty(), "{bad}");
        }
    }

    #[test]
    fn a_batch_is_a_list_an_object_or_ops() {
        assert_eq!(split(&json!({"op": "delete", "id": 1})).unwrap().0.len(), 1);
        assert_eq!(split(&json!([{"op": "delete", "id": 1}, {"op": "delete", "id": 2}])).unwrap(), (vec![json!({"op": "delete", "id": 1}), json!({"op": "delete", "id": 2})], false));
        assert!(split(&json!({"ops": [{"op": "delete", "id": 1}], "allow_disc": true})).unwrap().1);
        assert!(split(&json!([])).is_err() && split(&json!(3)).is_err());
        // A disc world is refused without allow_disc, before anything is read.
        let a = apply_ops(1023, &json!({"op": "delete", "id": 1}));
        assert!(a[0]["error"].as_str().unwrap().contains("isn't one of the user's") && a[1]["ok"] == json!(false), "{a:?}");
    }
}
