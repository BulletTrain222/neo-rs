//! `neopets-app --mcp [--root DIR]`: the level tools as an MCP server (docs/EDITOR-ROADMAP.md part 66), so that an
//! AI's client can make, look at, check, play and fix the user's worlds (Claude Code: `claude mcp add neopets --
//! "<full path to neopets-app.exe>" --mcp`; docs/LEVEL-AI.md).
//!
//! It speaks MCP's stdio transport: JSON-RPC 2.0, one message a line on standard input and standard output, and
//! nothing else ever on standard output (its notes go to standard error; on Windows anything else printed is turned
//! to standard error too). It answers `initialize`, `ping`, `tools/list`, `tools/call`, `resources/list` and
//! `resources/read`; a notification gets no answer. It reads the catalogue once and keeps it, and a land's walking
//! meshes once each; the game itself never starts here (no window): a picture or a script runs this program again as
//! a child, as `--level-shot` and `--level-script` do, its output taken (part 69's contact sheets are drawn here, from
//! the disc, as `--level-sheet` draws them). It ends when standard input ends.
//!
//! A tool is one entry of `TOOLS`: its name, what it does (written for an AI), its arguments as a JSON Schema, and
//! the function that runs it, which gives back content (`lines` of JSON, `image`s) or a `Fail`.

use crate::level_editor::path;
use crate::level_tools::{self as lt, Catalog};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

/// The protocol version answered when the client names none.
const PROTOCOL: &str = "2025-06-18";

/// What the server tells the client's AI at the start.
const INSTRUCTIONS: &str = "Tools to build levels for this rewrite of Neopets: The Darkest Faerie: the user's own worlds (91000 to 91999), each a level file of plain lines. First read the guide (resources/read neopets://guide), or the schema tool for every line's form. Then work in a loop: make (world_new, then world_change's operations, or world_write with the whole file), look (picture), check (check), play (run_script), and fix (world_change, or world_write again) until check has no errors and the pictures look right; balance says whether a world's fights are fair and its prices payable for what the hero has by then. The numbers a file uses come from the catalog tool. When the user has the game open with the level editor's File > AI live link on, the live_ tools work in their open editor while they watch: live_state (the world, the selection, the view), live_picture (the window), live_select, live_play, live_read and live_stop. A quest is easiest written as an outline with quest_write (quest_read gives one of a world's quests as an outline to change). report gives a world whole in one go (its quests, flags, problems, and solve's and balance's answers), written as a Markdown file and a JSON file; a world can keep its own tests beside it (world_test writes and runs them): keep one for each thing it must go on doing and run them after every round of changes. A whole fetch quest, escort, arena, shop, square, time trial, treasure hunt or locked door is quickest made from a template (template_list, then template_make). Before writing a world's quests or lines read the story notes (notes_read: the story so far, its places, characters, what each story flag means, the style), and after, add to them (notes_write). A character's conversation is easiest written as an outline with talk_write (talk_read gives a character's talk as one, with their sheet from the notes: how they talk). A whole place (its ground, streets, rooms and plots, paths between places, trees and lamps scattered) is quickest laid out with world_layout; dressed like a place of the game with world_dress (world_style measures how a disc world is dressed), and checked for how it looks with world_looks. Changes the user should look at first go as a proposal (world_propose): the editor shows them over the world and the user accepts or rejects each. After writing a quest across worlds, look at quest_map: the campaign's story as one graph, with what is wrong and how to fix it. Text results are JSON, one object a line; a failure is {\"error\": ..., \"fix\": ...}.";

/// The server's state between calls: the catalogue (read once), the lands' walking meshes (read once each), the
/// pictures taken so far, the world `world_query` (or a placement, part 79) last loaded, and the map of where the hero
/// can go in the world `world_reach` (or `check`, `solve`, a placement) last asked about.
#[derive(Default)]
pub(crate) struct Server {
    catalog: Option<Result<Catalog, String>>,
    lands: BTreeMap<u32, Result<Vec<neopets_sim::nav::NavMesh>, String>>,
    pictures: u32,
    queried: Option<Queried>,
    reached: Option<Reached>,
}

/// Part 74's map of where the hero can go in a world (`play::reach::Map`), kept for the next call as `Queried` keeps
/// its world: its number and its files' modified times when it was made.
pub(crate) struct Reached {
    world: u32,
    files: Stamp,
    map: crate::play::reach::Map,
}

/// A world loaded for `world_query` (part 68, `play::query::Scene`), kept for the next call: its number, and its level
/// and land files' modified times when it was loaded (either changed, it is loaded again).
pub(crate) struct Queried {
    world: u32,
    files: Stamp,
    scene: crate::play::query::Scene,
}

/// A world's level file's and land file's modified times (None: no such file).
type Stamp = (Option<std::time::SystemTime>, Option<std::time::SystemTime>);

fn stamp(world: u32) -> Stamp {
    let modified = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    (modified(path(world)), modified(path(world).with_extension("land")))
}

impl Server {
    /// The catalogue, read the first time (again if the disc couldn't be read before), with the user's worlds as
    /// they are now.
    fn catalog(&mut self) -> Result<&mut Catalog, String> {
        if !matches!(self.catalog, Some(Ok(_))) {
            self.catalog = Some(Catalog::get(false));
        }
        match self.catalog.as_mut() {
            Some(Ok(c)) => {
                c.user_worlds();
                Ok(c)
            }
            Some(Err(e)) => Err(e.clone()),
            None => Err("no catalogue".into()),
        }
    }

    /// The world loaded for queries (`world_query`'s, kept), loaded again when its files have changed: whether it was.
    fn scene(&mut self, world: u32) -> Result<bool, Fail> {
        let files = stamp(world);
        if self.queried.as_ref().is_some_and(|q| q.world == world && q.files == files) {
            return Ok(false);
        }
        // The world kept before goes first: one loaded world at a time.
        self.queried = None;
        let scene = crate::play::query::load(world).map_err(Fail::Tool)?;
        self.queried = Some(Queried { world, files, scene });
        Ok(true)
    }

    /// Part 74's map of where the hero can go in world `world`, made from the world loaded for queries (`scene`) and
    /// kept until its files change.
    fn reach(&mut self, world: u32) -> Result<&crate::play::reach::Map, Fail> {
        let files = stamp(world);
        if !self.reached.as_ref().is_some_and(|r| r.world == world && r.files == files) {
            self.reached = None;
            self.scene(world)?;
            let Some(q) = self.queried.as_ref() else { return Err(fail("the world wasn't kept", "call world_reach again")) };
            let map = crate::play::reach::of_scene(&q.scene);
            self.reached = Some(Reached { world, files, map });
        }
        self.reached.as_ref().map(|r| &r.map).ok_or_else(|| fail("the map wasn't kept", "call world_reach again"))
    }

    /// For `check` and `solve` (part 74): the pieces the hero can't get to in world `pack` as its file is, when the
    /// level is one the solver looks at; `text` is what is being checked (a text not written yet isn't worked out).
    fn unreached(&mut self, text: &str, pack: u32) -> Option<Result<crate::play::reach::Unreached, String>> {
        if !crate::play::reach::asked(&neopets_sim::level_edit::Edits::parse(text).0) {
            return None;
        }
        if std::fs::read_to_string(path(pack)).ok().as_deref() != Some(text) {
            return Some(Err("the text isn't the world's file yet (it is worked out from the file once written: check again then)".into()));
        }
        Some(match self.reach(pack) {
            Ok(map) => Ok(map.unreached()),
            Err(Fail::Tool(v)) => Err(v["error"].as_str().unwrap_or("the world couldn't be loaded").to_string()),
            Err(Fail::Params(e)) => Err(e),
        })
    }

    /// A level's text checked as world `pack`'s (`level_tools::check_level`); with `reach`, with the pieces the hero
    /// can't get to (part 74; not for a text about to be written, which isn't the world's yet).
    fn check(&mut self, text: &str, pack: u32, reach: bool) -> lt::Checked {
        let reach = if reach { self.unreached(text, pack) } else { None };
        let _ = self.catalog();
        let cat = match &self.catalog {
            Some(Ok(c)) => Ok(c),
            Some(Err(e)) => Err(e.as_str()),
            None => Err("no catalogue"),
        };
        let lands = &mut self.lands;
        let mut read = |land: u32| lands.entry(land).or_insert_with(|| lt::land_meshes(land)).clone();
        lt::check_level(text, pack, &path(pack).with_extension("land"), cat, &mut read, reach.as_ref().map(|r| r.as_ref().map_err(String::clone)))
    }

    /// Work that asks the catalogue (read the first time) and the lands' walking meshes (each read once), as the check
    /// asks them (part 78's report and world tests).
    fn with_disc<R>(&mut self, work: impl FnOnce(Result<&Catalog, &str>, &mut dyn FnMut(u32) -> Result<Vec<neopets_sim::nav::NavMesh>, String>) -> R) -> R {
        let _ = self.catalog();
        let cat = match &self.catalog {
            Some(Ok(c)) => Ok(c),
            Some(Err(e)) => Err(e.as_str()),
            None => Err("no catalogue"),
        };
        let lands = &mut self.lands;
        let mut read = |land: u32| lands.entry(land).or_insert_with(|| lt::land_meshes(land)).clone();
        work(cat, &mut read)
    }
}

/// Why a call didn't do what it was asked: its arguments are wrong (a JSON-RPC error -32602), or the tool failed (a
/// result with `isError`, its text `{"error": ..., "fix": ...}`).
#[derive(Debug)]
pub(crate) enum Fail {
    Params(String),
    Tool(Value),
}

/// What a tool hands back: its content, or why not.
pub(crate) type Done = Result<Vec<Value>, Fail>;

/// One tool: its name, what it does (for the AI), its arguments as a JSON Schema, and what runs it.
pub(crate) struct Tool {
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) schema: fn() -> Value,
    pub(crate) run: fn(&mut Server, &Value) -> Done,
}

/// Text content: one JSON object a line.
pub(crate) fn lines(items: impl IntoIterator<Item = Value>) -> Value {
    let text: Vec<String> = items.into_iter().map(|v| v.to_string()).collect();
    json!({"type": "text", "text": text.join("\n")})
}

/// Image content: a PNG in base64 (the world files' own encoder, `prefab::base64`).
pub(crate) fn image(png: &[u8]) -> Value {
    json!({"type": "image", "data": neopets_sim::prefab::base64(png), "mimeType": "image/png"})
}

/// A tool's failure: what went wrong and what to do.
pub(crate) fn fail(error: impl Into<String>, fix: impl Into<String>) -> Fail {
    Fail::Tool(json!({"error": error.into(), "fix": fix.into()}))
}

/// An argument that is a whole number, if given.
pub(crate) fn arg_u32(args: &Value, name: &str) -> Result<Option<u32>, Fail> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| Fail::Params(format!("{name} is a whole number, not {v}"))),
    }
}

/// An argument that is a string, if given.
pub(crate) fn arg_str<'a>(args: &'a Value, name: &str) -> Result<Option<&'a str>, Fail> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(v) => Err(Fail::Params(format!("{name} is a string, not {v}"))),
    }
}

/// An argument that is true or false (false if not given).
pub(crate) fn arg_bool(args: &Value, name: &str) -> Result<bool, Fail> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(v) => Err(Fail::Params(format!("{name} is true or false, not {v}"))),
    }
}

/// An argument that is a list of whole numbers, if given.
pub(crate) fn arg_u32s(args: &Value, name: &str) -> Result<Option<Vec<u32>>, Fail> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect::<Option<Vec<u32>>>().map(Some).ok_or_else(|| Fail::Params(format!("{name} is a list of whole numbers, not {}", Value::Array(a.clone())))),
        Some(v) => Err(Fail::Params(format!("{name} is a list of whole numbers, not {v}"))),
    }
}

/// An argument that is a list of strings (or one string, a list of one), if given.
pub(crate) fn arg_strs(args: &Value, name: &str) -> Result<Option<Vec<String>>, Fail> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(vec![s.clone()])),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_str().map(str::to_string)).collect::<Option<Vec<String>>>().map(Some).ok_or_else(|| Fail::Params(format!("{name} is a list of strings, not {}", Value::Array(a.clone())))),
        Some(v) => Err(Fail::Params(format!("{name} is a list of strings, not {v}"))),
    }
}

/// An argument that must be given.
pub(crate) fn need<T>(v: Option<T>, name: &str) -> Result<T, Fail> {
    v.ok_or_else(|| Fail::Params(format!("{name} is needed")))
}

/// A JSON Schema of an object with these properties (`(name, schema)`), these needed.
fn object(props: &[(&str, Value)], required: &[&str]) -> Value {
    let p: serde_json::Map<String, Value> = props.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    json!({"type": "object", "properties": p, "required": required, "additionalProperties": false})
}

fn world_prop(about: &str) -> Value {
    json!({"type": "integer", "minimum": 0, "description": about})
}

/// Part 72: the tool reference, made from the tool list: each tool's name, what it does and its arguments (from its
/// schema: those it needs first, then the others, each by name). docs/LEVEL-AI-TOOLS.md is this text, written by
/// `neopets-app --level-tools`; a test keeps the two the same.
pub(crate) fn tool_reference() -> String {
    let mut s = String::from("# The MCP tools\n\n");
    s.push_str(&format!(
        "Made from the tool list by `neopets-app --level-tools` (part 72; `--level-tools --json` gives the same as JSON lines): the {} tools of\n`neopets-app --mcp`, in the order `tools/list` gives them, each with what it does and its arguments. docs/LEVEL-AI.md\nsays how to use them (Start here, and The MCP server). Don't change this file by hand: write it again with\n`neopets-app --level-tools > docs/LEVEL-AI-TOOLS.md`.\n\n",
        TOOLS.len()
    ));
    for t in TOOLS {
        s.push_str(&format!("- [`{}`](#{})\n", t.name, t.name));
    }
    for t in TOOLS {
        let schema = (t.schema)();
        s.push_str(&format!("\n## {}\n\n{}\n", t.name, t.description));
        let needed: Vec<&str> = schema["required"].as_array().map(|r| r.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let Some(props) = schema["properties"].as_object().filter(|p| !p.is_empty()) else {
            s.push_str("\nNo arguments.\n");
            continue;
        };
        s.push_str("\nArguments:\n\n");
        let mut names: Vec<&String> = props.keys().collect();
        names.sort_by_key(|k| (!needed.contains(&k.as_str()), needed.iter().position(|n| n == k)));
        for k in names {
            let v = &props[k];
            let need = if needed.contains(&k.as_str()) { ", needed" } else { "" };
            let about = v["description"].as_str().map_or(String::new(), |d| format!(": {d}"));
            s.push_str(&format!("- `{k}` ({}{need}){about}\n", type_words(v)));
        }
    }
    s
}

/// An argument's type in words: `integer`, `a list of numbers`, `string: one of ...`.
fn type_words(v: &Value) -> String {
    let ty = match &v["type"] {
        Value::String(t) if t == "array" => match v["items"]["type"].as_str() {
            Some(i) => format!("a list of {i}s"),
            None => "a list".to_string(),
        },
        Value::String(t) => t.clone(),
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" or "),
        _ => "any".to_string(),
    };
    match v["enum"].as_array() {
        Some(e) => format!("{ty}: one of {}", e.iter().map(|x| format!("`{}`", x.as_str().map_or_else(|| x.to_string(), str::to_string))).collect::<Vec<_>>().join(", ")),
        None => ty,
    }
}

