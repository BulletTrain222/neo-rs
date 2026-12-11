//! The story notes (docs/EDITOR-ROADMAP.md part 84; this build's own, for AIs and people, not the game's): where each
//! campaign's and each world's notes are kept, their JSON, and the tools that read and change them:
//!
//! - `--level-notes WORLD|campaign [--json]`: the notes (the file as it is, or one JSON line);
//! - `--level-notes WORLD|campaign set|add|remove WORDS...`: one entry added or changed (`set flag 300 "the sword is
//!   mended"`); `--level-notes WORLD|campaign write FILE.json|-`: a list of changes, all or none;
//! - the level scripts' `notes ...` and the MCP server's `notes_read` and `notes_write` (in-process, through `read_json`
//!   and `write_changes`).
//!
//! A campaign's notes are beside its campaign file (`campaign.notes.md` for the levels folder's `campaign.txt`); a world
//! of the user's that the campaign doesn't hold keeps its own beside its level file (`91003.notes.md`). A world the
//! campaign holds is in the campaign's notes. The notes themselves are `neopets_sim::story_notes`. They give the
//! meanings that part 49's flag browser, part 78's level report and `--level-check` show.

use crate::level_editor::{path, received};
use crate::level_tools as lt;
use neopets_sim::level_edit::{Edits, Piece};
use neopets_sim::story_notes::{self as sn, Change, Field, Notes};
use serde_json::{Value as J, json};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Whose notes: a campaign's (by its campaign file), or one world's own.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Whose {
    Campaign(PathBuf),
    World(u32),
}

impl Whose {
    /// The notes file: beside the campaign file, or beside the world's level file.
    pub(crate) fn file(&self) -> PathBuf {
        match self {
            Whose::Campaign(c) => c.with_extension("notes.md"),
            Whose::World(w) => path(*w).with_extension("notes.md"),
        }
    }

    /// As the tools name it: `campaign`, or the world's number.
    pub(crate) fn word(&self) -> String {
        match self {
            Whose::Campaign(_) => "campaign".into(),
            Whose::World(w) => w.to_string(),
        }
    }

    fn json_word(&self) -> J {
        match self {
            Whose::Campaign(_) => json!("campaign"),
            Whose::World(w) => json!(w),
        }
    }

    /// The worlds the notes are about: the campaign's (its start first), or the one.
    pub(crate) fn worlds(&self) -> Vec<u32> {
        match self {
            Whose::World(w) => vec![*w],
            Whose::Campaign(c) => {
                let Ok(t) = std::fs::read_to_string(c) else { return Vec::new() };
                let c = neopets_sim::campaign::Campaign::parse(&t).0;
                let mut out: Vec<u32> = c.start.iter().map(|s| s.0).collect();
                out.extend(c.worlds.iter().copied().filter(|w| c.start.is_none_or(|s| s.0 != *w)));
                out
            }
        }
    }
}

/// The notes world `world`'s story is in: the campaign's, when the levels folder's campaign holds it; else its own.
pub(crate) fn of_world(world: u32) -> Whose {
    let c = crate::play::campaign::path();
    if let Ok(t) = std::fs::read_to_string(&c) {
        let camp = neopets_sim::campaign::Campaign::parse(&t).0;
        if camp.worlds.contains(&world) || camp.start.is_some_and(|s| s.0 == world) {
            return Whose::Campaign(c);
        }
    }
    Whose::World(world)
}

/// The notes of `whose` read from their file: None when there is none.
pub(crate) fn load(whose: &Whose) -> Option<Notes> {
    std::fs::read_to_string(whose.file()).ok().map(|t| Notes::read(&t))
}

/// The notes world `world` is in, when their file is there, and the file.
pub(crate) fn for_world(world: u32) -> Option<(Notes, PathBuf)> {
    let whose = of_world(world);
    load(&whose).map(|n| (n, whose.file()))
}

