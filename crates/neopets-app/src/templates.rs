//! Templates (docs/EDITOR-ROADMAP.md part 80; this build's own, for AIs and scripts, not the game's): prefabs with
//! blanks (`neopets_sim::template`), kept as text files in the levels folder's `templates` folder (the user's and an
//! AI's) and the game folder's `templates` folder (the ones that come with this build; a template of the user's of the
//! same name is used instead). `--level-templates [--json]` lists them with their blanks; `--level-make TEMPLATE WORLD
//! at X Y Z [turn T] [with] NAME=VALUE ...` fills one in and puts it into a world (docs/LEVEL-AI.md, "Templates");
//! the level scripts' `template list` and `template make ...`, and the MCP server's `template_list` and
//! `template_make`, do the same. The Project panel's Templates folder puts one in with its blanks' defaults.
//!
//! A make is all or none, as part 67's operations are: the level is checked as they check it (`level_edit::check` and
//! the disc's things against the kept catalogue), and the file is written only when the template brings no error,
//! once, through a temporary file, after a version of it is kept (part 64); then part 73's solver answers on the world.
//!
//! Part 125: an outline template (`outline` in its file) is a quest across worlds: `--level-make TEMPLATE campaign
//! [with] NAME=VALUE ...` (or the worlds' numbers with commas instead of `campaign`) fills its outline in and writes it
//! over those worlds as part 124's outlines are written (`quest_outline::write_quest_span`: all or none across the
//! files, then the solver over them).

use crate::level_editor::{folder, keep_version, land_path, path, received};
use crate::level_tools as lt;
use crate::quest_outline::Scope;
use neopets_sim::level_edit::{self as le, Edits};
use neopets_sim::level_solve as ls;
use neopets_sim::template::{self as tp, Filled, Lookup, Mistake, Template};
use serde_json::{Value as J, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The user's templates (and an AI's): the levels folder's `templates`.
pub(crate) fn user_folder() -> PathBuf {
    folder().join("templates")
}

/// The templates that come with this build: the game folder's `templates`.
pub(crate) fn game_folder() -> PathBuf {
    PathBuf::from("templates")
}

/// Every template's name and file, the user's first; one of the game's that the user has one of the same name of is
/// left out.
pub(crate) fn files() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    for dir in [user_folder(), game_folder()] {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&dir).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect()).unwrap_or_default();
        v.sort();
        for f in v {
            let Some(name) = f.file_stem().map(|s| s.to_string_lossy().into_owned()) else { continue };
            if !out.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                out.push((name, f));
            }
        }
    }
    out
}

/// Whether a file is a template (its first line is a template's).
pub(crate) fn is_template_file(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|t| t.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')) == Some(tp::HEADER))
}

/// Template `name` (a template's name, any case, or a template file's path) read: its file and the template.
pub(crate) fn read(name: &str) -> Result<(PathBuf, Template), J> {
    let given = Path::new(name);
    let (stem, file) = if name.ends_with(".txt") && given.is_file() {
        (given.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), given.to_path_buf())
    } else {
        let all = files();
        let want = name.trim_end_matches(".txt");
        match all.iter().find(|(n, _)| n.eq_ignore_ascii_case(want)) {
            Some((n, f)) => (n.clone(), f.clone()),
            None => {
                let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
                return Err(json!({
                    "error": format!("there is no template named {want}"),
                    "fix": if names.is_empty() { format!("put template files in {} (or {})", lt::shown(&user_folder()), lt::shown(&game_folder())) } else { format!("the templates are {} (--level-templates lists them with their blanks)", names.join(", ")) },
                }));
            }
        }
    };
    let text = std::fs::read_to_string(&file).map_err(|e| json!({"error": format!("{}: {e}", lt::shown(&file)), "fix": "check the templates folder"}))?;
    Template::read(&stem, &text).map(|t| (file.clone(), t)).map_err(|m| {
        let mut v = mistake_json(&m);
        v["error"] = json!(format!("template {stem} ({}): {}", lt::shown(&file), m.error));
        v
    })
}

/// A mistake as an answer: `{"error", "fix"}`, with the `blank` it is about and the template's `line` where there are.
pub(crate) fn mistake_json(m: &Mistake) -> J {
    let mut v = json!({"error": m.error, "fix": m.fix});
    if let Some(b) = &m.blank {
        v["blank"] = json!(b);
    }
    if let Some(l) = m.line {
        v["line"] = json!(l);
    }
    v
}

fn num(v: f64) -> J {
    let s = tp::num_text(v);
    s.parse::<i64>().map_or_else(|_| s.parse::<f64>().map_or(json!(v), |f| json!(f)), |i| json!(i))
}

/// A template as an answer: `{"template", "file", "about", "blanks": [{"name", "type", "needed", "default", "min",
/// "max", "piece", "about"}]}` (default, min, max and piece only when it has them).
pub(crate) fn template_json(file: &Path, t: &Template) -> J {
    let blanks: Vec<J> = t
        .blanks
        .iter()
        .map(|b| {
            let mut v = json!({"name": b.name, "type": b.kind.word(), "needed": b.needed()});
            if let Some(d) = &b.default {
                v["default"] = json!(d);
            }
            if let Some(m) = b.min {
                v["min"] = num(m);
            }
            if let Some(m) = b.max {
                v["max"] = num(m);
            }
            if let Some(p) = b.piece {
                v["piece"] = json!(p);
            }
            v["about"] = json!(b.about);
            v
        })
        .collect();
    let mut v = json!({"template": t.name, "file": lt::shown(file), "about": t.about, "blanks": blanks});
    if t.outline {
        v["outline"] = json!(true);
    }
    v
}