/// The tools, in the order `tools/list` gives them. Another tool is one more entry here.
pub(crate) const TOOLS: &[Tool] = &[
    Tool {
        name: "world_new",
        description: "Make a new world of the user's: a flat floor 1200 by 1200 round 0 0, a start at 0 0 0 and a name. Returns {world, file}: its number (91000 to 91999) and its level file. Then build it with world_change's operations, or write its whole file with world_write.",
        schema: || object(&[("name", json!({"type": "string", "description": "the world's name (left out: World N)"}))], &[]),
        run: world_new,
    },
    Tool {
        name: "catalog",
        description: "What the disc has to put in a level, with the numbers a level file uses: worlds, models, scenery kits, characters, items, music, sounds and banks, effects, chests, doors, entries, digs, foliage, textures, lights, hazes, skies, townsfolk, breakables, lines of text, books, movies, grounds and path looks. With no kind: each kind and how many it has. With a kind (one of those; all for every kind) and words: its entries whose line has every word, one JSON object a line ({kind, its numbers by the file's words (world, object, region, record, item, ...), name or about, area, line}), at most limit of them, then {shown, of}.",
        schema: || {
            object(
                &[
                    ("kind", json!({"type": "string", "description": "model, character, item, music, world, sound, bank, effect, ... or all"})),
                    ("words", json!({"type": "string", "description": "words each entry's line must have, parted by spaces (a name, a world's number, an area)"})),
                    ("limit", json!({"type": "integer", "minimum": 1, "description": "the most entries (default 100)"})),
                    ("rebuild", json!({"type": "boolean", "description": "read the disc again instead of the kept catalogue (slow)"})),
                ],
                &[],
            )
        },
        run: catalog,
    },
    Tool {
        name: "schema",
        description: "The level file's format as data, from the tables the game's parser reads by: every kind of line, trigger, test and action, each with its syntax, fields (type, range, default, words, optional), keywords and an example. All of it is large: give table (lines, triggers, tests, actions or campaign) and word (a line's, trigger's, test's or action's first word) to get less.",
        schema: || {
            object(
                &[
                    ("table", json!({"type": "string", "enum": ["lines", "triggers", "tests", "actions", "campaign"], "description": "one table"})),
                    ("word", json!({"type": "string", "description": "only the forms starting with this word (with table)"})),
                ],
                &[],
            )
        },
        run: schema,
    },
    Tool {
        name: "world_read",
        description: "A level's file as it is now. Returns {world, file, lines}, then the file's text.",
        schema: || object(&[("world", world_prop("the world's number"))], &["world"]),
        run: world_read,
    },
    Tool {
        name: "world_write",
        description: "Write a level's whole file: text replaces it. It is checked first; with errors it is not written and its problems come back (unless force). The file as it was is kept as a version first (the editor's File > Saved versions brings it back). Only the user's worlds (91000 to 91999), unless allow_disc (a file for a world of the disc changes that world when it is played). Returns each problem left (warnings), then {written, version, errors, warnings, summary}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("text", json!({"type": "string", "description": "the whole level file, its first line neo-rs level 1"})),
                    ("force", json!({"type": "boolean", "description": "write it even with errors"})),
                    ("allow_disc", json!({"type": "boolean", "description": "allow a world of the disc's file"})),
                ],
                &["world", "text"],
            )
        },
        run: world_write,
    },
    // Part 67: changes as operations (level_op.rs).
    Tool {
        name: "world_change",
        description: "The preferred way to change a world: typed operations instead of writing its whole file again. ops is one operation or a list of them, a batch that goes in all or none: each is checked as it comes (its line read back, and the level checked as the check tool checks it, but not the walks), and when one is refused nothing is written. The file is written once, its other lines and comments kept as they were; a version of it as it was is kept first (the editor's File > Saved versions brings it back), and an editor open on the world takes the whole batch as one undo step (Ctrl+Z). An operation is {\"op\": NAME, ...}; field names are the level file's own keywords, values as the file writes them after the keyword (at, turn and size as [x, y, z]; true or false for a word that stands alone; null takes a field away). The operations: add (line: a piece's line as the file writes it, _ for the next free id; or kind with its fields, and name), set (id, field, value; with step or node, a quest's step or a talk's node; with no id, the world's settings), move (id, to or by), turn (id, yaw, pitch, roll, or by), delete (id; strict refuses while anything names it), add_event (trigger, at, size, once, if, do; or line), add_action (id, action, at, node), add_quest (name, side, about, reward, steps), add_step (id, text, marker, reward), add_node (id, speaker, text, then, ask, do), rename (id, name). Read the guide's section \"Changing a world by operations\" (resources/read neopets://guide) for each operation's fields. An add, a move or a turn may carry place instead of coordinates, to put the piece by something: {\"near\": ID, \"side\": \"front\", \"gap\": 2}, {\"wall\": true}, {\"ring\": 8, \"round\": ID, \"radius\": 6}, {\"along\": PATH, \"every\": 5}, with \"facing\" (world_place says where it would go without writing; its answer adds placed, each piece's at and turn). Only the user's worlds (91000 to 91999), unless allow_disc. With propose: true the batch is kept as a proposal for the user to look at first instead of being written (as world_propose does). Returns one JSON object a line for each operation, {ok, op, id, line (the piece's lines as the file now has them), warnings} or {error, fix, op (its index)}, then {summary, ok, written, file, version, errors, warnings}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("ops", json!({"anyOf": [{"type": "object"}, {"type": "array", "items": {"type": "object"}}], "description": "one operation ({\"op\": \"add\", \"line\": \"point _ at 3 0 3\"}), or a list of them done in order, all or none"})),
                    ("allow_disc", json!({"type": "boolean", "description": "allow a world of the disc's file of changes"})),
                    ("propose", json!({"type": "boolean", "description": "keep the batch as a proposal for the user to accept or reject in the editor, nothing written (world_propose)"})),
                    ("about", json!({"type": "string", "description": "with propose: what the changes are for, in a few words, shown above them"})),
                ],
                &["world", "ops"],
            )
        },
        run: world_change,
    },
    Tool {
        name: "check",
        description: "Check a level's file: each problem one JSON object a line, {file, line, level (error or warning), message, fix}, then {errors, warnings, summary, notes}. Give world (its file as it is), or world and text (the text checked as that world's file, not written).",
        schema: || object(&[("world", world_prop("the world's number")), ("text", json!({"type": "string", "description": "a level file's text to check instead of the world's file"}))], &["world"]),
        run: check,
    },
    Tool {
        name: "picture",
        description: "A picture of a world in the editor, each piece's id written on it: the game runs hidden and takes it (about 15 to 40 seconds). view: top (the default: the whole world from above), all, camera ID (a camera piece's view), or X Y Z X Y Z (an eye, then the point it looks at). With before (an earlier picture's .png file, kept with file), the two side by side, labelled before and after: to see what a change did. Returns the image and {world, view, picture, width, height, kind}. For places to read off a picture, picture_grid is better.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("view", json!({"type": "string", "description": "top, all, camera ID, or X Y Z X Y Z"})),
                    ("file", json!({"type": "string", "description": "keep the picture in this .png file (left out: not kept)"})),
                    ("before", before_prop()),
                    ("show", json!({"type": "boolean", "description": "show the game's window while it runs"})),
                ],
                &["world"],
            )
        },
        run: picture,
    },
    Tool {
        name: "run_script",
        description: "Run the game with a script, hidden: the guide's Scripts section has its commands (world open N, play, hero, walk and key presses, wait S, log, shot FILE.png, and the editor's commands). Returns one JSON object a line of the script, {step (its line number), line, result (what it printed), pictures}, then {exit, steps, pictures}, and each picture it took.",
        schema: || {
            object(
                &[
                    ("script", json!({"type": "string", "description": "the script, one command a line"})),
                    ("show", json!({"type": "boolean", "description": "show the game's window while it runs"})),
                    ("timeout", json!({"type": "integer", "minimum": 10, "description": "seconds before it is stopped (default 600)"})),
                ],
                &["script"],
            )
        },
        run: run_script,
    },
    Tool {
        name: "import",
        description: "Bring a world in as a new world of the user's: file, a .world file (one export wrote), or world, a world of the disc (its land, with the characters and items the game puts there as pieces; the game runs hidden for about 20 seconds). Returns {world, file, pieces}.",
        schema: || {
            object(
                &[
                    ("file", json!({"type": "string", "description": "a .world file"})),
                    ("world", world_prop("a world of the disc (--level-catalog world)")),
                    ("show", json!({"type": "boolean", "description": "show the game's window while it runs"})),
                ],
                &[],
            )
        },
        run: import,
    },
    Tool {
        name: "export",
        description: "Write one of the user's worlds as one .world file (its level file and its sculpted ground), to share or keep. Returns {world, file}.",
        schema: || object(&[("world", world_prop("the world's number (91000 to 91999)")), ("file", json!({"type": "string", "description": "the .world file (left out: the levels folder's worlds folder, by its name)"}))], &["world"]),
        run: export,
    },
    // Part 71: the user's names and tags for the disc's things (thing_names.rs), for an AI with vision to name what it
    // sees on a contact sheet (part 69) and then find things by name.
    Tool {
        name: "names_find",
        description: "The disc's things the user (or you) named, found by their names and tags: each a catalogue entry (as the catalog tool gives it) with its key (the kind and numbers name_set takes, as model 909 3), name and tags, then {shown, of}. kind narrows it to one kind (model, scenery, character, effect, chest, breakable, dig, foliage, texture, world, music, movie; left out: every kind); words are what the names and tags must hold (any case; left out: every named thing). Use it to find a thing to put in a level by what it is (a well, a fence, a cart) instead of by its numbers.",
        schema: || object(&[("kind", names_kind("the kind (left out: every kind)")), ("words", json!({"type": "string", "description": "words the names and tags must all hold, parted by spaces or commas"})), ("limit", json!({"type": "integer", "minimum": 1, "description": "the most things (default 100)"}))], &[]),
        run: names_find,
    },
    Tool {
        name: "names_unnamed",
        description: "The disc's things not named yet (the disc names few: a model is only object 12 of world 909), each a catalogue entry with its key and the contact sheet tile it is on: sheet (its world's sheet, as model 909, for the kinds whose first number is a world; else its whole kind's, as character all), page and tile (48 tiles a page in catalogue order, both counted from 1), and sheet_all, page_all and tile_all on its whole kind's sheet; then {shown, of}. To name them: look at that page of the contact sheet (a picture of the tiles, each with its number), and call name_set for each tile with what you see. kind and words (words its catalogue line must hold, as a world's number) narrow it; left out, every kind.",
        schema: || object(&[("kind", names_kind("the kind (left out: every kind)")), ("words", json!({"type": "string", "description": "words each thing's catalogue line must hold, parted by spaces (a world's number, an area)"})), ("limit", json!({"type": "integer", "minimum": 1, "description": "the most things (default 100)"}))], &[]),
        run: names_unnamed,
    },
    Tool {
        name: "name_set",
        description: "Name one of the disc's things, or rename it, by what it is (\"stone well\", \"wooden cart\"), with tags to find it by (well, stone, village): kept in names.txt beside the levels, shown in the editor's Project panel within a second and searched by the catalog and names_find. kind and numbers say which thing (as names_unnamed's key: model 909 3 is kind model, numbers [909, 3]; scenery takes WORLD TREE LEAF PIECE, character REGION RECORD, model, chest, breakable, dig, foliage and texture WORLD and one more, effect, world, music and movie one). name left out keeps the name it has; tags left out keep the tags it has, an empty list takes them away. The thing must be in the catalogue. Returns {key, kind, numbers, name, tags, line, file}.",
        schema: || {
            object(
                &[
                    ("kind", names_kind("the thing's kind")),
                    ("numbers", json!({"type": "array", "items": {"type": "integer", "minimum": 0}, "description": "its numbers, as its key has them"})),
                    ("name", json!({"type": "string", "description": "what it is, a few words"})),
                    ("tags", json!({"type": "array", "items": {"type": "string"}, "description": "words to find it by (lower case; at most a few)"})),
                ],
                &["kind", "numbers"],
            )
        },
        run: name_set,
    },
    Tool {
        name: "name_clear",
        description: "Take a thing's name and tags away (kind and numbers as name_set takes them). Returns {key, kind, numbers, cleared (whether it had a name), file}.",
        schema: || object(&[("kind", names_kind("the thing's kind")), ("numbers", json!({"type": "array", "items": {"type": "integer", "minimum": 0}, "description": "its numbers, as its key has them"}))], &["kind", "numbers"]),
        run: name_clear,
    },
    // Part 73: can it be finished (`neopets_sim::level_solve`, `--level-solve`).
    Tool {
        name: "solve",
        description: "Can a world's quests be finished from its start, and how: a search over every order the hero could do things in (talk to someone and pick each answer, pick up, open, break, dig, buy, defeat, clear a wave, win or lose a game, go through a door) as the game runs them. Run it after any change to a world's quests, steps, talks or events (after world_write), and fix what it finds before playing. Every place counts as reachable for now (part 74 will check that a place can be walked to), so a quest it finishes may still need its places checked by playing. Give world (one of the user's worlds, its file as it is), or campaign: true for the user's campaign's worlds together from its start. Returns one JSON object a line: first {solve (the worlds), start, finished, goals, states, most, bound (true: it stopped at most states, and what it didn't reach may still be reachable)}; then the way through, one {step, world, id, text} a step (who to talk to and which answer, what to pick up, and what each does to the quests); each quest {quest, world, id, steps, reached, started, done, way}; each finding {finding (step, start, lock, flag, item, shop, way or bound), world, id (the piece to change), message (what can't be done and why), fix (what to write)}; and each note {note, world, id} (what it took for granted).",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("campaign", json!({"type": "boolean", "description": "solve the user's campaign (the levels folder's campaign.txt) instead of one world"})),
                    ("most", json!({"type": "integer", "minimum": 1, "description": "the most states to look at before it stops (default 100000)"})),
                ],
                &[],
            )
        },
        run: solve,
    },
    // Part 69: pictures for AIs (ai_pics.rs): places read off a grid, a piece seen from four sides, pairs, sheets.
    Tool {
        name: "picture_grid",
        description: "A world from straight above with a coordinate grid, to read places off and to see where things are: lines every 10, 25, 50 or 100 units labelled x=... along the top and z=... down the left, a north arrow (north is up the picture, -z; east is right, +x), a scale bar, the start, area outlines, and each piece as a dot labelled with its id and name. The game runs hidden (about 15 to 30 seconds). box [x0, z0, x1, z1] shows that part of the world (left out: all the pieces). The JSON line has grid.origin_px and grid.units_per_pixel: pixel (px, py) is at x = (px - origin_px[0]) * units_per_pixel, z = (py - origin_px[1]) * units_per_pixel, and pieces lists each piece's id, name, at and px. With before (an earlier picture's .png, kept with file), the two side by side, labelled before and after, the after's grid as it lies in the pair in after_grid. Returns the image and its JSON line.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("box", json!({"type": "array", "items": {"type": "number"}, "minItems": 4, "maxItems": 4, "description": "x0, z0, x1, z1: the part of the world to show (left out: all its pieces)"})),
                    ("file", json!({"type": "string", "description": "keep the picture in this .png file (left out: not kept)"})),
                    ("before", before_prop()),
                    ("show", json!({"type": "boolean", "description": "show the game's window while it runs"})),
                ],
                &["world"],
            )
        },
        run: picture_grid,
    },
    Tool {
        name: "picture_piece",
        description: "One piece of a world close up, to see what it looks like and which way it faces: four views in one picture, its front (the way its turn faces), right, back and left, each from 25 degrees above and as far off as frames it, each labelled with the side and the direction it is seen from. The game runs hidden (about 15 to 30 seconds). With before (an earlier picture's .png, kept with file), the two side by side. Returns the image and its JSON line {world, piece, name, views: [{side, seen, eye, looking_at, box}], width, height}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("piece", json!({"type": "integer", "minimum": 0, "description": "the piece's id (picture_grid or world_read gives them)"})),
                    ("file", json!({"type": "string", "description": "keep the picture in this .png file (left out: not kept)"})),
                    ("before", before_prop()),
                    ("show", json!({"type": "boolean", "description": "show the game's window while it runs"})),
                ],
                &["world", "piece"],
            )
        },
        run: picture_piece,
    },
    Tool {
        name: "contact_sheet",
        description: "A page of the disc's things of one kind as numbered tiles, to choose a model, scenery piece, character, item, effect, ground texture or plant by its looks, or to name things (names_unnamed says which sheet, page and tile each unnamed thing is on; name_set names it). 48 tiles a page (8 by 6) in the catalogue's order; each tile has its tile number in its corner, its picture (as the editor's Project panel draws it, or no picture), the numbers a level file uses for it in yellow (909 4 is add ID model 909 4), and its words or the name it was given. kind: model, kit (or scenery), character, item, effect, texture, foliage (or plant), or another catalogue kind (chest, breakable, dig, world, music, movie: tiles of numbers and words). pack: a world (for model, kit, chest, breakable, dig, foliage and texture: that world's sheet) or a region (character); left out or all: every one. Takes a few seconds; no game window. Returns the image and {sheet: {of, pack, page, pages, entries, level_file, tiles: [{tile, numbers, name, key, box, picture}]}, width, height}.",
        schema: || {
            object(
                &[
                    ("kind", json!({"type": "string", "description": "model, kit, character, item, effect, texture, foliage, or another catalogue kind"})),
                    ("pack", json!({"type": ["integer", "string"], "description": "a world's number (a region's for character), or all (the default)"})),
                    ("page", json!({"type": "integer", "minimum": 1, "description": "the page, from 1 (the default)"})),
                    ("file", json!({"type": "string", "description": "keep the picture in this .png file (left out: not kept)"})),
                ],
                &["kind"],
            )
        },
        run: contact_sheet,
    },
    // Part 68: where things are (play/query.rs), for an AI that can't see the world it builds in.
    Tool {
        name: "world_query",
        description: "Ask where things are in a world, as you can't see it: before putting a piece somewhere, to see whether the hero can get from one place to another, or what a line of sight meets. Coordinates are the level file's (X and Z across, Y up; the hero's feet on the ground, his eyes 1.5 above). Each query is words (\"height 10 -20\"), a list of them ([\"height\", 10, -20]) or an object ({\"query\": \"line\", \"from\": [X, Y, Z], \"to\": [X, Y, Z]}):\n- height X Z: every floor at X Z from the top down, each a floor, water (wading or deep), deadly ground or nothing, with its slope and whether it is too steep to walk up. Example: height 10 -20\n- walk X Y Z X Y Z: whether the hero can walk from the first point to the second (the game's autopilot route search: walls, solids, steps up of at most 1.5, no deep water or deadly ground), with the distance, the straight distance and the route's points on the ground. Example: walk 0 0 0 40 0 25\n- free X Y Z SIZE [RADIUS]: the nearest spot within RADIUS (default 20) where a thing SIZE across stands on dry ground clear of walls, solids, the file's pieces and water. Example: free 12 0 8 3\n- near X Y Z R: everything within R, nearest first: the file's pieces (id, kind, name) and, in a world of the disc or one of yours on a disc world's land, the land's doors, chests, objects and characters. Example: near 0 0 0 30\n- line X Y Z X Y Z: whether the straight line is clear, else the first thing it meets (ground, wall, object, piece with its id, ...) and where. Example: line 0 1.5 0 30 1.5 0\nThe world is loaded once (some seconds) and kept for the next call until its level or land file changes, so ask many queries at once or call again freely. Returns one JSON object a line for each query, in order (one that can't be answered is {error, fix}), then {world, answered, errors, loaded} (loaded: whether this call loaded the world). The guide's \"Where things are\" section has every field.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number (one of yours, or a world of the disc)")),
                    ("queries", json!({"type": "array", "minItems": 1, "items": {"type": ["string", "array", "object"]}, "description": "the queries, each one item: words, a list of words and numbers, or an object"})),
                ],
                &["world", "queries"],
            )
        },
        run: world_query,
    },
    // Part 70: the live link to the game the user has open (`level_editor::live_link`), off until the user turns it
    // on in the editor (File > AI live link). Each says so when the game isn't open or the link is off.
    Tool {
        name: "live_state",
        description: "See the game the user has open now, through its live link (the user turns it on in the level editor: File > AI live link): the world open (world, name, user_world), whether the editor is open (editor) or a play-test runs (playtest), what is selected in the editor (selected: each {piece, kind, name, at, turn, size}, the main one first; a world's own placed things as {object} or {scenery}), where the editor's view is (camera: eye, looking (a unit direction) and at, the point it turns about) and where the hero is (hero). Use it first when working with the user in their editor, and when they say 'this' or 'the selected'. When the game isn't open or its link is off it says so: the other tools still work on the world files.",
        schema: || object(&[], &[]),
        run: live_state,
    },
    Tool {
        name: "live_picture",
        description: "A picture of the game's window as it is now, as the user sees it (the editor with its panels and view, or the play-test), through the live link. Returns the image and {world, editor, playtest, width, height}. Use it to see what the user sees, after live_select or live_play, or to check a change in the open editor (the editor reads a world's file again within a second of world_write).",
        schema: || object(&[], &[]),
        run: live_picture,
    },
    Tool {
        name: "live_select",
        description: "Select a piece in the user's open level editor, as a click on it in the Hierarchy does, and with frame: true frame the view on it (the editor's F), so the user sees it too. piece is its id (live_state and world_read give the ids); also selects more pieces with it; frame: true alone frames what is selected. The editor must be open, not a play-test (live_stop first). Returns the state as live_state gives it.",
        schema: || {
            object(
                &[
                    ("piece", json!({"type": "integer", "minimum": 0, "description": "the piece's id"})),
                    ("also", json!({"type": "array", "items": {"type": "integer", "minimum": 0}, "description": "more pieces selected with it"})),
                    ("frame", json!({"type": "boolean", "description": "frame the view on what is selected"})),
                ],
                &[],
            )
        },
        run: live_select,
    },
    Tool {
        name: "live_play",
        description: "Start a play-test in the user's open level editor while they watch, as the editor's Play buttons do: from where the hero stood (the default, Play), from: camera (Play here: the ground where the editor's view looks), point (an entry point piece's id: Play from this point), or at [x, y, z] with turn (the heading in degrees: 0 faces +z, 90 faces +x). The world plays as the editor has it (write it first with world_write; the editor reads the file again within a second). The play-test panel shows its watch and log on the screen. Returns the state once it runs (playtest true, hero). Then read flags, values and quest steps with live_read, look with live_picture, and stop with live_stop.",
        schema: || {
            object(
                &[
                    ("from", json!({"type": "string", "enum": ["hero", "camera"], "description": "hero (the default) or camera"})),
                    ("point", json!({"type": "integer", "minimum": 0, "description": "an entry point piece's id to start at"})),
                    ("at", json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "a spot [x, y, z] to start at (the hero stands on the ground there)"})),
                    ("turn", json!({"type": "number", "description": "the heading at the spot, in degrees (with at)"})),
                ],
                &[],
            )
        },
        run: live_play,
    },
    Tool {
        name: "live_stop",
        description: "Stop the play-test in the user's game and go back to the level editor, as the play-test panel's Editor button does (the view comes back where it was; what is selected is not kept). Returns the state as live_state gives it.",
        schema: || object(&[], &[]),
        run: live_stop,
    },
    Tool {
        name: "live_read",
        description: "Read the game's state in the user's open game, during a play-test or at any time: the story flags on (flags_on), each story flag asked for (flags: their numbers; answered in flags as number: true or false), those turned on and off since the play-test began (flags_changed: on, off), the values (values: name: number), the quests started with their step and its words (quests: name, step, done, objective), the hero (hero: at, hp, max, np), the play-test panel's watch lines (watch: timers, counters, spawners, games) and the end of its log (log: each event that ran, why, and its actions). Use it to check that an event, a quest step or a value worked while the world is played.",
        schema: || object(&[("flags", json!({"type": "array", "items": {"type": "integer", "minimum": 0, "maximum": 65535}, "description": "story flags' numbers to say on or off"}))], &[]),
        run: live_read,
    },
    // Part 76: words measured where the game shows them, with the disc's fonts and the app's own layout (text_fit.rs).
    Tool {
        name: "text_fit",
        description: "Measure words before you write them into a level: they are laid out with the game's own fonts and boxes, as the game draws them, and the answer says whether they fit where they are shown. where (default dialogue): dialogue (a say, text or conversation node: the box wraps at 410 pixels and shows at most 7 lines; with more its bottom runs off the screen), sign (read in the same box, 7 lines; its board shrinks the letters to fit), message (wraps at 448 pixels; the first 3 lines show and the rest is cut), journal (a quest's words, or a step as the journal shows it with the quest's about and rewards: wraps at 316 pixels; at most 18 lines show, fewer lower down the page, the rest is cut), title (a quest's name: one line, 320 pixels), prompt (a button prompt: one line, 72 pixels for l1 and l2, 185 for r1, r2, square and cross; button picks it, default square), choice (one of a question's two choices: one line, 168 pixels for circle, the first, and 149 for triangle, the second; button picks it, default circle), name (a speaker's name over the box: one line, 406 pixels), counter (a counter's label as the quest list shows it, LABEL: 99 / 99: 29 letters a line). Write the words as the level file has them (\\n a new line; each {NAME} is measured as 999). The box, message, prompts and signs show plain ASCII only (anything else shows as ?). Returns one JSON object: {where, fits, lines (as the game breaks them), widths (pixels), line_count, room, most_lines, pages, what_happens, empty, missing ([{char, shows, write}]: characters the font doesn't draw as written, and what to write instead)}, and when it doesn't fit too_long and either split (the words cut into pieces that each fit, at sentence ends where it can: put each in its own say, node or message) or shorten (a one-line place's words cut back to what fits); with speaker, speaker (the name measured as name); for a sign, board ({lines, letter_height}).",
        schema: || {
            object(
                &[
                    ("text", json!({"type": "string", "description": "the words, as the level file has them"})),
                    ("where", json!({"type": "string", "enum": ["dialogue", "prompt", "choice", "sign", "message", "journal", "title", "counter", "name"], "description": "where the game shows them (default dialogue)"})),
                    ("button", json!({"type": "string", "enum": ["l1", "l2", "r1", "r2", "square", "cross", "circle", "triangle"], "description": "a prompt's button (l1 to cross) or a choice's (circle or triangle)"})),
                    ("speaker", json!({"type": "string", "description": "the speaker's name, measured over the box too"})),
                ],
                &["text"],
            )
        },
        run: text_fit,
    },
    Tool {
        name: "fonts",
        description: "What each of the game's three fonts can draw, read from the disc: one JSON object a font, {font, used_for, line_height, draws (the plain letters and marks it has), lacks (those it hasn't: they draw nothing), latin1 (letters and marks past ASCII it has a glyph for), composites (the accented vowels the game builds from a vowel and an accent; this build doesn't draw them yet), icons ([{char, draws}])}. Font 0 is the dialogue box's, the speaker's name's, the message's and the signs'; in it @ # ^ ~ _ = $ are the Triangle, Circle, Cross, Square, SELECT and START buttons' icons and NeoPoints'. Font 1 is the prompts' and choices' (it has no ( ) / & # @ and more); font 2 the journal's. Look here before writing marks other than letters, digits and . , ! ? ' \" - : ; (text_fit's missing says the same for one text).",
        schema: || object(&[], &[]),
        run: fonts,
    },
    // Part 75: the player bot (`--level-playtest`, play/autopilot/playbot.rs).
    Tool {
        name: "playtest",
        description: "Play one of the user's worlds with a bot to see that a player can do what the world asks: the game runs headless at full speed (no window; ten minutes of game time takes about 10 to 40 seconds) from a new game's kit, the bot walking, talking (Square; a question's first answer), picking up, opening, pressing and fighting as a player would. Use it after writing a quest (and after solve says it can be finished) to check that its places can be walked to and its fights won. goals, each one string, worked in order: \"quest NAME\" or \"quest ID\" (finish the quest: the bot works out each step from the world's events and conversations), \"reach ID\" or \"reach X Y Z\", \"fight ID\" (a spawner's waves cleared, or an added character defeated), \"chests\", \"items\", \"talks\". The hero has no weapon unless give names one (give [98]: a Wooden Sword; potions such as 58 keep it alive). solve: true follows the solve tool's way through instead of its own plan. Returns one JSON object a line: with solve first {way (the steps handed on), left (steps the bot doesn't do), finished, steps}; what it did in order, {did (target, fight, talk, pickup, door, quest, chest, died, goal or way), tick, seconds, at [x, y, z], ...}; each time it got stuck, {stuck (no route, blocked, same spot, nothing to do, dead, no progress or out of time), why (what it was doing and why it couldn't, for nothing to do what the step waits for), at (where the hero stood), to (where it was going), goal, picture (a file)}; each goal {goal, reached, tick, seconds}; and last {world, goals, reached, ended (all goals reached, stuck, dead or out of time), ticks, seconds, deaths, fights, talks, pickups}. Then a picture from above each place it got stuck, the pieces' ids written on it.",
        schema: || {
            object(
                &[
                    ("world", world_prop("one of the user's worlds (91000 to 91999)")),
                    ("goals", json!({"type": "array", "items": {"type": "string"}, "description": "the goals, each one string: quest NAME, quest ID, reach ID, reach X Y Z, fight ID, chests, items or talks"})),
                    ("ticks", json!({"type": "integer", "minimum": 60, "description": "the most game time it has, 60 ticks a second (default 36000, ten minutes)"})),
                    ("give", json!({"type": "array", "items": {"type": "integer", "minimum": 0}, "description": "items the hero starts with besides the kit, by number (the catalog's items; a weapon is put in hand)"})),
                    ("solve", json!({"type": "boolean", "description": "follow the solve tool's way through for its quest goals instead of its own plan"})),
                ],
                &["world", "goals"],
            )
        },
        run: playtest,
    },
    // Part 77: fair fights and prices (`neopets_sim::level_balance`, `--level-balance`).
    Tool {
        name: "balance",
        description: "Are a world's fights fair and its prices payable, for what the hero is likely to have by then: each fight (a spawner's waves, placed enemies together by alarm group or nearness, a boss) judged by the game's own numbers (the enemies' health, defence and strikes against the hero's weapon, armour, health and healing items from the start, the worlds before it in the campaign and what lies about before the fight), each price against the NeoPoints there are to find by then, and each time trial against the player bot's own time through it (part 75: a headless run of the game for each trial with a finish point, some seconds each; bot: false skips them). Run it after adding or changing enemies, spawners, bosses, shops or prizes, and fix its warnings before playing; the model leaves out dodging, blocking and Mote powers, so only fights far beyond what the hero has warn. Give world (one of the user's worlds, its file as it is; judged in the campaign's order when the user's campaign holds it, else from a new game), or campaign: true for the campaign's worlds in order. Returns one JSON object a line: first {balance (the worlds), start (what the hero starts with), fights, warnings}; each fight {fight (spawner, enemy, group or boss), world, id, ids, what, kit (what he has then), health, heals, seconds (to defeat them), damage (he would take meanwhile), verdict (fair, hard, too strong, weak or not judged), why, enemies (the numbers it went by: each kind's health, defence, weight and strikes)}; each price {price, world, id, item, name, when (the point by which there are that many NeoPoints to find; null: never), money}; each trial {trial, world, limit, bot (the player bot's seconds from its gate to its finish; null: not judged, why says why), verdict, why}; each warning {finding (fight, weak, price, shop or trial), world, id (the piece to change), message, fix (what to write)}; and each note {note, world, id}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("campaign", json!({"type": "boolean", "description": "judge the user's campaign (the levels folder's campaign.txt), its worlds in order, instead of one world"})),
                    ("bot", json!({"type": "boolean", "description": "run the player bot through the time trials to judge their clocks (default true; false: the trials aren't judged)"})),
                ],
                &[],
            )
        },
        run: balance,
    },
    // Part 81: quests as outlines (quest_outline.rs, `--level-quest`).
    Tool {
        name: "quest_read",
        description: "Read one of a world's quests as an outline: its name, about and reward, who gives it (giver: what sets it off in needs, what is said in say and ask, actions in do and after), and its steps in order (each: text, marker, reward, needs: one of talk, pickup, defeat, cleared, reach or on, with if, bring, count and once; and what is said when it is done). The outline is what quest_write takes: change it and write it back. Lines of the quest's own that an outline can't say are in kept, as the file writes them; they are written back as they are. Pieces are named by id; from (not read back) gives the world, the quest's id, each part's piece ids, and each named piece's line and name. A quest across worlds (given in one world, its steps done in others: part 124): give campaign: true (the campaign's worlds) or worlds: [...] instead of world, and the outline is the whole quest, its home (the world whose level holds its quest line), the giver and each step with its world, and kept lines as {world, lines}; from then has by_world, each world's parts, kept pieces and refs. Read the guide's sections Quests as outlines and Quests across worlds (resources/read neopets://guide). Returns one JSON object: the outline.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number (or give campaign or worlds)")),
                    ("name", json!({"type": "string", "description": "the quest's name, exactly as its quest line has it"})),
                    ("campaign", json!({"type": "boolean", "description": "read the quest across the user's campaign's worlds (campaign.txt), as one outline"})),
                    ("worlds", json!({"type": "array", "items": {"type": "integer"}, "description": "read the quest across these worlds, as one outline"})),
                ],
                &["name"],
            )
        },
        run: quest_read,
    },
    Tool {
        name: "quest_write",
        description: "The preferred way to make or change a quest: write it as an outline, and it is compiled into the world's ordinary lines (its quest and steps, a talk with its nodes for each conversation, events for pickups, defeats, cleared waves, places reached and counts). outline is an object: {quest (its name), side, about, reward, at, make (pieces to make first, each part 67's add operation with a name: the outline names them by it; one of that name already there is used, not made again), giver {needs, speaker, say, ask, do, after}, steps [{text, marker, reward, needs {talk | pickup | defeat | cleared (+ wave) | reach (a piece or [x, y, z], + size) | on (any trigger's words) | if alone; if: [tests], bring: [[item, n]], count: a value to count pickups or defeats in, need, once}, speaker, say, ask, do, after}], kept}. A line said is \"words\" (the speaker's), [\"hero\" or \"none\" or a name, \"words\"], or {speaker, text, emote, hero, do}; a choice is {choice, say, ask, accept: true for the one that starts the quest or does the step}. Pieces are named by id or by their name in the Hierarchy. Writing over a quest of the same name replaces that quest's own lines (each part keeps its piece's id) and leaves the rest of the world alone. All or none: an outline with a mistake is refused with each {error, fix, part} and nothing is written. Only the user's worlds (91000 to 91999), unless allow_disc. Read the guide's section Quests as outlines first. Returns one JSON object a line: {outline, ok, world, written, replaced, id (the quest's), giver, steps [{step, id, counts}], made, reused, kept, removed, warnings, errors, finished (whether the solver finishes the world's quests), file, version}, then the solve tool's lines on the world as written. A quest across worlds (part 124; the guide's Quests across worlds): give campaign: true or worlds: [...] instead of world, and in the outline home (the world that holds the quest line; else the giver's), world on the giver, on each step and on each make (where its pieces are, its marker a piece there, named or by id), kept lines as {world, lines}. Its quest and step lines go in the home (a step done elsewhere says in WORLD), each talk and event in the world where it happens. All or none across the files: a mistake in any world's part is refused with {error, fix, part, world} and no file is written; else each file is written through a temporary file once all are ready, a version of each kept. Then {outline, ok, home, id, worlds, written, replaced, files [{world, file, written, version, giver, steps, made, reused, kept, removed, errors}], warnings, errors, finished}, and the solver's lines across the worlds (the campaign from its start, worlds from the first given).",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number (or give campaign or worlds)")),
                    ("outline", json!({"type": "object", "description": "the quest as an outline (quest_read gives one to start from; the guide's Quests as outlines has a full example, Quests across worlds one across worlds)"})),
                    ("allow_disc", json!({"type": "boolean", "description": "allow a world of the disc's file of changes"})),
                    ("campaign", json!({"type": "boolean", "description": "write the quest across the user's campaign's worlds (campaign.txt)"})),
                    ("worlds", json!({"type": "array", "items": {"type": "integer"}, "description": "write the quest across these worlds"})),
                ],
                &["outline"],
            )
        },
        run: quest_write,
    },
    // Part 74: where the hero can go (play/reach.rs).
    Tool {
        name: "world_reach",
        description: "Where the hero can go in a world, as you can't play it: which places he gets to from its start (and the points other worlds send him to) by walking, jumping (the game's running jump: 3.2 up, 14 across), climbing (ladders, climbing walls and ceilings, ledges, grab lines, Rope Gun anchors), riding movers and taking doors or go actions within the world; which pieces he has to get to but can't (items, characters he talks to or fights, chests, dig sites, doors, event areas he walks into, bosses, breakables and spawners the story waits on), each with why and a fix (\"lower piece 10 to the ground at X Y Z, or give him a way up...\", \"join it to where he goes (a bridge... from X Y Z)...\"); and places he falls into and can't get back out of. Use it after building or moving things, before solve (solve and check use the same map: a quest step waiting on a piece out of reach says so). The world is loaded once (some seconds) and kept until its files change. With picture (or file or box), also a picture from straight above (the game run hidden, about a minute) with picture_grid's grid: green where he gets to, red ground he can stand on but can't get to, orange where he can't get back out, red rings on the pieces out of reach. Returns {reach: WORLD, from: [{name, at}], places, area, bounds, jump: {height, distance}, ways: {walk, drop, jump, climb, ride, door, rope}, pieces, reached: [ids], unreached: [ids], traps}, then one {problem: \"unreached\", id, kind, need, at, message, fix, to, nearest, distance} for each piece he can't get to (to: where to move it) and one {problem: \"trap\", at, area, box, in: {way, from, to}, pieces, message, fix} for each trap; with a picture, the image and its JSON line (kind reach, the grid's mapping, unreached: [{id, at, px}]).",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number (one of yours, or a world of the disc)")),
                    ("picture", json!({"type": "boolean", "description": "also take the picture (about a minute)"})),
                    ("box", json!({"type": "array", "items": {"type": "number"}, "minItems": 4, "maxItems": 4, "description": "the picture's x0, z0, x1, z1 (left out: round the level's pieces)"})),
                    ("file", json!({"type": "string", "description": "keep the picture in this .png file (left out: not kept)"})),
                    ("show", json!({"type": "boolean", "description": "show the game's window while the picture is taken"})),
                ],
                &["world"],
            )
        },
        run: world_reach,
    },
    // Part 79: put it by something (play/place.rs, neopets_sim::level_place), a dry run of world_change's places.
    Tool {
        name: "world_place",
        description: "Where a piece would go if you put it by something instead of by coordinates, without changing the world (a dry run: world_change with the same operations writes it). Each operation is world_change's add, move or turn with \"place\": {\"near\": ID or [x, y, z] or \"start\", \"side\": \"front\" (its own front: the way its turn faces), \"behind\", \"left\", \"right\" or \"top\", \"gap\": between their sides (default 1)}; {\"wall\": true (the nearest wall to where it is) or [x, y, z], \"reach\": how far to look (default 20)}: its back against the wall, facing out; {\"ring\": N, \"round\": ID or [x, y, z] or \"start\", \"radius\": R, \"angle\": the first's direction in degrees (0 is +z, 90 is +x)}: an add makes N of it; {\"along\": a path's id or [[x, y, z], ...], \"every\": N, \"from\": D, \"count\": N, \"side\": \"left\" or \"right\" (beside it, else on it)}: an add makes one every N units; {\"at\": [x, y, z]}; or no where at all (where it is). Any of them may add \"facing\": a piece's id, [x, y, z], \"start\" (the hero's start), \"out\" or \"in\" (away from or toward what it is put by: the ring's middle, the piece, the wall, the path), \"along\" or \"back\" (the way a path or ring runs), \"same\" (as the piece it is by); \"within\": how far it may be moved (default 20); \"strict\": true to refuse a spot that isn't free; \"index\": which of a ring's or path's spots a move takes. A thing that stands (a character, an item, a model, a chest, a lamp, ...) is set on the ground there, on dry ground that is level enough, clear of walls, solids and the other pieces (sizes from the level and the catalogue); when the spot asked for isn't, it goes to the nearest one that is and says so (moved: asked, distance, why), and whether the hero can get to it is said (reaches: false comes with a warning; the same map world_reach makes). An object without \"op\" is an add when it has kind or line, else a move of its id. The world and its map are made once (some seconds) and kept, as for world_query and world_reach. Returns world_change's answers, each operation's with placed: [{id, at, turn, facing, against, on, moved, reaches}] (ids when it made several), each \"written\": false, then {summary, ok, dry: true}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("ops", json!({"anyOf": [{"type": "object"}, {"type": "array", "items": {"type": "object"}}], "description": "one operation with place ({\"op\": \"add\", \"kind\": \"lamp\", \"place\": {\"ring\": 8, \"round\": 3, \"radius\": 6, \"facing\": \"out\"}}), or a list of them tried in order, all or none"})),
                    ("allow_disc", json!({"type": "boolean", "description": "allow a world of the disc's file of changes"})),
                ],
                &["world", "ops"],
            )
        },
        run: world_place,
    },
    // Part 78: the level report (level_report.rs, `--level-report`) and the tests kept with a world (world_tests.rs,
    // `--level-test`).
    Tool {
        name: "report",
        description: "One report of a world (or of the user's campaign's worlds) that brings together what the other tools find, each run once: its pieces by kind, its quests and their steps (with how far the solver gets in each), the story flags and values it sets, tests and shows (with the game's own words for a story flag and the user's notes), check's problems (each with from: file, walk, text, solve or balance), the text that doesn't fit, solve's answer, balance's verdicts (the player bot through the time trials unless bot: false), where the hero can go (world_reach's map: the pieces he can't get to and the places that trap him, each with its fix; check and solve are given it too), a grid picture and world_reach's picture from above (picture: false skips them; a minute or so) and the tests the world keeps (tests: true runs them, as world_test does). Use it to see a world whole before and after a round of changes. It is written as a Markdown file for people and a JSON file beside it (in the levels folder's reports folder, or out). Give world, or campaign: true. Returns one JSON object a line: first {report (the worlds), of (world or campaign), name, summary {pieces, quests, errors, warnings, text_warnings, finished, solver_findings, fights (how many by verdict), balance_warnings, unreached, traps, tests, tests_passed, tests_failed}, markdown, json, pictures (files)}; then each section {section, ...}: for each world world {world, name, file, base, start, summary}, pieces {count, kinds {kind: n}, pieces [{id, kind, name, at}]}, quests {quests [{id, name, side, about, reward, steps [{step, text, marker, reward}], started, done, reached}]}, flags {flags [{flag, uses, set, cleared, tested, game, note, meaning}], values [{value, uses, set, tested, shown, note, meaning}]}, check {errors, warnings, summary, notes, problems [check's, + from: file, walk, text, reach, solve or balance]}, text {warnings}, reach {checked, from, places, area, ways, pieces, reached, unreached, traps, problems [world_reach's unreached and trap lines], picture {file, width, height, grid, unreached}} (checked: false and why when the world couldn't be loaded), picture {world, file, width, height, grid, pieces} (as the picture tool's grid view), tests {file, kept, tests, unreadable, ran, passed, failed, results}; then solve {solve, start, finished, goals, states, most, bound, way, quests, findings, notes} and balance {worlds, start, fights, prices, trials, findings, notes} for them all. Then each world's grid picture and its picture of where the hero can go.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("campaign", json!({"type": "boolean", "description": "report the user's campaign (the levels folder's campaign.txt), its worlds in order, instead of one world"})),
                    ("bot", json!({"type": "boolean", "description": "run the player bot through the time trials (default true)"})),
                    ("picture", json!({"type": "boolean", "description": "take a grid picture and a picture of where the hero can go of each world (default true; a minute or so each)"})),
                    ("tests", json!({"type": "boolean", "description": "run the tests the world keeps (default false: they are listed)"})),
                    ("out", json!({"type": "string", "description": "the folder to write the report's files in (default the levels folder's reports folder)"})),
                ],
                &[],
            )
        },
        run: report,
    },
    Tool {
        name: "world_test",
        description: "Run the tests a world keeps beside its level file (WORLD.tests.txt in the levels folder), each answered pass or fail with what happened; with text, write the tests file first (refused, and nothing written, when a line can't be read). Keep a test for each thing a world must go on doing, and run them after every round of changes: they say at once what a change broke. The file: its first line `neo-rs tests 1`, then a test a line (# lines are notes), what to run, =>, and what should come of it, a name in quotes and a colon first if wanted: `playtest GOAL... [give ID...] [ticks N] [solve] => reached [within SECONDS] | not reached | stuck [WHY]` (the playtest tool's bot, headless; goals as playtest's, a quest's name in quotes), `solve [most N] => finished | not finished | quest \"NAME\" done | not done | started | not started | finding KIND | no finding KIND | no findings` (the solve tool), `script STEP; STEP; ... => TEST [and TEST...]` (the game run hidden with the world open: run_script's commands, play first to play it, then the level's tests as an event's if has them, such as flag 300 on and value gongs >= 3, looked at), `check => no errors | no warnings` (the check tool), `reach => everything | ID... | not ID... | no traps` (world_reach: he gets to every piece he has to, to these pieces, to none of them, or nothing traps him). Read the guide's section Tests kept with a world. Returns one JSON object a line: with text first {written (the file), tests, unreadable}; then each test {line, test, name, kind, expect, pass, got (what happened in words), seconds, ...: a playtest's ended, reached, goals, game_seconds, stuck; a solve's finished, findings; a script's holds [{test, holds, now}], exit; a check's errors, warnings; a reach's reached, unreached, traps}, a line that can't be read {line, test, pass: false, error, fix}; and last {world, file, tests, passed, failed, unreadable, seconds}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("text", json!({"type": "string", "description": "the tests file's whole text to write first (its first line neo-rs tests 1)"})),
                    ("run", json!({"type": "boolean", "description": "run the tests (default true; false with text only writes them)"})),
                ],
                &["world"],
            )
        },
        run: world_test,
    },
    // Part 80: templates (templates.rs, `--level-templates`, `--level-make`).
    Tool {
        name: "template_list",
        description: "List the templates: ready-made sets of pieces with blanks to fill in (a fetch quest, an escort, an arena of waves, a shop with its keeper, a village square, a time trial, a treasure hunt, a locked door with its key, and any the user or an AI wrote). Use it before template_make to see each template's blanks. Returns one JSON object a line: {template (its name), file, about (what it makes), blanks: [{name, type (whole, number, text, piece, or a catalogue kind: character, item, model, chest, effect, music, world, ...), needed (true: no default, it must be given), default, min, max, piece (the template's own piece id that a piece already in the world may stand in for), about}]}; a template that can't be read is {template, file, error, fix, line}.",
        schema: || object(&[], &[]),
        run: template_list,
    },
    Tool {
        name: "template_make",
        description: "Fill in a template (template_list lists them) and put it into a world: the quickest way to add a whole working quest, fight, shop or place. Its pieces go about the point at (the template's 0 0 0), turned by turn degrees, with new ids (the world's next free ones); values gives the blanks (by name; a blank left out takes its default): a number, words, a catalogue thing's numbers (\"914 0\" or [914, 0]) or its name (the catalogue's or the user's own, part 71), or a piece already in the world by its id or Hierarchy name (\"piece 12\", or a name) for a blank that may stand in for one of the template's pieces (that piece isn't made, the template's lines name the world's). All or none: a missing blank, a value of the wrong type, a name that names nothing or two things, or a line the level checker refuses is answered with each {error, fix, blank, line} and nothing is written. Only the user's worlds (91000 to 91999), unless allow_disc. Read the guide's section Templates. Returns one JSON object a line: {template, ok, world, written, at, turn, ids (the new pieces), made [{id, piece (its id in the template), kind, name}], stand_ins [{piece, id, blank}], blanks {name: value as filled in}, warnings, errors (the world's error count after it), finished (whether the solver finishes the world's quests), file, version}, then the solve tool's lines on the world as written. A quest across worlds (part 125: a template template_list marks outline: true, such as errand, gather, favours, opening and reply, shaped as the game's own quests are): give campaign: true (the user's campaign's worlds) or worlds: [...] instead of world and at; its outline is filled in (its world blanks name the worlds each part is in) and written over those worlds as quest_write writes one, all or none across the files, and the answer is {template, ok, worlds, outline (the quest's name), home, blanks, written, errors, finished (the solver finishes this quest), all_finished (one way finishes every quest of the worlds; with several that search may stop at its bound)}, then quest_write's lines (its files and the solver's lines across the worlds); refused, quest_write's refusals {error, fix, part, world} or the template's {error, fix, blank, line}, then {template, ok: false, worlds, written: false}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number (a template of pieces)")),
                    ("campaign", json!({"type": "boolean", "description": "a quest across worlds (an outline template): written over the user's campaign's worlds"})),
                    ("worlds", json!({"type": "array", "items": {"type": "integer"}, "description": "a quest across worlds (an outline template): written over these worlds (the first holds the quest's line unless the outline says)"})),
                    ("template", json!({"type": "string", "description": "the template's name, as template_list gives it"})),
                    ("at", json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "[x, y, z]: where the template's 0 0 0 goes (world_query's height gives the ground's y)"})),
                    ("turn", json!({"type": "number", "description": "degrees the template is turned about the up axis (0 when left out)"})),
                    ("values", json!({"type": "object", "description": "the blanks' values by name: {\"giver\": \"Lucy\", \"count\": 4, \"item\": [153]}", "additionalProperties": {"type": ["string", "number", "array"]}})),
                    ("allow_disc", json!({"type": "boolean", "description": "allow a world of the disc's file of changes"})),
                ],
                &["template"],
            )
        },
        run: template_make,
    },
    // Part 84: the story notes (story_notes.rs, `--level-notes`).
    Tool {
        name: "notes_read",
        description: "Read the story notes before writing a world's quests, characters or lines, so that they fit the rest of the user's story: the notes of the user's campaign (campaign: true), or of a world (the campaign's notes when the campaign holds it, else the world's own). Returns one JSON object: {notes (campaign or the world), of (campaign or world), file, exists (false: there are none yet, and what follows is empty), worlds (the worlds they are about), title, story (the story so far, free text), places [{world, name, line}], characters [{name, line, who, talks, knows, lives}] (each with their sheet: who they are, how they talk, what they know, the world they live in), flags [{flag, meaning}], values [{value, meaning}], style (how names and lines are written), sections [{heading, text}] (the user's own), unreadable [{line, text, why, fix}] (lines of the file that couldn't be read), unnoted {flags, values} (what the worlds' levels use that the notes give no meaning: add them with notes_write)}.",
        schema: || object(&[("world", world_prop("a world's number: the notes it is in")), ("campaign", json!({"type": "boolean", "description": "the user's campaign's notes"}))], &[]),
        run: notes_read,
    },
    Tool {
        name: "notes_write",
        description: "Add to or change the story notes after writing: a story flag's or value's meaning for each one the world now sets or tests (check warns of a flag set or tested with no meaning, once there are notes), a character and their line, a world's line among the places, a paragraph added to the story so far, the style. changes is a list, all made or none (the first refused is said, with its index as change): each {\"story\": TEXT, \"add\": true} (add false or left out: the story so far replaced), {\"style\": TEXT, \"add\": true}, {\"title\": TEXT}, {\"place\": WORLD, \"line\": TEXT}, {\"character\": NAME, \"line\": TEXT} (and their sheet's \"who\", \"talks\", \"knows\": TEXT and \"lives\": WORLD, any of them), {\"character\": NAME, \"remove\": true}, {\"flag\": N, \"meaning\": TEXT}, {\"value\": NAME, \"meaning\": TEXT}, {\"section\": HEADING, \"text\": TEXT} (a section of the user's own), or one string of --level-notes' words (\"set flag 300 the sword is mended\"); an empty text, or remove: true, takes an entry away. Or text: the whole file at once (Markdown; notes_read's fields are its sections). The file is made when there is none. Give world or campaign: true as notes_read does. Returns {notes, ok, file, written (false: nothing changed), made, done (what each change did)} then the notes as notes_read gives them; refused: {error, fix, change} and {ok: false}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("a world's number: the notes it is in")),
                    ("campaign", json!({"type": "boolean", "description": "the user's campaign's notes"})),
                    ("changes", json!({"type": "array", "description": "the changes, in order, all or none", "items": {"type": ["object", "string"]}})),
                    ("text", json!({"type": "string", "description": "instead of changes: the notes file's whole text"})),
                ],
                &[],
            )
        },
        run: notes_write,
    },
    // Part 82: characters with a voice (talk_outline.rs, `--level-talk`).
    Tool {
        name: "talk_read",
        description: "Read a character's conversation back as an outline (the same JSON talk_write takes: change it and write it back), with the character's sheet from the story notes (who they are, how they talk, what they know, where they live) when the notes have one. character is the character's id or name in the Hierarchy, \"talk ID\", or \"town NAME\" for a disc world's townsfolk. Returns one JSON object a line, one for each of the character's talks: {talk (the character), id, if, once, at, speaker, say, ask, go, do, parts, from: {world, id, nodes, character: {id, name}}, sheet: {name, line, who, talks, knows, lives}}; or {error, fix}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("character", json!({"type": "string", "description": "the character: its id or Hierarchy name, \"talk ID\", or \"town NAME\""})),
                ],
                &["world", "character"],
            )
        },
        run: talk_read,
    },
    Tool {
        name: "talk_write",
        description: "The preferred way to give a character something to say: write the conversation as an outline, and it is compiled into the world's talk and its nodes. outline is an object: {talk (the character: its id or Hierarchy name, or \"town NAME\"), id (a talk to write over; left out: the character's talk with the same if, else a new one), if [tests], once (true, or \"ever\"), at [x, y, z] (where the hero talks from; left out: before the character), speaker (the name over the box; left out: the character's), say [lines], ask [choices], go (a part's name, or \"end\"), do [effects], parts [{part (a name), say, ask, go, do}], split}. A line is \"words\" (the speaker's), [\"hero\" or \"none\" or a name, \"words\"], or {speaker, text, emote, hero, do}; a choice is {choice (its words), say, ask, go, do}: two choices are the game's question (Circle, Triangle), three or four a list under the last line. An effect is {\"flag\": N} (or \"on\": false), {\"set\": NAME, \"to\": N}, {\"add\": NAME, \"by\": N}, {\"give\": ITEM, \"count\": N}, {\"take\": ITEM}, {\"money\": N}, {\"quest\": NAME} (starts it), {\"quest\": NAME, \"step\": N|\"next\"}, {\"quest\": NAME, \"done\": true}, or an action as the file writes it. Every line is measured as the game draws it: a line too long for the dialogue box is refused with its pieces that fit as the fix (or split into them with split: true), a choice or a name too long with what fits. All or none: an outline with a mistake is refused with each {error, fix, part, line} and nothing is written. Only the user's worlds (91000 to 91999), unless allow_disc. Read the guide's section Characters with a voice first. Returns {talk (its id), ok, world, written (false: it was already so), replaced, nodes, parts [{part, node}], split [{part, line, into}], warnings, errors (the world's error count after it), file, version}; refused: each {error, fix, part, line}, then {talk, ok: false, world, written: false}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("outline", json!({"type": "object", "description": "the conversation as an outline (talk_read gives one to start from; the guide's Characters with a voice has a full example)"})),
                    ("allow_disc", json!({"type": "boolean", "description": "allow a world of the disc's file of changes"})),
                ],
                &["world", "outline"],
            )
        },
        run: talk_write,
    },
    // Part 83: laying out a place in big steps (play/layout.rs, neopets_sim::level_layout, `--level-layout`).
    Tool {
        name: "world_layout",
        description: "Lay out a place in one of the user's worlds in a few big steps instead of piece by piece, all or none: each step's pieces go in through world_change's operations (each checked) on the world as the steps before left it, and nothing is written unless every step goes in. steps is a list, each {\"step\": ...}: ground {describe: words from a small fixed vocabulary, a comma between shapes (\"valley north-south, river in it, hills east\"; shapes valley, hill, hills, ridge, plateau, river, lake, flat; a line runs north-south, east-west, northeast-southwest or northwest-southeast; where: north, south, east, west, the corners, middle, \"in it\" (in the shape before), \"at X Z\"; small, medium, large; low, high; deep, shallow; width, radius, length, height, depth N), or shapes: [{shape, run, where, at [x, z], size, count, width, radius, length, height, depth, deep}]; area [x0, z0, x1, z1] (default -150 -150 150 150; north is -z, east +x), cell (1, 2, 4 or 8), base (the ground's height elsewhere, 0), keep (add to the heights there are), names (the rivers' and lakes' names)}: the world's sculpted ground made by the guide's rules, a sheet of water in each river and lake (deep water kills: a river is waded unless deep), the hero's start set on the new ground. Lay the ground first. sketch {grid: rows of characters, the first row the north ('-' a street east-west, '|' north-south, '+' a crossing, '#' a room, 'D' its door, 'P' a plot, '.' open), cell (units a character, 4), at [x, z] (the grid's middle); or rooms [{at [x, z], size [w, d] or rect [x0, z0, x1, z1], door: a side}], streets [{points [[x, z], ...], width, look}], plots: [{at, size, facing}] or a rule along the streets {size [w, d], gap, every, side: both, left or right, most}; street {look, width}; kit: a disc world's number (its building kit's wall, floor and roof, --level-catalog kits) or {pack, wall, floor, roof}; roof: true; mark: paint (each plot painted) or point; level: false to leave sculpted ground under rooms and plots as it is}: rooms of kit walls (a door gap on the side nearest a street) and a floor, each with a point outside its door named \"Room N\"; streets as paths named \"Street N\"; plots for houses facing their streets, each with a point at its middle named \"Plot N\". path {from, to, via [...]: each [x, z], [x, y, z], a piece's id, \"start\" or a piece's name (\"Plot 2\", \"Room 1\"); width (2), look (dirt, gravel, sand, stone, cobbles, planks, grass, snow), name, step (the grid it is found on, 1)}: a path on the ground round walls, solids, deep water and steep ground, kept half its width clear of them (tight: true when only a way the hero fits along was found), gentle and dry ground taken first. scatter {thing: an add operation's keys without its place ({\"kind\": \"lamp\"}, {\"kind\": \"scenery\", \"scenery\": [PACK, TREE, LEAF, PIECE], \"solid\": \"box\"}, {\"kind\": \"model\", \"model\": [PACK, OBJECT]}, or foliage {\"kind\": \"plants\", \"world\": PACK, \"key\": KEY}: one plants piece), count, area [x0, z0, x1, z1] or {round [x, z], radius}, seed (the same seed and rules give the same places), apart (least distance between them; default its size), size (its footprint, 1), paths (off (default) or any), path_gap, water {near: D} or {away: D}, slope (steepest degrees), near / away [[a piece's id, a name or [x, z], distance], ...], turn (\"random\" or a yaw), scale [least, most], lift (height over the ground; a lamp's light 3), tries, keep_out (false: also in the layout's rooms and plots)}: as many as keep to the rules, each where a thing stands (dry, level enough, clear). Read the guide's section Laying out a place. Returns one JSON object a line: each step's {step, kind, ok, ids, ...} (ground: cell, area, shapes as worked out, water [{id, name, at, size, turn, deep}], lowest, highest, start; sketch: rooms [{room, rect, door, door_at, y, ids}], streets [{street, id, from, to, width, length}], plots [{plot, id, ground, at, size, facing, street}], levelled; path: id, points, ends [from, to], length, steepest, wading, tight, moved; scatter: placed, asked, tried, refused {rule: n}, at [...]), then {summary, ok, world, steps, written, dry, file, land, version, ids, errors, warnings, plots [{plot, id, at, reached}] (part 74: whether the hero gets to each plot from his start), unreached_plots}; a step that fails is {error, fix, step, op}. dry: true tries it without writing. Some seconds (the world is loaded; the reach of the plots is worked out).",
        schema: || {
            object(
                &[
                    ("world", world_prop("one of the user's worlds (91000 to 91999)")),
                    ("steps", json!({"anyOf": [{"type": "object"}, {"type": "array", "items": {"type": "object"}}], "description": "the steps in order: [{\"step\": \"ground\", \"describe\": \"valley north-south, river in it, hills east\"}, {\"step\": \"sketch\", \"grid\": [...], \"kit\": 684}, {\"step\": \"path\", \"from\": \"Plot 1\", \"to\": \"Plot 4\"}, {\"step\": \"scatter\", \"thing\": {\"kind\": \"lamp\"}, \"count\": 8, \"area\": [-40, -40, 40, 40], \"apart\": 10}]"})),
                    ("dry", json!({"type": "boolean", "description": "try it without writing anything"})),
                    ("reach", json!({"type": "boolean", "description": "whether to work out if the hero gets to each plot (default: when plots are made)"})),
                ],
                &["world", "steps"],
            )
        },
        run: world_layout,
    },
    // Part 104: houses you can enter (level_interior.rs, neopets_sim::level_house, `--level-interior`).
    Tool {
        name: "world_interior",
        description: "Make an interior for a house's door in one of the user's worlds, linked both ways, all or none: a new world of the user's with the interior line (entered through the door as the game enters its interiors: an 18-frame fade to black, the hero held, the interior camera inside, an 18-frame fade-in; leaving by its door out brings him back out in front of the door he went in by, facing away), its walls of a building kit's walls in rows up to its ceiling, its floor and a ceiling of the kit's floor, a dim warm ambient and warm lamps under the ceiling, the door out (exit) in a gap of its front wall with an invisible wall behind, and a point named Entry 5 inside facing in (its start). The outside door is sent to Entry, and a point 5 out from the door on the side away from the house (\"Back from NAME\") is added for the door out. The size is size [width along the door, depth, height] when given, else like's (a game interior measured from its scenery), else the house's (the floor or model behind the door, measured with the catalogue's sizes), else 16 x 12 x 8; held to 6..80 across and 7..16 high. The kit is kit's (a disc world with a kit, --level-catalog kits), else like's, else the catalogue's first. like also takes the game interior's light and haze. into sends the door to an interior made already (its point named Entry) instead: several doors, even of different worlds, may share one interior, and each comes back out at its own door. Read the guide's section Houses you can enter. Returns one JSON object: {ok, outside, door, interior, made, entry, way_out, back, back_at, size, size_from (size, like, house or default), house {id, width, depth, height} or null, kit, like, light, haze, lamps, pieces, dry, written, files, version (the outside's version kept), errors, warnings, notes}; with into: {ok, outside, door, interior, made: false, entry, ...}. dry: true says what it would make without writing.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the outside world, one of the user's (91000 to 91999), with the house's door")),
                    ("door", json!({"type": "integer", "description": "the id of the door piece the house is entered by (door ID go ... at X Y Z turn YAW 0 0 size 3 4 1; where it goes now is replaced)"})),
                    ("like", json!({"type": "integer", "description": "a game interior (a disc world, --level-catalog world) whose size, light, haze and kit it takes"})),
                    ("size", json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "[width along the door, depth, height]"})),
                    ("kit", json!({"type": "integer", "description": "the disc world whose building kit it is built of (--level-catalog kits)"})),
                    ("into", world_prop("an interior made already to send the door into, instead of making one")),
                    ("name", json!({"type": "string", "description": "the interior's name"})),
                    ("dry", json!({"type": "boolean", "description": "say what it would make without writing anything"})),
                ],
                &["world", "door"],
            )
        },
        run: world_interior,
    },
    // Part 85: changes to look at first (proposal.rs, `--level-op WORLD FILE --propose`, `--level-proposal`).
    Tool {
        name: "world_propose",
        description: "Propose changes to a world instead of making them: world_change's operations (the same ops, places included) checked as a dry run and kept beside the level as a proposal (WORLD.proposal.json), nothing written into it. The user sees the proposal over the world in the level editor (new pieces see-through in green, changed ones outlined in orange with a moved one's old place faint, removed ones crossed out in red) and accepts or rejects each change in its Proposal panel; what is accepted is written as one batch (one undo step), what is rejected dropped. Use it for changes the user should look at first: a big round of changes, ones you aren't sure of, or when asked to. Each operation is one change; a change that needs another (a talk on a character another change adds, a node on a new talk) is accepted with it, and rejecting one rejects the changes that need it. A new proposal replaces the one waiting. With the live link on (live_state) the open editor shows it at once, else when it next looks (at most a moment). There is no tool to accept: the user decides; proposal_read says what is still waiting and the world's file what went in. Returns world_change's answers for each operation (each \"written\": false) with its change: {change (its number), what (in words), adds, changes, removes (piece ids), settings (it changes the world's settings), needs [{change, why}], ops (what accepting it writes)}, then {summary, ok, written: false, proposed, proposal (its file), changes, replaced (how many changes the proposal it replaced had), shown (whether the editor shows it now; null without the live link), errors, warnings}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("the world's number")),
                    ("ops", json!({"anyOf": [{"type": "object"}, {"type": "array", "items": {"type": "object"}}], "description": "one operation, or a list of them, as world_change takes them: each one change of the proposal"})),
                    ("about", json!({"type": "string", "description": "what the changes are for, in a few words, shown above them"})),
                    ("allow_disc", json!({"type": "boolean", "description": "allow a world of the disc's file of changes"})),
                ],
                &["world", "ops"],
            )
        },
        run: world_propose,
    },
    Tool {
        name: "proposal_read",
        description: "The proposal waiting for a world (world_propose made it; the user accepts or rejects its changes in the editor): what is still waiting. Returns one JSON object a line: {world, proposal (its file, or null when none is waiting), by, about, made (seconds since 1970), changes (how many)}, then each change {change, what, adds, changes, removes, settings, needs [{change, why}], asked (the operation as given), ops (what accepting it writes), lines (its pieces' lines as they would be)}.",
        schema: || object(&[("world", world_prop("the world's number"))], &["world"]),
        run: proposal_read,
    },
    Tool {
        name: "proposal_clear",
        description: "Take back the proposal waiting for a world (world_propose's) whole: none of its changes go in, its file is removed and the editor stops showing it. Returns {world, cleared (how many changes it had)}.",
        schema: || object(&[("world", world_prop("the world's number"))], &["world"]),
        run: proposal_clear,
    },
    // Part 102: an editable copy of a world of the game (script_info.rs, `--level-copy`, `--level-script-info`).
    Tool {
        name: "world_copy",
        description: "Make a new world of the user's that is an editable copy of a world of the disc: the world's land with its own level script kept (base PACK script), so its characters talk, its doors open and its story events and flags run as in the game, and the user's pieces and events run beside them. land: the world of the disc (catalog world; 1023 is Meridell Village). world: the new world's number (left out: the first free). import: bring the land's own characters standing there in as pieces that stand in for them (moved, renamed or taken out by the user, the script still drives them by their entity, as own) and its entries as points; the game runs hidden for about 20 seconds. Without import it is written at once (no window). Then script_info lists the script, its file's script trigger N off and script character REGION RECORD off lines switch parts of it off, and check warns where the user's changes and the script clash. Returns {world, land, name, file, kept, pieces, characters, points}.",
        schema: || {
            object(
                &[
                    ("land", world_prop("the world of the disc to copy (catalog world)")),
                    ("world", world_prop("the new world's number (91000 and up; left out: the first free)")),
                    ("import", json!({"type": "boolean", "description": "bring the land's characters in as pieces that stand in for them (the game runs hidden)"})),
                    ("show", json!({"type": "boolean", "description": "show the game's window while it runs (with import)"})),
                ],
                &["land"],
            )
        },
        run: world_copy,
    },
    Tool {
        name: "script_info",
        description: "What a world of the game's own level script does, for an editable copy of it (world_copy) or a world of the disc itself: found by running the script with many sets of story flags (what a flag set only in a state those don't make isn't listed). world: one of the user's worlds on a disc world's land (what of the script it keeps, switches off and stands in for is said) or a world of the disc. Takes a few seconds; no window. Returns one JSON object a line: {world, land, area, kept, samples, triggers, characters, objects, flags, doors, found}, then each trigger {trigger, routine, at, shape, size, does (in words), reads, sets, clears (story flags), characters (entity ids), objects, lines [{line, speaker, text}], scene, hero_to, off}, each door and other hook {door|hook, does, reads, sets, clears, characters, objects, lines, scene}, each character {character (its entity), region, record, name, at, talk (its talk routine), says (lines), used_by [{by, how}], off, taken_by (the piece that stands in for it)}, each placed object it acts on {object, at, used_by, hidden, moved}, each story flag {flag, read_by, set_by, cleared_by}.",
        schema: || object(&[("world", world_prop("one of the user's worlds on a disc world's land, or a world of the disc"))], &["world"]),
        run: script_info,
    },
    // Part 126: dressed like the game (play/style.rs, neopets_sim::level_style, `--level-style`, `--level-dress`,
    // `--level-looks`).
    Tool {
        name: "world_style",
        description: "How a world of the disc is dressed, measured from the user's disc (this build's own measure, not the game's): the things it stands about its ground (its foliage, placed objects and the pieces of its scene that stand on the ground, and its point lights), each kind with how many there are on each 1000 square units of open ground within 10 of its things (its dressed part), how far each stands from the next of its kind (least, quarter, middle, three_quarters, most, mean; even: their spread over their mean), spread (the mean nearest distance over a random scatter's: under 0.7 in clumps, over 1.4 evenly spaced) and its clumps, what they stand by (shares: path, wall, water, open), the slope under them, how they are turned (along a path, square to a wall, square to the world, random; for placed objects) and how high they stand over the ground (lift: a light's height); its buildings (the ground its walls close in) and their doors, what stands round them (in groups by their doors, at their corners, along their walls) and its fences in runs. Kept beside the levels once measured (styles/PACK.txt); again: true measures it again. picture: true (or file) measures it again and returns the grid picture from above of the 120 by 120 square round its thickest dressing (or of area), its buildings framed red, their doors blue, its fence runs yellow and each thing a dot of its class's colour (the game runs hidden, about 15 to 30 seconds). Read the guide's section Dressed like the game. Returns one JSON object a line: {style: PACK, world (its name), area, box, paths, path_length, dressing_apart, left_out, thickest}, a line for each class {class: tree, plant, grass, light, fence, rock or prop, count, kinds, per_1000, apart, spread, spread_words, clumps, stands}, a line for each kind kept (the six of each class there are most of) {thing: its add operation's keys, name, class, count, per_1000, size, apart, spread, spread_words, clumps {count, mean, radius, alone}, stands {path, wall, water, open}, slope [middle, most], turn, turned, lift, long}, then {buildings: {count, size [long, short], apart, doors}}, {groups: {buildings, outline, door, corner, wall, size, single, same, gap, kinds [[kind, n], ...]}}, {fences: {runs, pieces, step, alone, house, path}}, then {summary, ok, style, classes, kinds, kept, file; with a picture picture, picture_file, grid}. A few seconds the first time (the world is loaded and read); at once after.",
        schema: || {
            object(
                &[
                    ("world", world_prop("a disc world's pack (Meridell Village is 1023; catalog kind world lists them)")),
                    ("again", json!({"type": "boolean", "description": "measure it again instead of using the kept measurement"})),
                    ("picture", json!({"type": "boolean", "description": "measure it again and return the grid picture round its thickest dressing, its buildings, doors, fence runs and things marked"})),
                    ("file", json!({"type": "string", "description": "a .png to keep that picture in"})),
                    ("area", json!({"type": "array", "items": {"type": "number"}, "minItems": 4, "maxItems": 4, "description": "[x0, z0, x1, z1]: the part the picture shows (left out: 60 each way round its thickest dressing)"})),
                ],
                &["world"],
            )
        },
        run: world_style,
    },
    Tool {
        name: "world_dress",
        description: "Dress one of the user's worlds in the style of a world of the disc (world_style's measure of it): first the world's sky, haze, character lights and music from the style world where the world still has the defaults (settings: false leaves them), then a building of the style world copied whole onto each of its empty plots (its scene round the building's middle, turned square with the plot and shrunk no more than it must; a room of a building kit when the style has no building to copy; houses: false leaves the plots empty), the style's fences in runs (end to end, turned along the run) round the plots with a gate at the front and beside the paths, and groups of the style's things round each building (by its doors, at its corners, along its walls) as the style's stand round its buildings; then for each kind the style keeps (grass left out; fences laid in runs left out), as many as its density gives on the place's ground (as the style's densities are of: dry ground within 10 of its paths, rooms, plots and things, or the area's open ground when that is more; the area left out: the box round the world's pieces), shared out as the style's stand: beside the world's paths (by their length), round its houses and plots (rooms and plots a layout made), by its water, and on its open ground, in clumps where the style's stand in clumps; each put by part 83's scatter rules (on ground it stands on, off paths, rooms and plots, kept apart as the style's are, and from what the other kinds put down), turned as the style's are (along the path, facing out from the house, square, or random), a light as high over the ground as the style's; then each bare patch left (farther than 10 from everything) gets a plant of the style's commonest kind, and (with no area) a belt of the style's commonest tree in rows round the place (belt: false leaves it out). All of it goes in through world_change's operations, all or none (dry: tried without writing; propose: kept as a proposal for the user to accept, as world_propose). Then look at it with world_looks or picture. Read the guide's section Dressed like the game. Returns one JSON object a line: the settings {order, settings, from, ops, ids}, each house copied {order, house, on, copy, reach, size, turn, footprint, high, ops, ids} (or of a kit {order, house, on, box, size, door, door_at, kit, interior (how to go in, part 104), ops, ids}), each run of fences and each order {order, thing, name, class, where, asked, placed, apart, turned, ops, ids, short (when fewer found room)}, each building's groups {order, where, groups, asked, placed, things, ops, ids}, an operation's {error, fix, op} when one failed, then the batch's summary {summary, ok, world, ops, written, file, version, errors, warnings, like, dressed, houses, orders, area, open, basis} (proposed, proposal, changes with propose).",
        schema: || {
            object(
                &[
                    ("world", world_prop("one of the user's worlds (91000 to 91999)")),
                    ("like", json!({"type": "integer", "description": "the disc world whose style it takes (Meridell Village is 1023)"})),
                    ("area", json!({"type": "array", "items": {"type": "number"}, "minItems": 4, "maxItems": 4, "description": "[x0, z0, x1, z1]: the part of the world to dress (left out: round its pieces)"})),
                    ("seed", json!({"type": "integer", "description": "the same seed, style and world give the same places (1)"})),
                    ("density", json!({"type": "number", "description": "times the style's density (1; 0.05 to 4)"})),
                    ("most", json!({"type": "integer", "description": "the most things it puts down (400)"})),
                    ("dry", json!({"type": "boolean", "description": "try it without writing anything"})),
                    ("propose", json!({"type": "boolean", "description": "keep it as a proposal for the user to look at first (world_propose)"})),
                    ("about", json!({"type": "string", "description": "a proposal's words (\"dressed like world PACK\")"})),
                    ("again", json!({"type": "boolean", "description": "measure the style again first"})),
                    ("houses", json!({"type": "boolean", "description": "put a house on each empty plot (true; false leaves the plots empty)"})),
                    ("belt", json!({"type": "boolean", "description": "a belt of the style's trees round the place (true; false leaves it out)"})),
                    ("settings", json!({"type": "boolean", "description": "the world's sky, haze, lights and music from the style world where it has the defaults (true; false leaves them)"})),
                ],
                &["world", "like"],
            )
        },
        run: world_dress,
    },
    Tool {
        name: "world_looks",
        description: "How one of the user's worlds looks (this build's own rules): bare patches (open ground farther than a gap from everything: 12 units, or with like 10, the reach the style's densities were measured within), pieces floating over the ground or sunk into it (by the ground under them as part 68's height reads it), solids inside each other (their boxes going into each other more than a corner's), things of one kind in grid rows (too evenly spaced: placed by a program), and dark patches where the hero walks (within 10 of a path, a house or a plot, beyond 0.9 of every light's radius; only when the world has lights). Each finding says where and how to put it right (an operation to send when there is one). picture: true (or file) marks them on the grid picture from above (bare orange, dark blue, rows violet, floating, sunken and inside ringed red; the game runs hidden, about 15 to 30 seconds), which comes back as an image. Read the guide's section Dressed like the game. Returns one JSON object a line: each finding {finding: bare, floating, sunken, inside, too_even or dark, at, ids, about, fix, box, op; a bare patch's square_units}, then {summary, ok, world, findings, counts, bare_area, box, like, picture, file, grid}.",
        schema: || {
            object(
                &[
                    ("world", world_prop("one of the user's worlds (91000 to 91999)")),
                    ("like", json!({"type": "integer", "description": "a disc world whose style the bare patches are judged by"})),
                    ("area", json!({"type": "array", "items": {"type": "number"}, "minItems": 4, "maxItems": 4, "description": "[x0, z0, x1, z1]: the part to look at (left out: round its pieces)"})),
                    ("picture", json!({"type": "boolean", "description": "mark the findings on the grid picture and return it"})),
                    ("file", json!({"type": "string", "description": "a .png to keep the marked picture in"})),
                ],
                &["world"],
            )
        },
        run: world_looks,
    },
    // Part 125: the game's own quests (game_quests.rs, `--level-game-quests`).
    Tool {
        name: "game_quests",
        description: "The game's own quests, read from the disc's quest table, to learn how they are shaped before writing quests in their spirit (read the guide's How the game's quests are shaped first; never copy the game's quests, names or words into a world). Each quest is the rows that share a title: its steps in the journal's words, each with its kind (this build's reading of the words: talk, fetch, deliver, defeat, reach, find, rescue, task, cutscene, other), its start and done flags, its map marker and the area it shows in with the disc's worlds of that area; the flags that start, move on and finish the quest; its areas, how often it moves between them and whether it comes back; the characters and items its words name; and the quests it follows, starts during, leads to and opens with. side: true lists side quests only, false story quests only; words: only quests whose name has them all; summary: true only the last line. Returns one JSON object a quest, {quest, side, act, rows, shape (one step, chain, parallel or mixed), flags {start, advance, finish}, steps [{row, text, kind, start, done, listed, marker (story, side or null), area, area_name, map [x, z], worlds, characters, items}], areas, area_changes, returns, worlds, characters, hand_ons, items [{item, name}], money, gives (null: not known), after, during, leads_to, opened_with}, then the summary {quests, story, side, steps, of, survey {all, story, side: steps_per_quest, areas_per_quest, shapes, acts, step_kinds, markers, returning, after_another, during_another, opened_together, leading_on, with_characters, with_hand_ons, with_items, with_money, title_words, step_words}, lines (the game's talk lines' words: median, most, count), known, unknown (what the disc's data doesn't say: rewards, which world sets each flag), notes}.",
        schema: || {
            object(
                &[
                    ("side", json!({"type": "boolean", "description": "true: side quests only; false: story quests only; left out: both"})),
                    ("words", json!({"type": "string", "description": "only quests whose name has all these words (any case)"})),
                    ("summary", json!({"type": "boolean", "description": "only the summary line (the survey), no quest lines"})),
                ],
                &[],
            )
        },
        run: game_quests,
    },
    // Part 86: the quest map of a campaign or of worlds (quest_map.rs, `--level-graph`).
    Tool {
        name: "quest_map",
        description: "The quest map of the campaign (campaign: true) or of worlds (worlds: [...]): one graph of how its story hangs together, and its picture. Nodes: each world (an interior with the world it is inside), each quest and its steps (each step in the world it is done in), each event and talk that touches the story (its trigger, tests and actions in short), each story flag and value (with what the story notes say it means), and the game's own script hooks that set or read them in a world of the disc or a copy that keeps its script. Edges: doors, trips and joins between worlds; each step to the next; what starts each quest and moves each step on; what sets, clears and reads each flag and value. Problems, each with a fix and, where it is plain, the operations that make it (each with its world, for world_change): a flag tested on that nothing sets, a flag or value set that nothing reads, a step whose world no door, trip or join reaches from the world of the step before, a step nothing moves on, a quest nothing starts, a step the solver finds no way to. quest narrows it to one quest and what touches it; flag to one flag (its number) or value (its name). Look at it after writing a quest across worlds. Returns {graph, name, worlds, start, quest, flag, nodes, edges, problems, errors, solved, picture}, then each node {node, kind, label, world, id, step, detail, meaning, game, inside, reached}, each edge {edge, from, to, label}, each problem {problem, node, world, id, level, message, fix, ops}; then the picture (worlds side by side, flags as circles between them, arrows coloured by kind, problems in red).",
        schema: || {
            object(
                &[
                    ("campaign", json!({"type": "boolean", "description": "the campaign's worlds (the levels folder's campaign.txt)"})),
                    ("worlds", json!({"type": "array", "items": {"type": "integer"}, "description": "these worlds instead"})),
                    ("quest", json!({"type": "string", "description": "only this quest and what touches it"})),
                    ("flag", json!({"type": ["integer", "string"], "description": "only this story flag (a number) or value (a name) and what touches it"})),
                    ("picture", json!({"type": "boolean", "description": "give the picture back (default true)"})),
                    ("solve", json!({"type": "boolean", "description": "run the solver to mark the steps it reaches (default true)"})),
                    ("file", json!({"type": "string", "description": "keep the picture in this .png file (default: the reports folder's quest-map.png)"})),
                ],
                &[],
            )
        },
        run: quest_map,
    },
];

