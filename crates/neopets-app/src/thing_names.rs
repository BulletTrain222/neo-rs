//! Part 71 (docs/EDITOR-ROADMAP.md, docs/LEVEL-AI.md): the user's own names and tags for the disc's things
//! (`neopets_sim::names`, kept beside the levels as names.txt, as the sound names are) on the command line, in the
//! catalogue and for the MCP server (part 66), which calls `find`, `unnamed`, `set_name`, `clear_name` and `check`
//! in-process. This build's own; nothing of it is the game's.
//!
//! - `--level-name KIND NUMBERS... NAME [tags TAG, TAG...]`: a thing named or renamed (its tags changed with `tags`;
//!   left out, they stay); `--level-name KIND NUMBERS... --clear` takes its name away; `--level-name check` lists the
//!   names file's lines that can't be read. `--json`: the answers as JSON lines.
//! - `--level-catalog KIND --find WORDS`, `--level-catalog find WORDS` and `--level-catalog KIND [WORDS] --unnamed`
//!   (level_tools.rs): the catalogue searched by the names and tags, and the things not named yet with the contact
//!   sheet page each one is on.
//!
//! How an AI client with vision names things: it looks at a contact sheet (part 69) and calls set-name. The game
//! itself never calls a model.

use neopets_sim::names::{self as nm, Key, Names};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// A contact sheet's tiles a page (part 69's `--level-sheet KIND [PACK|all] FILE --page N`). The pages this module
/// gives count from 1, and the tiles on a page from 1, in catalogue order.
pub const SHEET_TILES: usize = 48;

/// The catalogue's kinds whose first number is a disc world: each world has a contact sheet of its own of them.
const WORLD_FIRST: [&str; 7] = ["model", "kit", "chest", "breakable", "dig", "foliage", "texture"];

/// The names file: beside the levels.
pub(crate) fn path() -> PathBuf {
    crate::level_editor::folder().join("names.txt")
}

/// The names file as the tools print it (with forward slashes).
pub(crate) fn shown_path() -> String {
    path().display().to_string().replace('\\', "/")
}

/// The names file read (nothing named when it isn't there), with the lines that can't be read.
pub(crate) fn load() -> (Names, Vec<nm::Problem>) {
    match std::fs::read_to_string(path()) {
        Ok(t) => nm::read(&t),
        Err(_) => (Names::default(), Vec::new()),
    }
}

/// The names file written (its folder made when there is none).
pub(crate) fn save(names: &Names) -> Result<(), String> {
    let file = path();
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&file, names.text()).map_err(|e| format!("{}: {e}", shown_path()))
}

/// The names file's lines that can't be read, on standard error (the answers stay alone on standard output).
pub(crate) fn warn(problems: &[nm::Problem]) {
    for p in problems {
        eprintln!("{}:{}: {}", shown_path(), p.line, p.message);
    }
}

/// A failure as an answer.
fn error(what: impl Into<String>, fix: impl Into<String>) -> Value {
    json!({"error": what.into(), "fix": fix.into()})
}

/// The thing a catalogue line is, as the names file says it: a kit piece is its scenery piece (`kit P KIND scenery
/// T L N` is `scenery P T L N`) or its model (`kit P KIND model O` is `model P O`); the other kinds names are kept for
/// by their first numbers. None for what has its own name (items, books, lines, the user's worlds) or is a place
/// (doors, entries, lights, hazes, skies).
pub(crate) fn key_of(line: &str) -> Option<Key> {
    let w: Vec<&str> = line.split_whitespace().collect();
    let n = |k: usize| w.get(k).and_then(|x| x.parse::<u32>().ok());
    match *w.first()? {
        "kit" => match *w.get(3)? {
            "scenery" => Some(Key { kind: "scenery", numbers: vec![n(1)?, n(4)?, n(5)?, n(6)?] }),
            "model" => Some(Key { kind: "model", numbers: vec![n(1)?, n(4)?] }),
            _ => None,
        },
        first => {
            let k = nm::KINDS.iter().find(|k| k.word == first)?;
            Some(Key { kind: k.word, numbers: (1..=k.numbers).map(n).collect::<Option<Vec<u32>>>()? })
        }
    }
}