/// Every template, a JSON line each (`template_json`); one that can't be read is `{"template", "file", "error",
/// "fix", "line"}`. None at all: `{"error", "fix"}`. For `--level-templates --json`, the MCP server and the scripts.
pub(crate) fn list() -> Vec<J> {
    let all = files();
    if all.is_empty() {
        return vec![json!({"error": format!("there are no templates ({} and {} have none)", lt::shown(&user_folder()), lt::shown(&game_folder())), "fix": "run the program from its own folder (its templates folder comes with it), or write one (docs/LEVEL-AI.md, Templates)"})];
    }
    all.iter()
        .map(|(name, file)| {
            let read = match std::fs::read_to_string(file) {
                Ok(text) => Template::read(name, &text),
                Err(e) => Err(Mistake { error: e.to_string(), fix: "check the templates folder".into(), blank: None, line: None }),
            };
            match read {
                Ok(t) => template_json(file, &t),
                Err(m) => {
                    let mut v = mistake_json(&m);
                    v["template"] = json!(name);
                    v["file"] = json!(lt::shown(file));
                    v
                }
            }
        })
        .collect()
}

/// The disc's things as the catalogue lists them (`Catalog`), with the user's names for them (part 71): what a
/// template's thing blanks are looked up in. `open`: no catalogue to look in (every number taken as it is, no names).
pub(crate) struct CatLookup {
    lines: BTreeMap<(String, Vec<u32>), String>,
    names: neopets_sim::names::Names,
    open: bool,
}

impl CatLookup {
    fn of(lines: &[String]) -> CatLookup {
        let mut map = BTreeMap::new();
        for l in lines {
            let mut w = l.split_whitespace();
            let Some(kind) = w.next() else { continue };
            let n = match kind {
                "userworld" => 1,
                k => match tp::THINGS.iter().find(|t| t.0 == k) {
                    Some(t) => t.1,
                    None => continue,
                },
            };
            let numbers: Vec<u32> = w.map_while(|x| x.parse::<u32>().ok()).take(n).collect();
            if numbers.len() == n {
                map.entry((kind.to_string(), numbers)).or_insert_with(|| l.clone());
            }
        }
        CatLookup { lines: map, names: crate::thing_names::load().0, open: false }
    }

    /// From the catalogue (read from the disc the first time, as `--level-catalog` reads it).
    pub(crate) fn new() -> Result<CatLookup, String> {
        lt::Catalog::get(false).map(|c| CatLookup::of(&c.lines))
    }

    /// From this catalogue.
    pub(crate) fn with(cat: &lt::Catalog) -> CatLookup {
        CatLookup::of(&cat.lines)
    }

    /// From the catalogue the levels folder keeps, without reading the disc (the editor's: the window doesn't wait);
    /// with none, open.
    pub(crate) fn kept() -> CatLookup {
        match lt::catalog_kept_lines() {
            Some(lines) => CatLookup::of(&lines),
            None => CatLookup { lines: BTreeMap::new(), names: crate::thing_names::load().0, open: true },
        }
    }

    /// A line's name: the user's for it, else the catalogue's own (empty for none).
    fn name_of(&self, line: &str) -> String {
        if let Some(n) = crate::thing_names::key_of(line).and_then(|k| self.names.get(&k).map(|n| n.name.clone())) {
            return n;
        }
        lt::catalog_entry(line).get("name").and_then(J::as_str).unwrap_or("").to_string()
    }

    fn kinds(kind: &str) -> &'static [&'static str] {
        match kind {
            "world" => &["world", "userworld"],
            k => tp::THINGS.iter().find(|t| t.0 == k).map_or(&[], |t| std::slice::from_ref(&t.0)),
        }
    }
}