/// Part 126: `world_style`, with its picture as an image when asked.
fn world_style(server: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let keep = arg_str(args, "file")?;
    if keep.is_some_and(|f| !f.ends_with(".png")) {
        return Err(Fail::Params("file ends with .png".into()));
    }
    let file = (arg_bool(args, "picture")? || keep.is_some()).then(|| {
        let f = keep.map_or_else(|| temp_picture(server), PathBuf::from);
        std::path::absolute(&f).unwrap_or(f)
    });
    let area = match arg_box(args, "area")? {
        None => None,
        Some(a) => {
            let v: Vec<f32> = a.as_array().map(|l| l.iter().filter_map(Value::as_f64).map(|x| x as f32).collect()).unwrap_or_default();
            (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
        }
    };
    let answers = crate::play::style::style(pack, arg_bool(args, "again")?, file.as_ref().map(|f| f.display().to_string()).as_deref(), area);
    let ok = answers.last().and_then(|s| s.get("ok")).and_then(Value::as_bool) == Some(true);
    if !ok {
        return Err(Fail::Tool(json!({"content": [lines(answers)]})));
    }
    let mut content = Vec::new();
    if let Some(f) = &file {
        if let Ok(bytes) = std::fs::read(f) {
            content.push(image(&bytes));
            if keep.is_none() {
                let _ = std::fs::remove_file(f);
            }
        }
    }
    content.push(lines(answers));
    Ok(content)
}

/// An argument that is a box [x0, z0, x1, z1], if given.
fn arg_box(args: &Value, name: &str) -> Result<Option<Value>, Fail> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(a)) if a.len() == 4 && a.iter().all(Value::is_number) => Ok(Some(Value::Array(a.clone()))),
        Some(v) => Err(Fail::Params(format!("{name} is [x0, z0, x1, z1], not {v}"))),
    }
}