/// The story flags and values the worlds' levels use.
fn used(worlds: &[u32]) -> (Vec<u32>, Vec<String>) {
    let mut flags = std::collections::BTreeSet::new();
    let mut values = std::collections::BTreeSet::new();
    for w in worlds {
        if let Ok(t) = std::fs::read_to_string(path(*w)) {
            let u = Edits::parse(&t).0.uses();
            flags.extend(u.flags.into_keys());
            values.extend(u.values.into_keys());
        }
    }
    (flags.into_iter().collect(), values.into_iter().collect())
}

/// The notes as one JSON line: `{notes, of, file, exists, worlds, title, story, places [{world, name, line}],
/// characters [{name, line, who, talks, knows, lives}], flags [{flag, meaning}], values [{value, meaning}], style, sections [{heading, text}],
/// unreadable [{line, text, why, fix}], unnoted {flags, values}}` (`unnoted`: what the worlds' levels use that the notes
/// give no meaning).
pub(crate) fn notes_json(whose: &Whose, n: &Notes, exists: bool) -> J {
    let worlds = whose.worlds();
    let world_name = |w: u32| std::fs::read_to_string(path(w)).ok().and_then(|t| Edits::parse(&t).0.level.map(|l| l.name));
    let (flags, values) = used(&worlds);
    json!({
        "notes": whose.json_word(),
        "of": if matches!(whose, Whose::Campaign(_)) { "campaign" } else { "world" },
        "file": lt::shown(&whose.file()),
        "exists": exists,
        "worlds": worlds,
        "title": n.title,
        "story": n.story,
        "places": n.places.iter().map(|(w, l)| json!({"world": w, "name": world_name(*w), "line": l})).collect::<Vec<_>>(),
        "characters": n.characters.iter().map(character_json).collect::<Vec<_>>(),
        "flags": n.meanings.flags.iter().map(|(f, m)| json!({"flag": f, "meaning": m})).collect::<Vec<_>>(),
        "values": n.meanings.values.iter().map(|(v, m)| json!({"value": v, "meaning": m})).collect::<Vec<_>>(),
        "style": n.style,
        "sections": n.other.iter().map(|(h, t)| json!({"heading": h, "text": t})).collect::<Vec<_>>(),
        "unreadable": n.loose.iter().map(|l| json!({"line": l.line, "text": l.text, "why": l.why, "fix": l.fix()})).collect::<Vec<_>>(),
        "unnoted": {
            "flags": flags.iter().filter(|f| n.flag(**f).is_none()).collect::<Vec<_>>(),
            "values": values.iter().filter(|v| n.value(v).is_none()).collect::<Vec<_>>(),
        },
    })
}

/// A character as `{name, line, who, talks, knows, lives}` (its sheet's fields, part 82: empty words, or lives null,
/// when not written).
pub(crate) fn character_json(c: &sn::Character) -> J {
    json!({"name": c.name, "line": c.line, "who": c.who, "talks": c.talks, "knows": c.knows, "lives": c.lives})
}

/// `whose`'s notes as one JSON line (`notes_json`; an empty notes' when there is no file yet), or `{error, fix}`.
pub(crate) fn read_json(whose: &Whose) -> Vec<J> {
    if let Err(e) = allowed(whose, false) {
        return vec![e];
    }
    match load(whose) {
        Some(n) => vec![notes_json(whose, &n, true)],
        None => vec![notes_json(whose, &Notes::default(), false)],
    }
}

/// Whether `whose`'s notes may be read (or, with `write`, written): the user's worlds' and campaign's only.
fn allowed(whose: &Whose, write: bool) -> Result<(), J> {
    match whose {
        Whose::World(w) if !crate::play::quests::is_user_world(*w) => Err(json!({"error": format!("world {w} isn't one of the user's (91000 to 91999)"), "fix": "notes are kept for your own worlds and your campaign: give one of your worlds, or campaign"})),
        Whose::World(w) if !path(*w).exists() => Err(json!({"error": format!("there is no world {w} of the user's (no {})", lt::shown(&path(*w))), "fix": "--level-new \"NAME\" makes one, and prints its number"})),
        Whose::Campaign(c) if !c.exists() => Err(json!({"error": format!("there is no campaign ({} isn't there)", lt::shown(c)), "fix": "make the campaign first (the editor's Create menu, Campaign: start in this world; or write campaign.txt, the guide's A campaign), or give a world's number for its own notes"})),
        _ if write && received().is_some() => Err(json!({"error": "this computer is in the host's game, whose levels are the host's", "fix": "write the notes on the host's computer"})),
        _ => Ok(()),
    }
}