/// The numbers a catalogue line starts with after its kind.
fn lead_numbers(line: &str) -> Vec<u32> {
    line.split_whitespace().skip(1).map_while(|x| x.parse().ok()).collect()
}

/// A kind as the catalogue takes it: any case, a plural's `s` left off.
fn catalogue_kind(word: &str) -> String {
    word.trim_end_matches('s').to_lowercase()
}

/// A catalogue entry as an answer: its kind, its numbers, its line, and for a thing names are kept for the key
/// `--level-name` takes, with its name and tags when it has them.
pub fn entry_json(line: &str, names: &Names) -> Value {
    let mut v = json!({"kind": line.split_whitespace().next().unwrap_or(""), "numbers": lead_numbers(line), "text": line});
    add_name_fields(&mut v, line, names);
    v
}

/// `key`, and `name` and `tags` when it has them, put in a catalogue entry's answer (for part 65's answers too).
pub fn add_name_fields(v: &mut Value, line: &str, names: &Names) {
    let Some(obj) = v.as_object_mut() else { return };
    let Some(k) = key_of(line) else { return };
    obj.insert("key".into(), json!(k.to_string()));
    if let Some(n) = names.get(&k) {
        obj.insert("name".into(), json!(n.name));
        if !n.tags.is_empty() {
            obj.insert("tags".into(), json!(n.tags));
        }
    }
}