/// Part 126: `world_dress`.
fn world_dress(server: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let like = need(arg_u32(args, "like")?, "like")?;
    let mut input = json!({"world": pack, "like": like});
    if let Some(a) = arg_box(args, "area")? {
        input["area"] = a;
    }
    for k in ["seed", "most"] {
        if let Some(v) = args.get(k).filter(|v| !v.is_null()) {
            input[k] = json!(v.as_u64().ok_or_else(|| Fail::Params(format!("{k} is a whole number, not {v}")))?);
        }
    }
    if let Some(v) = args.get("density").filter(|v| !v.is_null()) {
        input["density"] = json!(v.as_f64().ok_or_else(|| Fail::Params(format!("density is a number, not {v}")))?);
    }
    for k in ["dry", "propose", "again"] {
        if arg_bool(args, k)? {
            input[k] = json!(true);
        }
    }
    if let Some(a) = arg_str(args, "about")? {
        input["about"] = json!(a);
    }
    for k in ["houses", "belt", "settings"] {
        if args.get(k).is_some_and(|v| !v.is_null()) && !arg_bool(args, k)? {
            input[k] = json!(false);
        }
    }
    server.reached = None;
    let answers = crate::play::style::dress(&input);
    let ok = answers.last().and_then(|s| s.get("ok")).and_then(Value::as_bool) == Some(true);
    if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) }
}