/// The notes' text written into their file (once, through a temporary file).
fn put(whose: &Whose, text: &str) -> Result<(), String> {
    let file = whose.file();
    crate::level_op::write(&file, text).map_err(|e| format!("{}: {e}", lt::shown(&file)))
}

/// Changes made to `whose`'s notes and written, all or none (the file made when there is none): `{notes, ok: true,
/// file, written, made, done: [what each did]}` then the notes as `notes_json` gives them; or, refused, `{error, fix,
/// change: K}` then `{notes, ok: false, written: false}`.
pub(crate) fn write_changes(whose: &Whose, changes: &[Change]) -> Vec<J> {
    let refused = |error: String, fix: String, change: Option<usize>| {
        let mut e = json!({"error": error, "fix": fix});
        if let Some(k) = change {
            e["change"] = json!(k);
        }
        vec![e, json!({"notes": whose.json_word(), "ok": false, "written": false})]
    };
    if let Err(e) = allowed(whose, true) {
        return refused(e["error"].as_str().unwrap_or("").to_string(), e["fix"].as_str().unwrap_or("").to_string(), None);
    }
    if changes.is_empty() {
        return refused("no changes".into(), format!("give one or more: {}", sn::CHANGE_FORMS), None);
    }
    let old = std::fs::read_to_string(whose.file()).ok();
    let n = old.as_deref().map(Notes::read).unwrap_or_default();
    let (new, done) = match n.apply(changes) {
        Ok(x) => x,
        Err(r) => return refused(r.error, r.fix, Some(r.index)),
    };
    let text = new.write();
    let written = old.as_deref() != Some(text.as_str());
    if written {
        if let Err(e) = put(whose, &text) {
            return refused(format!("{e}; nothing was written"), "try again (another program may hold the file)".into(), None);
        }
    }
    vec![json!({"notes": whose.json_word(), "ok": true, "file": lt::shown(&whose.file()), "written": written, "made": old.is_none(), "done": done}), notes_json(whose, &new, true)]
}

/// The notes' whole text written as it is (the header line put first when it hasn't one): `{notes, ok: true, file,
/// written, made, unreadable: N}` then the notes as `notes_json` gives them (their lines that can't be read said
/// there, and kept).
pub(crate) fn write_text(whose: &Whose, text: &str) -> Vec<J> {
    if let Err(e) = allowed(whose, true) {
        return vec![e, json!({"notes": whose.json_word(), "ok": false, "written": false})];
    }
    let text = if text.trim_start().starts_with("<!--") { text.to_string() } else { format!("{}\n{text}", sn::HEADER) };
    let text = if text.ends_with('\n') { text } else { format!("{text}\n") };
    let old = std::fs::read_to_string(whose.file()).ok();
    let written = old.as_deref() != Some(text.as_str());
    if written {
        if let Err(e) = put(whose, &text) {
            return vec![json!({"error": format!("{e}; nothing was written"), "fix": "try again (another program may hold the file)"}), json!({"notes": whose.json_word(), "ok": false, "written": false})];
        }
    }
    let n = Notes::read(&text);
    vec![json!({"notes": whose.json_word(), "ok": true, "file": lt::shown(&whose.file()), "written": written, "made": old.is_none(), "unreadable": n.loose.len()}), notes_json(whose, &n, true)]
}