/// An answer as the tools print it without `--json`: the catalogue's line, the user's name and tags after it, and the
/// contact sheet pages of a thing not named yet.
pub(crate) fn said(v: &Value) -> String {
    let mut s = v["text"].as_str().unwrap_or("").to_string();
    if let Some(n) = v["name"].as_str() {
        s.push_str(&format!("  \"{n}\""));
    }
    if let Some(t) = v["tags"].as_array().filter(|t| !t.is_empty()) {
        s.push_str(&format!(" tags {}", t.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")));
    }
    if let (Some(sheet), Some(p), Some(t)) = (v["sheet"].as_str(), v["page"].as_u64(), v["tile"].as_u64()) {
        s.push_str(&format!("  (sheet {sheet} page {p} tile {t}"));
        if let (Some(all), Some(pa), Some(ta)) = (v["sheet_all"].as_str(), v["page_all"].as_u64(), v["tile_all"].as_u64()) {
            if all != sheet {
                s.push_str(&format!("; {all} page {pa} tile {ta}"));
            }
        }
        s.push(')');
    }
    s
}

/// Whether a catalogue line holds every word (the catalogue's own search: in its line), or the user's name and tags
/// for its thing do.
pub(crate) fn line_has(line: &str, names: &Names, words: &[String]) -> bool {
    let low = line.to_lowercase();
    let named = key_of(line).and_then(|k| names.get(&k));
    words.iter().all(|w| low.contains(w.as_str()) || named.is_some_and(|n| nm::matches(n, std::slice::from_ref(w))))
}

/// The catalogue's things of a kind (every kind: None) whose names and tags hold every word, each thing once (its
/// first line: a world's model before its kit line), then the things named that the catalogue has no line for (a
/// scenery piece that isn't a kit piece), as their keys say them.
pub(crate) fn find_in(lines: &[String], names: &Names, kind: Option<&str>, words: &[String]) -> Vec<Value> {
    let kind = kind.map(catalogue_kind);
    let mut seen: HashSet<Key> = HashSet::new();
    let mut out = Vec::new();
    for l in lines {
        let Some(k) = key_of(l) else { continue };
        let Some(n) = names.get(&k) else { continue };
        let first = l.split_whitespace().next().unwrap_or("");
        if kind.as_deref().is_some_and(|w| w != first && w != k.kind) || !nm::matches(n, words) || !seen.insert(k.clone()) {
            continue;
        }
        out.push(entry_json(l, names));
    }
    for (k, n) in names.find(None, words) {
        if seen.contains(k) || kind.as_deref().is_some_and(|w| w != k.kind) {
            continue;
        }
        let mut v = json!({"kind": k.kind, "numbers": k.numbers, "text": k.to_string(), "key": k.to_string(), "name": n.name});
        if !n.tags.is_empty() {
            v["tags"] = json!(n.tags);
        }
        out.push(v);
    }
    out
}

/// The catalogue's things of a kind (every kind: None) with no name yet whose lines hold every word, each thing once,
/// with the contact sheet page it is on (part 69's sheets, `SHEET_TILES` a page, in catalogue order, pages and tiles
/// counted from 1): `sheet`, `page` and `tile` in its world's own sheet (`model 909`) for the kinds whose first number
/// is a world, else in the sheet of its whole kind; `sheet_all`, `page_all` and `tile_all` in the sheet of its whole
/// kind (`model all`).
pub(crate) fn unnamed_in(lines: &[String], names: &Names, kind: Option<&str>, words: &[String]) -> Vec<Value> {
    let kind = kind.map(catalogue_kind);
    let mut of_kind: HashMap<&str, usize> = HashMap::new();
    let mut of_world: HashMap<(&str, u32), usize> = HashMap::new();
    let mut seen: HashSet<Key> = HashSet::new();
    let mut out = Vec::new();
    for l in lines {
        let first = l.split_whitespace().next().unwrap_or("");
        let at_all = {
            let c = of_kind.entry(first).or_default();
            *c += 1;
            *c - 1
        };
        let world = lead_numbers(l).first().copied().filter(|_| WORLD_FIRST.contains(&first));
        let at_world = world.map(|w| {
            let c = of_world.entry((first, w)).or_default();
            *c += 1;
            *c - 1
        });
        let Some(k) = key_of(l) else { continue };
        if names.get(&k).is_some() || kind.as_deref().is_some_and(|w| w != first && w != k.kind) {
            continue;
        }
        let low = l.to_lowercase();
        if !words.iter().all(|w| low.contains(w.as_str())) || !seen.insert(k) {
            continue;
        }
        let mut v = entry_json(l, names);
        let (sheet, at) = match (world, at_world) {
            (Some(w), Some(i)) => (format!("{first} {w}"), i),
            _ => (format!("{first} all"), at_all),
        };
        v["sheet"] = json!(sheet);
        v["page"] = json!(at / SHEET_TILES + 1);
        v["tile"] = json!(at % SHEET_TILES + 1);
        v["sheet_all"] = json!(format!("{first} all"));
        v["page_all"] = json!(at_all / SHEET_TILES + 1);
        v["tile_all"] = json!(at_all % SHEET_TILES + 1);
        out.push(v);
    }
    out
}

/// The catalogue (catalog.txt beside the levels, read from the disc the first time), as an answer's failure when it
/// can't be had.
fn catalogue() -> Result<Vec<String>, Value> {
    crate::level_tools::catalog_lines().map_err(|e| error(format!("the disc couldn't be read for the catalogue: {e}"), "check that private/iso-path.txt names the game's disc"))
}

/// Part 71 for the MCP server: the catalogue's named things of a kind (None, "all" or "find": every kind) whose names
/// and tags hold every word (an empty list: every named thing), as `find_in` gives them.
// The MCP server (part 66) calls it in-process; the command line takes `find_in`.
#[allow(dead_code)]
pub fn find(kind: Option<&str>, words: &[String]) -> Result<Vec<Value>, Value> {
    let lines = catalogue()?;
    let (names, _) = load();
    let kind = kind.filter(|k| !matches!(catalogue_kind(k).as_str(), "all" | "find"));
    Ok(find_in(&lines, &names, kind, &nm::search_words(words)))
}

/// Part 71 for the MCP server: the catalogue's things of a kind (None or "all": every kind) not named yet whose lines
/// hold every word, with their contact sheet pages, as `unnamed_in` gives them.
// The MCP server (part 66) calls it in-process; the command line takes `find_in`.
#[allow(dead_code)]
pub fn unnamed(kind: Option<&str>, words: &[String]) -> Result<Vec<Value>, Value> {
    let lines = catalogue()?;
    let (names, _) = load();
    let kind = kind.filter(|k| catalogue_kind(k) != "all");
    let words: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    Ok(unnamed_in(&lines, &names, kind, &words))
}

/// Where the catalogue lists a kind's things, for a fix.
fn listed_by(key: &Key) -> String {
    match (key.kind, key.numbers.first()) {
        ("scenery", Some(w)) => format!("--level-scenery {w} lists world {w}'s scenery pieces (--level-catalog kit {w} its kit pieces)"),
        ("character", _) => "--level-catalog character lists the characters (REGION RECORD)".to_string(),
        (k, Some(w)) if WORLD_FIRST.contains(&k) => format!("--level-catalog {k} {w} lists world {w}'s"),
        (k, _) => format!("--level-catalog {k} lists them"),
    }
}

/// Whether the catalogue has the thing: a line of it, or for a scenery piece its world (a world's scenery pieces
/// aren't all in the catalogue: `--level-scenery` reads them; the piece itself isn't checked).
fn known(lines: &[String], key: &Key) -> Result<(), Value> {
    if lines.iter().any(|l| key_of(l).as_ref() == Some(key)) {
        return Ok(());
    }
    if key.kind == "scenery" {
        let w = key.numbers[0].to_string();
        if lines.iter().any(|l| l.split_whitespace().take(2).eq(["world", w.as_str()])) {
            return Ok(());
        }
        return Err(error(format!("{key}: world {w} isn't a world of the disc"), "--level-catalog world lists the worlds"));
    }
    Err(error(format!("{key} isn't in the catalogue"), listed_by(key)))
}

/// An answer about a named thing: its key, kind and numbers, its name and tags, its line in the file and the file.
fn named_json(key: &Key, n: &nm::Named) -> Value {
    json!({"key": key.to_string(), "kind": key.kind, "numbers": key.numbers, "name": n.name, "tags": n.tags, "line": nm::line(key, n), "file": shown_path()})
}

/// Part 71 for the MCP server (and `--level-name`): a thing of the catalogue named or renamed (`name` Some), its tags
/// set (`tags` Some: these; None: those it has stay), and the names file written.
pub fn set_name(kind: &str, numbers: &[u32], name: Option<&str>, tags: Option<&[String]>) -> Result<Value, Value> {
    let key = Key::new(kind, numbers).map_err(|e| error(e, format!("--level-name KIND NUMBERS NAME [tags A, B], KIND one of {}", nm::kind_words())))?;
    let name = name.map(str::trim).filter(|n| !n.is_empty());
    if name.is_none() && tags.is_none() {
        return Err(error(format!("no name for {key}"), format!("--level-name {key} \"NAME\" [tags A, B] (--clear takes a name away)")));
    }
    known(&catalogue()?, &key)?;
    let (mut names, problems) = load();
    warn(&problems);
    let n = names.set(key.clone(), name, tags.map(|t| nm::clean_tags(t))).map_err(|e| error(e, format!("--level-name {key} \"NAME\" [tags A, B]")))?.clone();
    save(&names).map_err(|e| error(e, "check that the levels folder can be written"))?;
    Ok(named_json(&key, &n))
}

/// Part 71 for the MCP server (and `--level-name ... --clear`): a thing's name taken away (`cleared` says whether it
/// had one), and the names file written.
pub fn clear_name(kind: &str, numbers: &[u32]) -> Result<Value, Value> {
    let key = Key::new(kind, numbers).map_err(|e| error(e, format!("--level-name KIND NUMBERS --clear, KIND one of {}", nm::kind_words())))?;
    let (mut names, problems) = load();
    warn(&problems);
    let had = names.clear(&key);
    if had.is_some() {
        save(&names).map_err(|e| error(e, "check that the levels folder can be written"))?;
    }
    Ok(json!({"key": key.to_string(), "kind": key.kind, "numbers": key.numbers, "cleared": had.is_some(), "file": shown_path()}))
}

/// Part 71 for the MCP server (and `--level-name check`): each line of the names file that can't be read, with its
/// number.
pub fn check() -> Vec<Value> {
    let (_, problems) = load();
    problems
        .iter()
        .map(|p| {
            let mut v = error(format!("{} line {}: {}", shown_path(), p.line, p.message), "write it as KIND NUMBERS \"NAME\" [tags A, B], or delete the line");
            v["file"] = json!(shown_path());
            v["line"] = json!(p.line);
            v
        })
        .collect()
}

/// `--level-name KIND NUMBERS... NAME [tags TAG, TAG...] [--json]`, `--level-name KIND NUMBERS... --clear [--json]`
/// and `--level-name check [--json]`.
pub(crate) fn command(rest: &[String]) -> i32 {
    let json = rest.iter().any(|w| w == "--json");
    let clear = rest.iter().any(|w| w == "--clear");
    let words: Vec<&str> = rest.iter().map(String::as_str).filter(|w| !matches!(*w, "--json" | "--clear")).collect();
    let usage = format!("--level-name KIND NUMBERS... \"NAME\" [tags A, B] or --level-name KIND NUMBERS... --clear (KIND one of {}), or --level-name check", nm::kind_words());
    let answer = |r: Result<Value, Value>| -> i32 {
        match r {
            Ok(v) if json => {
                println!("{v}");
                0
            }
            Ok(v) => {
                match (v["line"].as_str(), v["cleared"].as_bool()) {
                    (Some(l), _) => {
                        println!("{l}");
                        eprintln!("Kept in {}", shown_path());
                    }
                    (None, Some(true)) => println!("{} has no name now", v["key"].as_str().unwrap_or("")),
                    (None, _) => println!("{} had no name", v["key"].as_str().unwrap_or("")),
                }
                0
            }
            Err(e) if json => {
                println!("{e}");
                1
            }
            Err(e) => {
                eprintln!("{} ({})", e["error"].as_str().unwrap_or(""), e["fix"].as_str().unwrap_or(""));
                1
            }
        }
    };
    if words.first() == Some(&"check") {
        let problems = check();
        for p in &problems {
            if json {
                println!("{p}");
            } else {
                println!("{}:{}: error: {}", shown_path(), p["line"], p["error"].as_str().unwrap_or("").split_once(": ").map_or("", |x| x.1));
            }
        }
        if !json {
            println!("{} lines of {} can't be read", problems.len(), shown_path());
        }
        return i32::from(!problems.is_empty());
    }
    let (key, used) = match Key::read(&words) {
        Ok(x) => x,
        Err(e) => return answer(Err(error(e, usage))),
    };
    let after = &words[used..];
    if clear {
        if !after.is_empty() {
            return answer(Err(error(format!("--clear takes no name, not \"{}\"", after.join(" ")), usage)));
        }
        return answer(clear_name(key.kind, &key.numbers));
    }
    // The name is the words up to the word `tags` (as the shell gave them: a quoted "price tags" is one word), the
    // tags those after it.
    let (name, tags) = match after.iter().position(|w| w.eq_ignore_ascii_case("tags")) {
        Some(at) => (after[..at].join(" "), Some(nm::tags(&after[at + 1..].join(" ")))),
        None => (after.join(" "), None),
    };
    answer(set_name(key.kind, &key.numbers, Some(name.as_str()).filter(|n| !n.trim().is_empty()), tags.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A catalogue of made-up lines in the catalogue's form (no game data).
    fn lines() -> Vec<String> {
        let mut v: Vec<String> = vec!["world 900 Test Town".into(), "world 901 World 901".into(), "effect 5 1 emitter, sprites; placed in no world".into(), "character 40 0 Unnamed, type 7 variant 0 (NPC)".into(), "item 3 Test Apple (shown in every world)".into()];
        v.extend((0..60).map(|o| format!("model 900 {o} about 1.0 x 2.0 x 3.0 (Test Town)")));
        v.extend((0..5).map(|o| format!("model 901 {o} about 1.0 x 1.0 x 1.0 (World 901)")));
        v.push("kit 900 wall scenery 0 1234 2 about 9.0 x 3.0 x 0.5, 2 there (Test Town)".into());
        v.push("kit 900 wall model 7 about 1.0 x 2.0 x 3.0, 1 there (Test Town)".into());
        v.push("chest 900 1 (Test Town)".into());
        v
    }

    fn names() -> Names {
        nm::read("neo-rs names 1\nmodel 900 7 \"stone well\" tags well, stone, village\nscenery 900 0 1234 2 \"fence\" tags wood\ncharacter 40 0 \"miner\"\nscenery 900 0 99 1 \"old well\" tags well\n").0
    }

    fn keys(v: &[Value]) -> Vec<String> {
        v.iter().map(|e| e["key"].as_str().unwrap_or("").to_string()).collect()
    }

    #[test]
    fn catalogue_lines_are_the_names_files_things() {
        let k = |l: &str| key_of(l).map(|k| k.to_string());
        assert_eq!(k("model 900 7 about 1.0 x 2.0 x 3.0 (Test Town)").as_deref(), Some("model 900 7"));
        assert_eq!(k("kit 900 wall scenery 0 1234 2 about 9.0 x 3.0 x 0.5, 2 there (Test Town)").as_deref(), Some("scenery 900 0 1234 2"));
        assert_eq!(k("kit 900 roof model 7 about 1.0 x 2.0 x 3.0, 1 there (Test Town)").as_deref(), Some("model 900 7"));
        assert_eq!(k("character 40 0 Unnamed, type 7 variant 0 (NPC)").as_deref(), Some("character 40 0"));
        assert_eq!(k("chest 900 1 sealed, opened by element 2 (Test Town)").as_deref(), Some("chest 900 1"));
        assert_eq!(k("effect 5 1 emitter, sprites; placed in no world").as_deref(), Some("effect 5"));
        assert_eq!(k("world 901 World 901").as_deref(), Some("world 901"));
        for l in ["item 3 Test Apple (shown in every world)", "userworld 91000 Mine", "door 900 0 at 1 2 3", "sky 900 dome 1 (Test Town)", "book 1 A Title", "line 900 0 Hello"] {
            assert_eq!(k(l), None, "{l}");
        }
    }

    #[test]
    fn the_catalogue_is_searched_by_names_and_tags() {
        let (lines, names) = (lines(), names());
        let w = |s: &[&str]| nm::search_words(s);
        // Every kind: the model's own line first (not its kit line again), the scenery kit piece, then a named piece
        // the catalogue has no line for.
        let found = find_in(&lines, &names, None, &w(&["well"]));
        assert_eq!(keys(&found), vec!["model 900 7", "scenery 900 0 99 1"]);
        assert_eq!(found[0]["text"], "model 900 7 about 1.0 x 2.0 x 3.0 (Test Town)");
        assert_eq!(found[0]["name"], "stone well");
        assert_eq!(found[0]["tags"], json!(["well", "stone", "village"]));
        assert_eq!(found[0]["numbers"], json!([900, 7]));
        assert_eq!(found[1]["text"], "scenery 900 0 99 1");
        assert_eq!(said(&found[0]), "model 900 7 about 1.0 x 2.0 x 3.0 (Test Town)  \"stone well\" tags well, stone, village");
        // A kind: the kit's lines (a kit model is found as a kit piece), the scenery pieces, the characters.
        assert_eq!(keys(&find_in(&lines, &names, Some("kits"), &w(&[]))), vec!["scenery 900 0 1234 2", "model 900 7"]);
        assert_eq!(keys(&find_in(&lines, &names, Some("scenery"), &w(&["well"]))), vec!["scenery 900 0 99 1"]);
        assert_eq!(keys(&find_in(&lines, &names, Some("character"), &w(&["miner"]))), vec!["character 40 0"]);
        // By a tag and a name's word together; nothing for words no name has.
        assert_eq!(keys(&find_in(&lines, &names, None, &w(&["village", "stone"]))), vec!["model 900 7"]);
        assert_eq!(keys(&find_in(&lines, &names, None, &w(&["wood"]))), vec!["scenery 900 0 1234 2"]);
        assert!(find_in(&lines, &names, None, &w(&["dragon"])).is_empty());
        // The catalogue's own search also takes the names: a line holds the word, or its name does.
        assert!(line_has(&lines[5 + 7], &names, &["stone well".into()]));
        assert!(line_has(&lines[5 + 7], &names, &["test town".into(), "village".into()]));
        assert!(!line_has(&lines[5 + 8], &names, &["well".into()]));
        // Every entry of the catalogue as an answer has its key; a named one its name and tags; an item no key.
        let e = entry_json("model 900 8 about 1.0 x 2.0 x 3.0 (Test Town)", &names);
        assert_eq!((e["key"].as_str(), e.get("name")), (Some("model 900 8"), None));
        assert_eq!(entry_json("item 3 Test Apple (shown in every world)", &names).get("key"), None);
        assert_eq!(entry_json("character 40 0 Unnamed, type 7 variant 0 (NPC)", &names)["name"], "miner");
    }

    #[test]
    fn the_things_not_named_yet_say_their_contact_sheet_page() {
        let (lines, names) = (lines(), names());
        let models = unnamed_in(&lines, &names, Some("model"), &[]);
        // World 900's 60 models less the named one, then world 901's five.
        assert_eq!(models.len(), 64);
        assert!(!keys(&models).contains(&"model 900 7".to_string()));
        // Model 900 0 is tile 1 of page 1 of world 900's sheet and of the sheet of every model; 900 50 is tile 3 of
        // page 2 (48 a page); 901 2 is tile 3 of world 901's page 1 and tile 15 of page 2 of every model's.
        let at = |key: &str| models.iter().find(|m| m["key"] == key).cloned().unwrap();
        let m = at("model 900 0");
        assert_eq!((m["sheet"].as_str(), m["page"].as_u64(), m["tile"].as_u64(), m["sheet_all"].as_str(), m["page_all"].as_u64(), m["tile_all"].as_u64()), (Some("model 900"), Some(1), Some(1), Some("model all"), Some(1), Some(1)));
        let m = at("model 900 50");
        assert_eq!((m["page"].as_u64(), m["tile"].as_u64(), m["page_all"].as_u64(), m["tile_all"].as_u64()), (Some(2), Some(3), Some(2), Some(3)));
        let m = at("model 901 2");
        assert_eq!((m["sheet"].as_str(), m["page"].as_u64(), m["tile"].as_u64(), m["page_all"].as_u64(), m["tile_all"].as_u64()), (Some("model 901"), Some(1), Some(3), Some(2), Some(15)));
        assert_eq!(said(&m), "model 901 2 about 1.0 x 1.0 x 1.0 (World 901)  (sheet model 901 page 1 tile 3; model all page 2 tile 15)");
        // A kind with no world first: the sheet of every one of its kind. The words filter the lines.
        let fx = unnamed_in(&lines, &names, Some("effect"), &[]);
        assert_eq!((fx.len(), fx[0]["sheet"].as_str(), fx[0]["page"].as_u64()), (1, Some("effect all"), Some(1)));
        assert_eq!(said(&fx[0]), "effect 5 1 emitter, sprites; placed in no world  (sheet effect all page 1 tile 1)");
        assert_eq!(keys(&unnamed_in(&lines, &names, Some("model"), &["world 901".into()])).len(), 5);
        // Every kind: each thing once; the named ones, the items and the world's own name left out.
        let all = unnamed_in(&lines, &names, None, &[]);
        assert_eq!(keys(&all).iter().filter(|k| k.as_str() == "model 900 7").count(), 0);
        assert!(keys(&all).contains(&"world 901".to_string()) && keys(&all).contains(&"chest 900 1".to_string()));
        assert_eq!(all.len(), 2 + 1 + 64 + 1);
        assert!(unnamed_in(&lines, &names, Some("character"), &[]).is_empty());
    }

    #[test]
    fn a_thing_must_be_in_the_catalogue_to_be_named() {
        let lines = lines();
        assert!(known(&lines, &Key::new("model", &[900, 59]).unwrap()).is_ok());
        let e = known(&lines, &Key::new("model", &[900, 60]).unwrap()).unwrap_err();
        assert_eq!(e["error"], "model 900 60 isn't in the catalogue");
        assert_eq!(e["fix"], "--level-catalog model 900 lists world 900's");
        // A scenery piece: its world must be a disc world's.
        assert!(known(&lines, &Key::new("scenery", &[900, 0, 5, 5]).unwrap()).is_ok());
        assert!(known(&lines, &Key::new("scenery", &[902, 0, 5, 5]).unwrap()).unwrap_err()["error"].as_str().unwrap().contains("isn't a world of the disc"));
        assert!(known(&lines, &Key::new("character", &[40, 1]).unwrap()).unwrap_err()["fix"].as_str().unwrap().contains("--level-catalog character"));
    }
}