/// Part 126: `world_looks`, with the marked picture as an image when asked.
fn world_looks(server: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let like = arg_u32(args, "like")?;
    let area = match arg_box(args, "area")? {
        Some(Value::Array(a)) => {
            let v: Vec<f32> = a.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect();
            Some([v[0].min(v[2]), v[1].min(v[3]), v[0].max(v[2]), v[1].max(v[3])])
        }
        _ => None,
    };
    let keep = arg_str(args, "file")?;
    if keep.is_some_and(|f| !f.ends_with(".png")) {
        return Err(Fail::Params("file ends with .png".into()));
    }
    let file = (arg_bool(args, "picture")? || keep.is_some()).then(|| {
        let f = keep.map_or_else(|| temp_picture(server), PathBuf::from);
        std::path::absolute(&f).unwrap_or(f)
    });
    let answers = crate::play::style::looks(pack, like, area, file.as_ref().map(|f| f.display().to_string()).as_deref());
    let ok = answers.last().and_then(|s| s.get("ok")).and_then(Value::as_bool) == Some(true);
    if !ok {
        return Err(Fail::Tool(json!({"content": [lines(answers)]})));
    }
    let mut content = Vec::new();
    if let Some(f) = &file {
        if let Ok(bytes) = std::fs::read(f) {
            content.push(image(&bytes));
            if keep.is_none() {
                let _ = std::fs::remove_file(f);
            }
        }
    }
    content.push(lines(answers));
    Ok(content)
}

/// A picture tool's `before`: an earlier picture's file.
fn before_prop() -> Value {
    json!({"type": "string", "description": "an earlier picture's .png file (taken with file to keep it): the new picture is put beside it, labelled before and after"})
}

/// The kind of thing names are kept for, as a tool's argument.
fn names_kind(about: &str) -> Value {
    let kinds: Vec<&str> = neopets_sim::names::KINDS.iter().map(|k| k.word).collect();
    json!({"type": "string", "enum": kinds, "description": about})
}

/// The disc's fonts and box words (text_fit.rs, read once and kept), or why not.
fn disc_text() -> Result<&'static crate::text_fit::DiscText, Fail> {
    crate::text_fit::disc().map_err(|e| fail(format!("the game's fonts weren't read: {e}"), "set the game's ISO (Set-ISO.cmd, private/iso-path.txt)"))
}

fn text_fit(_: &mut Server, args: &Value) -> Done {
    let text = need(arg_str(args, "text")?, "text")?;
    let place = arg_str(args, "where")?.unwrap_or("dialogue");
    let v = crate::text_fit::answer(&disc_text()?.measures(), text, place, arg_str(args, "button")?, arg_str(args, "speaker")?);
    if v.get("error").is_some() {
        return Err(Fail::Tool(v));
    }
    Ok(vec![lines([v])])
}

fn fonts(_: &mut Server, _: &Value) -> Done {
    Ok(vec![lines(crate::text_fit::font_answers(&disc_text()?.measures()))])
}

fn world_new(_: &mut Server, args: &Value) -> Done {
    let name = arg_str(args, "name")?.unwrap_or("");
    let pack = lt::new_world(name).map_err(|e| fail(e, "remove a world you don't need from the levels folder"))?;
    Ok(vec![lines([json!({"world": pack, "file": lt::shown(&path(pack))})])])
}

fn catalog(server: &mut Server, args: &Value) -> Done {
    let kind = arg_str(args, "kind")?;
    let words: Vec<&str> = arg_str(args, "words")?.unwrap_or("").split_whitespace().collect();
    let limit = arg_u32(args, "limit")?.unwrap_or(100).max(1) as usize;
    if arg_bool(args, "rebuild")? {
        server.catalog = Some(Catalog::get(true));
    }
    let cat = server.catalog().map_err(|e| fail(format!("the disc couldn't be read: {e}"), "set the game's ISO (private/iso-path.txt, or the game's Setup screen)"))?;
    let (found, of) = lt::catalog_find(cat, kind, &words, limit);
    if found.is_empty() {
        return Err(fail(format!("nothing in the catalogue is a {} with {}", kind.unwrap_or(""), words.join(" ")), "call catalog with no kind for the kinds, or with fewer words"));
    }
    let shown = found.len();
    Ok(vec![lines(found.into_iter().chain([json!({"shown": shown, "of": of})]))])
}

fn schema(_: &mut Server, args: &Value) -> Done {
    let (table, word) = (arg_str(args, "table")?, arg_str(args, "word")?);
    match lt::schema_part(table, word) {
        Ok(v) => Ok(vec![lines([v])]),
        Err(e) => Err(Fail::Tool(e)),
    }
}

/// A world's level file's text, or a failure that says how to make one.
fn read_world(pack: u32) -> Result<String, Fail> {
    std::fs::read_to_string(path(pack)).map_err(|e| fail(format!("{}: {e}", lt::shown(&path(pack))), "make a world with world_new (or catalog userworld lists the user's worlds)"))
}