/// The JSON forms of a change (docs/LEVEL-AI.md, The story notes).
pub(crate) const JSON_FORMS: &str = "{\"story\": TEXT, \"add\": true}, {\"style\": TEXT, \"add\": true}, {\"title\": TEXT}, {\"place\": WORLD, \"line\": TEXT}, {\"character\": NAME, \"line\": TEXT, \"who\": TEXT, \"talks\": TEXT, \"knows\": TEXT, \"lives\": WORLD} (any of them), {\"character\": NAME, \"remove\": true}, {\"flag\": N, \"meaning\": TEXT}, {\"value\": NAME, \"meaning\": TEXT}, {\"section\": HEADING, \"text\": TEXT}, or the words of --level-notes as one string (\"set flag 300 the sword is mended\")";

/// The changes one JSON change asks for (a character's fields each a change), or what is wrong and how to fix it.
pub(crate) fn changes_from_json(v: &J) -> Result<Vec<Change>, (String, String)> {
    let fix = || format!("give each change as {JSON_FORMS}");
    if let Some(s) = v.as_str() {
        let words = sn::split_words(s).map_err(|e| (format!("\"{s}\": {e}"), fix()))?;
        return sn::change_from_words(&words).map(|c| vec![c]);
    }
    let Some(o) = v.as_object() else { return Err((format!("a change is an object or a string, not {v}"), fix())) };
    let text = |k: &str| -> Result<String, (String, String)> {
        match o.get(k) {
            None | Some(J::Null) => Ok(String::new()),
            Some(J::String(s)) => Ok(s.clone()),
            Some(x) => Err((format!("{k} is words in a string, not {x}"), fix())),
        }
    };
    let flag = |k: &str| -> Result<bool, (String, String)> {
        match o.get(k) {
            None | Some(J::Null) => Ok(false),
            Some(J::Bool(b)) => Ok(*b),
            Some(x) => Err((format!("{k} is true or false, not {x}"), fix())),
        }
    };
    let number = |k: &str| -> Result<u32, (String, String)> { o.get(k).and_then(J::as_u64).and_then(|n| u32::try_from(n).ok()).ok_or_else(|| (format!("{k} is a whole number, not {}", o.get(k).unwrap_or(&J::Null)), fix())) };
    let only = |keys: &[&str]| -> Result<(), (String, String)> {
        match o.keys().find(|k| !keys.contains(&k.as_str())) {
            Some(k) => Err((format!("\"{k}\" isn't a key of this change"), format!("its keys are {}", keys.join(", ")))),
            None => Ok(()),
        }
    };
    let remove = flag("remove")?;
    let or_gone = |t: String| if remove { String::new() } else { t };
    if o.contains_key("story") || o.contains_key("style") {
        only(&["story", "style", "add"])?;
        let add = flag("add")?;
        let mut out = Vec::new();
        if o.contains_key("story") {
            out.push(Change::Story { text: text("story")?, add });
        }
        if o.contains_key("style") {
            out.push(Change::Style { text: text("style")?, add });
        }
        return Ok(out);
    }
    if o.contains_key("title") {
        only(&["title"])?;
        return Ok(vec![Change::Title(text("title")?)]);
    }
    if o.contains_key("place") {
        only(&["place", "line", "remove"])?;
        return Ok(vec![Change::Place { world: number("place")?, line: or_gone(text("line")?) }]);
    }
    if o.contains_key("flag") {
        only(&["flag", "meaning", "remove"])?;
        return Ok(vec![Change::Flag { flag: number("flag")?, meaning: or_gone(text("meaning")?) }]);
    }
    if o.contains_key("value") {
        only(&["value", "meaning", "remove"])?;
        let name = text("value")?;
        return Ok(vec![Change::Value { name, meaning: or_gone(text("meaning")?) }]);
    }
    if o.contains_key("section") {
        only(&["section", "text", "remove"])?;
        return Ok(vec![Change::Section { heading: text("section")?, text: or_gone(text("text")?) }]);
    }
    if o.contains_key("character") {
        let mut keys = vec!["character", "remove"];
        keys.extend(Field::ALL.iter().map(|f| f.word()));
        only(&keys)?;
        let name = text("character")?;
        if remove {
            return Ok(vec![Change::Forget(name)]);
        }
        let mut out = Vec::new();
        for f in Field::ALL {
            if let Some(v) = o.get(f.word()).filter(|v| !v.is_null()) {
                let t = match v {
                    J::String(s) => s.clone(),
                    J::Number(n) => n.to_string(),
                    x => return Err((format!("{} is words in a string, not {x}", f.word()), fix())),
                };
                out.push(Change::Character { name: name.clone(), field: f, text: t });
            }
        }
        if out.is_empty() {
            return Err((format!("the change of \"{name}\" gives none of {}", Field::ALL.map(|f| f.word()).join(", ")), "give what to set (\"line\": \"...\"), or \"remove\": true to take the character off".into()));
        }
        return Ok(out);
    }
    Err((format!("{v} isn't a change of the notes"), fix()))
}