impl Lookup for CatLookup {
    fn thing(&self, kind: &str, numbers: &[u32]) -> Result<String, String> {
        if self.open {
            return Ok(String::new());
        }
        for k in CatLookup::kinds(kind) {
            if let Some(line) = self.lines.get(&(k.to_string(), numbers.to_vec())) {
                return Ok(self.name_of(line));
            }
        }
        Err(format!("the catalogue has no {kind} {}", numbers.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")))
    }

    fn named(&self, kind: &str, name: &str) -> Vec<(Vec<u32>, String)> {
        let kinds = CatLookup::kinds(kind);
        let name = name.trim();
        self.lines
            .iter()
            .filter(|((k, _), _)| kinds.contains(&k.as_str()))
            .filter_map(|((_, numbers), line)| {
                let own = crate::thing_names::key_of(line).and_then(|k| self.names.get(&k).map(|n| n.name.clone()));
                let cat = lt::catalog_entry(line).get("name").and_then(J::as_str).map(str::to_string);
                let hit = [own.as_deref(), cat.as_deref()].into_iter().flatten().any(|n| n.eq_ignore_ascii_case(name));
                hit.then(|| (numbers.clone(), self.name_of(line)))
            })
            .collect()
    }
}

/// What a make is given: the template, the world (None: the one being edited, in a script), the point, the turn, the
/// blanks' values, and whether a world of the disc may be written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MakeArgs {
    pub(crate) template: String,
    pub(crate) world: Option<u32>,
    /// Part 125: `campaign`, or worlds' numbers with commas (an outline template's worlds), instead of a world.
    pub(crate) span: Option<Scope>,
    pub(crate) at: [f32; 3],
    pub(crate) turn: f32,
    pub(crate) values: Vec<(String, String)>,
    pub(crate) allow_disc: bool,
}

const MAKE_FORM: &str = "TEMPLATE WORLD at X Y Z [turn T] [with] NAME=VALUE ... (a value of more than one word: NAME=\"two words\", or the words after it: giver=914 0); a quest across worlds (an outline template): TEMPLATE campaign [with] NAME=VALUE ..., or worlds' numbers with commas (91000,91001) instead of campaign";

/// `TEMPLATE [WORLD] at X Y Z [turn T] [with] NAME=VALUE ...` read (the words after `--level-make`, or a script's
/// `template make`); `--allow-disc` anywhere.
pub(crate) fn parse_make(words: &[String]) -> Result<MakeArgs, (String, String)> {
    let allow_disc = words.iter().any(|w| w == "--allow-disc");
    let w: Vec<&str> = words.iter().map(String::as_str).filter(|w| *w != "--allow-disc" && *w != "--json").collect();
    let template = w.first().filter(|t| **t != "at").ok_or_else(|| ("a make needs a template's name".to_string(), MAKE_FORM.to_string()))?.to_string();
    let mut k = 1;
    let mut span = None;
    let world = match w.get(k) {
        Some(x) if Scope::word(x).is_some() => {
            k += 1;
            span = Scope::word(x);
            None
        }
        Some(x) if *x != "at" => {
            k += 1;
            Some(x.parse::<u32>().map_err(|_| (format!("\"{x}\" isn't a world's number"), MAKE_FORM.to_string()))?)
        }
        _ => None,
    };
    let real = |i: usize, what: &str| -> Result<f32, (String, String)> { w.get(i).and_then(|x| x.parse::<f32>().ok()).filter(|v| v.is_finite()).ok_or_else(|| (format!("{what} needs a number"), MAKE_FORM.to_string())) };
    let mut at = [0.0; 3];
    if w.get(k) == Some(&"at") {
        at = [real(k + 1, "at X")?, real(k + 2, "at Y")?, real(k + 3, "at Z")?];
        k += 4;
    } else if span.is_none() {
        return Err(("a make needs at X Y Z: the point the template's 0 0 0 goes to".into(), MAKE_FORM.into()));
    }
    let mut turn = 0.0;
    if w.get(k) == Some(&"turn") {
        turn = real(k + 1, "turn")?;
        k += 2;
    }
    if w.get(k) == Some(&"with") {
        k += 1;
    }
    let mut values: Vec<(String, String)> = Vec::new();
    for x in &w[k.min(w.len())..] {
        match x.split_once('=') {
            Some((n, v)) if !n.is_empty() => values.push((n.to_string(), v.trim_matches('"').to_string())),
            _ => match values.last_mut() {
                Some((_, v)) => {
                    if !v.is_empty() {
                        v.push(' ');
                    }
                    v.push_str(x.trim_matches('"'));
                }
                None => return Err((format!("\"{x}\" has no blank's name"), MAKE_FORM.into())),
            },
        }
    }
    Ok(MakeArgs { template, world, span, at, turn, values, allow_disc })
}

/// A script line's words: by spaces, a quoted run one word (its quotes taken off; `name="two words"` one word).
pub(crate) fn split_words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in line.chars() {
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

/// Template `a.template` made in world `world` (`a`'s point, turn and values): `{"template", "ok": true, "world",
/// "written", "at", "turn", "ids", "made": [{"id", "piece", "kind", "name"}], "stand_ins": [{"piece", "id",
/// "blank"}], "blanks": {NAME: VALUE}, "warnings", "errors", "finished", "file", "version"}`, then the solver's lines
/// on the world as written (`level_tools::solve_json`); or each mistake `{"error", "fix", "blank", "line"}`, then
/// `{"template", "ok": false, "world", "written": false}`. For the command line, the MCP server (in-process) and the
/// scripts.
pub(crate) fn make(world: u32, a: &MakeArgs, lookup: &dyn Lookup, atlas: &dyn ls::Atlas) -> Vec<J> {
    let refused = |errs: Vec<J>| -> Vec<J> { errs.into_iter().chain([json!({"template": a.template, "ok": false, "world": world, "written": false})]).collect() };
    let no = |error: String, fix: &str| refused(vec![json!({"error": error, "fix": fix})]);
    let user = crate::play::quests::is_user_world(world);
    if !user && !a.allow_disc {
        return no(format!("world {world} isn't one of the user's (91000 to 91999)"), "give one of the user's worlds (--level-new \"NAME\" makes one), or allow_disc (--allow-disc) to write into the file of changes to a world of the disc");
    }
    if world == crate::play::race::RACE_WORLD {
        return no("the Whinny races' racetrack is built in code".into(), "make the template in another world");
    }
    if received().is_some() {
        return no("this computer is in the host's game, whose levels are the host's".into(), "make it on the host's computer");
    }
    let t = match read(&a.template) {
        Ok((_, t)) => t,
        Err(e) => return refused(vec![e]),
    };
    if t.outline {
        return make_outline(&Scope::Worlds(vec![world]), a, &t, lookup, atlas);
    }
    let file = path(world);
    let more = lt::kept_catalog_check();
    let check = |text: &str, e: &Edits| more.as_ref().map_or_else(Vec::new, |f| f(text, e, world));
    // Another program (the editor) may write the file meanwhile: then the template goes into what that wrote.
    for _ in 0..3 {
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !user => String::new(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return no(format!("there is no world {world} of the user's (no {})", lt::shown(&file)), "--level-new \"NAME\" makes one, and prints its number"),
            Err(e) => return no(format!("{}: {e}", lt::shown(&file)), "check the levels folder"),
        };
        let m = match tp::make(&text, world, user, &t, &a.values, a.at, a.turn, lookup, &check) {
            Ok(m) => m,
            Err(ms) => return refused(ms.iter().map(mistake_json).collect()),
        };
        let written = m.text != text;
        let mut version = None;
        if written {
            if std::fs::read_to_string(&file).unwrap_or_default() != text {
                continue;
            }
            if !text.is_empty() {
                match keep_version(world, &(text.clone(), std::fs::read(land_path(world)).ok()), false) {
                    Ok(v) => version = v,
                    Err(e) => return no(format!("a version of the world couldn't be kept ({e}), so nothing was written"), "check the levels folder's versions folder"),
                }
            }
            if let Err(e) = crate::level_op::write(&file, &m.text) {
                return no(format!("{}: {e}; nothing was written", lt::shown(&file)), "try again (another program may hold the file)");
            }
        }
        let solved = ls::solve_text(world, &m.text, atlas, ls::MOST);
        let (e, _) = Edits::parse(&m.text);
        let made: Vec<J> = m
            .made
            .iter()
            .map(|(id, piece)| {
                let mut v = json!({"id": id, "piece": piece, "kind": e.pieces.get(id).map_or("", le::piece_word)});
                if let Some(n) = e.names.get(id) {
                    v["name"] = json!(n);
                }
                v
            })
            .collect();
        let stand_ins: Vec<J> = m
            .stand_ins
            .iter()
            .map(|(piece, id)| {
                let blank = m.values.iter().find(|(_, f)| matches!(f, Filled::Piece { own, .. } if own == piece)).map_or("", |(n, _)| n.as_str());
                json!({"piece": piece, "id": id, "blank": blank})
            })
            .collect();
        let blanks: serde_json::Map<String, J> = m.values.iter().map(|(n, f)| (n.clone(), json!(f.said()))).collect();
        let mut s = json!({
            "template": t.name,
            "ok": true,
            "world": world,
            "written": written,
            "at": a.at.iter().map(|v| num(f64::from(*v))).collect::<Vec<_>>(),
            "turn": num(f64::from(a.turn)),
            "ids": m.made.keys().collect::<Vec<_>>(),
            "made": made,
            "stand_ins": stand_ins,
            "blanks": blanks,
            "warnings": m.warnings,
            "errors": m.problems.iter().filter(|p| p.error).count(),
            "finished": solved.finished,
            "file": lt::shown(&file),
        });
        if let Some(v) = version {
            s["version"] = json!(lt::shown(&v));
        }
        let mut out = vec![s];
        out.extend(lt::solve_json(&solved));
        return out;
    }
    no("the file kept changing while the template was made (another program writing it)".into(), "make it again once the other program is done")
}

/// Part 125: template `a.template` made over the worlds `a.span` names (the campaign's, or those given), as
/// `make_outline` makes it; a template of pieces is refused (it goes into one world, at a point).
pub(crate) fn make_span(a: &MakeArgs, lookup: &dyn Lookup, atlas: &dyn ls::Atlas) -> Vec<J> {
    let refused = |error: String, fix: String| vec![json!({"error": error, "fix": fix}), json!({"template": a.template, "ok": false, "worlds": [], "written": false})];
    let Some(scope) = a.span.clone() else {
        return refused("a quest across worlds needs its worlds".into(), format!("--level-make {MAKE_FORM}"));
    };
    if received().is_some() {
        return refused("this computer is in the host's game, whose levels are the host's".into(), "make it on the host's computer".into());
    }
    let t = match read(&a.template) {
        Ok((_, t)) => t,
        Err(e) => return vec![e, json!({"template": a.template, "ok": false, "worlds": [], "written": false})],
    };
    if !t.outline {
        return refused(format!("template {} puts pieces into one world, not a quest across worlds", t.name), format!("give one world and a point: --level-make {} WORLD at X Y Z [with] NAME=VALUE ...; the quests across worlds are the templates --level-templates marks outline", t.name));
    }
    make_outline(&scope, a, &t, lookup, atlas)
}

/// Outline template `t` (part 125) filled in with `a`'s values and written over the worlds of `scope` as part 124's
/// outlines are (`quest_outline::write_quest_span`: all or none across the files, a version of each kept, then the
/// solver over them). The blanks are filled in against the first world's level (a `piece` blank names one of its
/// pieces). The answer: `{"template", "ok": true, "worlds", "outline", "home", "blanks", "written", "errors",
/// "finished" (the solver finishes this quest), "all_finished" (one way finishes every quest of the worlds)}`, then
/// the outline's answer lines; or the mistakes (the template's `{"error", "fix", "blank", "line"}`, or the outline's
/// refusals `{"error", "fix", "part", "world"}` and its `{"outline", "ok": false, ...}`), then `{"template", "ok":
/// false, "worlds", "written": false}`.
fn make_outline(scope: &Scope, a: &MakeArgs, t: &Template, lookup: &dyn Lookup, atlas: &dyn ls::Atlas) -> Vec<J> {
    let (worlds, _) = match scope.worlds() {
        Ok(x) => x,
        Err((error, fix)) => return vec![json!({"error": error, "fix": fix}), json!({"template": t.name, "ok": false, "worlds": [], "written": false})],
    };
    let refused = |errs: Vec<J>| -> Vec<J> { errs.into_iter().chain([json!({"template": t.name, "ok": false, "worlds": worlds, "written": false})]).collect() };
    let home = worlds[0];
    let text = std::fs::read_to_string(path(home)).unwrap_or_default();
    let (e, _) = Edits::parse(&text);
    let (filled, values) = match tp::fill_outline(t, &a.values, &e, home, e.next_id(), lookup) {
        Ok(x) => x,
        Err(ms) => return refused(ms.iter().map(mistake_json).collect()),
    };
    let mut outline: J = match serde_json::from_str(&filled) {
        Ok(v @ J::Object(_)) => v,
        Ok(v) => return refused(vec![json!({"error": format!("template {} fills in to {}, not an outline (a JSON object)", t.name, v), "fix": "write the outline after the line outline as one JSON object (docs/LEVEL-AI.md, Quests across worlds)"})]),
        Err(err) => return refused(vec![json!({"error": format!("template {} doesn't fill in to JSON: {err} (filled in: {})", t.name, filled.lines().nth(err.line().saturating_sub(1)).unwrap_or("")), "fix": "write the outline after the line outline as JSON, each string on one line (docs/LEVEL-AI.md, Templates)"})]),
    };
    if let Some(o) = outline.as_object_mut() {
        for k in ["campaign", "worlds", "world"] {
            o.remove(k);
        }
    }
    let answers = crate::quest_outline::write_quest_span(scope, &outline, a.allow_disc, atlas);
    let head = answers.iter().find(|v| v.get("outline").is_some() && v.get("ok").is_some()).cloned().unwrap_or(J::Null);
    if head.get("ok") != Some(&J::Bool(true)) {
        return refused(answers);
    }
    let blanks: serde_json::Map<String, J> = values.iter().map(|(n, f)| (n.clone(), json!(f.said()))).collect();
    // Whether the solver finishes this quest (its own line), and whether one way finishes every quest of the worlds
    // (the outline's `finished`: with many quests in the worlds that search may stop at its bound first).
    let mine = answers.iter().any(|v| v.get("quest") == Some(&head["outline"]) && v.get("world") == Some(&head["home"]) && v.get("done") == Some(&J::Bool(true)));
    let s = json!({
        "template": t.name,
        "ok": true,
        "worlds": worlds,
        "outline": head["outline"],
        "home": head["home"],
        "blanks": blanks,
        "written": head["written"],
        "errors": head["errors"],
        "finished": mine,
        "all_finished": head["finished"],
    });
    std::iter::once(s).chain(answers).collect()
}

/// The answers as words (without `--json`).
fn said(v: &J) -> String {
    let s = |k: &str| v.get(k).and_then(J::as_str).unwrap_or("").to_string();
    if v.get("error").is_some() {
        let mut where_ = Vec::new();
        if let Some(t) = v.get("template").and_then(J::as_str) {
            where_.push(format!("template {t}"));
        }
        if let Some(b) = v.get("blank").and_then(J::as_str) {
            where_.push(format!("blank {b}"));
        }
        if let Some(l) = v.get("line").and_then(J::as_u64) {
            where_.push(format!("line {l}"));
        }
        // Part 125: an outline's refusal, with its part and world.
        if let Some(w) = v.get("world").and_then(J::as_u64) {
            where_.push(format!("world {w}"));
        }
        if let Some(p) = v.get("part").and_then(J::as_str) {
            where_.push(p.to_string());
        }
        let at = if where_.is_empty() { String::new() } else { format!("{}: ", where_.join(", ")) };
        return format!("{at}{}\n    fix: {}", s("error"), s("fix"));
    }
    if let Some(blanks) = v.get("blanks").and_then(J::as_array) {
        let mut out = format!("{}: {} ({})", s("template"), s("about"), s("file"));
        if v.get("outline") == Some(&J::Bool(true)) {
            out.push_str(&format!("\n  a quest across worlds: --level-make {} campaign [with] NAME=VALUE ...", s("template")));
        }
        for b in blanks {
            let g = |k: &str| b.get(k).map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string));
            let mut w = format!("\n  {} {}", g("name").unwrap_or_default(), g("type").unwrap_or_default());
            match g("default") {
                Some(d) => w.push_str(&format!(" (default {d})")),
                None if b.get("needed") == Some(&J::Bool(true)) => w.push_str(" (needed)"),
                None => {}
            }
            if let (Some(lo), Some(hi)) = (g("min"), g("max")) {
                w.push_str(&format!(" {lo} to {hi}"));
            }
            if let Some(p) = g("piece") {
                w.push_str(&format!(" (or a piece of the world, for the template's piece {p})"));
            }
            w.push_str(&format!(": {}", g("about").unwrap_or_default()));
            out.push_str(&w);
        }
        return out;
    }
    if v.get("outline").is_some() && v.get("template").is_none() {
        // Part 125: the outline's own answer, after the template's line (its files).
        let files: Vec<String> = v["files"].as_array().map(|a| a.iter().map(|f| format!("{} ({})", f["world"], if f["written"] == J::Bool(true) { "written" } else { "as it was" })).collect()).unwrap_or_default();
        return if files.is_empty() { String::new() } else { format!("  worlds: {}", files.join(", ")) };
    }
    if v.get("ok") == Some(&J::Bool(false)) {
        return match v.get("worlds") {
            Some(w) => format!("nothing was made in worlds {w}"),
            None => format!("nothing was made in world {}", v["world"]),
        };
    }
    if v.get("ok") == Some(&J::Bool(true)) && v.get("outline").is_some() {
        let mut out = format!("template {} made the quest \"{}\" across worlds {} (its line in world {}), {}", s("template"), s("outline"), v["worlds"], v["home"], if v["finished"] == J::Bool(true) { "and it can be finished" } else { "but it can't be finished (yet)" });
        if let Some(b) = v["blanks"].as_object() {
            out.push_str(&format!("\n  blanks: {}", b.iter().map(|(k, x)| format!("{k}={}", x.as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ")));
        }
        return out;
    }
    if v.get("ok") == Some(&J::Bool(true)) {
        let ids: Vec<String> = v["ids"].as_array().map(|a| a.iter().map(J::to_string).collect()).unwrap_or_default();
        let mut out = format!("template {} made in world {} at {} turn {}: pieces {}", s("template"), v["world"], v["at"], v["turn"], if ids.is_empty() { "none".into() } else { ids.join(", ") });
        if let Some(st) = v["stand_ins"].as_array().filter(|a| !a.is_empty()) {
            let w: Vec<String> = st.iter().map(|x| format!("{} for the template's {}", x["id"], x["piece"])).collect();
            out.push_str(&format!("; the world's pieces used: {}", w.join(", ")));
        }
        if let Some(b) = v["blanks"].as_object() {
            out.push_str(&format!("\n  blanks: {}", b.iter().map(|(k, x)| format!("{k}={}", x.as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ")));
        }
        for w in v["warnings"].as_array().into_iter().flatten() {
            out.push_str(&format!("\n  warning: {}", w.as_str().unwrap_or("")));
        }
        out.push_str(&format!("\n  {}", s("file")));
        return out;
    }
    if let Some(f) = v.get("finished").and_then(J::as_bool).filter(|_| v.get("solve").is_some()) {
        return format!("the solver: the world's quests {}", if f { "can be finished" } else { "can't be finished (yet)" });
    }
    if v.get("finding").is_some() {
        return format!("  {}: {}\n    fix: {}", s("finding"), s("message"), s("fix"));
    }
    String::new()
}

/// `--level-templates [--json]`.
pub(crate) fn run_list(rest: &[String]) -> i32 {
    let json = rest.iter().any(|a| a == "--json");
    let out = list();
    for v in &out {
        if json {
            println!("{v}");
        } else {
            println!("{}", said(v));
        }
    }
    i32::from(out.iter().any(|v| v.get("error").is_some()))
}

/// `--level-make TEMPLATE WORLD at X Y Z [turn T] [with] NAME=VALUE ... [--allow-disc] [--json]`.
pub(crate) fn run_make(rest: &[String]) -> i32 {
    let json = rest.iter().any(|a| a == "--json");
    let say = |v: &J| {
        if json {
            println!("{v}");
        } else {
            let t = said(v);
            if !t.is_empty() {
                println!("{t}");
            }
        }
    };
    let a = match parse_make(rest) {
        Ok(a) => a,
        Err((error, fix)) => {
            say(&json!({"error": error, "fix": format!("--level-make {fix}")}));
            return 2;
        }
    };
    if a.world.is_none() && a.span.is_none() {
        say(&json!({"error": "--level-make needs the world's number after the template's name", "fix": format!("--level-make {MAKE_FORM}")}));
        return 2;
    }
    let lookup = match CatLookup::new() {
        Ok(l) => l,
        Err(e) => {
            say(&json!({"error": format!("the catalogue can't be read: {e}"), "fix": "check private/iso-path.txt names the game's ISO (the catalogue is read from it once)"}));
            return 2;
        }
    };
    let out = match a.world {
        Some(world) => make(world, &a, &lookup, &lt::SolveAtlas::new()),
        None => make_span(&a, &lookup, &lt::SolveAtlas::new()),
    };
    out.iter().for_each(&say);
    i32::from(!out.iter().any(|v| v.get("ok") == Some(&J::Bool(true))))
}

/// A level script's `template list` and `template make TEMPLATE [WORLD] at X Y Z [turn T] [with] NAME=VALUE ...` (on
/// the world being edited, `pack`, when no world is named): the answers, a line of JSON each.
pub(crate) fn script_template(rest: &str, pack: u32) -> Vec<String> {
    let words = split_words(rest);
    let answers = match words.first().map(String::as_str) {
        Some("list") => list(),
        Some("make") => match parse_make(&words[1..]) {
            Ok(a) => match CatLookup::new() {
                Ok(l) if a.span.is_some() => make_span(&a, &l, &lt::SolveAtlas::new()),
                Ok(l) => make(a.world.unwrap_or(pack), &a, &l, &lt::SolveAtlas::new()),
                Err(e) => vec![json!({"error": format!("the catalogue can't be read: {e}"), "fix": "check private/iso-path.txt"})],
            },
            Err((error, fix)) => vec![json!({"error": error, "fix": format!("template make {fix}")})],
        },
        _ => vec![json!({"error": format!("template {rest}: template list, or template make ..."), "fix": format!("template list, or template make {MAKE_FORM}")})],
    };
    answers.iter().map(J::to_string).collect()
}

/// The Project panel's Templates folder (part 80): template file `file` filled in with its blanks' defaults for world
/// `pack` as the editor has it (`edits`), as copied pieces about 0 0 0 to put in as a prefab's are (part 33), with
/// what its blanks took; or why it can't be (a blank with no default, a quest's name the world has).
pub(crate) fn editor_copied(edits: &Edits, pack: u32, file: &Path) -> Result<(neopets_sim::prefab::Copied, String), String> {
    let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let t = Template::read(&name, &text).map_err(|m| format!("{}{}", m.error, m.line.map_or(String::new(), |l| format!(" (line {l})"))))?;
    if t.outline {
        return Err(format!("{name} is a quest across worlds: make it with --level-make {name} campaign (or the MCP server's template_make with campaign)"));
    }
    let f = tp::fill(&t, &[], edits, pack, edits.next_id(), &CatLookup::kept()).map_err(|ms| {
        let m = &ms[0];
        format!("{} ({}; --level-make or the MCP server's template_make gives the blanks their values)", m.error, m.fix)
    })?;
    for p in f.pieces.pieces.values() {
        if let le::Piece::Quest(q) = p {
            if edits.pieces.values().any(|x| matches!(x, le::Piece::Quest(o) if o.name == q.name)) {
                return Err(format!("the world has a quest named \"{}\" already (--level-make with another name in its blank)", q.name));
            }
        }
    }
    let values = f.values.iter().map(|(n, v)| format!("{n}={}", v.said())).collect::<Vec<_>>().join(", ");
    Ok((neopets_sim::prefab::Copied { from: pack, middle: [0.0; 3], pieces: f.pieces.pieces, names: f.pieces.names, anim_names: f.pieces.anim_names }, values))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        split_words(s)
    }

    #[test]
    fn a_make_reads_its_words() {
        let a = parse_make(&words("fetch 91000 at 1 2.5 -3 turn 90 with giver=914 0 count=4 quest=\"Lucy's neggs\" --allow-disc")).unwrap();
        assert_eq!(a, MakeArgs { template: "fetch".into(), world: Some(91000), span: None, at: [1.0, 2.5, -3.0], turn: 90.0, values: vec![("giver".into(), "914 0".into()), ("count".into(), "4".into()), ("quest".into(), "Lucy's neggs".into())], allow_disc: true });
        // Part 125: over the campaign's worlds, or worlds given, with no point.
        let a = parse_make(&words("errand campaign with pay=5 quest=\"Two words\"")).unwrap();
        assert_eq!((a.world, a.span, a.values.len()), (None, Some(Scope::Campaign), 2));
        let a = parse_make(&words("errand 91000,91001 pay=5")).unwrap();
        assert_eq!((a.world, a.span), (None, Some(Scope::Worlds(vec![91000, 91001]))));
        // In a script: no world (the one being edited), no with.
        let a = parse_make(&words("hunt at 0 0 0 chests=5")).unwrap();
        assert_eq!((a.world, a.turn, a.values.len()), (None, 0.0, 1));
        assert!(parse_make(&words("fetch 91000 0 0 0")).unwrap_err().0.contains("at X Y Z"));
        assert!(parse_make(&words("fetch 91000 at 0 zero 0")).unwrap_err().0.contains("at Y needs a number"));
        assert!(parse_make(&words("fetch 91000 at 0 0 0 with 4")).unwrap_err().0.contains("has no blank's name"));
        assert!(parse_make(&words("fetch nine at 0 0 0")).unwrap_err().0.contains("isn't a world's number"));
        assert_eq!(words("a  \"b c\" d=\"e f\" \"\""), vec!["a", "b c", "d=e f", ""]);
    }

    #[test]
    fn the_catalogue_names_its_things() {
        let lines: Vec<String> = ["world 1023 Meridell Village", "userworld 91000 My Meadow", "character 914 0 Lucy (NPC)", "character 754 0 Dumb Skeleton (Enemy)", "item 153 Speckled Negg (shown in every world)", "chest 757 1 (Rathbone Family Crypts)", "model 909 13 about 1 2 3"].map(str::to_string).to_vec();
        let mut l = CatLookup::of(&lines);
        l.names = neopets_sim::names::Names::default();
        assert_eq!(l.thing("character", &[914, 0]), Ok("Lucy".into()));
        assert_eq!(l.thing("chest", &[757, 1]), Ok(String::new()));
        assert_eq!(l.thing("world", &[91000]), Ok("My Meadow".into()));
        assert!(l.thing("item", &[999]).unwrap_err().contains("no item 999"));
        assert_eq!(l.named("character", "dumb skeleton"), vec![(vec![754, 0], "Dumb Skeleton".to_string())]);
        assert_eq!(l.named("world", "my meadow"), vec![(vec![91000], "My Meadow".to_string())]);
        assert!(l.named("item", "Lucy").is_empty());
    }

    /// The templates that come with the build read, each with an about and its blanks' lines, and fill in with their
    /// defaults where the catalogue isn't asked (an open lookup: no disc in a test).
    #[test]
    fn the_shipped_templates_read_and_fill_in() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
        let mut names = Vec::new();
        let open = CatLookup { lines: BTreeMap::new(), names: neopets_sim::names::Names::default(), open: true };
        for e in std::fs::read_dir(&dir).unwrap() {
            let f = e.unwrap().path();
            if f.extension().is_none_or(|x| x != "txt") {
                continue;
            }
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            let t = Template::read(&name, &std::fs::read_to_string(&f).unwrap()).unwrap_or_else(|m| panic!("{name}: {m:?}"));
            assert!(!t.about.is_empty() && t.blanks.iter().all(|b| !b.about.is_empty()), "{name}");
            if t.outline {
                // Part 125's quests across worlds: the_quest_templates_span_a_campaign.
                continue;
            }
            let made = tp::make("", 91000, true, &t, &[], [0.0; 3], 0.0, &open, &|_: &str, _: &Edits| Vec::new()).unwrap_or_else(|m| panic!("{name}: {m:?}"));
            assert!(!made.made.is_empty() && !made.problems.iter().any(|p| p.error), "{name}: {:?}", made.problems);
            names.push(name);
        }
        names.sort();
        assert_eq!(names, ["arena", "catch", "defend", "door", "escort", "fetch", "hunt", "maze", "pattern", "race", "seek", "shop", "square", "targets", "trial", "whack"]);
    }

    /// Part 125: the five quests across worlds that come with the build (shaped as the game's own quests are, part
    /// 125's survey), each filled in with its defaults and written over a test campaign of four synthetic worlds (two
    /// villages and a farm joined by doors, and a fourth world no door leads to) one after the other as part 124 writes
    /// an outline, with no world's check refusing it; the solver finishes every quest after each, from the first
    /// village, the opening quest's last step through the way it opens (and one way finishes the first two together).
    #[test]
    fn the_quest_templates_span_a_campaign() {
        use neopets_sim::quest_span::{self as qs, Level};
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
        let open = CatLookup { lines: BTreeMap::new(), names: neopets_sim::names::Names::default(), open: true };
        let mut texts: Vec<(u32, String)> = vec![
            (91000, "neo-rs level 1\nname \"East village\"\nstart at 0 0 0\npoint 1 at 0 0 4\ndoor 2 go 91001 1 touch at 30 0 0 size 2 4 6\ndoor 3 go 91002 1 touch at -30 0 0 size 2 4 6\n".into()),
            (91001, "neo-rs level 1\nname \"West village\"\nstart at 0 0 0\npoint 1 at 0 0 4\ndoor 2 go 91000 1 touch at -30 0 0 size 2 4 6\n".into()),
            (91002, "neo-rs level 1\nname \"Farm\"\nstart at 0 0 0\npoint 1 at 0 0 4\ndoor 2 go 91000 1 touch at 30 0 0 size 2 4 6\n".into()),
            (91003, "neo-rs level 1\nname \"Meadow\"\nstart at 0 0 0\npoint 1 at 0 0 4\n".into()),
        ];
        let none = |_: u32, _: &str, _: &Edits| Vec::new();
        let mut made = Vec::new();
        for name in ["errand", "gather", "favours", "opening", "reply"] {
            let t = Template::read(name, &std::fs::read_to_string(dir.join(format!("{name}.txt"))).unwrap()).unwrap_or_else(|m| panic!("{name}: {m:?}"));
            assert!(t.outline && !t.about.is_empty() && t.blanks.iter().all(|b| !b.about.is_empty() && b.default.is_some()), "{name}");
            let home = Edits::parse(&texts[0].1).0;
            let (json, _) = tp::fill_outline(&t, &[], &home, 91000, home.next_id(), &open).unwrap_or_else(|m| panic!("{name}: {m:?}"));
            let v: J = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{name}: {e}\n{json}"));
            let o = crate::quest_outline::outline_from(&v).unwrap_or_else(|r| panic!("{name}: {r:?}"));
            let levels: Vec<Level> = texts.iter().map(|(w, x)| Level { pack: *w, text: x, user: true }).collect();
            let c = qs::compile(&levels, &o, &none).unwrap_or_else(|r| panic!("{name}: {r:?}"));
            for (w, x) in &c.worlds {
                assert!(x.problems.iter().all(|p| !p.error), "{name} {w}: {:?}", x.problems);
            }
            for (w, x) in &c.worlds {
                if let Some(t) = texts.iter_mut().find(|(k, _)| k == w) {
                    t.1 = x.text.clone();
                }
            }
            made.push((name, o.steps.len(), c.worlds.iter().filter(|(_, x)| x.changed).count()));
            // Each quest made so far is finished (one way through all of them together is a bigger search, which may
            // stop at its bound as the quests grow).
            let worlds: BTreeMap<u32, Edits> = texts.iter().map(|(w, x)| (*w, Edits::parse(x).0)).collect();
            let a = ls::solve(&worlds, &ls::Start::world(91000), &ls::NoAtlas, ls::MOST);
            assert_eq!(a.quests.iter().filter(|q| q.done).count(), made.len(), "{name}: {:?}\n{}", a.lines(), texts.iter().map(|(w, x)| format!("{w}:\n{x}")).collect::<String>());
            assert!(a.quests.iter().any(|q| q.name == o.name && q.world == 91000 && q.done), "{name}");
            if made.len() <= 2 {
                assert!(a.finished, "{name}: {:?}", a.lines());
            }
        }
        // Their shapes: one step and two worlds, four steps and three worlds (each place a step), four steps across
        // three, three across three (the last into the new one), two across two.
        assert_eq!(made, vec![("errand", 1, 2), ("gather", 4, 3), ("favours", 4, 3), ("opening", 3, 3), ("reply", 2, 2)]);
    }

    /// Part 92: each of the eight minigame templates, made with its defaults, is a whole minigame with no problem: a
    /// mode with its camera, score and prizes, turned on by Square at its Play spot, a give-up button, and actions that
    /// win and lose it.
    #[test]
    fn the_minigame_templates_make_whole_minigames() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
        let open = CatLookup { lines: BTreeMap::new(), names: neopets_sim::names::Names::default(), open: true };
        for name in ["catch", "defend", "maze", "pattern", "race", "seek", "targets", "whack"] {
            let t = Template::read(name, &std::fs::read_to_string(dir.join(format!("{name}.txt"))).unwrap()).unwrap_or_else(|m| panic!("{name}: {m:?}"));
            let made = tp::make("neo-rs level 1\nstart at 0 0 -6\n", 91000, true, &t, &[], [0.0; 3], 0.0, &open, &|_: &str, _: &Edits| Vec::new()).unwrap_or_else(|m| panic!("{name}: {m:?}"));
            assert!(made.problems.is_empty(), "{name}: {:?}", made.problems);
            let mode = made.text.lines().find(|l| l.starts_with("mode ")).unwrap_or_else(|| panic!("{name}: no mode"));
            let id = mode.split_whitespace().nth(1).unwrap();
            assert!(mode.contains(" camera ") && mode.contains(" score ") && mode.contains(" prize "), "{name}: {mode}");
            for want in [format!("mode {id} on"), format!("mode {id} win"), format!("mode {id} lose"), "button guard hold 1".into(), " press \"".into()] {
                assert!(made.text.contains(&want), "{name}: no {want}");
            }
        }
    }
}