fn world_read(_: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let text = read_world(pack)?;
    Ok(vec![lines([json!({"world": pack, "file": lt::shown(&path(pack)), "lines": text.lines().count()})]), json!({"type": "text", "text": text})])
}

fn world_write(server: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let text = need(arg_str(args, "text")?, "text")?;
    if !crate::play::quests::is_user_world(pack) && !arg_bool(args, "allow_disc")? {
        return Err(fail(format!("world {pack} is a world of the disc, not one of the user's (91000 to 91999)"), "write one of the user's worlds (world_new makes one), or give allow_disc to change the disc world's level file"));
    }
    let text = if text.ends_with('\n') { text.to_string() } else { format!("{text}\n") };
    let checked = server.check(&text, pack, false);
    let file = lt::shown(&path(pack));
    let problems: Vec<Value> = checked.problems.iter().map(|p| checked.problem_json(&file, &text, p)).collect();
    if checked.errors() > 0 && !arg_bool(args, "force")? {
        let refused = json!({"error": format!("the text has {} errors, so it wasn't written", checked.errors()), "fix": "fix the errors above (each has its line and a fix) and write it again, or give force to write it anyway"});
        return Err(Fail::Tool(json!({"content": [lines(problems.into_iter().chain([checked.totals(), refused]))]})));
    }
    // The file as it was, kept first (part 64's versions).
    let version = match std::fs::read_to_string(path(pack)) {
        Ok(old) => crate::level_editor::keep_version(pack, &(old, std::fs::read(path(pack).with_extension("land")).ok()), true).map_err(|e| fail(format!("the old file couldn't be kept as a version: {e}"), "see that the levels folder can be written"))?,
        Err(_) => None,
    };
    let _ = std::fs::create_dir_all(crate::level_editor::folder());
    std::fs::write(path(pack), &text).map_err(|e| fail(format!("{file}: {e}"), "see that the levels folder can be written"))?;
    let mut totals = checked.totals();
    totals["written"] = json!(file);
    totals["version"] = json!(version.map(|v| lt::shown(&v)));
    Ok(vec![lines(problems.into_iter().chain([totals]))])
}

/// Part 67: a batch of operations on a world (`level_op::apply_ops`); a batch that didn't go in is the tool's failure,
/// with every answer. Operations placed by relation (part 79) read the world kept as `world_query` keeps it. With
/// "propose": true, world_propose's.
fn world_change(server: &mut Server, args: &Value) -> Done {
    batch(server, args, if arg_bool(args, "propose")? { Mode::Propose } else { Mode::Apply })
}

/// Part 79: world_change's operations tried without writing (`level_op::place_ops`), on the world kept as
/// `world_query` keeps it.
fn world_place(server: &mut Server, args: &Value) -> Done {
    batch(server, args, Mode::Dry)
}

/// Part 83: `world_layout`. The world kept for queries is used when it is this one as its files are (the layout
/// changes it, so it isn't kept after); the map of where the hero can go is made again.
fn world_layout(server: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let steps = match args.get("steps") {
        Some(Value::Array(a)) => Value::Array(a.clone()),
        Some(Value::Object(o)) if o.contains_key("steps") => o.get("steps").cloned().unwrap_or(Value::Null),
        Some(o @ Value::Object(_)) => json!([o]),
        None | Some(Value::Null) => return Err(Fail::Params("steps is needed".into())),
        Some(v) => return Err(Fail::Params(format!("steps is a step or a list of them, not {v}"))),
    };
    let mut input = json!({"steps": steps});
    if let Some(r) = args.get("reach").filter(|r| !r.is_null()) {
        input["reach"] = Value::Bool(r.as_bool().ok_or_else(|| Fail::Params(format!("reach is true or false, not {r}")))?);
    }
    let dry = arg_bool(args, "dry")?;
    let files = stamp(pack);
    let kept = server.queried.take().filter(|q| q.world == pack && q.files == files).map(|q| q.scene);
    server.reached = None;
    let answers = crate::play::layout::layout(pack, &input, dry, kept);
    let ok = answers.last().and_then(|s| s.get("ok")).and_then(Value::as_bool) == Some(true);
    if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) }
}

/// Part 104: an interior made for a house's door, linked both ways (`level_interior::interior`).
fn world_interior(server: &mut Server, args: &Value) -> Done {
    let ask = crate::level_interior::from_json(args).map_err(|e| Fail::Params(format!("{} ({})", e["error"].as_str().unwrap_or(""), e["fix"].as_str().unwrap_or(""))))?;
    server.queried = None;
    server.reached = None;
    let a = crate::level_interior::interior(&ask);
    let ok = a.get("ok").and_then(Value::as_bool) == Some(true);
    if ok { Ok(vec![lines(vec![a])]) } else { Err(Fail::Tool(json!({"content": [lines(vec![a])]}))) }
}

/// Part 85: world_change's operations kept as a proposal (`proposal::propose`), nothing written into the level.
fn world_propose(server: &mut Server, args: &Value) -> Done {
    batch(server, args, Mode::Propose)
}

fn proposal_read(_: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let answers = crate::proposal::read_answers(pack);
    if answers.iter().any(|a| a.get("error").is_some()) { Err(Fail::Tool(json!({"content": [lines(answers)]}))) } else { Ok(vec![lines(answers)]) }
}

fn proposal_clear(_: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let answers = crate::proposal::clear(pack);
    if answers.iter().any(|a| a.get("error").is_some()) { Err(Fail::Tool(json!({"content": [lines(answers)]}))) } else { Ok(vec![lines(answers)]) }
}

/// Part 125: the game's own quests from the disc (`game_quests::from_disc`, with the server's catalogue).
fn game_quests(server: &mut Server, args: &Value) -> Done {
    let side = match args.get("side") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(v) => return Err(Fail::Params(format!("side is true or false, not {v}"))),
    };
    let filter = crate::game_quests::Filter {
        side,
        words: arg_str(args, "words")?.unwrap_or("").split_whitespace().map(str::to_lowercase).collect(),
        summary: arg_bool(args, "summary")?,
    };
    let cat = server.catalog().map(|c| &*c);
    let answers = crate::game_quests::from_disc(cat.as_ref().map(|c| *c).map_err(String::as_str), &filter);
    match answers.first() {
        Some(v) if v.get("error").is_some() => Err(Fail::Tool(v.clone())),
        _ => Ok(vec![lines(answers)]),
    }
}

/// What a batch of operations is for: written, tried (a dry run), or kept as a proposal (part 85).
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Apply,
    Dry,
    Propose,
}

fn batch(server: &mut Server, args: &Value, mode: Mode) -> Done {
    let dry = mode == Mode::Dry;
    let about = arg_str(args, "about")?.map(str::to_string);
    let propose = |pack: u32, input: &Value, g: Option<&mut dyn neopets_sim::level_place::Ground>| crate::proposal::propose(pack, input, g, "mcp", about.as_deref(), true);
    let pack = need(arg_u32(args, "world")?, "world")?;
    let ops = match args.get("ops") {
        Some(Value::Array(a)) => Value::Array(a.clone()),
        Some(Value::Object(o)) if o.contains_key("ops") => o.get("ops").cloned().unwrap_or(Value::Null),
        Some(o @ Value::Object(_)) => json!([o]),
        None | Some(Value::Null) => return Err(Fail::Params("ops is needed".into())),
        Some(v) => return Err(Fail::Params(format!("ops is an operation or a list of them, not {v}"))),
    };
    let ops = if dry { crate::level_op::bare_ops(ops) } else { ops };
    let input = json!({"ops": ops, "allow_disc": arg_bool(args, "allow_disc")?});
    let placing = input["ops"].as_array().is_some_and(|a| a.iter().any(|o| o.get("place").is_some_and(|p| !p.is_null())));
    let answers = if placing {
        // The catalogue's sizes when the server has read it already (else read when a model's size is first asked).
        let lines = match &server.catalog {
            Some(Ok(c)) => Some(c.lines.clone()),
            _ => None,
        };
        // The world and part 74's map of where the hero can go, both kept for the next call.
        server.reach(pack)?;
        let (Some(kept), Some(reached)) = (server.queried.as_ref(), server.reached.as_ref()) else { return Err(fail("the world wasn't kept", "call the tool again")) };
        let view = crate::play::query::View::of(&kept.scene.play);
        let g = match lines {
            Some(l) => crate::play::place::WorldGround::with_catalog(&view, l),
            None => crate::play::place::WorldGround::new(&view),
        };
        let mut g = g.with_map(&reached.map);
        match mode {
            Mode::Dry => crate::level_op::place_ops(pack, &input, Some(&mut g)),
            Mode::Propose => propose(pack, &input, Some(&mut g)),
            Mode::Apply => crate::level_op::apply_ops_on(pack, &input, Some(&mut g)),
        }
    } else {
        match mode {
            Mode::Dry => crate::level_op::place_ops(pack, &input, None),
            Mode::Propose => propose(pack, &input, None),
            Mode::Apply => crate::level_op::apply_ops(pack, &input),
        }
    };
    let ok = answers.last().and_then(|s| s.get("ok")).and_then(Value::as_bool) == Some(true);
    if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) }
}

fn check(server: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let text = match arg_str(args, "text")? {
        Some(t) => t.to_string(),
        None => read_world(pack)?,
    };
    let checked = server.check(&text, pack, true);
    let file = lt::shown(&path(pack));
    Ok(vec![lines(checked.problems.iter().map(|p| checked.problem_json(&file, &text, p)).chain([checked.totals()]))])
}

/// A script run for a tool: its steps, or a failure.
fn run(text: &str, show: bool, seconds: u64) -> Result<lt::ScriptDone, Fail> {
    lt::run_script_captured(text, show, Some(std::time::Duration::from_secs(seconds))).map_err(|e| fail(e, "see that the game runs here (its ISO set: private/iso-path.txt); try again with a longer timeout"))
}

/// The pictures a run took, as image content (read, and taken away unless `keep`).
fn images(done: &lt::ScriptDone, keep: bool) -> Vec<Value> {
    let mut out = Vec::new();
    for p in done.steps.iter().flat_map(|s| &s.pictures) {
        if let Ok(bytes) = std::fs::read(&p.file) {
            out.push(image(&bytes));
        }
        if !keep {
            let _ = std::fs::remove_file(&p.file);
        }
    }
    out
}

/// A file for a picture no one asked to keep: in the system's temporary folder, taken away once read.
fn temp_picture(server: &mut Server) -> PathBuf {
    server.pictures += 1;
    std::env::temp_dir().join(format!("neopets-mcp-{}-{}.png", std::process::id(), server.pictures))
}

fn picture(server: &mut Server, args: &Value) -> Done {
    let view = arg_str(args, "view")?.map(str::trim).filter(|v| !v.is_empty()).unwrap_or("top").to_string();
    if lt::shot_view(&view) != Ok(lt::ShotView::Plain) {
        return Err(Fail::Params(format!("view is top, all, camera ID or X Y Z X Y Z, not \"{view}\" (picture_grid and picture_piece take the others)")));
    }
    shoot(server, args, &view)
}

fn picture_grid(server: &mut Server, args: &Value) -> Done {
    let view = match args.get("box") {
        None | Some(Value::Null) => "grid".to_string(),
        Some(Value::Array(a)) if a.len() == 4 && a.iter().all(Value::is_number) => {
            let n: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
            if (n[2] - n[0]).abs() < 1.0 || (n[3] - n[1]).abs() < 1.0 {
                return Err(Fail::Params("box is at least 1 across each way".into()));
            }
            format!("grid {} {} {} {}", n[0], n[1], n[2], n[3])
        }
        Some(v) => return Err(Fail::Params(format!("box is [x0, z0, x1, z1], not {v}"))),
    };
    shoot(server, args, &view)
}

fn picture_piece(server: &mut Server, args: &Value) -> Done {
    let piece = need(arg_u32(args, "piece")?, "piece")?;
    shoot(server, args, &format!("piece {piece}"))
}

/// A picture of a world taken by the game run hidden (`level_tools::take_shot`), beside `before` when given: the
/// image and its JSON line (the picture taken away unless `file` keeps it).
fn shoot(server: &mut Server, args: &Value, view: &str) -> Done {
    let world = need(arg_u32(args, "world")?, "world")?;
    let keep = arg_str(args, "file")?;
    if keep.is_some_and(|f| !f.ends_with(".png")) {
        return Err(Fail::Params("file ends with .png".into()));
    }
    let before = arg_str(args, "before")?;
    if before.is_some_and(|f| !f.ends_with(".png")) {
        return Err(Fail::Params("before is a .png file".into()));
    }
    let file = keep.map_or_else(|| temp_picture(server), PathBuf::from);
    let file = std::path::absolute(&file).unwrap_or(file);
    let line = lt::take_shot(world, view, &file.display().to_string(), before, arg_bool(args, "show")?, Some(std::time::Duration::from_secs(240))).map_err(Fail::Tool)?;
    picture_answer(&file, keep.is_some(), line)
}

/// A picture made as an image with its JSON line, the file taken away unless kept.
fn picture_answer(file: &Path, keep: bool, line: Value) -> Done {
    let bytes = std::fs::read(file).map_err(|e| fail(format!("{}: {e}", lt::shown(file)), "try again; see that the folder can be written"))?;
    if !keep {
        let _ = std::fs::remove_file(file);
    }
    Ok(vec![image(&bytes), lines([line])])
}

fn contact_sheet(server: &mut Server, args: &Value) -> Done {
    let kind = need(arg_str(args, "kind")?, "kind")?.to_string();
    let pack = match args.get("pack") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("all") => None,
        Some(Value::String(s)) => Some(s.trim().parse::<u32>().map_err(|_| Fail::Params(format!("pack is a world's number or all, not \"{s}\"")))?),
        Some(v) => Some(v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| Fail::Params(format!("pack is a world's number or all, not {v}")))?),
    };
    let page = arg_u32(args, "page")?.unwrap_or(1).max(1) as usize;
    let keep = arg_str(args, "file")?;
    if keep.is_some_and(|f| !f.ends_with(".png")) {
        return Err(Fail::Params("file ends with .png".into()));
    }
    let file = keep.map_or_else(|| temp_picture(server), PathBuf::from);
    let file = std::path::absolute(&file).unwrap_or(file);
    let cat = server.catalog().map_err(|e| fail(format!("the disc couldn't be read: {e}"), "set the game's ISO (private/iso-path.txt, or the game's Setup screen)"))?;
    let line = crate::ai_pics::sheet(&cat.lines, &kind, pack, &file.display().to_string(), page).map_err(Fail::Tool)?;
    picture_answer(&file, keep.is_some(), line)
}

fn run_script(_: &mut Server, args: &Value) -> Done {
    let script = need(arg_str(args, "script")?, "script")?;
    let seconds = arg_u32(args, "timeout")?.unwrap_or(600).max(10);
    let done = run(script, arg_bool(args, "show")?, u64::from(seconds))?;
    let mut content = vec![lines(done.steps.iter().map(lt::Step::json).chain([done.totals()]))];
    content.extend(images(&done, true));
    Ok(content)
}

fn import(_: &mut Server, args: &Value) -> Done {
    let made = |pack: u32, bad: usize| {
        let mut o = json!({"world": pack, "file": lt::shown(&path(pack)), "pieces": crate::level_editor::stored(pack).pieces.len()});
        if bad > 0 {
            o["left_out"] = json!(bad);
        }
        o
    };
    if let Some(f) = arg_str(args, "file")? {
        let (pack, bad) = std::fs::read_to_string(f).map_err(|e| e.to_string()).and_then(|t| crate::level_editor::world_import_text(&t)).map_err(|e| fail(format!("{f}: {e}"), "give a .world file that export (or the editor) wrote"))?;
        return Ok(vec![lines([made(pack, bad)])]);
    }
    let Some(world) = arg_u32(args, "world")? else {
        return Err(Fail::Params("give file (a .world file) or world (a world of the disc)".into()));
    };
    if crate::play::quests::is_user_world(world) {
        return Err(Fail::Params(format!("world {world} is one of the user's; import brings in a world of the disc (catalog world)")));
    }
    let pack = lt::free_world().ok_or_else(|| fail("all the user's worlds are made", "remove a world you don't need"))?;
    let done = run(&lt::land_script(world), arg_bool(args, "show")?, 180)?;
    if !path(pack).exists() {
        return Err(fail(format!("world {world}'s land couldn't be made into a world (the run ended with {})", done.exit), "see that it is a world of the disc with a land (catalog world)"));
    }
    Ok(vec![lines([made(pack, 0)])])
}

fn world_copy(_: &mut Server, args: &Value) -> Done {
    let land = need(arg_u32(args, "land")?, "land")?;
    let v = crate::script_info::copy(land, arg_u32(args, "world")?, arg_bool(args, "import")?, arg_bool(args, "show")?);
    if v.get("error").is_some() {
        return Err(Fail::Tool(v));
    }
    Ok(vec![lines([v])])
}

fn script_info(_: &mut Server, args: &Value) -> Done {
    let world = need(arg_u32(args, "world")?, "world")?;
    let out = crate::script_info::info(world);
    if let Some(e) = out.first().filter(|v| v.get("error").is_some()) {
        return Err(Fail::Tool(e.clone()));
    }
    Ok(vec![lines(out)])
}

/// Part 86: the quest map (`quest_map::make`): its JSON lines, then its picture.
fn quest_map(_: &mut Server, args: &Value) -> Done {
    let scope = quest_scope(args)?.ok_or_else(|| Fail::Params("give campaign: true or worlds: [...]".into()))?;
    let flag = match args.get("flag") {
        None | Some(Value::Null) => None,
        Some(Value::Number(n)) => Some(n.to_string()),
        Some(Value::String(s)) => Some(s.clone()),
        Some(v) => return Err(Fail::Params(format!("flag is a flag's number or a value's name, not {v}"))),
    };
    let flag_or = |k: &str, default: bool| args.get(k).and_then(Value::as_bool).unwrap_or(default);
    let ask = crate::quest_map::Ask { scope, quest: arg_str(args, "quest")?.map(str::to_string), flag, solve: flag_or("solve", true), game: crate::quest_map::Game::Wait };
    let m = crate::quest_map::make(&ask).map_err(|(e, fix)| fail(e, fix))?;
    let mut out = crate::quest_map::answers(&m);
    if !flag_or("picture", true) {
        return Ok(vec![lines(out)]);
    }
    let file = arg_str(args, "file")?.map_or_else(|| crate::level_report::reports_folder().join("quest-map.png"), PathBuf::from);
    let p = crate::quest_map::save_picture(&m, &file).map_err(|(e, fix)| fail(e, fix))?;
    out[0]["picture"] = p["picture"].clone();
    let mut content = vec![lines(out)];
    if let Ok(bytes) = std::fs::read(&file) {
        content.push(image(&bytes));
    }
    Ok(content)
}

fn export(_: &mut Server, args: &Value) -> Done {
    let world = need(arg_u32(args, "world")?, "world")?;
    let (name, text) = crate::level_editor::world_file(world).map_err(|e| fail(e, "give one of the user's worlds (catalog userworld)"))?;
    let file = arg_str(args, "file")?.map_or_else(|| crate::level_editor::world_folder().join(format!("{name}.world")), PathBuf::from);
    if let Some(d) = file.parent().filter(|d| !d.as_os_str().is_empty()) {
        let _ = std::fs::create_dir_all(d);
    }
    std::fs::write(&file, text).map_err(|e| fail(format!("{}: {e}", lt::shown(&file)), "give a file in a folder that can be written"))?;
    Ok(vec![lines([json!({"world": world, "file": lt::shown(&file)})])])
}

/// Part 71's things found (`names_find`, `names_unnamed`): each a catalogue entry in the catalog tool's shape
/// (`level_tools::named_entry`), at most `limit`, then `{shown, of}`; none, a failure saying what to do.
fn names_listed(found: Result<Vec<Value>, Value>, limit: usize, none: (&str, &str)) -> Done {
    let found = found.map_err(Fail::Tool)?;
    if found.is_empty() {
        return Err(fail(none.0, none.1));
    }
    let (names, _) = crate::thing_names::load();
    let shown: Vec<Value> = found.iter().take(limit).map(|v| lt::named_entry(v, &names)).collect();
    let tail = json!({"shown": shown.len(), "of": found.len()});
    Ok(vec![lines(shown.into_iter().chain([tail]))])
}

/// A names tool's `kind`, `words` (split at spaces) and `limit` (100 when not given), read before anything else is.
fn names_args(args: &Value) -> Result<(Option<&str>, Vec<String>, usize), Fail> {
    let words = arg_str(args, "words")?.unwrap_or("").split_whitespace().map(str::to_string).collect();
    Ok((arg_str(args, "kind")?, words, arg_u32(args, "limit")?.unwrap_or(100).max(1) as usize))
}