/// A list of JSON changes (or `{"changes": [...]}`, or one change) read, all or none.
pub(crate) fn changes_from(v: &J) -> Result<Vec<Change>, (String, String, Option<usize>)> {
    let list = match v {
        J::Array(a) => a.clone(),
        J::Object(o) if o.contains_key("changes") => match &o["changes"] {
            J::Array(a) => a.clone(),
            x => vec![x.clone()],
        },
        x => vec![x.clone()],
    };
    let mut out = Vec::new();
    for (k, c) in list.iter().enumerate() {
        out.extend(changes_from_json(c).map_err(|(e, f)| (e, f, Some(k)))?);
    }
    Ok(out)
}

/// `campaign` (the levels folder's campaign) or a world's number: whose notes.
fn whose_of(word: &str) -> Option<Whose> {
    match word {
        "campaign" => Some(Whose::Campaign(crate::play::campaign::path())),
        w => w.parse::<u32>().ok().map(of_world),
    }
}

const USAGE: &str = "--level-notes WORLD|campaign [--json]; --level-notes WORLD|campaign set|add|remove WORDS...; --level-notes WORLD|campaign write FILE.json|- (docs/LEVEL-AI.md, The story notes)";

/// `--level-notes WORLD|campaign [--json]`, `... set|add|remove WORDS...` and `... write FILE.json|-`.
pub(crate) fn command(rest: &[String]) -> i32 {
    use std::io::{Read as _, Write as _};
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{v}");
    };
    let json = rest.iter().any(|a| a == "--json");
    let words: Vec<String> = rest.iter().filter(|a| *a != "--json").cloned().collect();
    let Some(whose) = words.first().and_then(|w| whose_of(w)) else {
        say(&json!({"error": "--level-notes needs a world's number or campaign", "fix": USAGE}));
        return 2;
    };
    let answered = |out: Vec<J>| -> i32 {
        out.iter().for_each(&say);
        i32::from(!out.iter().any(|a| a.get("ok") == Some(&J::Bool(true))))
    };
    match words.get(1).map(String::as_str) {
        None | Some("read") => {
            let out = read_json(&whose);
            if json || out[0].get("error").is_some() {
                out.iter().for_each(&say);
                return i32::from(out[0].get("error").is_some());
            }
            match std::fs::read_to_string(whose.file()) {
                Ok(t) => {
                    let _ = write!(std::io::stdout(), "{t}");
                }
                Err(_) => {
                    eprintln!("(no notes yet: {}; --level-notes {} set ... makes them)", lt::shown(&whose.file()), whose.word());
                    let _ = write!(std::io::stdout(), "{}", Notes::default().write());
                }
            }
            0
        }
        Some("write") => {
            let text = match words.get(2).map(String::as_str) {
                None | Some("-") => {
                    let mut s = String::new();
                    std::io::stdin().read_to_string(&mut s).map(|_| s).map_err(|e| format!("standard input: {e}"))
                }
                Some(f) => std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}")),
            };
            let v = match text.and_then(|t| serde_json::from_str::<J>(&t).map_err(|e| format!("the changes aren't JSON: {e}"))) {
                Ok(v) => v,
                Err(e) => {
                    say(&json!({"error": e, "fix": format!("give a JSON list of changes, each {JSON_FORMS}")}));
                    return 2;
                }
            };
            if let Some(t) = v.get("text").and_then(J::as_str) {
                return answered(write_text(&whose, t));
            }
            match changes_from(&v) {
                Ok(c) => answered(write_changes(&whose, &c)),
                Err((error, fix, k)) => answered(vec![json!({"error": error, "fix": fix, "change": k}), json!({"notes": whose.json_word(), "ok": false, "written": false})]),
            }
        }
        Some("set" | "add" | "remove") => match sn::change_from_words(&words[1..]) {
            Ok(c) => answered(write_changes(&whose, &[c])),
            Err((error, fix)) => answered(vec![json!({"error": error, "fix": fix}), json!({"notes": whose.json_word(), "ok": false, "written": false})]),
        },
        Some(w) => {
            say(&json!({"error": format!("--level-notes {}: \"{w}\"", whose.word()), "fix": USAGE}));
            2
        }
    }
}