fn names_find(_: &mut Server, args: &Value) -> Done {
    let (kind, words, limit) = names_args(args)?;
    names_listed(crate::thing_names::find(kind, &words), limit, ("nothing named so", "names_unnamed lists the things not named yet; name_set names one"))
}

fn names_unnamed(_: &mut Server, args: &Value) -> Done {
    let (kind, words, limit) = names_args(args)?;
    names_listed(crate::thing_names::unnamed(kind, &words), limit, ("nothing found that isn't named", "names_find lists the named ones; call it with fewer words"))
}

fn name_set(_: &mut Server, args: &Value) -> Done {
    let kind = need(arg_str(args, "kind")?, "kind")?;
    let numbers = need(arg_u32s(args, "numbers")?, "numbers")?;
    let (name, tags) = (arg_str(args, "name")?, arg_strs(args, "tags")?);
    let v = crate::thing_names::set_name(kind, &numbers, name, tags.as_deref()).map_err(Fail::Tool)?;
    Ok(vec![lines([v])])
}

fn name_clear(_: &mut Server, args: &Value) -> Done {
    let kind = need(arg_str(args, "kind")?, "kind")?;
    let numbers = need(arg_u32s(args, "numbers")?, "numbers")?;
    let v = crate::thing_names::clear_name(kind, &numbers).map_err(Fail::Tool)?;
    Ok(vec![lines([v])])
}

/// Part 68's queries, answered from the world kept since the last call when it is the same world and its files haven't
/// changed, else from the world loaded again (`play::query::load`).
fn world_query(server: &mut Server, args: &Value) -> Done {
    let world = need(arg_u32(args, "world")?, "world")?;
    let queries = match args.get("queries") {
        Some(Value::Array(a)) if !a.is_empty() => a.clone(),
        // One string of queries, one a line.
        Some(Value::String(s)) if !s.trim().is_empty() => s.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| Value::String(l.to_string())).collect(),
        None | Some(Value::Null) => return Err(Fail::Params("queries is needed".into())),
        Some(v) => return Err(Fail::Params(format!("queries is a list of queries (each words, a list or an object), not {v}"))),
    };
    let loaded = server.scene(world)?;
    let Some(kept) = server.queried.as_mut() else { return Err(fail("the world wasn't kept", "call world_query again")) };
    let answers: Vec<Value> = queries.iter().map(|q| kept.scene.answer(q)).collect();
    let errors = answers.iter().filter(|a| a.get("error").is_some()).count();
    let tail = json!({"world": world, "answered": answers.len() - errors, "errors": errors, "loaded": loaded});
    Ok(vec![lines(answers.into_iter().chain([tail]))])
}

/// Part 74: where the hero can go in a world (`play::reach`), from the map kept since the last call when the world's
/// files haven't changed; with `picture`, the picture of it too (the game run hidden, `take_shot`'s view `reach`).
fn world_reach(server: &mut Server, args: &Value) -> Done {
    let world = need(arg_u32(args, "world")?, "world")?;
    let view = match args.get("box") {
        None | Some(Value::Null) => "reach".to_string(),
        Some(Value::Array(a)) if a.len() == 4 && a.iter().all(Value::is_number) => {
            let n: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
            if (n[2] - n[0]).abs() < 1.0 || (n[3] - n[1]).abs() < 1.0 {
                return Err(Fail::Params("box is at least 1 across each way".into()));
            }
            format!("reach {} {} {} {}", n[0], n[1], n[2], n[3])
        }
        Some(v) => return Err(Fail::Params(format!("box is [x0, z0, x1, z1], not {v}"))),
    };
    let keep = arg_str(args, "file")?;
    if keep.is_some_and(|f| !f.ends_with(".png")) {
        return Err(Fail::Params("file ends with .png".into()));
    }
    let picture = arg_bool(args, "picture")? || keep.is_some() || args.get("box").is_some_and(|b| !b.is_null());
    let show = arg_bool(args, "show")?;
    let answers = server.reach(world)?.answers();
    let mut out = vec![lines(answers)];
    if picture {
        let file = keep.map_or_else(|| temp_picture(server), PathBuf::from);
        let file = std::path::absolute(&file).unwrap_or(file);
        let line = lt::take_shot(world, &view, &file.display().to_string(), None, show, Some(std::time::Duration::from_secs(240))).map_err(Fail::Tool)?;
        out.extend(picture_answer(&file, keep.is_some(), line)?);
    }
    Ok(out)
}

/// A JSON-RPC error answer.
fn solve(server: &mut Server, args: &Value) -> Done {
    use neopets_sim::level_solve as ls;
    let most = arg_u32(args, "most")?.map_or(ls::MOST, |n| n.max(1) as usize);
    let campaign = arg_bool(args, "campaign")?;
    let world = arg_u32(args, "world")?;
    if !campaign && world.is_none() {
        return Err(Fail::Params("world is needed (or campaign: true)".into()));
    }
    // Part 74: the pieces the hero can't get to in the world solved.
    let reach = match world.filter(|_| !campaign) {
        Some(pack) => server.unreached(&read_world(pack)?, pack).and_then(Result::ok),
        None => None,
    };
    let atlas = lt::SolveAtlas::of(server.catalog().ok().map(|c| &*c));
    let atlas = match (world, &reach) {
        (Some(pack), Some(u)) => atlas.with_reach(pack, u),
        _ => atlas,
    };
    let answers = match world.filter(|_| !campaign) {
        Some(pack) => ls::solve_text(pack, &read_world(pack)?, &atlas, most),
        None => {
            let file = crate::play::campaign::path();
            let text = std::fs::read_to_string(&file).map_err(|e| fail(format!("{}: {e}", lt::shown(&file)), "write the campaign first (the guide's A campaign), or solve one world"))?;
            ls::solve_campaign(&neopets_sim::campaign::Campaign::parse(&text).0, &atlas, most).map_err(|e| fail(e, "check the campaign (--campaign-check)"))?
        }
    };
    Ok(vec![lines(lt::solve_json(&answers))])
}

/// A request through the live link (part 70) and its answer; the game not open, its link off, or the game's own
/// error, as the tool's failure.
fn live(ask: Value, seconds: u64) -> Result<Value, Fail> {
    let v = crate::level_editor::live_link::call(&ask, std::time::Duration::from_secs(seconds)).map_err(Fail::Tool)?;
    match v.get("error") {
        Some(e) => Err(Fail::Tool(json!({"error": e, "fix": v.get("fix").cloned().unwrap_or_else(|| json!("call live_state to see how the game stands"))}))),
        None => Ok(v),
    }
}

fn live_state(_: &mut Server, _: &Value) -> Done {
    Ok(vec![lines([live(json!({"do": "state"}), 15)?])])
}

fn live_picture(_: &mut Server, _: &Value) -> Done {
    let mut v = live(json!({"do": "picture"}), 30)?;
    let png = v.as_object_mut().and_then(|m| m.remove("png")).and_then(|p| p.as_str().map(str::to_string)).ok_or_else(|| fail("the game sent no picture", "call live_picture again"))?;
    Ok(vec![json!({"type": "image", "data": png, "mimeType": "image/png"}), lines([v])])
}

fn live_select(_: &mut Server, args: &Value) -> Done {
    let piece = arg_u32(args, "piece")?;
    let also = arg_u32s(args, "also")?.unwrap_or_default();
    let frame = arg_bool(args, "frame")?;
    if piece.is_none() && (!frame || !also.is_empty()) {
        return Err(Fail::Params("give piece (an id), or frame: true alone to frame what is selected".into()));
    }
    Ok(vec![lines([live(json!({"do": "select", "piece": piece, "also": also, "frame": frame}), 15)?])])
}

fn live_play(_: &mut Server, args: &Value) -> Done {
    let mut ask = json!({"do": "play"});
    if let Some(from) = arg_str(args, "from")? {
        if !matches!(from, "hero" | "camera") {
            return Err(Fail::Params(format!("from is hero or camera, not \"{from}\" (point and at are their own arguments)")));
        }
        ask["from"] = json!(from);
    }
    if let Some(p) = arg_u32(args, "point")? {
        ask["point"] = json!(p);
    }
    match args.get("at") {
        None | Some(Value::Null) => {}
        Some(Value::Array(a)) if a.len() == 3 && a.iter().all(Value::is_number) => ask["at"] = json!(a),
        Some(v) => return Err(Fail::Params(format!("at is [x, y, z], not {v}"))),
    }
    match args.get("turn") {
        None | Some(Value::Null) => {}
        Some(t) if t.is_number() => ask["turn"] = t.clone(),
        Some(t) => return Err(Fail::Params(format!("turn is a number of degrees, not {t}"))),
    }
    if [ask.get("from").is_some_and(|f| f == "camera"), ask.get("point").is_some(), ask.get("at").is_some()].iter().filter(|b| **b).count() > 1 {
        return Err(Fail::Params("give one of from: camera, point or at".into()));
    }
    Ok(vec![lines([live(ask, 30)?])])
}

fn live_stop(_: &mut Server, _: &Value) -> Done {
    Ok(vec![lines([live(json!({"do": "stop"}), 30)?])])
}

fn live_read(_: &mut Server, args: &Value) -> Done {
    let flags = arg_u32s(args, "flags")?.unwrap_or_default();
    if let Some(f) = flags.iter().find(|f| **f > u32::from(u16::MAX)) {
        return Err(Fail::Params(format!("a story flag is 0 to 65535, not {f}")));
    }
    Ok(vec![lines([live(json!({"do": "read", "flags": flags}), 15)?])])
}

fn playtest(_: &mut Server, args: &Value) -> Done {
    let world = need(arg_u32(args, "world")?, "world")?;
    let goals = need(arg_strs(args, "goals")?, "goals")?;
    if goals.is_empty() {
        return Err(Fail::Params("goals is a list of at least one goal".into()));
    }
    let ticks = arg_u32(args, "ticks")?.map_or(lt::PLAYTEST_TICKS, u64::from).max(60);
    let give = arg_u32s(args, "give")?.unwrap_or_default().into_iter().map(u16::try_from).collect::<Result<Vec<u16>, _>>().map_err(|_| Fail::Params("give is a list of item numbers (0 to 65535)".into()))?;
    // Each goal one string: its first word, then the rest (a quest's name, with or without its quotes).
    let mut words = Vec::new();
    for g in &goals {
        let w = neopets_sim::playbot::split_words(g);
        match w.split_first() {
            Some((kind, rest)) if kind == "quest" && rest.len() > 1 => words.extend([kind.clone(), rest.join(" ")]),
            _ => words.extend(w),
        }
    }
    let answer = lt::playtest(world, &words, ticks, &give, arg_bool(args, "solve")?);
    if let Some(e) = answer.iter().find(|l| l.get("error").is_some()) {
        return Err(Fail::Tool(e.clone()));
    }
    let mut content = vec![lines(answer.iter().cloned())];
    let mut shown: Vec<&str> = Vec::new();
    for p in answer.iter().filter_map(|l| l.get("picture").and_then(Value::as_str)) {
        if !shown.contains(&p) {
            shown.push(p);
            if let Ok(bytes) = std::fs::read(p) {
                content.push(image(&bytes));
            }
        }
    }
    Ok(content)
}

fn balance(server: &mut Server, args: &Value) -> Done {
    let campaign = arg_bool(args, "campaign")?;
    // The player bot through the time trials (part 75) unless `bot: false`.
    let bot = args.get("bot").and_then(Value::as_bool).unwrap_or(true);
    let world = arg_u32(args, "world")?;
    if !campaign && world.is_none() {
        return Err(Fail::Params("world is needed (or campaign: true)".into()));
    }
    let atlas = lt::SolveAtlas::of(server.catalog().ok().map(|c| &*c));
    let b = match world.filter(|_| !campaign) {
        Some(pack) => crate::level_balance::judge_world(pack, &neopets_sim::level_edit::Edits::parse(&read_world(pack)?).0, &atlas, bot),
        None => {
            let file = crate::play::campaign::path();
            let text = std::fs::read_to_string(&file).map_err(|e| fail(format!("{}: {e}", lt::shown(&file)), "write the campaign first (the guide's A campaign), or judge one world"))?;
            crate::level_balance::campaign(&neopets_sim::campaign::Campaign::parse(&text).0, &atlas, bot).map_err(|e| fail(e, "check the campaign (--campaign-check)"))?
        }
    };
    Ok(vec![lines(crate::level_balance::json_lines(&b))])
}

/// Part 81: a quest read back as an outline (`quest_outline::read_quest`).
fn quest_read(_: &mut Server, args: &Value) -> Done {
    let name = need(arg_str(args, "name")?, "name")?;
    let out = match quest_scope(args)? {
        Some(sc) => crate::quest_outline::read_quest_span(&sc, name),
        None => crate::quest_outline::read_quest(need(arg_u32(args, "world")?, "world (or campaign: true, or worlds)")?, name),
    };
    match out.first() {
        Some(v) if v.get("error").is_some() => Err(Fail::Tool(v.clone())),
        _ => Ok(vec![lines(out)]),
    }
}

/// Part 81: an outline compiled into a world (`quest_outline::write_quest`), the solver's answer after it; an outline
/// refused is the tool's failure, with every answer.
fn quest_write(server: &mut Server, args: &Value) -> Done {
    let scope = quest_scope(args)?;
    let pack = match scope {
        Some(_) => 0,
        None => need(arg_u32(args, "world")?, "world (or campaign: true, or worlds)")?,
    };
    let outline = match args.get("outline") {
        Some(o @ Value::Object(_)) => o.clone(),
        None | Some(Value::Null) => return Err(Fail::Params("outline is needed".into())),
        Some(v) => return Err(Fail::Params(format!("outline is an object, not {v}"))),
    };
    let allow_disc = arg_bool(args, "allow_disc")?;
    let atlas = lt::SolveAtlas::of(server.catalog().ok().map(|c| &*c));
    let answers = match &scope {
        Some(sc) => crate::quest_outline::write_quest_span(sc, &outline, allow_disc, &atlas),
        None => crate::quest_outline::write_quest(pack, &outline, allow_disc, &atlas),
    };
    let ok = answers.iter().any(|a| a.get("outline").is_some() && a.get("ok") == Some(&Value::Bool(true)));
    if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) }
}

/// Part 124: the worlds quest_read and quest_write work across (campaign: true, or worlds), None for one world.
fn quest_scope(args: &Value) -> Result<Option<crate::quest_outline::Scope>, Fail> {
    let campaign = arg_bool(args, "campaign")?;
    let worlds = arg_u32s(args, "worlds")?;
    match (campaign, worlds) {
        (true, Some(_)) => Err(Fail::Params("give campaign: true or worlds, not both".into())),
        (true, None) => Ok(Some(crate::quest_outline::Scope::Campaign)),
        (false, Some(w)) if w.is_empty() => Err(Fail::Params("worlds is an empty list (give the quest's worlds' numbers)".into())),
        (false, Some(w)) => Ok(Some(crate::quest_outline::Scope::Worlds(w))),
        (false, None) => Ok(None),
    }
}

/// Part 78: a world's or the campaign's report made and written (`level_report::make`, `write`), its lines, then each
/// grid picture.
fn report(server: &mut Server, args: &Value) -> Done {
    let campaign = arg_bool(args, "campaign")?;
    let world = arg_u32(args, "world")?;
    let of = match world.filter(|_| !campaign) {
        Some(pack) => {
            read_world(pack)?;
            crate::level_report::Of::World(pack)
        }
        None if campaign => crate::level_report::Of::Campaign(crate::play::campaign::path()),
        None => return Err(Fail::Params("world is needed (or campaign: true)".into())),
    };
    let flag = |k: &str, default: bool| args.get(k).and_then(Value::as_bool).unwrap_or(default);
    let opts = crate::level_report::Options { bot: flag("bot", true), picture: flag("picture", true), tests: flag("tests", false) };
    let out = arg_str(args, "out")?.map_or_else(crate::level_report::reports_folder, PathBuf::from);
    // A world's map of where the hero can go (part 74) is the one world_reach keeps; a campaign's worlds are each loaded.
    let kept = match &of {
        crate::level_report::Of::World(pack) => Some((*pack, server.reach(*pack).map(crate::level_report::Reach::of).map_err(fail_words))),
        crate::level_report::Of::Campaign(_) => None,
    };
    let mut reaches = |w: u32| match &kept {
        Some((k, m)) if *k == w => m.clone(),
        _ => crate::level_report::reach(w),
    };
    let mut r = server.with_disc(|cat, lands| crate::level_report::make(&of, opts, &out, cat, lands, &mut reaches)).map_err(Fail::Tool)?;
    crate::level_report::write(&mut r, &out, &crate::level_report::file_stem(&of)).map_err(|e| fail(e, "give out a folder that can be written"))?;
    let mut content = vec![lines(std::iter::once(r.head.clone()).chain(r.sections.iter().cloned()))];
    for p in &r.pictures {
        if let Ok(bytes) = std::fs::read(p) {
            content.push(image(&bytes));
        }
    }
    Ok(content)
}

/// A failure in words (the map of where the hero can go not made, for the report and the tests).
fn fail_words(f: Fail) -> String {
    match f {
        Fail::Tool(v) => v["error"].as_str().unwrap_or("the world couldn't be loaded").to_string(),
        Fail::Params(e) => e,
    }
}

/// Part 78: a world's tests run (`world_tests::run_tests`), its tests file written first when `text` is given.
fn world_test(server: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    read_world(pack)?;
    let mut out = Vec::new();
    if let Some(text) = arg_str(args, "text")? {
        let t = crate::world_tests::parse(text);
        let file = crate::world_tests::file(pack);
        if !t.unread.is_empty() {
            let unread: Vec<Value> = t.unread.iter().map(|u| json!({"line": u.line, "test": u.text, "error": u.error, "fix": u.fix})).collect();
            return Err(Fail::Tool(json!({"error": format!("{} lines of the tests can't be read; nothing was written", unread.len()), "fix": "write each line as the guide's Tests kept with a world has them", "lines": unread})));
        }
        std::fs::write(&file, text).map_err(|e| fail(format!("{}: {e}", lt::shown(&file)), "check that the levels folder can be written"))?;
        out.push(json!({"written": lt::shown(&file), "tests": t.tests.len(), "unreadable": 0}));
    }
    if args.get("run").and_then(Value::as_bool).unwrap_or(true) {
        let tests = crate::world_tests::read(pack).map_err(Fail::Tool)?;
        // Where the hero can go (part 74), when a test asks it: the map world_reach keeps.
        let kept = crate::world_tests::needs_reach(&tests, pack).then(|| server.reach(pack).map(crate::level_report::Reach::of).map_err(fail_words));
        let mut reaches = |w: u32| kept.clone().unwrap_or_else(|| crate::level_report::reach(w));
        out.extend(server.with_disc(|cat, lands| crate::world_tests::run_tests(pack, &tests, cat, lands, &mut reaches)));
    }
    Ok(vec![lines(out)])
}

/// Part 80: the templates with their blanks (`templates::list`).
fn template_list(_: &mut Server, _: &Value) -> Done {
    let out = crate::templates::list();
    match out.as_slice() {
        [v] if v.get("error").is_some() && v.get("template").is_none() => Err(Fail::Tool(v.clone())),
        _ => Ok(vec![lines(out)]),
    }
}

/// A blank's value as `template_make` takes it: words, a number, or a list of numbers (a catalogue thing's).
fn value_words(name: &str, v: &Value) -> Result<String, Fail> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        Value::Array(a) => a.iter().map(|x| x.as_u64().map(|n| n.to_string())).collect::<Option<Vec<_>>>().map(|w| w.join(" ")).ok_or_else(|| Fail::Params(format!("values.{name} is a list of whole numbers, not {v}"))),
        _ => Err(Fail::Params(format!("values.{name} is words, a number or a list of numbers, not {v}"))),
    }
}

/// Part 80: a template filled in and put into a world (`templates::make`), the solver's answer after it; a make
/// refused is the tool's failure, with every answer.
fn template_make(server: &mut Server, args: &Value) -> Done {
    let template = need(arg_str(args, "template")?, "template")?.to_string();
    // Part 125: a quest across worlds, over the campaign's worlds or those given.
    if let Some(span) = quest_scope(args)? {
        if args.get("world").is_some_and(|v| !v.is_null()) {
            return Err(Fail::Params("give world (a template of pieces) or campaign / worlds (a quest across worlds), not both".into()));
        }
        let values = match args.get("values") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Object(m)) => m.iter().map(|(k, v)| value_words(k, v).map(|w| (k.clone(), w))).collect::<Result<Vec<_>, Fail>>()?,
            Some(v) => return Err(Fail::Params(format!("values is an object of the blanks' values, not {v}"))),
        };
        let allow_disc = arg_bool(args, "allow_disc")?;
        let cat = server.catalog().map_err(|e| fail(format!("the catalogue can't be read: {e}"), "check that private/iso-path.txt names the game's ISO"))?;
        let lookup = crate::templates::CatLookup::with(cat);
        let atlas = lt::SolveAtlas::of(Some(&*cat));
        let a = crate::templates::MakeArgs { template, world: None, span: Some(span), at: [0.0; 3], turn: 0.0, values, allow_disc };
        let answers = crate::templates::make_span(&a, &lookup, &atlas);
        let ok = answers.iter().any(|a| a.get("template").is_some() && a.get("ok") == Some(&Value::Bool(true)));
        return if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) };
    }
    let pack = need(arg_u32(args, "world")?, "world (or campaign: true, or worlds, for a quest across worlds)")?;
    let at = match args.get("at") {
        Some(Value::Array(a)) if a.len() == 3 && a.iter().all(Value::is_number) => [0, 1, 2].map(|k| a[k].as_f64().unwrap_or(0.0) as f32),
        None | Some(Value::Null) => return Err(Fail::Params("at is needed".into())),
        Some(v) => return Err(Fail::Params(format!("at is [x, y, z], not {v}"))),
    };
    let turn = match args.get("turn") {
        None | Some(Value::Null) => 0.0,
        Some(v) => v.as_f64().ok_or_else(|| Fail::Params(format!("turn is a number, not {v}")))? as f32,
    };
    let values = match args.get("values") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Object(m)) => m.iter().map(|(k, v)| value_words(k, v).map(|w| (k.clone(), w))).collect::<Result<Vec<_>, Fail>>()?,
        Some(v) => return Err(Fail::Params(format!("values is an object of the blanks' values, not {v}"))),
    };
    let allow_disc = arg_bool(args, "allow_disc")?;
    let cat = server.catalog().map_err(|e| fail(format!("the catalogue can't be read: {e}"), "check that private/iso-path.txt names the game's ISO"))?;
    let lookup = crate::templates::CatLookup::with(cat);
    let atlas = lt::SolveAtlas::of(Some(&*cat));
    let a = crate::templates::MakeArgs { template, world: Some(pack), span: None, at, turn, values, allow_disc };
    let answers = crate::templates::make(pack, &a, &lookup, &atlas);
    let ok = answers.iter().any(|a| a.get("template").is_some() && a.get("ok") == Some(&Value::Bool(true)));
    if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) }
}

/// Whose story notes a tool names: `campaign: true`, else `world`'s (part 84).
fn notes_of(args: &Value) -> Result<crate::story_notes::Whose, Fail> {
    if arg_bool(args, "campaign")? {
        return Ok(crate::story_notes::Whose::Campaign(crate::play::campaign::path()));
    }
    let pack = need(arg_u32(args, "world")?, "world (or campaign: true)")?;
    Ok(crate::story_notes::of_world(pack))
}

/// Part 84: the story notes read (`story_notes::read_json`).
fn notes_read(_: &mut Server, args: &Value) -> Done {
    let out = crate::story_notes::read_json(&notes_of(args)?);
    match out.first() {
        Some(v) if v.get("error").is_some() => Err(Fail::Tool(v.clone())),
        _ => Ok(vec![lines(out)]),
    }
}

/// Part 84: changes made to the story notes, all or none, or their whole text written (`story_notes::write_changes`,
/// `write_text`); refused, the tool's failure with every answer.
fn notes_write(_: &mut Server, args: &Value) -> Done {
    let whose = notes_of(args)?;
    let answers = match (args.get("changes").filter(|v| !v.is_null()), arg_str(args, "text")?) {
        (Some(_), Some(_)) => return Err(Fail::Params("give changes or text, not both".into())),
        (None, Some(t)) => crate::story_notes::write_text(&whose, t),
        (None, None) => return Err(Fail::Params("changes is needed (or text, the whole file)".into())),
        (Some(c), None) => match crate::story_notes::changes_from(c) {
            Ok(c) => crate::story_notes::write_changes(&whose, &c),
            Err((error, fix, k)) => vec![json!({"error": error, "fix": fix, "change": k}), json!({"ok": false, "written": false})],
        },
    };
    let ok = answers.iter().any(|a| a.get("ok") == Some(&Value::Bool(true)));
    if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) }
}

/// Part 82: a character's talks read back as outlines (`talk_outline::read_talk`).
fn talk_read(_: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let who = need(arg_str(args, "character")?, "character")?;
    let out = crate::talk_outline::read_talk(pack, who);
    match out.first() {
        Some(v) if v.get("error").is_some() => Err(Fail::Tool(v.clone())),
        _ => Ok(vec![lines(out)]),
    }
}

/// Part 82: a conversation's outline compiled into a world (`talk_outline::write_talk`); refused, the tool's failure
/// with every answer.
fn talk_write(_: &mut Server, args: &Value) -> Done {
    let pack = need(arg_u32(args, "world")?, "world")?;
    let outline = match args.get("outline") {
        Some(o @ Value::Object(_)) => o.clone(),
        None | Some(Value::Null) => return Err(Fail::Params("outline is needed".into())),
        Some(v) => return Err(Fail::Params(format!("outline is an object, not {v}"))),
    };
    let answers = crate::talk_outline::write_talk(pack, &outline, arg_bool(args, "allow_disc")?, None);
    let ok = answers.iter().any(|a| a.get("ok") == Some(&Value::Bool(true)));
    if ok { Ok(vec![lines(answers)]) } else { Err(Fail::Tool(json!({"content": [lines(answers)]}))) }
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The answer to one line from the client (None for a notification, or a line of responses to nothing).
pub(crate) fn handle(server: &mut Server, line: &str) -> Option<String> {
    let msg: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return Some(error(Value::Null, -32700, &format!("Parse error: {e}")).to_string()),
    };
    if let Value::Array(batch) = &msg {
        let answers: Vec<Value> = batch.iter().filter_map(|m| answer(server, m)).collect();
        return (!answers.is_empty()).then(|| Value::Array(answers).to_string());
    }
    answer(server, &msg).map(|v| v.to_string())
}

/// The answer to one message.
fn answer(server: &mut Server, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        // A client's answer to a request of ours (there are none) needs nothing.
        if msg.get("result").is_some() || msg.get("error").is_some() {
            return None;
        }
        return Some(error(id.unwrap_or(Value::Null), -32600, "Invalid request: no method"));
    };
    if msg.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return id.map(|id| error(id, -32600, "Invalid request: jsonrpc is \"2.0\""));
    }
    // A notification (notifications/initialized, notifications/cancelled, ...) gets no answer.
    let id = id?;
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    if !params.is_object() {
        return Some(error(id, -32602, "Invalid params: params is an object"));
    }
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL),
            "capabilities": {"tools": {}, "resources": {}},
            "serverInfo": {"name": "neopets-editor", "version": env!("CARGO_PKG_VERSION")},
            "instructions": INSTRUCTIONS,
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": TOOLS.iter().map(|t| json!({"name": t.name, "description": t.description, "inputSchema": (t.schema)()})).collect::<Vec<_>>()})),
        "tools/call" => call(server, &params),
        "resources/list" => Ok(json!({"resources": [
            {"uri": "neopets://guide", "name": "guide", "title": "Making levels: a guide for AIs", "description": "The level files, their lines, the tools and how to work (as --level-help prints it)", "mimeType": "text/markdown"},
            {"uri": "neopets://schema", "name": "schema", "title": "The level format as data", "description": "Every line, trigger, test and action with its fields (as --level-schema prints it)", "mimeType": "application/json"},
        ]})),
        "resources/read" => match params.get("uri").and_then(Value::as_str) {
            Some(uri @ "neopets://guide") => Ok(json!({"contents": [{"uri": uri, "mimeType": "text/markdown", "text": lt::GUIDE.trim_end()}]})),
            Some(uri @ "neopets://schema") => Ok(json!({"contents": [{"uri": uri, "mimeType": "application/json", "text": lt::schema_part(None, None).unwrap_or_default().to_string()}]})),
            Some(uri) => Err((-32002, format!("Resource not found: {uri} (resources/list lists them)"))),
            None => Err((-32602, "Invalid params: resources/read needs the resource's uri".to_string())),
        },
        _ => Err((-32601, format!("Method not found: {method}"))),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err((code, m)) => error(id, code, &m),
    })
}

/// `tools/call`: the tool run with its arguments.
fn call(server: &mut Server, params: &Value) -> Result<Value, (i64, String)> {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return Err((-32602, "Invalid params: tools/call needs the tool's name".into()));
    };
    let Some(tool) = TOOLS.iter().find(|t| t.name == name) else {
        return Err((-32602, format!("Unknown tool: {name} (tools/list lists them)")));
    };
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    if !args.is_object() {
        return Err((-32602, "Invalid params: arguments is an object".into()));
    }
    match (tool.run)(server, &args) {
        Ok(content) => Ok(json!({"content": content, "isError": false})),
        Err(Fail::Params(m)) => Err((-32602, format!("Invalid params for {name}: {m}"))),
        Err(Fail::Tool(e)) => Ok(json!({"content": e.get("content").cloned().unwrap_or_else(|| json!([lines([e.clone()])])), "isError": true})),
    }
}

/// The game's folder for the server: `--root DIR`, else the one this program is in or above it (the packaged
/// game's folder, or a build's project folder: one with private/iso-path.txt, a private folder or Cargo.toml), as
/// the client may start it anywhere; else the folder it was started in, as `setup::find_game_folder` left it.
fn enter_folder(rest: &[String]) -> Result<(), String> {
    if let Some(i) = rest.iter().position(|a| a == "--root") {
        let dir = rest.get(i + 1).ok_or("--root DIR: the game's folder")?;
        return std::env::set_current_dir(dir).map_err(|e| format!("--root {dir}: {e}"));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Some(d) = exe.parent().and_then(|d| exe_folder(d, |d| d.join("private").is_dir() || d.join("Cargo.toml").is_file())) {
        std::env::set_current_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    Ok(())
}

/// The game's folder from this program's: the nearest of it and the three above it that `marked` holds.
pub(crate) fn exe_folder(exe_dir: &Path, marked: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    exe_dir.ancestors().take(4).find(|d| marked(d)).map(Path::to_path_buf)
}

/// Where the protocol's lines go: standard output as it was, with anything else this program prints turned to
/// standard error (Windows), so that only the protocol is ever on standard output.
fn protocol_out() -> Box<dyn Write> {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsHandle as _;
        use windows::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle};
        let _ = std::io::stdout().flush();
        if let Ok(own) = std::io::stdout().as_handle().try_clone_to_owned() {
            // SAFETY: the process's own standard handles, swapped before any other thread prints.
            unsafe {
                if let Ok(err) = GetStdHandle(STD_ERROR_HANDLE) {
                    let _ = SetStdHandle(STD_OUTPUT_HANDLE, err);
                }
            }
            return Box::new(std::fs::File::from(own));
        }
    }
    Box::new(std::io::stdout())
}

/// `--mcp [--root DIR]`: serves until standard input ends.
pub(crate) fn serve(rest: &[String]) -> i32 {
    if let Err(e) = enter_folder(rest) {
        eprintln!("{e}");
        return 2;
    }
    let mut out = protocol_out();
    eprintln!("neopets-editor {} (MCP on standard input and output) in {}", env!("CARGO_PKG_VERSION"), std::env::current_dir().map(|d| d.display().to_string()).unwrap_or_default());
    let mut server = Server::default();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle(&mut server, &line) {
            if writeln!(out, "{reply}").and_then(|()| out.flush()).is_err() {
                break;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use neopets_sim::level_edit as le;

    fn ask(server: &mut Server, line: &str) -> Value {
        serde_json::from_str(&handle(server, line).expect("an answer")).expect("JSON")
    }

    #[test]
    fn answers_initialize_ping_and_notifications() {
        let mut s = Server::default();
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#);
        assert_eq!(a["id"], 1);
        assert_eq!(a["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(a["result"]["serverInfo"]["name"], "neopets-editor");
        assert_eq!(a["result"]["capabilities"], json!({"tools": {}, "resources": {}}));
        assert!(a["result"]["instructions"].as_str().unwrap().contains("neopets://guide"));
        // No version asked: this server's.
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":"x","method":"initialize"}"#);
        assert_eq!((a["id"].as_str(), a["result"]["protocolVersion"].as_str()), (Some("x"), Some(PROTOCOL)));
        // A notification has no answer, a known one or not.
        assert_eq!(handle(&mut s, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#), None);
        assert_eq!(handle(&mut s, r#"{"jsonrpc":"2.0","method":"notifications/whatever","params":{}}"#), None);
        assert_eq!(ask(&mut s, r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#), json!({"jsonrpc": "2.0", "id": 7, "result": {}}));
        // A response to nothing needs nothing.
        assert_eq!(handle(&mut s, r#"{"jsonrpc":"2.0","id":3,"result":{}}"#), None);
    }

    /// Part 72: docs/LEVEL-AI-TOOLS.md is the reference the tool list makes (it can't go stale), with every tool and
    /// its arguments; the skill file for Claude Code teaches the loop with the commands it names.
    #[test]
    fn the_tool_reference_is_made_from_the_tool_list() {
        let doc = include_str!("../../../docs/LEVEL-AI-TOOLS.md").replace("\r\n", "\n");
        let made = tool_reference();
        assert!(doc.trim_end() == made.trim_end(), "docs/LEVEL-AI-TOOLS.md isn't what the tool list makes: write it again with `neopets-app --level-tools > docs/LEVEL-AI-TOOLS.md`");
        for t in TOOLS {
            assert!(made.contains(&format!("\n## {}\n\n{}\n", t.name, t.description)), "{}", t.name);
            for k in (t.schema)()["properties"].as_object().unwrap().keys() {
                assert!(made.contains(&format!("- `{k}` (")), "{} {k}", t.name);
            }
        }
        assert!(made.contains("- `world` (integer, needed): one of the user's worlds"), "a needed argument");
        assert!(made.contains("(a list of numbers)"), "a list's type");
        let skill = include_str!("../../../docs/level-skill/SKILL.md").replace("\r\n", "\n");
        assert!(skill.starts_with("---\nname: neo-rs-levels\ndescription: "), "the skill's front matter");
        for w in ["--level-new", "--level-shot", "--level-check", "--level-solve", "--level-script", "--level-op", "--level-help", "--mcp", "LEVEL-AI-TOOLS.md"] {
            assert!(skill.contains(w), "the skill file has no {w}");
            assert!(lt::GUIDE.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn lists_its_tools_and_resources() {
        let mut s = Server::default();
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        let tools = a["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        for n in ["world_new", "catalog", "schema", "world_read", "world_write", "check", "picture", "run_script", "import", "export", "names_find", "names_unnamed", "name_set", "name_clear", "solve", "world_change", "world_query", "live_state", "live_picture", "live_select", "live_play", "live_stop", "live_read", "text_fit", "fonts", "playtest", "balance", "quest_read", "quest_write", "world_reach", "world_place", "report", "world_test", "template_list", "template_make", "notes_read", "notes_write", "talk_read", "talk_write", "world_layout", "world_interior", "world_propose", "proposal_read", "proposal_clear", "world_copy", "script_info", "world_style", "world_dress", "world_looks", "game_quests", "quest_map"] {
            assert!(names.contains(&n), "{n}");
        }
        // Part 70: the guide has each live tool; part 72: each tool.
        for n in &names {
            assert!(lt::GUIDE.contains(&format!("`{n}`")), "the guide has no `{n}`");
        }
        for t in tools {
            assert_eq!(t["inputSchema"]["type"], "object", "{t}");
            assert!(t["description"].as_str().unwrap().len() > 40, "{t}");
            for r in t["inputSchema"]["required"].as_array().unwrap() {
                assert!(t["inputSchema"]["properties"].get(r.as_str().unwrap()).is_some(), "{t}");
            }
        }
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":3,"method":"resources/list"}"#);
        assert_eq!(a["result"]["resources"][0]["uri"], "neopets://guide");
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"neopets://guide"}}"#);
        assert_eq!(a["result"]["contents"][0]["mimeType"], "text/markdown");
        assert!(a["result"]["contents"][0]["text"].as_str().unwrap().starts_with("# Making levels"));
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":5,"method":"resources/read","params":{"uri":"neopets://schema"}}"#);
        let schema: Value = serde_json::from_str(a["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(schema["format"], le::HEADER);
        // The schema tool, one table and word: in process, no disc.
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"schema","arguments":{"table":"actions","word":"fade"}}}"#);
        assert_eq!(a["result"]["isError"], false);
        let v: Value = serde_json::from_str(a["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(v["forms"][0]["syntax"], "fade out|in [SECONDS] [white|black|rgb R G B] [wait]");
        assert_eq!(v["forms"][0]["fields"][0]["default"], json!(0.5));
    }

    #[test]
    fn refuses_what_it_cannot_do() {
        let mut s = Server::default();
        let code = |a: &Value| a["error"]["code"].as_i64();
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/frobnicate"}"#)), Some(-32601));
        assert_eq!(code(&ask(&mut s, "{not json")), Some(-32700));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1}"#)), Some(-32600));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#)), Some(-32600));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"ping","params":[1]}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"nope"}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"schema","arguments":"x"}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_read","arguments":{"world":"big"}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_read","arguments":{}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"picture","arguments":{"world":91000,"view":"sideways"}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"resources/read","params":{}}"#)), Some(-32602));
        // Part 71's tools: their kind and numbers checked before the catalogue or the names file is read.
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"name_set","arguments":{"kind":"model"}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"name_set","arguments":{"kind":"model","numbers":[909,"x"]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"name_set","arguments":{"kind":"model","numbers":[909,3],"tags":[1]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"name_clear","arguments":{"numbers":[1]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"names_find","arguments":{"limit":"all"}}}"#)), Some(-32602));
        // Part 68's world_query: its world and queries checked before the world is loaded.
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_query","arguments":{"queries":["height 0 0"]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_query","arguments":{"world":91000}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_query","arguments":{"world":91000,"queries":[]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_query","arguments":{"world":91000,"queries":7}}}"#)), Some(-32602));
        // Part 74's world_reach: its world and box checked before the world is loaded.
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_reach","arguments":{}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_reach","arguments":{"world":91000,"box":[1,2,3]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_reach","arguments":{"world":91000,"box":[0,0,0.5,9]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_reach","arguments":{"world":91000,"file":"x.jpg"}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"resources/read","params":{"uri":"neopets://nothing"}}"#)), Some(-32002));
        // A tool that fails says why and what to do, as a result.
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"schema","arguments":{"table":"spells"}}}"#);
        assert_eq!(a["result"]["isError"], true);
        let e: Value = serde_json::from_str(a["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert!(e["error"].is_string() && e["fix"].is_string(), "{e}");
        // Part 67: world_change needs its ops, and refuses a world of the disc (before any file is read), with the
        // summary after the error.
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"world_change","arguments":{"world":91000}}}"#)), Some(-32602));
        let a = ask(&mut s, r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"world_change","arguments":{"world":1023,"ops":{"op":"delete","id":1}}}}"#);
        assert_eq!(a["result"]["isError"], true);
        let said: Vec<Value> = a["result"]["content"][0]["text"].as_str().unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert!(said[0]["error"].as_str().unwrap().contains("isn't one of the user's") && said[1]["summary"] == true && said[1]["written"] == false, "{said:?}");
        // Part 70: the live tools' arguments checked before the game is asked.
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"live_select","arguments":{}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"live_select","arguments":{"also":[2],"frame":true}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"live_play","arguments":{"at":[1,2]}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"live_play","arguments":{"from":"camera","point":2}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"live_play","arguments":{"from":"moon"}}}"#)), Some(-32602));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"live_read","arguments":{"flags":[70000]}}}"#)), Some(-32602));
        // A batch is answered as one, its notifications left out.
        let a = ask(&mut s, r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"notifications/initialized"}]"#);
        assert_eq!(a.as_array().map(Vec::len), Some(1));
    }

    #[test]
    fn the_live_tools_say_when_the_game_isnt_open() {
        // Part 70: no link file (no game open with its link on): a failure saying so and how to turn it on.
        if crate::level_editor::live_link::file().exists() {
            return;
        }
        let mut s = Server::default();
        for name in ["live_state", "live_picture", "live_stop", "live_read"] {
            let a = ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{name}","arguments":{{}}}}}}"#));
            assert_eq!(a["result"]["isError"], true, "{a}");
            let e: Value = serde_json::from_str(a["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
            assert!(e["error"].as_str().unwrap().contains("isn't open with its live link on"), "{e}");
            assert!(e["fix"].as_str().unwrap().contains("File > AI live link"), "{e}");
        }
    }

    #[test]
    fn ends_at_the_end_of_its_input() {
        // The serving loop reads lines until there are none; the same loop over a finished reader ends.
        let mut s = Server::default();
        let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\n";
        let answers: Vec<String> = std::io::Cursor::new(input).lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()).filter_map(|l| handle(&mut s, &l)).collect();
        assert_eq!(answers.len(), 1);
    }

    #[test]
    fn finds_the_game_folder_from_its_own() {
        let root = Path::new("/games/neo");
        let marked = |d: &Path| d == root;
        assert_eq!(exe_folder(&root.join("target").join("release"), marked), Some(root.to_path_buf()));
        assert_eq!(exe_folder(root, marked), Some(root.to_path_buf()));
        assert_eq!(exe_folder(Path::new("/elsewhere/bin"), marked), None);
    }
}