/// A level script's `notes [campaign|WORLD] [read]`, `notes ... set|add|remove WORDS` and `notes ... write {JSON}`: on
/// the notes the world being edited (`pack`) is in, unless a world or campaign is named. The answers, each a line of
/// JSON.
pub(crate) fn script(rest: &str, pack: u32) -> Vec<String> {
    let rest = rest.trim();
    let (whose, rest) = match rest.split_once(char::is_whitespace).map_or((rest, ""), |(a, b)| (a, b.trim())) {
        (w, r) if w == "campaign" || w.parse::<u32>().is_ok() => (whose_of(w).unwrap_or(Whose::World(pack)), r),
        _ => (of_world(pack), rest),
    };
    let out = if rest.is_empty() || rest == "read" {
        read_json(&whose)
    } else if let Some(t) = rest.strip_prefix("write") {
        match serde_json::from_str::<J>(t.trim()).map_err(|e| (format!("the changes aren't JSON: {e}"), format!("write notes write then a JSON list of changes, on one line: [{JSON_FORMS}]"), None)).and_then(|v| changes_from(&v)) {
            Ok(c) => write_changes(&whose, &c),
            Err((error, fix, k)) => vec![json!({"error": error, "fix": fix, "change": k})],
        }
    } else {
        match sn::split_words(rest).map_err(|e| (e, sn::CHANGE_FORMS.to_string())).and_then(|w| sn::change_from_words(&w)) {
            Ok(c) => write_changes(&whose, &[c]),
            Err((error, fix)) => vec![json!({"error": error, "fix": format!("notes [campaign|WORLD] read, or notes [campaign|WORLD] {fix}")})],
        }
    };
    out.iter().map(J::to_string).collect()
}

/// Where each story flag a level sets or tests is first used: its line, and whether it is set (else tested).
fn flag_lines(edits: &Edits, text: &str) -> BTreeMap<u32, (usize, bool)> {
    let lines = neopets_sim::level_edit::piece_lines(text);
    let mut out: BTreeMap<u32, (usize, bool)> = BTreeMap::new();
    for (&id, p) in &edits.pieces {
        if !matches!(p, Piece::Event(_) | Piece::Talk(_) | Piece::Quest(_)) {
            continue;
        }
        let line = lines.get(&id).copied().unwrap_or(0);
        let one = Edits { pieces: [(id, p.clone())].into(), ..Edits::default() }.uses();
        for (f, uses) in one.flags {
            let set = uses.iter().any(|u| !u.contains(" tests it"));
            let e = out.entry(f).or_insert((line, set));
            if line < e.0 {
                *e = (line, set);
            }
        }
    }
    out
}

/// Part 84's warnings for `--level-check`: each story flag world `pack`'s level sets or tests that its story notes
/// give no meaning, on the line it is first used, with its fix; none when the world has no notes file.
pub(crate) fn check(edits: &Edits, text: &str, pack: u32) -> Vec<(usize, String, String)> {
    if !crate::play::quests::is_user_world(pack) {
        return Vec::new();
    }
    let whose = of_world(pack);
    let Some(n) = load(&whose) else { return Vec::new() };
    let file = whose.file();
    let name = file.file_name().map_or_else(|| lt::shown(&file), |f| f.to_string_lossy().to_string());
    flag_lines(edits, text)
        .into_iter()
        .filter(|(f, _)| n.flag(*f).is_none())
        .map(|(f, (line, set))| {
            (
                line,
                format!("story flag {f} is {} here, but the story notes ({name}) don't say what it means", if set { "set" } else { "tested" }),
                format!("--level-notes {} set flag {f} \"WHAT IT MEANS\" (or notes_write: {{\"flag\": {f}, \"meaning\": \"...\"}})", whose.word()),
            )
        })
        .collect()
}

/// For part 78's report: the notes of a report's worlds (a campaign's file, or a world's own or campaign's).
pub(crate) fn of_report(of: &crate::level_report::Of) -> Option<(Notes, PathBuf)> {
    match of {
        crate::level_report::Of::World(w) => for_world(*w),
        crate::level_report::Of::Campaign(c) => {
            let whose = Whose::Campaign(c.clone());
            load(&whose).map(|n| (n, whose.file()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_changes_read_as_changes() {
        let v = json!([
            {"flag": 300, "meaning": "the sword is mended"},
            {"value": "neggs", "remove": true},
            {"story": "The hero found the key.", "add": true},
            {"character": "Lucy", "line": "The baker's daughter."},
            {"place": 91000, "line": "Reed Village."},
            {"section": "Ideas", "text": "A boat race."},
            "set flag 301 \"the mill's key\"",
            {"character": "Bob", "remove": true},
            {"character": "Lucy", "talks": "Warm.", "lives": 91000},
        ]);
        let c = changes_from(&v).unwrap();
        assert_eq!(c.len(), 10);
        assert_eq!(c[8], Change::Character { name: "Lucy".into(), field: Field::Talks, text: "Warm.".into() });
        assert_eq!(c[9], Change::Character { name: "Lucy".into(), field: Field::Lives, text: "91000".into() });
        assert_eq!(c[0], Change::Flag { flag: 300, meaning: "the sword is mended".into() });
        assert_eq!(c[1], Change::Value { name: "neggs".into(), meaning: String::new() });
        assert_eq!(c[2], Change::Story { text: "The hero found the key.".into(), add: true });
        assert_eq!(c[3], Change::Character { name: "Lucy".into(), field: Field::Line, text: "The baker's daughter.".into() });
        assert_eq!(c[6], Change::Flag { flag: 301, meaning: "the mill's key".into() });
        assert_eq!(c[7], Change::Forget("Bob".into()));
        // A mistake names its change.
        let e = changes_from(&json!([{"flag": 1, "meaning": "x"}, {"flag": "big"}])).unwrap_err();
        assert_eq!(e.2, Some(1));
        let e = changes_from(&json!({"changes": [{"flag": 1, "colour": "red"}]})).unwrap_err();
        assert!(e.0.contains("\"colour\"") && e.1.contains("meaning"), "{e:?}");
        assert!(changes_from(&json!([{"weather": "rain"}])).is_err());
    }

    #[test]
    fn a_flag_is_found_where_it_is_first_used() {
        let text = "neo-rs level 1\nevent 1 enter if flag 300 off do flag 301 on\nquest 2 \"Q\" reward flag 302\nevent 3 enter do flag 300 on\n";
        let (e, _) = Edits::parse(text);
        let at = flag_lines(&e, text);
        assert_eq!(at.get(&300), Some(&(2, false)));
        assert_eq!(at.get(&301), Some(&(2, true)));
        assert_eq!(at.get(&302), Some(&(3, true)));
    }
}
