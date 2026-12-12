//! The level tools on the command line, for people and AIs who write a level's file by hand (docs/LEVEL-AI.md):
//!
//! - `--level-help`: the guide to the files and these tools.
//! - `--level-tools [--json]` (part 72): the MCP tools, each with what it does and its arguments, made from the tool
//!   list (docs/LEVEL-AI-TOOLS.md is its Markdown); `--json`: one line a tool, as `tools/list` gives it.
//! - `--level-new "NAME"`: a new world of the user's; prints its number and file.
//! - `--level-check WORLD|FILE`: every problem in a level's file, by line, with what to write instead.
//! - `--level-catalog [KIND] [WORDS...]`: what the disc has to put in a level, with the numbers the file uses (read
//!   from the disc once and kept in the levels folder as catalog.txt; `--level-catalog rebuild` reads it again).
//! - `--level-scenery WORLD [X Z RADIUS]`: the pieces of a disc world's scenery (its trees, flowers, rocks, walls),
//!   with the numbers `add N scenery` copies them by, their sizes and where they stand; `kits` those read as building
//!   kit pieces (part 56), with what their surfaces are made of.
//! - `--level-script FILE [--show]`: the game run with the editor's script commands, in a hidden window unless
//!   `--show` (`level_editor::script_plan`).
//! - `--level-import WORLD [--show]`: a new world of the user's built on a disc world's land, with the characters
//!   and items the game puts there brought in as pieces; prints its number and file. `--level-import FILE.world`:
//!   a world file brought in as a new world of the user's.
//! - `--level-export WORLD [FILE.world]`: one of the user's worlds as one world file (its level file and its sculpted
//!   ground), to share or keep; prints the file.
//! - `--level-shot WORLD [top|all|camera ID|X Y Z X Y Z] OUT.png [--show]`: a picture of a world with each piece's
//!   id written on it. Part 69's pictures for AIs (ai_pics.rs): `grid [X0 Z0 X1 Z1]` (from straight above with a
//!   grid, a north arrow, a scale and the pieces' ids and names), `piece ID` (one piece from four sides) and part 74's
//!   `reach [X0 Z0 X1 Z1]` (the grid tinted by where the hero can go);
//!   `--before FILE.png` puts an earlier picture beside the new one; `--json` prints the picture's JSON line alone.
//! - `--level-op WORLD [FILE.json|-]`: a batch of operations on a world (part 67, `level_op`), answered in JSON.
//! - `--level-sheet KIND [PACK|all] FILE.png [--page N] [--json]` (part 69): a contact sheet of a catalogue kind's
//!   pictures, each tile with the numbers the level file uses.
//! - `--campaign-check [FILE]`: the user's campaign (docs/EDITOR-ROADMAP.md part 51; the levels folder's campaign.txt
//!   when no file is named): its lines, its start, its worlds and the ways between them.
//! - `--level-schema [TABLE] [WORD]` (part 65): the level format as one JSON object, from the tables the parser reads
//!   by (`level_edit::LINE_FORMS` and the rest).
//! - `--json` (part 65) on `--level-catalog`, `--level-check`, `--level-script` and `--level-shot`: their answers as JSON
//!   Lines, one object a line (a failure is `{"error": ..., "fix": ...}`).
//! - `--mcp [--root DIR]` (part 66): these tools as an MCP server on standard input and output (`crate::mcp`).
//! - `--level-name KIND NUMBERS... NAME [tags A, B]` (part 71, thing_names.rs): the user's own name and tags for one of
//!   the disc's things, kept in names.txt beside the levels; the catalogue searches them (`--find`, `find`, and its
//!   own words) and lists the things not named yet (`--unnamed`).
//! - `--level-solve WORLD|FILE|campaign [FILE] [--json] [--most N]`: can it be finished (docs/EDITOR-ROADMAP.md part
//!   73; `neopets_sim::level_solve`): a way through its quests, or the first step that can't be reached and why.
//! - `--level-query WORLD QUERY ARGS... [--json]`, `--level-query WORLD --from FILE|- [--json]`: where things are in a
//!   world (part 68; play/query.rs): `height`, `walk`, `free`, `near` and `line`, one query or a file's (or standard
//!   input's) lines answered from one load.
//! - `--level-live REQUEST [--out FILE.png]` (part 70, `level_editor::live_link`): one request to the game the user
//!   has open, through its live link (File > AI live link), its answer a JSON line.
//! - `--level-playtest WORLD GOAL... [--ticks N] [--give ID]... [--solve] [--json]` (part 75,
//!   play/autopilot/playbot.rs): the player bot plays the world headless at full speed toward its goals (with
//!   `--solve`, following part 73's way through), and answers with what it did, the goals it reached and when, and
//!   where it got stuck and why, with a picture from above each place it got stuck.
//! - `--level-balance WORLD|FILE|campaign [FILE] [--json] [--no-bot]`: fair fights and prices (docs/EDITOR-ROADMAP.md
//!   part 77; `crate::level_balance`, `neopets_sim::level_balance`): the fights against what the hero has by then, the
//!   prices against the NeoPoints there are by then, the time trials against the player bot's time (part 75).
//! - `--level-quest WORLD read NAME [--json]` and `--level-quest WORLD write FILE.json|- [--allow-disc]` (part 81,
//!   quest_outline.rs): a quest read back as an outline, and an outline compiled into the world's lines. WORLD may be
//!   `campaign` or worlds' numbers with commas (part 124, `neopets_sim::quest_span`): a quest across worlds.
//! - `--level-reach WORLD [--json] [--picture OUT.png [--box X0 Z0 X1 Z1]] [--show]`: where the hero can go (part 74;
//!   play/reach.rs): the places he gets to from the world's ways in by walking, jumping, climbing, riding and doors,
//!   the pieces he has to get to but can't (with the fix), the places that trap him, and a picture of it.
//! - `--level-place WORLD FILE.json|-|JSON|WORDS... [--json]` (part 79, `level_op::place_cli`): where a piece put by
//!   something (in front of a piece, against a wall, in a ring, along a path, facing something) would go, nothing
//!   written.
//! - `--level-report WORLD|campaign [FILE] [--json] [--out DIR] [--no-bot] [--no-picture] [--tests]` (part 78,
//!   level_report.rs): one report of a world or a campaign, from the other tools' answers (where the hero can go
//!   among them), as Markdown and JSON files, a grid picture and a picture of where he can go.
//! - `--level-test WORLD [--json]` (part 78, world_tests.rs): the tests a world keeps beside its level file
//!   (`WORLD.tests.txt`), each answered pass or fail with what happened.
//! - `--level-templates [--json]` and `--level-make TEMPLATE WORLD at X Y Z [turn T] [with] NAME=VALUE ...
//!   [--allow-disc] [--json]` (part 80, templates.rs): the templates with their blanks, and one filled in and put into
//!   a world.
//! - `--level-notes WORLD|campaign [--json]`, `--level-notes WORLD|campaign set|add|remove WORDS...` and
//!   `--level-notes WORLD|campaign write FILE.json|-` (part 84, story_notes.rs): the story notes of the user's campaign
//!   (or of a world in none) read, and changed an entry at a time, all or none.
//! - `--level-talk WORLD read CHARACTER [--json]` and `--level-talk WORLD write FILE.json|- [--allow-disc]` (part 82,
//!   talk_outline.rs): a character's conversation read back as an outline, and one written as an outline compiled
//!   into its talk, all or none.
//! - `--level-layout WORLD FILE.json|- [--dry]` (part 83, play/layout.rs): a place laid out in big steps (the ground
//!   from a description, rooms, streets and plots from a sketch, paths between places, things scattered by rules),
//!   all or none.
//! - `--level-proposal WORLD [read | accept N...|all | reject N...|all | clear]` (part 85, proposal.rs): the changes
//!   waiting for a world as a proposal (`--level-op WORLD FILE --propose` keeps them), read, accepted or rejected.
//! - `--level-interior OUTSIDE DOOR [like PACK] [size W D H] [kit PACK] [into WORLD] [name "NAME"] [--dry]` (part 104,
//!   level_interior.rs): an interior made for a house's door, linked both ways, all or none.
//! - `--level-copy PACK [WORLD] [--import] [--show] [--json]` and `--level-script-info WORLD [--json]` (part 102,
//!   script_info.rs): an editable copy of a world of the disc that keeps its own level script (`base PACK script`),
//!   and that script listed (its triggers, characters, placed objects, story flags and doors).
//! - `--level-style PACK [again] [--picture OUT.png]`, `--level-dress WORLD like PACK [area X0 Z0 X1 Z1] [--seed N]
//!   [--no-houses] [--dry] [--propose]` and `--level-looks WORLD [like PACK] [--picture OUT.png]` (part 126,
//!   play/style.rs): how a disc world is dressed (its things, buildings, groups and fences), measured at run time; a
//!   world of the user's dressed the same way (houses on its empty plots, fences, groups, then the rest); how a world
//!   looks.
//! - `--level-graph campaign|W1,W2|W [--quest NAME] [--flag N|VALUE] [--json] [--markdown [FILE]] [--picture OUT.png]`
//!   (part 86, quest_map.rs): the quest map of a campaign or of worlds, its problems each with a fix.
//! - `--level-game-quests [story|side] [WORDS...] [--summary] [--json]` (part 125, game_quests.rs): the game's own
//!   quests from the disc's quest rows, with their steps, flags, areas, worlds and joins, and what they have in common.

use crate::level_editor::{folder, path};
use neopets_sim::level_edit::{self as le, Action, Edits, Piece, Thing};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) const GUIDE: &str = include_str!("../../../docs/LEVEL-AI.md");

/// A line to standard output; a reader that stops early (`| head`) just ends the listing.
macro_rules! out {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($t)*);
    }};
}

/// The catalogue file's first line (its form changes, it is read again).
const CATALOG_HEADER: &str = "neo-rs catalog 15";

/// The tool the command line asks for, run: Some(exit code), or None when it asks for none (the game starts).
pub fn run() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or(&[]);
    Some(match args.first()?.as_str() {
        "--level-help" => {
            out!("{}", GUIDE.trim_end());
            0
        }
        "--level-tools" => {
            if rest.iter().any(|a| a == "--json") {
                for t in crate::mcp::TOOLS {
                    out!("{}", json!({"name": t.name, "description": t.description, "inputSchema": (t.schema)()}));
                }
            } else {
                out!("{}", crate::mcp::tool_reference().trim_end());
            }
            0
        }
        "--level-new" => new(rest),
        "--level-check" => check(rest),
        "--level-catalog" => catalog(rest),
        "--level-scenery" => scenery(rest),
        "--level-script" => script(rest),
        "--level-shot" => shot(rest),
        "--level-sheet" => sheet(rest),
        "--level-import" => import(rest),
        "--level-export" => export(rest),
        "--level-op" => crate::level_op::run(rest),
        "--level-place" => crate::level_op::place_cli(rest),
        "--campaign-check" => campaign_check(rest),
        "--level-schema" => {
            let words: Vec<&str> = rest.iter().map(String::as_str).filter(|a| !a.starts_with("--")).collect();
            match schema_part(words.first().copied(), words.get(1).copied()) {
                Ok(v) => {
                    out!("{v}");
                    0
                }
                Err(e) => {
                    out!("{e}");
                    1
                }
            }
        }
        "--mcp" => crate::mcp::serve(rest),
        "--level-name" => crate::thing_names::command(rest),
        "--level-solve" => solve(rest),
        "--level-query" => query(rest),
        "--level-live" => crate::level_editor::live_link::command(rest),
        "--level-text-fit" => crate::text_fit::cli(rest),
        "--level-playtest" => playtest_command(rest),
        "--level-balance" => crate::level_balance::command(rest),
        "--level-quest" => crate::quest_outline::run(rest),
        "--level-reach" => reach(rest),
        "--level-report" => crate::level_report::command(rest),
        "--level-test" => crate::world_tests::command(rest),
        "--level-templates" => crate::templates::run_list(rest),
        "--level-make" => crate::templates::run_make(rest),
        "--level-notes" => crate::story_notes::command(rest),
        "--level-talk" => crate::talk_outline::run(rest),
        "--level-layout" => crate::play::layout::cli(rest),
        "--level-interior" => crate::level_interior::cli(rest),
        "--level-proposal" => crate::proposal::command(rest),
        "--level-script-info" => crate::script_info::command(rest),
        "--level-copy" => crate::script_info::copy_command(rest),
        "--level-style" => crate::play::style::style_cli(rest),
        "--level-dress" => crate::play::style::dress_cli(rest),
        "--level-looks" => crate::play::style::looks_cli(rest),
        "--level-graph" => crate::quest_map::command(rest),
        "--level-game-quests" => crate::game_quests::command(rest),
        _ => return None,
    })
}

/// A new world of the user's: the first free number, a name and a start; its number and file printed.
fn new(rest: &[String]) -> i32 {
    match new_world(&rest.join(" ")) {
        Ok(pack) => {
            out!("{pack} {}", shown(&path(pack)));
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// The first of the user's world numbers with no level file, if one is left.
pub(crate) fn free_world() -> Option<u32> {
    use crate::play::quests::{USER_WORLDS, USER_WORLD_COUNT};
    (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).find(|p| !path(*p).exists())
}

/// A new world of the user's (`--level-new`, the MCP's `world_new`): the first free number, `name` (or "World N"),
/// a start at 0 0 0.
pub(crate) fn new_world(name: &str) -> Result<u32, String> {
    use crate::play::quests::{USER_WORLDS, USER_WORLD_COUNT};
    let pack = free_world().ok_or(format!("All {USER_WORLD_COUNT} of the user's worlds are made"))?;
    let name = if name.trim().is_empty() { format!("World {}", pack - USER_WORLDS + 1) } else { name.trim().to_string() };
    let edits = Edits { level: Some(le::NewLevel { name, ..le::NewLevel::default() }), start: Some(le::Place::default()), ..Edits::default() };
    crate::level_editor::save(pack, &edits).map_err(|e| format!("{}: {e}", shown(&path(pack))))?;
    Ok(pack)
}

/// `--level-check WORLD|FILE [--json]`: the file's problems, by line (`check_level`); with `--json` one object a
/// problem (`problem_json`) and then `{errors, warnings, summary, notes}`.
fn check(rest: &[String]) -> i32 {
    let json = rest.iter().any(|a| a == "--json");
    let Some(target) = rest.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("--level-check WORLD (a number) or FILE [--json]");
        return 2;
    };
    let (file, pack) = match target.parse::<u32>() {
        Ok(n) => (path(n), n),
        Err(_) => {
            let f = std::path::PathBuf::from(target);
            let n = f.file_stem().and_then(|s| s.to_str()?.parse().ok()).unwrap_or(0);
            (f, n)
        }
    };
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => {
            if json {
                out!("{}", json!({"error": format!("{}: {e}", shown(&file)), "fix": "give a world's number (its file in the levels folder) or a level file that is there"}));
            } else {
                eprintln!("{}: {e}", shown(&file));
            }
            return 2;
        }
    };
    let cat = Catalog::get(false);
    let reach = check_reach(&text, pack, &file);
    let checked = check_level(&text, pack, &file.with_extension("land"), cat.as_ref().map_err(String::as_str), &mut land_meshes, reach.as_ref().map(|r| r.as_ref().map_err(String::clone)));
    if json {
        for p in &checked.problems {
            out!("{}", checked.problem_json(&shown(&file), &text, p));
        }
        out!("{}", checked.totals());
    } else {
        for n in &checked.notes {
            out!("({n})");
        }
        for p in &checked.problems {
            out!("{}:{}: {}: {}", shown(&file), p.line, if p.error { "error" } else { "warning" }, p.message);
            // A fix kept apart from its message (the text's, part 76, and the solver's, part 73) on the next line.
            if let Some(fix) = checked.fixes.get(&(p.line, p.message.clone())) {
                out!("    fix: {fix}");
            }
        }
        let errors = checked.errors();
        out!("{errors} errors, {} warnings. {}", checked.problems.len() - errors, checked.summary);
    }
    i32::from(checked.errors() > 0)
}

/// Part 74 for `--level-check`: the pieces the hero can't get to, for a level the solver looks at (`play::reach`), the
/// world loaded without a window from its file; only when `file` is world `pack`'s own file in the levels folder.
fn check_reach(text: &str, pack: u32, file: &Path) -> Option<Result<crate::play::reach::Unreached, String>> {
    if !crate::play::reach::asked(&Edits::parse(text).0) {
        return None;
    }
    Some(world_reach(pack, file))
}

/// The pieces of world `pack` the hero can't get to (`play::reach::unreached_of`), when `file` is its own file in the
/// levels folder (the world is loaded from there).
fn world_reach(pack: u32, file: &Path) -> Result<crate::play::reach::Unreached, String> {
    let same = match (std::fs::canonicalize(file), std::fs::canonicalize(path(pack))) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if !same {
        return Err(format!("{} isn't world {pack}'s file in the levels folder (name the world by its number)", shown(file)));
    }
    crate::play::reach::unreached_of(pack)
}

/// What `--level-check` finds in a level's text: its problems by line, what couldn't be checked, and what it has.
pub(crate) struct Checked {
    pub(crate) problems: Vec<le::Problem>,
    /// The fixes that come apart from their problems' messages (the text's, part 76, and the solver's, part 73), by
    /// the problem's line and message.
    pub(crate) fixes: BTreeMap<(usize, String), String>,
    /// Which check found a problem, by its line and message, for those the file's own lines and the disc's things
    /// didn't (part 78's report sorts them by it): "text" (part 76), "walk" (the walking meshes), "reach" (part 74),
    /// "solve" (part 73), "balance" (part 77) or "notes" (part 84: a story flag the story notes give no meaning).
    pub(crate) from: BTreeMap<(usize, String), &'static str>,
    pub(crate) notes: Vec<String>,
    pub(crate) summary: String,
}

/// Analyses a check runs, already run by its caller so that each runs once (part 78's report): the solver's answers
/// (part 73) and the fights and prices judged (part 77), the world's own findings taken from them. None: the check
/// runs its own.
#[derive(Clone, Copy, Default)]
pub(crate) struct Ran<'a> {
    pub(crate) solved: Option<&'a neopets_sim::level_solve::Answers>,
    pub(crate) balanced: Option<&'a neopets_sim::level_balance::Balance>,
}

impl Checked {
    pub(crate) fn errors(&self) -> usize {
        self.problems.iter().filter(|p| p.error).count()
    }

    /// Which check found problem `p` (`from`): "file" for the file's own lines and the disc's things.
    pub(crate) fn found_by(&self, p: &le::Problem) -> &'static str {
        self.from.get(&(p.line, p.message.clone())).copied().unwrap_or("file")
    }

    /// What to write instead for problem `p`: its own fix (the solver's), else the one its message holds
    /// (`problem_fix`).
    pub(crate) fn fix(&self, text: &str, p: &le::Problem) -> Option<String> {
        self.fixes.get(&(p.line, p.message.clone())).cloned().or_else(|| problem_fix(text, p))
    }

    /// Problem `p` as JSON (`problem_json`), with its own fix when it has one.
    pub(crate) fn problem_json(&self, file: &str, text: &str, p: &le::Problem) -> Value {
        let mut v = problem_json(file, text, p);
        v["fix"] = json!(self.fix(text, p));
        v
    }

    /// The last line of the JSON answer: `{errors, warnings, summary, notes}`.
    pub(crate) fn totals(&self) -> Value {
        let errors = self.errors();
        json!({"errors": errors, "warnings": self.problems.len() - errors, "summary": self.summary, "notes": self.notes})
    }
}

/// A level's text checked as world `pack`'s (`level_edit::check`, then the disc's own things from the catalogue, then
/// its walks against its walking meshes: a flat world's made from its land file `land_file`, a world on a disc
/// world's land read by `lands`). `reach` (part 74): the pieces the hero can't get to in the world as its file is
/// (`play::reach`), for a level the solver looks at; Err says why they weren't worked out; None, not asked.
pub(crate) fn check_level(
    text: &str,
    pack: u32,
    land_file: &Path,
    cat: Result<&Catalog, &str>,
    lands: &mut dyn FnMut(u32) -> Result<Vec<neopets_sim::nav::NavMesh>, String>,
    reach: Option<Result<&crate::play::reach::Unreached, String>>,
) -> Checked {
    check_level_with(text, pack, land_file, cat, lands, reach, Ran::default())
}

/// `check_level`, with the solver's answers and the balance taken from `ran` when its caller has run them (part 78).
pub(crate) fn check_level_with(
    text: &str,
    pack: u32,
    land_file: &Path,
    cat: Result<&Catalog, &str>,
    lands: &mut dyn FnMut(u32) -> Result<Vec<neopets_sim::nav::NavMesh>, String>,
    reach: Option<Result<&crate::play::reach::Unreached, String>>,
    ran: Ran,
) -> Checked {
    let user = crate::play::quests::is_user_world(pack);
    let (edits, mut problems) = le::check(text, pack, user);
    let mut notes = Vec::new();
    match cat {
        Ok(cat) => cat.problems(&edits, &le::piece_lines(text), pack, &mut problems),
        Err(e) => notes.push(format!("the disc's own things weren't checked: {e}")),
    }
    // Part 76: the text against where the game shows it, in the disc's fonts (read once and kept), each warning with
    // its fix apart (as the solver's below).
    let mut fixes = BTreeMap::new();
    let mut from = BTreeMap::new();
    let measures = match crate::text_fit::disc() {
        Ok(d) => Some(d.measures()),
        Err(e) => {
            notes.push(format!("the text wasn't measured: the game's fonts weren't read: {e}"));
            None
        }
    };
    for (p, fix) in crate::text_fit::check(&edits, text, pack, cat.ok().map(|c| &c.lines[..]), measures.as_ref()) {
        fixes.insert((p.line, p.message.clone()), fix);
        from.insert((p.line, p.message.clone()), "text");
        problems.push(p);
    }
    // A user's flat world's walks with no way on its walking meshes, made as the game makes them (part 42), with its
    // sculpted ground from the land file beside it.
    if user && edits.level.as_ref().is_none_or(|l| l.base.is_none()) {
        let mut src = neopets_sim::navbuild::Source::of(&edits);
        if let (Some(t), Ok(bytes)) = (src.terrain.as_mut(), std::fs::read(land_file)) {
            let _ = t.read_bytes(&bytes);
        }
        let lines = le::piece_lines(text);
        for (id, message) in neopets_sim::navbuild::walk_problems(&edits, &src.build().meshes) {
            let line = lines.get(&id).copied().unwrap_or(0);
            from.insert((line, message.clone()), "walk");
            problems.push(le::Problem { line, error: false, message });
        }
    }
    // Part 58: a user's world on a disc world's land, against that land's walking meshes (read from the disc).
    if let Some(land) = edits.level.as_ref().and_then(|l| l.base).filter(|_| user) {
        match lands(land) {
            Ok(meshes) => {
                let lines = le::piece_lines(text);
                for (id, message) in neopets_sim::navbuild::walk_problems(&edits, &meshes) {
                    let (line, message) = (lines.get(&id).copied().unwrap_or(0), format!("{message} (world {land}'s land)"));
                    from.insert((line, message.clone()), "walk");
                    problems.push(le::Problem { line, error: false, message });
                }
            }
            Err(e) => notes.push(format!("the walks and spawners weren't checked against world {land}'s walking mesh: {e}")),
        }
    }
    // Part 102: a copy that keeps its land's script, against that script: what it switches off, the characters that
    // stand in for the land's, and where the user's changes and the script clash, each on its line with its fix.
    if let Some(land) = edits.level.as_ref().filter(|l| l.keep_script && user).and_then(|l| l.base) {
        match crate::script_info::read(land) {
            Ok(s) => {
                for (line, message, fix) in crate::script_info::problems(&s, &edits, text, pack) {
                    if let Some(f) = fix {
                        fixes.insert((line, message.clone()), f);
                    }
                    from.insert((line, message.clone()), "script");
                    problems.push(le::Problem { line, error: false, message });
                }
            }
            Err(e) => notes.push(format!("the land's script wasn't checked: {e}")),
        }
    }
    // Part 73: what keeps its quests from being finished, each on its piece's line with its fix (the ways to nowhere
    // and the quests nothing starts are said above already).
    if crate::play::reach::asked(&edits) {
        let mut atlas = SolveAtlas::of(cat.ok());
        let lines = le::piece_lines(text);
        // Part 74: the pieces the hero has to get to but can't, each on its line with its fix.
        match reach {
            Some(Ok(u)) => {
                for (id, (why, fix)) in u {
                    let line = lines.get(id).copied().unwrap_or(0);
                    let message = format!("the hero can't get to it: {why}");
                    fixes.insert((line, message.clone()), fix.clone());
                    from.insert((line, message.clone()), "reach");
                    problems.push(le::Problem { line, error: false, message });
                }
                atlas = atlas.with_reach(pack, u);
            }
            Some(Err(e)) => notes.push(format!("where the hero can go wasn't worked out, so every piece was taken as reached: {e}")),
            None => {}
        }
        let own;
        let answers = match ran.solved {
            Some(a) => a,
            None => {
                own = neopets_sim::level_solve::solve_world(pack, &edits, &atlas, neopets_sim::level_solve::MOST_CHECK);
                &own
            }
        };
        for f in answers.findings.iter().filter(|f| f.world == pack && !matches!(f.kind, "way" | "start")) {
            let line = f.id.and_then(|i| lines.get(&i).copied()).unwrap_or(0);
            fixes.insert((line, f.message.clone()), f.fix.clone());
            from.insert((line, f.message.clone()), "solve");
            problems.push(le::Problem { line, error: false, message: f.message.clone() });
        }
    }
    // Part 77: fights far too strong for what the hero has by then (or trivially weak where they end a quest), and
    // prices out of reach when a fight needs what they buy, each on its piece's line with its fix (a price above all
    // the NeoPoints there are is part 73's, said once).
    if crate::level_balance::judges(&edits) {
        let own;
        let b = match ran.balanced {
            Some(b) => b,
            None => {
                own = crate::level_balance::world(pack, &edits, &SolveAtlas::of(cat.ok()));
                &own
            }
        };
        let lines = le::piece_lines(text);
        for f in b.findings.iter().filter(|f| f.world == pack) {
            let line = f.id.and_then(|i| lines.get(&i).copied()).unwrap_or(0);
            if fixes.insert((line, f.message.clone()), f.fix.clone()).is_none() {
                from.insert((line, f.message.clone()), "balance");
                problems.push(le::Problem { line, error: false, message: f.message.clone() });
            }
        }
        // (A campaign's balance handed in has every world's notes: this world's alone.)
        notes.extend(b.notes.iter().filter(|n| n.message.contains("weren't judged") && (ran.balanced.is_none() || n.world.is_none_or(|w| w == pack))).map(|n| n.message.clone()));
    }
    // Part 84: the story flags it sets or tests that its story notes (its campaign's, or its own) give no meaning, each
    // on the line that first uses it with its fix; only when it has notes.
    for (line, message, fix) in crate::story_notes::check(&edits, text, pack) {
        fixes.insert((line, message.clone()), fix);
        from.insert((line, message.clone()), "notes");
        problems.push(le::Problem { line, error: false, message });
    }
    // A terrain layer's problem (part 40) is on its line.
    for p in problems.iter_mut().filter(|p| p.line == 0) {
        if let Some(n) = p.message.strip_prefix("layer ").and_then(|r| r.split_whitespace().next()) {
            p.line = text.lines().position(|l| l.split_whitespace().take(2).eq(["layer", n])).map_or(0, |i| i + 1);
        }
    }
    problems.sort_by_key(|p| (p.line, !p.error));
    Checked { summary: summary(&edits, pack), problems, fixes, from, notes }
}

/// A problem as `--level-check --json` gives it: `{file, line, level, message, fix}`.
pub(crate) fn problem_json(file: &str, text: &str, p: &le::Problem) -> Value {
    json!({"file": file, "line": p.line, "level": if p.error { "error" } else { "warning" }, "message": p.message, "fix": problem_fix(text, p)})
}

/// What to write instead: the hint a message ends with in brackets when it says what to do, else for an error the
/// form (or forms) its line's first word takes (`level_edit::LINE_FORMS`); None when there is nothing to add.
pub(crate) fn problem_fix(text: &str, p: &le::Problem) -> Option<String> {
    const DO: &[&str] = &["add", "make", "use", "put", "give", "keep", "write", "set", "take", "move", "paint", "roll", "type", "start", "starts", "remove", "change", "name", "turns", "action", "hurt", "names"];
    let m = p.message.trim_end();
    if let Some(open) = m.strip_suffix(')').and_then(|m| m.rfind('(')) {
        let hint = &m[open + 1..m.len() - 1];
        if hint.contains('`') || hint.split(|c: char| !c.is_alphanumeric()).any(|w| DO.contains(&w)) {
            return Some(hint.to_string());
        }
    }
    if !p.error {
        return None;
    }
    let w = text.lines().nth(p.line.checked_sub(1)?)?.split_whitespace().next()?;
    let forms: Vec<&str> = le::forms_with(le::LINE_FORMS, w).map(|f| f.syntax).collect();
    Some(if forms.is_empty() { format!("a line starts with one of: {}", le::form_words(le::LINE_FORMS)) } else { format!("write the line as {}", forms.join(", or as ")) })
}

/// What the solver (part 73) asks of the disc and of the other worlds: the catalogue's worlds, entries, land doors and
/// enemies, the level files, and the game's story flags (the quest rows' start and done flags, read from the disc the
/// first time a level tests a flag).
pub(crate) struct SolveAtlas {
    worlds: BTreeSet<u32>,
    entries: BTreeMap<u32, BTreeSet<u32>>,
    doors: BTreeSet<(u32, u32)>,
    enemies: BTreeMap<(u32, u32), bool>,
    names: BTreeMap<(u32, u32), String>,
    story: std::cell::OnceCell<Vec<neopets_sim::mappage::Quest>>,
    /// Part 74: the pieces the hero can't get to, by world and id (why, and the fix), from the map of where he can go.
    reach: BTreeMap<(u32, u32), (String, String)>,
}

impl SolveAtlas {
    /// With the catalogue (read from the disc the first time, as `--level-catalog` reads it).
    pub(crate) fn new() -> SolveAtlas {
        SolveAtlas::of(Catalog::get(false).ok().as_ref())
    }

    /// With this catalogue (none: nothing known of the disc).
    pub(crate) fn of(cat: Option<&Catalog>) -> SolveAtlas {
        let mut a = SolveAtlas {
            worlds: BTreeSet::new(),
            entries: BTreeMap::new(),
            doors: BTreeSet::new(),
            enemies: BTreeMap::new(),
            names: BTreeMap::new(),
            story: std::cell::OnceCell::new(),
            reach: BTreeMap::new(),
        };
        let Some(cat) = cat else { return a };
        a.worlds = cat.numbers("world", 1).into_iter().map(|v| v[0]).collect();
        for v in cat.numbers("entry", 2) {
            a.entries.entry(v[0]).or_default().insert(v[1]);
        }
        a.doors = cat.numbers("door", 2).into_iter().map(|v| (v[0], v[1])).collect();
        for l in &cat.lines {
            let mut w = l.split_whitespace();
            if w.next() != Some("character") {
                continue;
            }
            if let (Some(Ok(r)), Some(Ok(o))) = (w.next().map(str::parse::<u32>), w.next().map(str::parse::<u32>)) {
                a.enemies.insert((r, o), l.ends_with("(Enemy)"));
                // `character REGION RECORD NAME (GROUP)`
                let name = w.collect::<Vec<_>>().join(" ");
                let name = name.rsplit_once(" (").map_or(name.as_str(), |(n, _)| n).trim();
                if !name.is_empty() {
                    a.names.insert((r, o), name.to_string());
                }
            }
        }
        a
    }

    /// With world `pack`'s pieces the hero can't get to (part 74's map, `play::reach`).
    pub(crate) fn with_reach(mut self, pack: u32, unreached: &crate::play::reach::Unreached) -> SolveAtlas {
        self.reach.extend(unreached.iter().map(|(&id, w)| ((pack, id), w.clone())));
        self
    }
}

impl neopets_sim::level_solve::Atlas for SolveAtlas {
    fn level(&self, pack: u32) -> Option<String> {
        std::fs::read_to_string(path(pack)).ok()
    }
    fn world(&self, pack: u32) -> Option<bool> {
        (!self.worlds.is_empty()).then(|| self.worlds.contains(&pack))
    }
    fn entries(&self, pack: u32) -> Option<BTreeSet<u32>> {
        self.entries.get(&pack).cloned()
    }
    fn land_door(&self, pack: u32, door: u32) -> Option<bool> {
        self.worlds.contains(&pack).then(|| self.doors.contains(&(pack, door)))
    }
    fn enemy(&self, region: u32, record: u32) -> Option<bool> {
        self.enemies.get(&(region, record)).copied()
    }
    fn character(&self, region: u32, record: u32) -> Option<String> {
        self.names.get(&(region, record)).cloned()
    }
    fn story_flag(&self, flag: u32) -> Option<String> {
        let quests = self.story.get_or_init(|| story_quests().unwrap_or_default());
        neopets_sim::mappage::flag_gloss(quests, flag as i32)
    }
    fn unreached(&self, pack: u32, id: u32) -> Option<(String, String)> {
        self.reach.get(&(pack, id)).cloned()
    }
}

/// The game's quest rows (SPEC-0049 Quest rows: their titles and start and done flags), read from the disc.
fn story_quests() -> Result<Vec<neopets_sim::mappage::Quest>, String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let iso = neopets_data::iso_path(&root, None)?;
    let mut disc = neopets_data::Disc::open(&iso)?;
    disc.verify_neopets()?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
    let design = neopets_data::design::DesignTables::parse(&index.read(&mut disc, neopets_data::design::RESOURCE)?)?;
    let Some(t) = design.tables.get(1) else { return Ok(Vec::new()) };
    let text = |p: u32| t.string(p).map(<[u8]>::to_vec).unwrap_or_default();
    Ok((0..t.count).filter_map(|i| t.record(i)).filter_map(|r| neopets_sim::mappage::Quest::read(r, &text)).collect())
}

/// `--level-solve WORLD|FILE|campaign [FILE] [--json] [--most N]` (part 73): whether the world's quests (or the
/// campaign's, its worlds together) can be finished from the start: a way through, step by step, or the first step
/// that can't be reached and why, with the fix; and the orders of doing things that lock a quest for good. With `--json`
/// the answers are JSON lines (`solve_json`), and nothing else is on standard output. The exit code is 1 while it
/// can't be finished (or wasn't within the bound), 2 when there was nothing to solve.
fn solve(rest: &[String]) -> i32 {
    use neopets_sim::level_solve as ls;
    let json = rest.iter().any(|a| a == "--json");
    let mut most = ls::MOST;
    let mut words: Vec<&str> = Vec::new();
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => {}
            "--most" => match it.next().and_then(|n| n.parse::<usize>().ok()) {
                Some(n) if n > 0 => most = n,
                _ => return solve_fail(json, "--most needs a number of states above 0".into(), "--level-solve WORLD --most 500000"),
            },
            w => words.push(w),
        }
    }
    let usage = "--level-solve WORLD (a number), FILE, or campaign [FILE]; add --json for JSON lines";
    let Some(&target) = words.first() else { return solve_fail(json, "--level-solve needs a world".into(), usage) };
    let atlas = SolveAtlas::new();
    let answers = if target == "campaign" {
        let file = words.get(1).map_or_else(crate::play::campaign::path, std::path::PathBuf::from);
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) => return solve_fail(json, format!("{}: {e}", shown(&file)), "write the campaign first (docs/LEVEL-AI.md, A campaign), or name its file"),
        };
        match ls::solve_campaign(&neopets_sim::campaign::Campaign::parse(&text).0, &atlas, most) {
            Ok(a) => a,
            Err(e) => return solve_fail(json, e, "check the campaign (--campaign-check)"),
        }
    } else {
        let (file, pack) = match target.parse::<u32>() {
            Ok(n) => (path(n), n),
            Err(_) => {
                let f = std::path::PathBuf::from(target);
                let n = f.file_stem().and_then(|s| s.to_str()?.parse().ok()).unwrap_or(0);
                (f, n)
            }
        };
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) => return solve_fail(json, format!("{}: {e}", shown(&file)), "name one of the user's worlds (--level-catalog userworld) or a level file"),
        };
        // Part 74: the pieces the hero can't get to in it, from the world loaded as its file is.
        let atlas = match world_reach(pack, &file) {
            Ok(u) => atlas.with_reach(pack, &u),
            Err(e) => {
                eprintln!("where the hero can go wasn't worked out, so every piece is taken as reached: {e}");
                atlas
            }
        };
        ls::solve_text(pack, &text, &atlas, most)
    };
    if json {
        for v in solve_json(&answers) {
            out!("{v}");
        }
    } else {
        for l in answers.lines() {
            out!("{l}");
        }
    }
    i32::from(!answers.finished && !answers.goals.is_empty())
}

fn solve_fail(json: bool, error: String, fix: &str) -> i32 {
    if json {
        out!("{}", serde_json::json!({ "error": error, "fix": fix }));
    } else {
        eprintln!("{error} ({fix})");
    }
    2
}

/// The solver's answers as JSON lines (part 73, for `--level-solve --json` and the MCP server): first
/// `{"solve": [WORLDS], "start", "finished", "goals", "states", "most", "bound"}`, then the way through, a step a line
/// (`{"step": N, "world", "id", "text"}`), each quest (`{"quest": NAME, "world", "id", "steps", "reached", "started",
/// "done", "way": [TEXTS]}`), each finding (`{"finding": KIND, "world", "id", "message", "fix"}`) and each note
/// (`{"note": TEXT, "world", "id"}`).
pub(crate) fn solve_json(a: &neopets_sim::level_solve::Answers) -> Vec<serde_json::Value> {
    use serde_json::json;
    let mut out = vec![json!({ "solve": a.worlds, "start": a.start, "finished": a.finished, "goals": a.goals, "states": a.states, "most": a.most, "bound": a.bounded })];
    for (i, s) in a.way.iter().enumerate() {
        out.push(json!({ "step": i + 1, "world": s.world, "id": s.id, "text": s.text }));
    }
    for q in &a.quests {
        let way: Vec<&str> = q.way.iter().map(|s| s.text.as_str()).collect();
        out.push(json!({ "quest": q.name, "world": q.world, "id": q.id, "steps": q.steps, "reached": q.reached, "started": q.started, "done": q.done, "way": way }));
    }
    for f in &a.findings {
        out.push(json!({ "finding": f.kind, "world": f.world, "id": f.id, "message": f.message, "fix": f.fix }));
    }
    for n in &a.notes {
        out.push(json!({ "note": n.message, "world": n.world, "id": n.id }));
    }
    out
}

/// A disc world's walking meshes, read from the disc as the game reads them when the world loads.
pub(crate) fn land_meshes(pack: u32) -> Result<Vec<neopets_sim::nav::NavMesh>, String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let iso = neopets_data::iso_path(&root, None)?;
    let mut disc = neopets_data::Disc::open(&iso)?;
    disc.verify_neopets()?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
    let bytes = index.read(&mut disc, pack)?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
    Ok(neopets_data::navmesh::navmeshes(&bytes, &chain.chunks)
        .into_iter()
        .map(|m| neopets_sim::nav::NavMesh { kind: m.kind, triangles: m.triangles, neighbours: m.neighbours, table: m.table })
        .collect())
}

/// `--level-query WORLD QUERY ARGS... [--json]` or `--level-query WORLD --from FILE|- [--json]` (part 68): where things are
/// in a world (play/query.rs), the world loaded once and each query answered on its own line: one query from the words
/// after the world's number, or every line of FILE (`-`: standard input; a line of words, or a JSON array or object;
/// blank lines and `#` lines skipped). With `--json` each answer is a JSON line (a failure `{"error", "fix"}`) and nothing
/// else goes to standard output; without, a sentence. 0 when every query was answered, 1 when one wasn't, 2 for no world.
fn query(rest: &[String]) -> i32 {
    use crate::play::query;
    use serde_json::Value;
    let json = rest.iter().any(|a| a == "--json");
    let words: Vec<&String> = rest.iter().filter(|a| *a != "--json").collect();
    let say = |v: &Value| {
        if json {
            out!("{v}");
        } else {
            out!("{}", query::said(v));
        }
    };
    let Some(world) = words.first().and_then(|w| w.parse::<u32>().ok()) else {
        say(&query::error("--level-query needs a world's number first", format!("--level-query WORLD QUERY ARGS... [--json] or --level-query WORLD --from FILE (queries: {})", query::USAGE)));
        return 2;
    };
    let lines: Vec<Value> = match words.get(1).map(|w| w.as_str()) {
        Some("--from") => {
            let Some(file) = words.get(2) else {
                say(&query::error("--from needs a file (or - for standard input)", "--level-query WORLD --from FILE"));
                return 2;
            };
            let text = if file.as_str() == "-" {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut s).map(|_| s)
            } else {
                std::fs::read_to_string(file.as_str())
            };
            let text = match text {
                Ok(t) => t,
                Err(e) => {
                    say(&query::error(format!("{file}: {e}"), "name a file of queries, one a line"));
                    return 2;
                }
            };
            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|l| if l.starts_with('{') || l.starts_with('[') { serde_json::from_str(l).unwrap_or_else(|_| Value::String(l.to_string())) } else { Value::String(l.to_string()) })
                .collect()
        }
        Some(_) => vec![Value::Array(words[1..].iter().map(|w| Value::String(w.to_string())).collect())],
        None => {
            say(&query::error("--level-query needs a query after the world", format!("one of: {}", query::USAGE)));
            return 2;
        }
    };
    let mut scene = match query::load(world) {
        Ok(s) => s,
        Err(e) => {
            say(&e);
            return 2;
        }
    };
    let mut failed = false;
    for q in &lines {
        let v = scene.answer(q);
        failed |= v.get("error").is_some();
        say(&v);
    }
    i32::from(failed)
}

/// `--level-reach WORLD [--json] [--picture OUT.png [--box X0 Z0 X1 Z1]] [--show]` (part 74): where the hero can go
/// in a world (play/reach.rs), the world loaded once without a window: with `--json` its answers as JSON lines (the
/// map's head `{"reach": WORLD, ...}`, then `{"problem": "unreached", ...}` for each piece he can't get to and
/// `{"problem": "trap", ...}` for each place that traps him), nothing else on standard output; without, sentences.
/// `--picture` takes the picture too (the game run hidden, `take_shot`'s view `reach`), its JSON line last. 0 when
/// nothing is out of reach and nothing traps him, 1 when something is, 2 when the world couldn't be loaded.
fn reach(rest: &[String]) -> i32 {
    let usage = "--level-reach WORLD [--json] [--picture OUT.png [--box X0 Z0 X1 Z1]] [--show]";
    let json = rest.iter().any(|a| a == "--json");
    let show = rest.iter().any(|a| a == "--show");
    let fail = |error: String, fix: &str| {
        if json {
            out!("{}", json!({"error": error, "fix": fix}));
        } else {
            eprintln!("{error} ({fix})");
        }
        2
    };
    let mut world = None;
    let mut picture: Option<String> = None;
    let mut bx: Option<Vec<f32>> = None;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" | "--show" => {}
            "--picture" => match it.next().filter(|f| f.ends_with(".png")) {
                Some(f) => picture = Some(f.clone()),
                None => return fail("--picture needs a .png file".into(), usage),
            },
            "--box" => {
                let n: Vec<f32> = it.by_ref().take(4).filter_map(|v| v.parse::<f32>().ok()).collect();
                if n.len() != 4 || (n[2] - n[0]).abs() < 1.0 || (n[3] - n[1]).abs() < 1.0 {
                    return fail("--box needs X0 Z0 X1 Z1, at least 1 across each way".into(), usage);
                }
                bx = Some(n);
            }
            w => match w.parse::<u32>() {
                Ok(n) if world.is_none() => world = Some(n),
                _ => return fail(format!("{w}: not a world's number or one of the flags"), usage),
            },
        }
    }
    let Some(world) = world else { return fail("--level-reach needs a world's number".into(), usage) };
    let map = match crate::play::query::load(world) {
        Ok(scene) => crate::play::reach::of_scene(&scene),
        Err(e) => {
            if json {
                out!("{e}");
            } else {
                eprintln!("{}", crate::play::query::said(&e));
            }
            return 2;
        }
    };
    if json {
        for v in map.answers() {
            out!("{v}");
        }
    } else {
        for l in map.said() {
            out!("{l}");
        }
    }
    if let Some(file) = picture {
        let view = bx.map_or_else(|| "reach".to_string(), |n| format!("reach {} {} {} {}", n[0], n[1], n[2], n[3]));
        match take_shot(world, &view, &file, None, show, None) {
            Ok(v) if json => out!("{v}"),
            Ok(v) => out!("picture {}: {} x {}, world {world} from straight above, green where the hero gets to, red where he doesn't", file, v["width"], v["height"]),
            Err(e) => {
                if json {
                    out!("{e}");
                } else {
                    eprintln!("the picture wasn't taken: {}", e["error"].as_str().unwrap_or(""));
                }
                return 2;
            }
        }
    }
    i32::from(!map.lost.is_empty() || !map.traps.is_empty())
}

/// `--campaign-check [FILE]`: the campaign's problems, by line (`neopets_sim::campaign::check`, with the user's worlds'
/// level files from the levels folder), and what it holds.
fn campaign_check(rest: &[String]) -> i32 {
    let file = rest.first().map_or_else(crate::play::campaign::path, std::path::PathBuf::from);
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{}: {e}", shown(&file));
            return 2;
        }
    };
    let (c, problems) = neopets_sim::campaign::check(&text, &|w| std::fs::read_to_string(path(w)).ok());
    for p in &problems {
        out!("{}:{}: {}: {}", shown(&file), p.line, if p.error { "error" } else { "warning" }, p.message);
    }
    let errors = problems.iter().filter(|p| p.error).count();
    let pictures = c.worlds.iter().filter(|&&w| crate::play::campaign::map_png(w).exists()).count();
    out!(
        "{errors} errors, {} warnings. \"{}\": {} worlds ({pictures} with map pictures), starting in {}; {} flags, {} values, {} items, {} NP; {} credit lines {}",
        problems.len() - errors,
        c.name,
        c.worlds.len(),
        c.start.map_or("nowhere".to_string(), |(w, p)| format!("world {w}{}", p.map_or(String::new(), |p| format!(" at point {p}")))),
        c.flags.len(),
        c.values.len(),
        c.items.len(),
        c.money,
        c.lines.len(),
        match c.credits {
            neopets_sim::campaign::CreditsMode::Before => "before the game's",
            neopets_sim::campaign::CreditsMode::After => "after the game's",
            neopets_sim::campaign::CreditsMode::Only => "in place of the game's",
        }
    );
    i32::from(errors > 0)
}

/// A file's name as the tools print it (with forward slashes, as on the command line).
pub(crate) fn shown(file: &std::path::Path) -> String {
    file.display().to_string().replace('\\', "/")
}

/// What a level has, in a line.
fn summary(edits: &Edits, pack: u32) -> String {
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for p in edits.pieces.values() {
        *kinds.entry(le::piece_word(p)).or_default() += 1;
    }
    let actions: usize = edits.pieces.values().map(|p| if let Piece::Event(e) = p { e.actions.len() } else { 0 }).sum();
    let name = edits.level.as_ref().map_or(String::new(), |l| format!(" \"{}\"", l.name));
    // "plants" is its own plural.
    let list: Vec<String> = kinds.iter().map(|(k, n)| format!("{n} {k}{}", if *n == 1 || k.ends_with('s') { "" } else { "s" })).collect();
    format!("World {pack}{name}: {}{}", if list.is_empty() { "nothing placed".to_string() } else { list.join(", ") }, if actions > 0 { format!(" ({actions} event actions)") } else { String::new() })
}

/// The catalogue's lines (catalog.txt, read from the disc the first time; the user's worlds as they are now), for the
/// tools that answer from it (part 71's names, the MCP server).
pub(crate) fn catalog_lines() -> Result<Vec<String>, String> {
    Catalog::get(false).map(|c| c.lines)
}

/// Part 67: a check of the disc's own things a level names (its characters, models, items, worlds, ...) against the
/// catalogue the levels folder keeps, without reading the disc; None when there is none yet (`--level-catalog` makes
/// it) or it is of an older form.
pub(crate) fn kept_catalog_check() -> Option<impl Fn(&str, &Edits, u32) -> Vec<le::Problem>> {
    let text = std::fs::read_to_string(folder().join("catalog.txt")).ok().filter(|t| t.lines().next() == Some(CATALOG_HEADER))?;
    let mut cat = Catalog { lines: text.lines().skip(1).map(str::to_string).collect() };
    cat.user_worlds();
    Some(move |text: &str, edits: &Edits, pack: u32| {
        let mut out = Vec::new();
        cat.problems(edits, &le::piece_lines(text), pack, &mut out);
        out
    })
}

/// Part 80: the catalogue's lines as the levels folder keeps them (with the user's worlds as they are now), without
/// reading the disc; None when there is none yet or it is of an older form.
pub(crate) fn catalog_kept_lines() -> Option<Vec<String>> {
    let text = std::fs::read_to_string(folder().join("catalog.txt")).ok().filter(|t| t.lines().next() == Some(CATALOG_HEADER))?;
    let mut cat = Catalog { lines: text.lines().skip(1).map(str::to_string).collect() };
    cat.user_worlds();
    Some(cat.lines)
}

/// What the disc has to put in a level, one entry a line (`KIND NUMBERS... NAME`), as `--level-catalog` lists it.
pub(crate) struct Catalog {
    pub(crate) lines: Vec<String>,
}

impl Catalog {
    /// The catalogue: the levels folder's catalog.txt, or the disc read again (with `rebuild`, or when there is none),
    /// and the user's worlds as they are now.
    pub(crate) fn get(rebuild: bool) -> Result<Catalog, String> {
        let file = folder().join("catalog.txt");
        let cached = std::fs::read_to_string(&file).ok().filter(|t| !rebuild && t.lines().next() == Some(CATALOG_HEADER));
        let lines: Vec<String> = match cached {
            Some(text) => text.lines().skip(1).map(str::to_string).collect(),
            None => {
                eprintln!("Reading the disc's worlds for the catalogue (once; kept in {})...", shown(&file));
                let lines = build()?;
                let _ = std::fs::create_dir_all(folder());
                let text = std::iter::once(CATALOG_HEADER.to_string()).chain(lines.iter().cloned()).collect::<Vec<_>>().join("\n") + "\n";
                if let Err(e) = std::fs::write(&file, text) {
                    eprintln!("{}: {e}", shown(&file));
                }
                lines
            }
        };
        let mut cat = Catalog { lines };
        cat.user_worlds();
        Ok(cat)
    }

    /// The user's worlds' lines (`userworld N NAME`) as the worlds are now, after the disc's worlds.
    pub(crate) fn user_worlds(&mut self) {
        self.lines.retain(|l| !l.starts_with("userworld "));
        let at = self.lines.iter().position(|l| !l.starts_with("world ")).unwrap_or(self.lines.len());
        self.lines.splice(at..at, crate::level_editor::user_worlds().into_iter().map(|(p, name)| format!("userworld {p} {name}")));
    }

    /// The entries of a kind, each with its first `n` numbers.
    fn numbers(&self, kind: &str, n: usize) -> BTreeSet<Vec<u32>> {
        self.lines
            .iter()
            .filter_map(|l| {
                let mut w = l.split_whitespace();
                (w.next() == Some(kind)).then_some(())?;
                let v: Vec<u32> = w.take(n).map_while(|x| x.parse().ok()).collect();
                (v.len() == n).then_some(v)
            })
            .collect()
    }

    /// What only the disc knows: the worlds, characters, models, items, chests, breakables, music and lines a level
    /// names.
    fn problems(&self, edits: &Edits, lines: &BTreeMap<u32, usize>, pack: u32, out: &mut Vec<le::Problem>) {
        let worlds: BTreeSet<u32> = self.numbers("world", 1).into_iter().chain(self.numbers("userworld", 1)).map(|v| v[0]).collect();
        let characters = self.numbers("character", 2);
        let models = self.numbers("model", 2);
        // The models with a clip of their own (part 45).
        let clips: BTreeSet<Vec<u32>> = self
            .lines
            .iter()
            .filter(|l| l.starts_with("model ") && l.contains(" clip "))
            .filter_map(|l| l.split_whitespace().skip(1).take(2).map(|x| x.parse().ok()).collect::<Option<Vec<u32>>>())
            .collect();
        let items: BTreeSet<u32> = self.numbers("item", 1).into_iter().map(|v| v[0]).collect();
        let mut unseen = Vec::new();
        // Part 56: the kit pieces (`kit PACK KIND scenery TREE LEAF PIECE ...` or `kit PACK KIND model OBJECT ...`), by
        // their numbers, with their kinds.
        let kits: BTreeMap<Vec<u32>, String> = self
            .lines
            .iter()
            .filter_map(|l| {
                let w: Vec<&str> = l.split_whitespace().collect();
                let n = |k: usize| w.get(k).and_then(|x| x.parse::<u32>().ok());
                match w.get(..4)? {
                    ["kit", _, kind, "scenery"] => Some((vec![n(1)?, n(4)?, n(5)?, n(6)?], kind.to_string())),
                    ["kit", _, kind, "model"] => Some((vec![n(1)?, n(4)?], kind.to_string())),
                    _ => None,
                }
            })
            .collect();
        let solid_models: BTreeSet<Vec<u32>> = self.lines.iter().filter(|l| l.starts_with("model ") && l.split_whitespace().any(|x| x == "solid")).filter_map(|l| l.split_whitespace().skip(1).take(2).map(|x| x.parse().ok()).collect::<Option<Vec<u32>>>()).collect();
        // Part 48: an item is shown in every world, its own model or its home world's; "no model" is seen nowhere.
        let everywhere: BTreeSet<u32> = self.lines.iter().filter(|l| l.starts_with("item ") && l.contains("(shown in every world")).filter_map(|l| l.split_whitespace().nth(1)?.parse().ok()).collect();
        let chests = self.numbers("chest", 2);
        let digs = self.numbers("dig", 2);
        let foliage = self.numbers("foliage", 2);
        let effects: BTreeSet<i32> = self.numbers("effect", 1).into_iter().map(|v| v[0] as i32).collect();
        let breakables = self.numbers("breakable", 2);
        let music: BTreeSet<u32> = self.numbers("music", 1).into_iter().map(|v| v[0]).collect();
        // The game's books (part 50).
        let books: BTreeSet<u32> = self.numbers("book", 1).into_iter().map(|v| v[0]).collect();
        let mut line_counts: BTreeMap<u32, u32> = BTreeMap::new();
        for v in self.numbers("line", 2) {
            let c = line_counts.entry(v[0]).or_default();
            *c = (*c).max(v[1] + 1);
        }
        // The disc world a user's world is built on (`base PACK`, docs/EDITOR-ROADMAP.md part 26).
        if let Some(b) = edits.level.as_ref().and_then(|l| l.base) {
            let disc: BTreeSet<u32> = self.numbers("world", 1).into_iter().map(|v| v[0]).collect();
            if !disc.contains(&b) {
                out.push(le::Problem { line: 0, error: true, message: format!("the world is built on world {b}'s land, which isn't a world of the disc (--level-catalog world)") });
            }
        }
        // Part 104: a joined world is a flat one of the user's that isn't an interior and joins this one back.
        if let Some(level) = edits.level.as_ref().filter(|l| l.base.is_none() && !l.interior && crate::play::quests::is_user_world(pack)) {
            for (&edge, &w) in &level.joins {
                let say = |m: String| le::Problem { line: 0, error: true, message: m };
                if w == pack {
                    continue;
                }
                if !crate::play::quests::is_user_world(w) || w == crate::play::race::RACE_WORLD || !path(w).exists() {
                    out.push(say(format!("the {} edge joins world {w}, which isn't one of the user's worlds with a level file (--level-new \"NAME\" makes one)", edge.word())));
                    continue;
                }
                let (other, _) = Edits::parse(&std::fs::read_to_string(path(w)).unwrap_or_default());
                let o = other.level.unwrap_or_default();
                if o.base.is_some() || o.interior {
                    out.push(say(format!("the {} edge joins world {w}, which is {}: only the user's flat worlds join edge to edge", edge.word(), if o.interior { "an interior" } else { "built on a disc world's land" })));
                } else if o.joins.get(&edge.opposite()) != Some(&pack) {
                    out.push(le::Problem { line: 0, error: false, message: format!("the {} edge joins world {w}, but its {} edge doesn't join this one (add join {pack} {} to world {w}): the hero can walk over but not back", edge.word(), edge.opposite().word(), edge.opposite().word()) });
                }
            }
        }
        let mut err = |id: u32, message: String| out.push(le::Problem { line: lines.get(&id).copied().unwrap_or(0), error: true, message });
        // A piece named by its kind and id.
        let who = |id: u32| edits.pieces.get(&id).map_or(format!("{id}"), |p| format!("{} {id}", le::piece_word(p)));
        let item = |id: u32| items.contains(&id);
        let world = |p: u32| p == pack || worlds.contains(&p) || (crate::play::quests::is_user_world(p) && path(p).exists());
        // A user's world's points (doors and go into it).
        let points_of = |p: u32| -> Option<BTreeSet<u32>> {
            crate::play::quests::is_user_world(p).then(|| {
                let (e, _) = Edits::parse(&std::fs::read_to_string(path(p)).unwrap_or_default());
                e.pieces.iter().filter(|(_, x)| matches!(x, Piece::Point(_))).map(|(k, _)| *k).collect()
            })
        };
        // Part 59: the land's doors (a world on a disc world's land).
        let base = edits.level.as_ref().and_then(|l| l.base);
        let land_doors: BTreeSet<u32> = base.map_or_else(BTreeSet::new, |b| self.numbers("door", 2).into_iter().filter(|v| v[0] == b).map(|v| v[1]).collect());
        let way = |id: u32, a: &Action, err: &mut dyn FnMut(u32, String)| match *a {
            Action::LandDoor { door } if base.is_some() && !land_doors.contains(&door) => {
                let b = base.unwrap_or(0);
                err(id, format!("{} takes door {door} of world {b}'s land, which has {} (--level-catalog door {b})", who(id), if land_doors.is_empty() { "no doors".to_string() } else { format!("doors 0 to {}", land_doors.len() - 1) }))
            }
            Action::Warp { pack: p, .. } | Action::Go { pack: p, .. } | Action::Exit { pack: p, .. } if !world(p) => {
                err(id, format!("{} goes to world {p}, which isn't a world of the disc or one of the user's (--level-catalog world)", who(id)))
            }
            Action::Go { pack: p, point } | Action::Exit { pack: p, point } if p != pack && point != 0 && points_of(p).is_some_and(|s| !s.contains(&point)) => {
                err(id, format!("{} goes to point {point} of world {p}, which has no point {point}", who(id)))
            }
            Action::Warp { pack: p, .. } if crate::play::quests::is_user_world(p) => {
                err(id, format!("{} warps to world {p}, one of the user's: use go {p} POINT (0 is its start)", who(id)))
            }
            Action::Line { pack: p, n } => match line_counts.get(&p) {
                None => err(id, format!("{} shows line {n} of world {p}, which has no lines (--level-catalog line)", who(id))),
                Some(&c) if n >= c => err(id, format!("{} shows line {n} of world {p}, which has lines 0 to {}", who(id), c - 1)),
                _ => {}
            },
            Action::Give { item: i, .. } | Action::Take { item: i, .. } if !item(i) => {
                err(id, format!("{} gives or takes item {i}, which the disc doesn't have (--level-catalog item)", who(id)))
            }
            // Part 45: an added model's clip, or the world's own placed object's.
            Action::Animate { id: m, object: false, .. } => {
                if let Some(Piece::Added(le::Added { thing: Thing::Model { pack: p, object }, .. })) = edits.pieces.get(&m) {
                    if !clips.contains(&vec![*p, *object]) {
                        err(id, format!("{} animates model {m}, object {object} of world {p}, which has no clip of its own (--level-catalog model {p} lists clip SECONDS)", who(id)))
                    }
                }
            }
            Action::Animate { id: o, object: true, .. } => {
                let p = edits.level.as_ref().and_then(|l| l.base).unwrap_or(pack);
                if worlds.contains(&p) && !clips.contains(&vec![p, o]) {
                    err(id, format!("{} animates object {o} of world {p}, which has no model with a clip of its own (--level-catalog model {p} lists clip SECONDS)", who(id)))
                }
            }
            _ => {}
        };
        for (&id, p) in &edits.pieces {
            let fight = match p {
                Piece::Spawner(x) => Some(&x.fight),
                Piece::Added(a) => Some(&a.fight),
                _ => None,
            };
            if let Some((i, _)) = fight.and_then(|f| f.drops.iter().find(|(i, _)| !item(*i))) {
                err(id, format!("{} {id} drops item {i}, which the disc doesn't have (--level-catalog item)", le::piece_word(p)));
            }
            match p {
                Piece::Added(a) => match a.thing {
                    Thing::Character { region, ordinal } if !characters.contains(&vec![region, ordinal]) => {
                        err(id, format!("character {id} is region {region} record {ordinal}, which the disc doesn't have (--level-catalog character)"))
                    }
                    Thing::Model { pack: p, object } if !models.contains(&vec![p, object]) => {
                        err(id, format!("model {id} is object {object} of world {p}, which has no model there (--level-catalog model {p})"))
                    }
                    Thing::Item { id: i } if !item(i) => err(id, format!("item {id} is item {i}, which the disc doesn't have (--level-catalog item)")),
                    Thing::Item { id: i } if !everywhere.contains(&i) => unseen.push(le::Problem {
                        line: lines.get(&id).copied().unwrap_or(0),
                        error: false,
                        message: format!("item {id} is item {i}, which has no model on the disc: its pickup isn't seen (--level-catalog item every lists the items seen everywhere)"),
                    }),
                    // A kit piece (part 56) that stops nothing: a scenery copy is only drawn unless it is `solid box`, a
                    // model only stops the hero with walls and floors of its own or a box.
                    Thing::Scenery { pack: p, tree, leaf, piece } if a.solid != le::Collide::Box && kits.contains_key(&vec![p, tree, leaf, piece]) => unseen.push(le::Problem {
                        line: lines.get(&id).copied().unwrap_or(0),
                        error: false,
                        message: format!("scenery {id} is a kit {} of world {p} that stops nothing: the hero walks through it (end its line with solid box)", kits[&vec![p, tree, leaf, piece]]),
                    }),
                    Thing::Model { pack: p, object } if kits.contains_key(&vec![p, object]) && (a.solid == le::Collide::Off || (a.solid == le::Collide::Own && !solid_models.contains(&vec![p, object]))) => unseen.push(le::Problem {
                        line: lines.get(&id).copied().unwrap_or(0),
                        error: false,
                        message: format!("model {id} is a kit {} of world {p} that stops nothing: the hero walks through it (end its line with solid box)", kits[&vec![p, object]]),
                    }),
                    _ => {}
                },
                // A spawner's enemy, and what any enemy drops (docs/EDITOR-ROADMAP.md part 28).
                Piece::Spawner(x) if !characters.contains(&vec![x.region, x.ordinal]) => {
                    err(id, format!("spawner {id} brings region {} record {}, which the disc doesn't have (--level-catalog character enemy)", x.region, x.ordinal))
                }
                // A delivery's item (part 39).
                Piece::Game(le::Game { kind: le::GameKind::Delivery { item: i, .. }, .. }) if !item(*i) => {
                    err(id, format!("delivery {id} carries item {i}, which the disc doesn't have (--level-catalog item)"))
                }
                // An effect (part 38): one of the table's definitions.
                Piece::Effect(x) if !effects.contains(&x.fx) => err(id, format!("effect {id} is effect {}, which the game's effect table doesn't have (--level-catalog effect)", x.fx)),
                Piece::Plants(x) if !foliage.contains(&vec![x.world, x.key]) => {
                    err(id, format!("plants {id} are foliage key {} of world {}, which that world doesn't have (--level-catalog foliage {})", x.key, x.world, x.world))
                }
                Piece::Chest(c) if !chests.contains(&vec![c.pack, c.group]) => {
                    err(id, format!("chest {id} looks like chest {} of world {}, which isn't one (--level-catalog chest)", c.group, c.pack))
                }
                Piece::Chest(c) if c.key > 0 && !items.contains(&c.key) => err(id, format!("chest {id}'s key is item {}, which the disc doesn't have (--level-catalog item)", c.key)),
                // A dig site (part 48): one of the disc's.
                Piece::Dig(d) if !digs.contains(&vec![d.pack, d.group]) => {
                    err(id, format!("dig {id} looks like dig site {} of world {}, which isn't one (--level-catalog dig)", d.group, d.pack))
                }
                Piece::Breakable(b) if !breakables.contains(&vec![b.pack, b.index]) => {
                    err(id, format!("breakable {id} is breakable {} of world {}, which isn't one (--level-catalog breakable)", b.index, b.pack))
                }
                Piece::Door(d) => way(id, &d.to, &mut err),
                // A boss fight: the boss that stands for it (one the catalogue lists; an arena's own record is listed once,
                // under another world) and its arena, on this disc. The Cloud Beast is fought here (part 55).
                Piece::Boss(b) => {
                    if let Some(Thing::Character { region, ordinal }) = crate::play::quests::boss_look(b.fight) {
                        if crate::play::quests::boss_look_listed(b.fight) && !characters.contains(&vec![region, ordinal]) {
                            err(id, format!("boss {id} stands as character {ordinal} of region {region}, which this disc doesn't have"));
                        }
                    }
                    match crate::play::quests::boss_start(b.fight).map(|s| s.pack) {
                        Some(arena) if !worlds.contains(&arena) => err(id, format!("boss {id}'s arena, world {arena}, isn't on this disc")),
                        Some(_) => {}
                        None if le::boss_fought_here(b.fight) => {}
                        None => err(id, format!("boss {id} names a fight this build doesn't have")),
                    }
                }
                Piece::Event(e) => {
                    for a in &e.actions {
                        way(id, a, &mut err);
                    }
                    for t in &e.tests {
                        if let le::Test::Item { id: i, .. } = t {
                            if !item(*i) {
                                err(id, format!("event {id} tests item {i}, which the disc doesn't have (--level-catalog item)"));
                            }
                        }
                    }
                    if let le::Trigger::Town(n) = &e.trigger {
                        let prefix = format!("townsfolk {pack} ");
                        let here = |l: &&String| l.strip_prefix(&prefix).is_some_and(|r| r.to_lowercase().starts_with(&format!("{} (", n.trim().to_lowercase())));
                        if n.trim().is_empty() {
                            err(id, format!("event {id} waits for a talk with the townsfolk but names nobody (talk town \"NAME\")"));
                        } else if worlds.contains(&pack) && !self.lines.iter().any(|l| here(&l)) {
                            unseen.push(le::Problem {
                                line: lines.get(&id).copied().unwrap_or(0),
                                error: false,
                                message: format!("event {id} waits for a talk with \"{n}\", who isn't among world {pack}'s own townsfolk (--level-catalog townsfolk {pack}); fine if a region streams them in"),
                            });
                        }
                    }
                }
                _ => {}
            }
            let reward = match p {
                Piece::Chest(c) => Some(c.reward),
                Piece::Breakable(b) => Some(b.reward),
                Piece::Dig(d) => Some(d.reward),
                _ => None,
            };
            if let Some(le::Reward::Item { id: i, .. }) = reward {
                if !item(i) {
                    err(id, format!("{} gives item {i}, which the disc doesn't have (--level-catalog item)", who(id)));
                }
            }
            // Part 49: a quest's rewards, and its steps'.
            if let Piece::Quest(q) = p {
                let prizes = q.rewards.iter().map(|r| (None, r)).chain(q.steps.iter().flat_map(|(n, s)| s.rewards.iter().map(move |r| (Some(*n), r))));
                for (step, r) in prizes {
                    if let le::Prize::Item { id: i, .. } = *r {
                        if !item(i) {
                            err(id, format!("quest {id}{} gives item {i}, which the disc doesn't have (--level-catalog item)", step.map_or(String::new(), |n| format!(" step {n}"))));
                        }
                    }
                }
            }
        }
        let lights: BTreeSet<u32> = self.numbers("light", 1).into_iter().map(|v| v[0]).collect();
        let hazes: BTreeSet<u32> = self.numbers("haze", 1).into_iter().map(|v| v[0]).collect();
        let sounds = self.lines.iter().find_map(|l| l.strip_prefix("sound 0 to ")?.split(':').next()?.trim().parse::<u32>().ok());
        // The sound banks (part 41): each one's last cue (`bank B 0 to N: ...`).
        let banks: BTreeMap<u32, u32> = self
            .lines
            .iter()
            .filter_map(|l| {
                let (b, rest) = l.strip_prefix("bank ")?.split_once(" 0 to ")?;
                Some((b.parse().ok()?, rest.split(':').next()?.trim().parse().ok()?))
            })
            .collect();
        // A sound of a bank (the main one when it names none): its bank on the disc, its cue in it.
        let sound_problem = |cue: u32, bank: Option<u32>| -> Option<String> {
            let b = bank.unwrap_or(le::MAIN_BANK);
            let last = match bank {
                Some(b) => banks.get(&b).copied(),
                None => banks.get(&le::MAIN_BANK).copied().or(sounds),
            };
            match last {
                None if bank.is_some() && !banks.is_empty() => Some(format!("bank {b}, which the disc doesn't have (--level-catalog bank)")),
                Some(n) if cue > n => Some(format!("sound {cue} of bank {b}, which has sounds 0 to {n} (--level-catalog bank {b})")),
                _ => None,
            }
        };
        let tune_problem = |t: le::Tune| match t {
            le::Tune::Key(k) if !music.contains(&(k as u32)) => Some(format!("music {k}, which isn't one of the disc's music records (--level-catalog music)")),
            _ => None,
        };
        let waters: BTreeSet<u32> = self.lines.iter().filter_map(|l| l.strip_prefix("water look ")?.split_whitespace().next()?.parse().ok()).collect();
        for (&id, p) in &edits.pieces {
            if let le::Piece::Added(le::Added { thing: le::Thing::Character { region, ordinal }, emerge: Some(_), .. }) = p {
                let line = format!("character {region} {ordinal} ");
                if self.lines.iter().any(|l| l.starts_with(&line) && !l.ends_with("(Enemy)")) {
                    err(id, format!("character {id} comes up from the ground, which only an enemy does (--level-catalog character enemy)"));
                }
            }
            if let le::Piece::Water(le::Water { look: Some(w), .. }) = p {
                if !waters.contains(w) {
                    err(id, format!("water {id} looks like world {w}'s water, which it has none of (--level-catalog water)"));
                }
            }
            if let le::Piece::Fall(f) = p {
                if let Some(w) = f.look.filter(|w| !waters.contains(w)) {
                    err(id, format!("falls {id} look like world {w}'s water, which it has none of (--level-catalog water)"));
                }
            }
            if let le::Piece::HazeZone(le::HazeZone { haze: le::Haze::From(w), .. }) = p {
                if !hazes.contains(w) {
                    err(id, format!("haze zone {id} takes world {w}'s haze, which has none (--level-catalog haze)"));
                }
            }
            // Part 50: a book station's book.
            if let le::Piece::Book(b) = p {
                if !books.is_empty() && !books.contains(&b.book) {
                    err(id, format!("book {id} holds book {}, which the disc has none of (--level-catalog book)", b.book));
                }
            }
            // Part 52: a light zone's light sets.
            if let le::Piece::LightZone(le::LightZone { sets: Some(w), .. }) = p {
                if !lights.contains(w) {
                    err(id, format!("light zone {id} lights the characters as world {w}, which has no character lights (--level-catalog light)"));
                }
            }
            // Part 41: a music zone's music, a point's or a fall's looping sound from a bank of its own.
            if let le::Piece::MusicZone(z) = p {
                if let Some(m) = tune_problem(z.tune) {
                    err(id, format!("music zone {id} plays {m}"));
                }
            }
            if let le::Piece::Point(le::Point { sound: Some(s), .. }) | le::Piece::Fall(le::Fall { sound: Some(s), .. }) = p {
                if let Some(m) = s.bank.and_then(|b| sound_problem(s.cue, Some(b))) {
                    err(id, format!("{} {id}'s looping sound is {m}", le::piece_word(p)));
                }
            }
        }
        for (&id, p) in &edits.pieces {
            // An event's actions, and a conversation's (part 41: its sounds and music too).
            let actions: Vec<&le::Action> = match p {
                le::Piece::Event(e) => e.actions.iter().collect(),
                le::Piece::Talk(t) => t.nodes.values().flat_map(|n| n.actions.iter()).collect(),
                _ => continue,
            };
            for a in actions {
                match a {
                    le::Action::Haze(le::Haze::From(w)) if !hazes.contains(w) => err(id, format!("{} {id} takes world {w}'s haze, which has none (--level-catalog haze)", le::piece_word(p))),
                    le::Action::Sound { cue, bank, .. } | le::Action::Loop { cue, bank, .. } => {
                        if let Some(m) = sound_problem(*cue, *bank) {
                            err(id, format!("{} {id} plays {m}", le::piece_word(p)));
                        }
                    }
                    le::Action::Music(Some(t)) => {
                        if let Some(m) = tune_problem(*t) {
                            err(id, format!("{} {id} plays {m}", le::piece_word(p)));
                        }
                    }
                    _ => {}
                }
            }
        }
        out.extend(unseen);
        // Ground textures (part 40): a disc world's ground texture (--level-catalog texture). Another of its material
        // groups is drawn if it has a texture (a warning); a world that isn't the disc's is an error.
        let textures = self.numbers("texture", 2);
        let disc: BTreeSet<u32> = self.numbers("world", 1).into_iter().map(|v| v[0]).collect();
        let texture_problem = |what: String, t: neopets_sim::terrain::GroundTexture| -> Option<(bool, String)> {
            if !disc.contains(&t.pack) {
                Some((true, format!("{what} takes world {}'s ground texture {}, but world {} isn't a world of the disc (--level-catalog texture)", t.pack, t.group, t.pack)))
            } else if !textures.contains(&vec![t.pack, t.group]) {
                Some((false, format!("{what} takes texture {} of world {}, which isn't one of its ground's (--level-catalog texture {}); it shows only if that world has such a texture", t.group, t.pack, t.pack)))
            } else {
                None
            }
        };
        for (&id, p) in &edits.pieces {
            if let Piece::Paint(le::Paint { texture: Some(t), .. }) = p {
                if let Some((error, message)) = texture_problem(format!("paint {id}"), *t) {
                    out.push(le::Problem { line: lines.get(&id).copied().unwrap_or(0), error, message });
                }
            }
        }
        for (k, l) in edits.terrain.iter().flat_map(|t| t.layers.iter()) {
            if let Some((error, message)) = l.texture.and_then(|t| texture_problem(format!("layer {k}"), t)) {
                out.push(le::Problem { line: 0, error, message });
            }
        }
        // Part 52: a disc world's sky (its dome, and the colour of its haze if it has one).
        if let Some(p) = edits.level.as_ref().and_then(|l| le::sky_world(l.sky)) {
            if !disc.contains(&p) {
                out.push(le::Problem { line: 0, error: true, message: format!("sky {p}: world {p} isn't a world of the disc (a sky is 1 to {}, or a disc world: --level-catalog sky)", le::SKIES) });
            } else if !hazes.contains(&p) {
                out.push(le::Problem { line: 0, error: false, message: format!("sky {p}: world {p} has no haze of its own, so its sky is only its dome (--level-catalog sky)") });
            }
        }
        if let Some(p) = edits.level.as_ref().and_then(|l| l.light).filter(|p| !lights.contains(p)) {
            out.push(le::Problem { line: 0, error: true, message: format!("light {p}: world {p} has no character lights (--level-catalog light)") });
        }
        if let Some(le::Haze::From(p)) = edits.level.as_ref().and_then(|l| l.haze).filter(|h| !matches!(h, le::Haze::From(p) if hazes.contains(p))) {
            out.push(le::Problem { line: 0, error: true, message: format!("haze {p}: world {p} has no haze (--level-catalog haze)") });
        }
        if let Some(key) = edits.level.as_ref().and_then(|l| l.music) {
            if !music.contains(&(key as u32)) {
                out.push(le::Problem { line: 0, error: true, message: format!("music {key} isn't one of the disc's music records (--level-catalog music)") });
            }
        }
    }
}

/// A disc world's door as the catalogue lists it (part 59): its number, its place as a door piece takes it, its prompt,
/// and where it goes. A door its world's script decides is tried with 64 sets of the story's flags (each flag on or
/// off at random, the same sets each time), and every world it can lead to is listed; a door the default rule takes
/// goes where the cell it stands in names, as the game finds it when the hero is there.
fn door_line(play: &crate::play::Play, pack: u32, n: usize, pl: &neopets_data::ground::TeleportPlane, scripted: bool, area: &str) -> String {
    use neopets_sim::level::Action as A;
    let Some(place) = crate::play::quests::plane_place(pl) else {
        return format!("door {pack} {n} lying flat at {:.2} {:.2} {:.2} (no door piece can be it) ({area})", pl.p[0], pl.p[1], pl.p[2]);
    };
    let [x, y, z] = place.at;
    let [w, h, _] = place.size;
    let at = format!("at {x:.2} {y:.2} {z:.2} turn {:.1} 0 0 size {w:.2} {h:.2} 1", place.turn[0]);
    if !scripted {
        return format!("door {pack} {n} {at}, Enter outdoors or Exit indoors, by the game's default rule (the neighbour its cell names) ({area})");
    }
    let Some(context) = neopets_sim::level::teleport_context(pack, n) else {
        return format!("door {pack} {n} {at}, its world's script decides (not described yet) ({area})");
    };
    let prompt = match context {
        0 => "walk-in".to_string(),
        13 => "Enter".to_string(),
        26 => "Exit".to_string(),
        c => format!("prompt {c}"),
    };
    let mut rng = neopets_sim::rng::Rng::seeded(0x5EED_0000 + n as u32);
    let mut to: Vec<u32> = Vec::new();
    for _ in 0..64 {
        let mut state = neopets_sim::level::GameState::default();
        for f in 0..=crate::level_editor::USER_FLAG as u16 {
            if rng.next_u32() & 1 == 1 {
                state.set(f, true);
            }
        }
        for a in neopets_sim::level::on_teleport(pack, n, &mut state) {
            // The slot is the area table's (as the game's load runs it).
            let slot = match a {
                A::EnterInterior { slot } | A::LeaveInterior { slot } | A::ReplaceExterior { slot, .. } | A::ReplaceExteriorNoFade { slot, .. } | A::ReturnTransition { slot } => slot,
                _ => continue,
            };
            if let Some(&p) = play.boot.areas.packs.get(slot) {
                if !to.contains(&p) {
                    to.push(p);
                }
            }
        }
    }
    let to = if to.is_empty() {
        "to no world by its script (a message, or nothing)".to_string()
    } else {
        let names: Vec<String> = to.iter().map(|p| format!("world {p}")).collect();
        format!("to {} by the story's flags", names.join(", "))
    };
    format!("door {pack} {n} {at}, {prompt}, {to} ({area})")
}

/// The catalogue read from the disc: every world's things (`level_add::world_objects`; a breakable that looks like
/// one listed before says so), the characters (`dev_spawn::scan`), the items, the movies, and the words the file
/// uses for looks.
fn build() -> Result<Vec<String>, String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let iso = neopets_data::iso_path(&root, None)?;
    let mut disc = neopets_data::Disc::open(&iso)?;
    disc.verify_neopets()?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
    let play = crate::play::Play::load(&mut disc, &index, crate::PLAY_PACK, crate::PLAY_OUTFIT)?;
    let mut out = Vec::new();
    let mut tail = Vec::new();
    let mut music = BTreeMap::new();
    let mut looks = std::collections::HashMap::new();
    let mut fx_areas: BTreeMap<i32, Vec<String>> = BTreeMap::new();
    for pack in crate::dev_menu::worlds(&play) {
        let Some(w) = crate::level_add::world_objects(&mut disc, &index, pack) else { continue };
        let area = w.area.and_then(|m| play.area_name(m)).map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("World {pack}"));
        out.push(format!("world {pack} {area}"));
        if let Some(k) = w.music {
            music.entry(k).or_insert_with(|| area.clone());
        }
        tail.extend(w.objects.iter().map(|(o, size)| {
            let solid = if w.solid.contains(o) { " solid" } else { "" };
            // Part 45: its own clip's seconds (an `animate` plays it).
            let clip = w.clips.get(o).map_or(String::new(), |s| format!(" clip {s:.1}"));
            match size {
                Some([x, y, z]) => format!("model {pack} {o} about {x:.1} x {y:.1} x {z:.1}{solid}{clip} ({area})"),
                None => format!("model {pack} {o}{solid}{clip} ({area})"),
            }
        }));
        // Its building kit (part 56): the pieces whose shapes make them walls, floors, roofs, fences, stairs and rocks
        // (this build's own grouping; rocks since report 395), the most used of each kind first.
        tail.extend(w.kit.iter().map(|p| {
            let what = match p.thing {
                Thing::Scenery { tree, leaf, piece, .. } => format!("scenery {tree} {leaf} {piece}"),
                Thing::Model { object, .. } => format!("model {object}"),
                _ => String::new(),
            };
            let [x, y, z] = p.size;
            format!("kit {pack} {} {what} about {x:.1} x {y:.1} x {z:.1}, {} there ({area})", p.kind.word(), p.copies)
        }));
        tail.extend(w.chests.iter().map(|g| format!("chest {pack} {g} ({area})")));
        // Its doors and entry records (part 59).
        for (n, pl) in w.doors.iter().enumerate() {
            tail.push(door_line(&play, pack, n, pl, w.scripted_doors, &area));
        }
        for (k, (at, f)) in w.entries.iter().enumerate() {
            let yaw = f[0].atan2(f[2]).to_degrees();
            tail.push(format!("entry {pack} {k} at {:.2} {:.2} {:.2} turn {yaw:.1} 0 0 ({area})", at[0], at[1], at[2]));
        }
        // Its dig sites (part 48).
        tail.extend(w.digs.iter().map(|g| format!("dig {pack} {g} ({area})")));
        for &id in &w.effects {
            fx_areas.entry(id).or_default().push(area.clone());
        }
        // Its plants (part 36): the foliage keys a plants piece can take from it.
        tail.extend(w.plants.iter().map(|&(k, n)| format!("foliage {pack} {k} {} ({n} plants there; {area})", neopets_sim::foliage::key_name(k))));
        // Its ground's textures (part 40): the material groups a terrain layer or a paint can take (`texture PACK N`).
        tail.extend(w.grounds.iter().map(|g| format!("texture {pack} {} {}x{}, about {:.0} square units of ground, one copy every {:.1} units ({area})", g.group, g.width, g.height, g.area, g.repeat)));
        if w.lights {
            out.push(format!("light {pack} ({area})"));
        }
        // Its looping sounds: their cues are in the area bank its music brings.
        for (cue, r, f) in &w.ambience {
            tail.push(format!("ambience {pack} {cue} radius {r:.0} volume {f:.2} ({area}{})", w.music.map_or(String::new(), |k| format!("; with music {k}"))));
        }
        if let Some(h) = &w.haze {
            out.push(format!("haze {pack} is {} ({area})", le::haze_text(h).trim_start_matches("haze ")));
        }
        // Its sky (part 52: `sky PACK`): its area's dome (SPEC-0046 Sky domes), and its haze's colour over it.
        let dome = neopets_data::area::dome_for_slot(play.boot.areas.slot_of(pack));
        out.push(format!("sky {pack} dome {dome}{} ({area})", if w.haze.is_some() { " with its haze" } else { "" }));
        if w.water {
            out.push(format!("water look {pack} ({area})"));
        }
        tail.extend(w.sealed.iter().map(|(g, e)| format!("chest {pack} {g} sealed, opened by element {e} ({area})")));
        tail.extend(w.folk.iter().map(|n| format!("townsfolk {pack} {n} ({area})")));
        for &(i, look) in &w.breakables {
            match looks.get(&look) {
                Some((p, k)) => tail.push(format!("breakable {pack} {i} ({area}; looks like breakable {p} {k})")),
                None => {
                    looks.insert(look, (pack, i));
                    tail.push(format!("breakable {pack} {i} ({area})"));
                }
            }
        }
        tail.extend(w.lines.iter().enumerate().map(|(n, l)| format!("line {pack} {n} {}", l.replace('\n', " / "))));
    }
    out.extend(music.iter().map(|(k, area)| format!("music {k} ({area})")));
    // The game's books (part 50): each book value a `book` station holds (the reader opens record value - 1,
    // SPEC-0035 section 6.1), with its title (SPEC-0024).
    if let Ok(bytes) = index.read(&mut disc, neopets_data::book::RESOURCE) {
        for v in 1..=le::BOOK_MOST {
            let Some(book) = play.book_entry(v as usize - 1).and_then(|e| neopets_data::book::read(&bytes, e)) else { continue };
            let title: String = book.title.iter().map(|&c| if (b' '..=b'~').contains(&c) { c as char } else { ' ' }).collect();
            let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
            out.push(format!("book {v} {}", if title.is_empty() { "(no title)" } else { &title }));
        }
    }
    // The game's effects (part 38): each definition of its one table, what its emitters draw, and the worlds that
    // place it (the rest are the game's own: hits, pickups, magic).
    let t = &play.effect_table;
    for d in &t.definitions {
        let nodes: Vec<&neopets_sim::effect::Node> = d.nodes.iter().filter_map(|&k| t.nodes.get(k)).collect();
        let light = |n: &&neopets_sim::effect::Node| t.a.get(n.a).is_some_and(|a| a.light);
        let sprites = nodes.iter().any(|n| n.material.is_some() && !light(n));
        let models = nodes.iter().any(|n| n.material.is_none() && !light(n));
        let what = match (sprites, models, nodes.iter().any(light)) {
            (true, true, l) => format!("sprites and models{}", if l { " and a light" } else { "" }),
            (true, false, l) => format!("sprites{}", if l { " and a light" } else { "" }),
            (false, true, l) => format!("models{}", if l { " and a light" } else { "" }),
            (false, false, true) => "a light".to_string(),
            _ => "nothing drawn".to_string(),
        };
        let placed = match fx_areas.get(&d.id) {
            Some(a) => format!("placed in {} world{}: {}", a.len(), if a.len() == 1 { "" } else { "s" }, a.join(", ")),
            None => "placed in no world".to_string(),
        };
        out.push(format!("effect {} {} emitter{}, {what}; {placed}", d.id, nodes.len(), if nodes.len() == 1 { "" } else { "s" }));
    }
    // The game's own sound effects: the cues of the block the sound manager's main slot holds.
    let main = play.sound.slots[neopets_sim::sound::MAIN];
    let sounds = main.and_then(|b| index.read(&mut disc, b).ok()).and_then(|b| neopets_data::block::Block::parse(&b).ok()).map_or(0, |b| b.cues.len());
    if sounds > 0 {
        out.push(format!("sound 0 to {}: the game's own sound effects, the main bank 347 (no names; try them in an event, or name them in the editor's Sounds folder)", sounds - 1));
    }
    // The sound banks (part 41): how many sounds each holds and what they are (SPEC-0031 Block families); an area's
    // with the music records that bring it.
    let mut brought: BTreeMap<u32, Vec<i32>> = BTreeMap::new();
    for &k in music.keys() {
        if let Some(b) = play.music_area_bank(k) {
            brought.entry(b).or_default().push(k);
        }
    }
    for b in le::SOUND_BANKS.0..=le::SOUND_BANKS.1 {
        let n = index.read(&mut disc, b).ok().and_then(|x| neopets_data::block::Block::parse(&x).ok()).map_or(0, |x| x.cues.len());
        if n == 0 {
            continue;
        }
        let with = brought.get(&b).map_or(String::new(), |ks| format!("; music {} bring{} it", ks.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(", "), if ks.len() == 1 { "s" } else { "" }));
        out.push(format!("bank {b} 0 to {}: {}{with}", n - 1, le::bank_family(b)));
    }
    let mut characters = Vec::new();
    crate::dev_spawn::scan(&mut disc, &index, |list| characters.extend(list));
    out.extend(characters.iter().map(|c| format!("character {} {} {} ({})", c.region, c.ordinal, c.name, c.group.word())));
    // An item's model is the game's own (as the game finds it in a world that has no pack of its own), else its home
    // world's (the first that has one; part 48), else none: shown in every world but the last.
    let mut boot = None;
    let homes = crate::item_home_scan(&mut disc, &index, &crate::dev_menu::worlds(&play));
    for id in 0..1024u16 {
        let Some(name) = play.debug_item_name(id).filter(|n| !n.trim().is_empty()) else { continue };
        let model = |disc: &mut neopets_data::Disc, boot: &mut _, pack: u32| matches!(crate::item_model(disc, &index, boot, id as u32, pack), Ok(Some(m)) if !m.parts.is_empty());
        let own = model(&mut disc, &mut boot, crate::play::quests::USER_WORLDS);
        let home = if own { None } else { homes.get(&(id as u32)).copied().filter(|&h| model(&mut disc, &mut boot, h)) };
        let seen = match (own, home) {
            (true, _) => "shown in every world".to_string(),
            (false, Some(h)) if (565..=575).contains(&h) => format!("shown in every world; resource {h}'s model"),
            (false, Some(h)) => format!("shown in every world; world {h}'s model"),
            (false, None) => "no model".to_string(),
        };
        out.push(format!("item {id} {} ({seen})", name.trim()));
    }
    out.extend(tail);
    if let Ok(names) = neopets_data::archive::verified_boot_program(&mut disc).and_then(|b| neopets_data::movie::names(&b)) {
        out.extend(names.iter().enumerate().map(|(n, m)| format!("movie {n} {}", m.trim_end_matches(".BIK").replace('\\', "/"))));
    }
    out.extend(le::GROUNDS.iter().map(|g| format!("ground {g}")));
    out.extend((1..=le::SKIES).map(|k| format!("sky {k}")));
    out.extend(le::PATH_LOOKS.iter().map(|g| format!("pathlook {g}")));
    out.extend(le::HILL_SHAPES.iter().map(|g| format!("hillshape {g}")));
    Ok(out)
}

/// `--level-catalog [KIND] [WORDS...]`: the entries of a kind (all with `all`) holding every word (in their line, or in
/// the user's name and tags for them: part 71's names.txt); none, the kinds. Part 71: `--find WORDS` keeps those whose
/// names and tags hold the words (`find` as the kind: every kind), `--unnamed` those not named yet with their contact
/// sheet pages (`thing_names`); `--json` gives one JSON object a line (`named_entry`: part 65's entry with part 71's
/// `key`, `name` and `tags`).
fn catalog(rest: &[String]) -> i32 {
    use crate::thing_names as tn;
    let json = rest.iter().any(|w| w == "--json");
    let unnamed = rest.iter().any(|w| w == "--unnamed");
    let find_at = rest.iter().position(|w| w == "--find");
    let plain: Vec<String> = rest[..find_at.unwrap_or(rest.len())].iter().filter(|w| !w.starts_with("--")).cloned().collect();
    let find_words: Vec<String> = find_at.map_or(Vec::new(), |at| rest[at + 1..].iter().filter(|w| !w.starts_with("--")).cloned().collect());
    let fail = |what: String, fix: &str| {
        if json {
            out!("{}", json!({"error": what, "fix": fix}));
        } else {
            eprintln!("{what} ({fix})");
        }
        1
    };
    let rebuild = plain.first().is_some_and(|w| w == "rebuild");
    let cat = match Catalog::get(rebuild) {
        Ok(c) => c,
        Err(e) => return fail(format!("The disc couldn't be read: {e}"), "check that private/iso-path.txt names the game's disc"),
    };
    let (names, problems) = tn::load();
    tn::warn(&problems);
    let Some(kind) = plain.first().filter(|_| !rebuild) else {
        if json {
            for v in catalog_kinds(&cat, &names) {
                out!("{v}");
            }
            return 0;
        }
        let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
        for l in &cat.lines {
            *kinds.entry(l.split_whitespace().next().unwrap_or("")).or_default() += 1;
        }
        out!("The catalogue's kinds (--level-catalog KIND [WORDS...] lists one; all for every kind):");
        for (k, n) in kinds {
            out!("  {k} ({n})");
        }
        out!("  find ({} named by you in {}: --level-catalog find WORDS searches their names and tags)", names.things.len(), tn::shown_path());
        return 0;
    };
    let found = catalog_select(&cat.lines, &names, kind, &plain[1..], find_at.map(|_| find_words.as_slice()), unnamed);
    if found.is_empty() {
        let kind = kind.trim_end_matches('s').to_lowercase();
        return match (kind.as_str(), find_at.is_some(), unnamed) {
            ("find", _, _) | (_, true, _) => fail("Nothing named so".to_string(), "--level-catalog KIND --unnamed lists the things not named yet; --level-name KIND NUMBERS NAME [tags A, B] names one"),
            (_, _, true) => fail("Nothing found that isn't named".to_string(), "--level-catalog KIND --find WORDS lists the named ones"),
            _ => fail("Nothing found".to_string(), "--level-catalog alone lists the kinds"),
        };
    }
    for v in &found {
        if json {
            out!("{}", named_entry(v, &names));
        } else {
            out!("{}", tn::said(v));
        }
    }
    0
}

/// The catalogue's kinds as JSON: `{kind, count}` for each, then `find` with how many things the user has named.
fn catalog_kinds(cat: &Catalog, names: &neopets_sim::names::Names) -> Vec<Value> {
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for l in &cat.lines {
        *kinds.entry(l.split_whitespace().next().unwrap_or("")).or_default() += 1;
    }
    kinds.iter().map(|(k, n)| json!({"kind": k, "count": n})).chain([json!({"kind": "find", "count": names.things.len()})]).collect()
}

/// The catalogue's entries of a kind (`all` for every kind; a plural's `s` and the case don't matter) whose line, or
/// the user's name and tags for its thing, holds every word, as part 71's answers (`thing_names::entry_json`: `text`
/// the line). `find` as the kind, or `find` words (`--find`): the named things whose names and tags hold them (the
/// kind's words still search its lines); `unnamed`: those not named yet, with their contact sheet pages.
pub(crate) fn catalog_select(lines: &[String], names: &neopets_sim::names::Names, kind: &str, words: &[String], find: Option<&[String]>, unnamed: bool) -> Vec<Value> {
    use crate::thing_names as tn;
    let kind = kind.trim_end_matches('s').to_lowercase();
    let words: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    if kind == "find" || find.is_some() {
        // Part 71: by the user's names and tags (a kind's words, after the kind, still search its lines).
        let every = matches!(kind.as_str(), "find" | "all");
        let mut by = neopets_sim::names::search_words(find.unwrap_or(&[]));
        if kind == "find" {
            by.extend(neopets_sim::names::search_words(&words));
        }
        let mut found = tn::find_in(lines, names, (!every).then_some(kind.as_str()), &by);
        if kind != "find" {
            found.retain(|e| words.iter().all(|w| e["text"].as_str().unwrap_or("").to_lowercase().contains(w.as_str())));
        }
        found
    } else if unnamed {
        tn::unnamed_in(lines, names, (kind != "all").then_some(kind.as_str()), &words)
    } else {
        lines.iter().filter(|l| (kind == "all" || l.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case(&kind))) && tn::line_has(l, names, &words)).map(|l| tn::entry_json(l, names)).collect()
    }
}

/// A catalogue entry as `--level-catalog --json` and the MCP's `catalog` give it: part 65's `catalog_entry` of its line,
/// with part 71's `key`, the user's `name` and `tags` for it (`thing_names::add_name_fields`; a name the user gave
/// stands in for the disc's, which stays in `line`), and the contact sheet page `--unnamed` found (`sheet`, `page`,
/// `tile`, `sheet_all`, `page_all`, `tile_all`).
pub(crate) fn named_entry(v: &Value, names: &neopets_sim::names::Names) -> Value {
    let line = v["text"].as_str().unwrap_or("");
    let mut e = catalog_entry(line);
    crate::thing_names::add_name_fields(&mut e, line, names);
    for k in ["sheet", "page", "tile", "sheet_all", "page_all", "tile_all"] {
        if let Some(x) = v.get(k) {
            e[k] = x.clone();
        }
    }
    e
}

/// The catalogue as JSON (the MCP's `catalog`): with no kind, `{kind, count}` for each kind (`catalog_kinds`); with one
/// (`all` for every kind, `find` the things the user named), the entries `--level-catalog` lists for it, as
/// `named_entry` gives them, at most `most` of them; and how many there were in all.
pub(crate) fn catalog_find(cat: &Catalog, kind: Option<&str>, words: &[&str], most: usize) -> (Vec<Value>, usize) {
    let (names, _) = crate::thing_names::load();
    let Some(kind) = kind else {
        let v = catalog_kinds(cat, &names);
        let n = v.len();
        return (v, n);
    };
    let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    let found = catalog_select(&cat.lines, &names, kind, &words, None, false);
    (found.iter().take(most).map(|v| named_entry(v, &names)).collect(), found.len())
}

/// The numbers a catalogue line of a kind starts with, named by the level file's words for them.
const CATALOG_NUMBERS: &[(&str, &[&str])] = &[
    ("world", &["world"]),
    ("userworld", &["world"]),
    ("model", &["world", "object"]),
    ("kit", &["world"]),
    ("scenery", &["world", "tree", "leaf", "piece"]),
    ("chest", &["world", "group"]),
    ("door", &["world", "door"]),
    ("entry", &["world", "entry"]),
    ("dig", &["world", "group"]),
    ("foliage", &["world", "key"]),
    ("texture", &["world", "texture"]),
    ("light", &["world"]),
    ("ambience", &["world", "cue"]),
    ("haze", &["world"]),
    ("water look", &["world"]),
    ("townsfolk", &["world"]),
    ("breakable", &["world", "index"]),
    ("line", &["world", "line"]),
    ("music", &["music"]),
    ("book", &["book"]),
    ("effect", &["effect"]),
    ("bank", &["bank"]),
    ("character", &["region", "record"]),
    ("item", &["item"]),
    ("movie", &["movie"]),
];

/// The kinds whose words after the numbers are a name (the rest are what the entry is about).
const CATALOG_NAMED: &[&str] = &["world", "userworld", "character", "item", "movie", "book", "townsfolk", "line"];

/// A catalogue line as JSON: `{kind, ...}` with its numbers by the file's words (`CATALOG_NUMBERS`; `sky K` its
/// dome's `sky`, `sky PACK dome D` its `world` and `dome`), its `name` or what it is `about`, the `area` (a
/// character's `group`, an item's `seen`) in brackets at its end, a model's `size`, `solid` and `clip`, any place
/// (`at`, `turn`, `size`), and the `line` as the catalogue has it.
pub(crate) fn catalog_entry(line: &str) -> Value {
    let kind = if line.starts_with("water look ") { "water look" } else { line.split(' ').next().unwrap_or("") };
    let mut rest = line[kind.len()..].trim_start();
    let mut o = json!({"kind": kind});
    let names: &[&str] = match kind {
        "sky" if line.contains(" dome ") => &["world"],
        "sky" => &["sky"],
        _ => CATALOG_NUMBERS.iter().find(|(k, _)| *k == kind).map_or(&[] as &[&str], |(_, n)| *n),
    };
    for name in names {
        let (w, after) = rest.split_once(' ').unwrap_or((rest, ""));
        let Ok(n) = w.parse::<i64>() else { break };
        o[*name] = json!(n);
        rest = after;
    }
    let mut text = rest.trim().to_string();
    if text.ends_with(')') {
        let mut depth = 0i32;
        let open = text.char_indices().rev().find(|&(_, c)| {
            depth += match c {
                ')' => 1,
                '(' => -1,
                _ => 0,
            };
            depth == 0
        });
        if let Some((i, _)) = open {
            let key = match kind {
                "character" => "group",
                "item" => "seen",
                _ => "area",
            };
            o[key] = json!(text[i + 1..text.len() - 1]);
            text = text[..i].trim_end().to_string();
        }
    }
    let words: Vec<&str> = text.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    let three = |at: usize| -> Option<Vec<f64>> { words.get(at + 1..at + 4)?.iter().map(|w| w.parse::<f64>().ok()).collect() };
    for (i, w) in words.iter().enumerate() {
        match *w {
            "at" | "turn" | "size" => {
                if let Some(v) = three(i) {
                    o[*w] = json!(v);
                }
            }
            "about" if kind == "model" => {
                let v: Option<Vec<f64>> = [1, 3, 5].iter().map(|k| words.get(i + k)?.parse::<f64>().ok()).collect();
                if let Some(v) = v {
                    o["size"] = json!(v);
                }
            }
            "solid" if kind == "model" => o["solid"] = json!(true),
            "clip" if kind == "model" => {
                if let Some(c) = words.get(i + 1).and_then(|c| c.parse::<f64>().ok()) {
                    o["clip"] = json!(c);
                }
            }
            "dome" if kind == "sky" => {
                if let Some(d) = words.get(i + 1).and_then(|d| d.parse::<i64>().ok()) {
                    o["dome"] = json!(d);
                }
            }
            _ => {}
        }
    }
    if !text.is_empty() {
        o[if CATALOG_NAMED.contains(&kind) { "name" } else { "about" }] = json!(text);
    }
    o["line"] = json!(line);
    o
}

/// A number of the schema as JSON: a whole one as a whole number, the rest to six places (the tables' f32 numbers
/// read as they are written).
fn num(v: f64) -> Value {
    let v = (v * 1e6).round() / 1e6;
    if v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(v) }
}

/// A form of the level format as JSON (`level_edit::form_parts`).
fn form_json(f: &le::Form) -> Value {
    let (fields, words) = le::form_parts(f).unwrap_or_default();
    let fields: Vec<Value> = fields
        .iter()
        .map(|u| {
            let mut o = json!({"name": u.field.name, "type": u.field.ty, "optional": u.optional});
            if u.quoted {
                o["quoted"] = json!(true);
            }
            if let Some(v) = u.field.min {
                o["min"] = num(v);
            }
            if let Some(v) = u.field.max {
                o["max"] = num(v);
            }
            if let Some(v) = u.field.default {
                o["default"] = num(v);
            } else if let Some(w) = u.field.default_word {
                o["default"] = json!(w);
            }
            if !u.field.words.is_empty() {
                o["words"] = json!(u.field.words);
            }
            o["about"] = json!(u.field.about);
            o
        })
        .collect();
    json!({"name": f.name, "word": f.word(), "group": f.group, "syntax": f.syntax, "about": f.about, "fields": fields, "keywords": words, "example": f.example})
}

/// The tables of the level format by their names in the schema.
const SCHEMA_TABLES: [(&str, &[le::Form]); 5] = [("lines", le::LINE_FORMS), ("triggers", le::TRIGGER_FORMS), ("tests", le::TEST_FORMS), ("actions", le::ACTION_FORMS), ("campaign", le::CAMPAIGN_FORMS)];

/// The level format as one JSON object (`--level-schema`, the MCP's `schema`), all of it, or one table's forms (one
/// word's, with `word`).
pub(crate) fn schema_part(table: Option<&str>, word: Option<&str>) -> Result<Value, Value> {
    let forms = |t: &[le::Form]| -> Vec<Value> { t.iter().filter(|f| word.is_none_or(|w| f.word() == w || f.name == w)).map(form_json).collect() };
    if let Some(t) = table {
        let Some((name, forms_of)) = SCHEMA_TABLES.iter().find(|(n, _)| *n == t || n.trim_end_matches('s') == t) else {
            return Err(json!({"error": format!("there is no table \"{t}\""), "fix": "a table is lines, triggers, tests, actions or campaign"}));
        };
        let found = forms(forms_of);
        if found.is_empty() {
            return Err(json!({"error": format!("the {name} have no form starting with \"{}\"", word.unwrap_or("")), "fix": format!("the {name} start with {}", le::form_words(forms_of))}));
        }
        return Ok(json!({"table": name, "forms": found}));
    }
    let types: serde_json::Map<String, Value> = le::FIELD_TYPES.iter().map(|(t, about)| (t.to_string(), json!(about))).collect();
    Ok(json!({
        "format": le::HEADER,
        "about": "A level file: its first line is the format line, then one line each; # starts a comment, and blank lines are skipped. A piece's line starts with its kind and its id (a whole number from 1, each piece its own); the lines under a piece (node, step, name, editor) come after it. An event's actions are parted by ; and its tests by and. In a form's syntax, lowercase words are written as they stand, UPPERCASE words are its fields, [ ] may be left out, a|b is one of them and ... more of the same.",
        "conventions": {
            "coordinates": "x y z, y up; a user's world's floor is y 0, 1200 by 1200 round 0 0",
            "turn": "yaw pitch roll in degrees; yaw 0 faces +z",
            "place": le::PLACE_ABOUT,
            "text": "double quotes; \\n a new line, \\\" a quote, {NAME} a value",
            "user worlds": "91000 to 91999; the disc's worlds are lower (--level-catalog world)",
            "catalog": "the numbers come from --level-catalog KIND (the MCP's catalog tool)",
        },
        "types": types,
        "lines": forms(le::LINE_FORMS),
        "triggers": forms(le::TRIGGER_FORMS),
        "tests": forms(le::TEST_FORMS),
        "actions": forms(le::ACTION_FORMS),
        "campaign": {"format": neopets_sim::campaign::HEADER, "file": "campaign.txt in the levels folder", "lines": forms(le::CAMPAIGN_FORMS)},
    }))
}

/// `--level-scenery WORLD [X Z RADIUS]`: each piece of the world's scenery (those standing within RADIUS of X Z), as
/// `scenery WORLD TREE LEAF PIECE size X x Y x Z at X Y Z texture T`: the numbers `add N scenery` takes, its box's
/// size, the middle of its box's bottom (where a copy's place puts it), and the texture it is drawn with (copies of
/// one tree share one).
fn scenery(rest: &[String]) -> i32 {
    let nums: Vec<f32> = rest.iter().filter_map(|w| w.parse::<f32>().ok()).collect();
    let Some(&pack) = nums.first() else {
        eprintln!("--level-scenery WORLD [X Z RADIUS [parts] | points TREE LEAF PIECE | instances | kits [all]]");
        return 2;
    };
    let pack = pack as u32;
    // `points TREE LEAF PIECE`: that piece's corners, one line each.
    let points = rest.iter().any(|w| w == "points");
    let near = (!points && nums.len() >= 4).then(|| (nums[1], nums[2], nums[3]));
    let read = || -> Result<crate::level_editor::SceneModel, String> {
        let root = std::env::current_dir().map_err(|e| e.to_string())?;
        let iso = neopets_data::iso_path(&root, None)?;
        let mut disc = neopets_data::Disc::open(&iso)?;
        disc.verify_neopets()?;
        let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
        let bytes = index.read(&mut disc, pack)?;
        let chain = neopets_data::resource::walk_chunks(&bytes, None)?;
        let m = crate::archive_view::world_scene(&mut disc, &index, pack, &bytes, &chain.chunks, false, 0)?.ok_or_else(|| format!("world {pack} has no scene"))?;
        Ok(crate::level_editor::SceneModel::new(m))
    };
    let scene = match read() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("World {pack}'s scene couldn't be read: {e}");
            return 1;
        }
    };
    let (pieces, _) = scene.pieces();
    // `kits` (part 56): each piece read as a kit piece, with what its surface is made of (this build's own rules,
    // `neopets_sim::kit::classify`); `kits all` the others too.
    if rest.iter().any(|w| w == "kits") {
        let all = rest.iter().any(|w| w == "all");
        for q in pieces {
            let part = &scene.model.parts[q.part];
            let tris = q.tris.iter().filter_map(|&t| part.indices.get(t as usize * 3..t as usize * 3 + 3)).map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]);
            let s = neopets_sim::kit::surface(&part.positions, tris);
            // Report 395: its picture's look (see-through share, colour, grain), which a rock's must pass.
            let l = crate::level_add::picture_look(&scene.model, part);
            let kind = neopets_sim::kit::classify_look(&s, &l);
            if kind.is_none() && (!all || s.area < 1.0) {
                continue;
            }
            let at = q.pivot();
            let share = |v: f32| v / s.area.max(1e-6);
            out!(
                "kit {pack} {} {} {} {} size {:.1} x {:.1} x {:.1} at {:.1} {:.1} {:.1}: flat {:.2} side {:.2} (facing {:.2}, fills {:.2}) slope {:.2} (planes {:.2}), covers {:.2} from above, foot {:.2}, {} levels, texture {} (clear {:.2}, colour {:.2} {:.2} {:.2}, grain {:.3})",
                kind.map_or("none", |k| k.word()),
                q.key.tree,
                q.key.leaf,
                q.key.piece,
                s.size[0],
                s.size[1],
                s.size[2],
                at.x,
                at.y,
                at.z,
                share(s.flat),
                share(s.side),
                s.facing / s.side.max(1e-6),
                s.fills,
                share(s.slope),
                s.planes,
                s.cover,
                s.foot,
                s.levels.len(),
                part.texture.map_or("none".to_string(), |t| t.to_string()),
                l.clear,
                l.colour[0],
                l.colour[1],
                l.colour[2],
                l.grain
            );
        }
        return 0;
    }
    // `instances`: each mesh the world draws many times (SPEC-0004 Instanced meshes: a pine forest, a field of
    // corn), with its count; only its first copy has pieces of its own (`SceneModel::pieces`), so copy that one.
    if rest.iter().any(|w| w == "instances") {
        let mut groups: Vec<((u32, u32), usize, usize, [f32; 3])> = Vec::new();
        for (i, p) in scene.model.parts.iter().enumerate() {
            let Some((at, _, _)) = p.cull else { continue };
            let key = (p.tree as u32, p.leaf_offset as u32);
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.1 += 1,
                None => groups.push((key, 1, i, at)),
            }
        }
        groups.sort_by(|a, b| b.1.cmp(&a.1));
        for ((tree, leaf), count, first, at) in groups {
            let p = &scene.model.parts[first];
            let (lo, hi) = p.positions.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
            let texture = p.texture.map_or("none".to_string(), |t| t.to_string());
            out!(
                "instances {pack} {tree} {leaf} count {count} size {:.1} x {:.1} x {:.1} first at {:.1} {:.1} {:.1} (bottom {:.1}) texture {texture}",
                hi[0] - lo[0],
                hi[1] - lo[1],
                hi[2] - lo[2],
                at[0],
                at[1],
                at[2],
                lo[1]
            );
        }
        return 0;
    }
    if points {
        let [tree, leaf, piece] = [1, 2, 3].map(|i| nums.get(i).copied().unwrap_or(-1.0) as i64);
        let Some(q) = pieces.iter().find(|q| [q.key.tree as i64, q.key.leaf as i64, q.key.piece as i64] == [tree, leaf, piece]) else {
            eprintln!("No piece {tree} {leaf} {piece} in world {pack}");
            return 1;
        };
        let part = &scene.model.parts[q.part];
        let mut seen = std::collections::HashSet::new();
        for &t in &q.tris {
            for k in 0..3 {
                let Some(&v) = part.indices.get(t as usize * 3 + k) else { continue };
                if seen.insert(v) {
                    let [x, y, z] = part.positions[v as usize];
                    out!("point {x:.2} {y:.2} {z:.2}");
                }
            }
        }
        return 0;
    }
    let mut shown = 0;
    for q in pieces {
        let (size, at) = (q.hi - q.lo, q.pivot());
        if near.is_some_and(|(x, z, r)| (at.x - x).hypot(at.z - z) > r) {
            continue;
        }
        let texture = scene.model.parts[q.part].texture.map_or("none".to_string(), |t| t.to_string());
        let k = q.key;
        out!("scenery {pack} {} {} {} size {:.1} x {:.1} x {:.1} at {:.1} {:.1} {:.1} texture {texture}", k.tree, k.leaf, k.piece, size.x, size.y, size.z, at.x, at.y, at.z);
        // `parts`: how the piece's part is drawn (diagnostic).
        if rest.iter().any(|w| w == "parts") {
            let part = &scene.model.parts[q.part];
            let used: Vec<usize> = q.tris.iter().flat_map(|&t| (0..3).filter_map(move |k| part.indices.get(t as usize * 3 + k).map(|&v| v as usize))).collect();
            let (mut lo, mut hi, mut sum) = ([f32::MAX; 4], [f32::MIN; 4], [0.0f32; 4]);
            for &v in &used {
                if let Some(c) = part.colors.get(v) {
                    for i in 0..4 {
                        lo[i] = lo[i].min(c[i]);
                        hi[i] = hi[i].max(c[i]);
                        sum[i] += c[i];
                    }
                }
            }
            let n = used.len().max(1) as f32;
            out!(
                "  part {}: program {:?} lit {} pass {} alpha {:?} pass1 {:?} scroll {:?} env {} flipbook {} zone {:?} colour mean {:.2} {:.2} {:.2} {:.2}, alpha {:.2} to {:.2}, red {:.2} to {:.2}",
                q.part,
                part.program,
                part.lit,
                part.pass,
                part.alpha.map(|a| format!("{a:#x}")),
                part.pass1.as_ref().map(|p| (p.texture, p.uv_mode, p.alpha.map(|a| format!("{a:#x}")))),
                part.scroll,
                part.env_map,
                part.flipbook.is_some(),
                part.zone,
                sum[0] / n,
                sum[1] / n,
                sum[2] / n,
                sum[3] / n,
                lo[3],
                hi[3],
                lo[0],
                hi[0]
            );
        }
        shown += 1;
    }
    if shown == 0 {
        eprintln!("No pieces there");
        return 1;
    }
    0
}

/// `--level-script FILE [--show]`: the game started again with the script's commands (NEOPETS_EDITOR_SCRIPT).
fn script(rest: &[String]) -> i32 {
    let Some(file) = rest.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("--level-script FILE [--show] [--json]");
        return 2;
    };
    let show = rest.iter().any(|a| a == "--show");
    match std::fs::read_to_string(file) {
        Ok(text) if rest.iter().any(|a| a == "--json") => match run_script_captured(&text, show, None) {
            Ok(done) => {
                for step in &done.steps {
                    out!("{}", step.json());
                }
                out!("{}", done.totals());
                done.exit
            }
            Err(e) => {
                out!("{}", json!({"error": e, "fix": "see that this program can run the game (its ISO set, the levels folder there)"}));
                1
            }
        },
        Ok(text) => run_script(&text, show),
        Err(e) => {
            eprintln!("{file}: {e}");
            2
        }
    }
}

/// `--level-import WORLD [--show]`: a new world of the user's built on disc world WORLD's land (`base WORLD`), with the
/// characters and placed items the game has put there once it is loaded brought in as pieces
/// (`level_editor::new_land_world`); its number and file printed.
fn import(rest: &[String]) -> i32 {
    use crate::play::quests::{is_user_world, USER_WORLDS, USER_WORLD_COUNT};
    // A world file (part 33): brought in as a new world.
    if let Some(f) = rest.iter().find(|a| a.ends_with(".world")) {
        return match std::fs::read_to_string(f).map_err(|e| e.to_string()).and_then(|t| crate::level_editor::world_import_text(&t)) {
            Ok((pack, bad)) => {
                let left = if bad > 0 { format!(" ({bad} of its lines couldn't be read and were left out)") } else { String::new() };
                out!("{pack} {}{left}", shown(&path(pack)));
                0
            }
            Err(e) => {
                eprintln!("{f}: {e}");
                1
            }
        };
    }
    let Some(world) = rest.iter().find(|a| !a.starts_with("--")).and_then(|w| w.parse::<u32>().ok()).filter(|w| !is_user_world(*w)) else {
        eprintln!("--level-import WORLD [--show] (a world of the disc: --level-catalog world), or --level-import FILE.world");
        return 2;
    };
    let Some(pack) = (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).find(|p| !path(*p).exists()) else {
        eprintln!("All {USER_WORLD_COUNT} of the user's worlds are made");
        return 1;
    };
    // The world's characters come as its regions load: a few seconds after the warp.
    let code = run_script(&land_script(world), rest.iter().any(|a| a == "--show"));
    if !path(pack).exists() {
        eprintln!("World {world}'s land couldn't be made into a world (did it load?)");
        return if code == 0 { 1 } else { code };
    }
    let edits = crate::level_editor::stored(pack);
    out!("{pack} {} ({} pieces)", shown(&path(pack)), edits.pieces.len());
    0
}

/// `--level-export WORLD [FILE.world]`: one of the user's worlds as a world file (part 33: its level file and its
/// sculpted ground), written to FILE or to the levels folder's worlds folder under its name; the file printed.
fn export(rest: &[String]) -> i32 {
    let Some(world) = rest.first().and_then(|w| w.parse::<u32>().ok()) else {
        eprintln!("--level-export WORLD [FILE.world] (one of the user's worlds, 91000 and up)");
        return 2;
    };
    match crate::level_editor::world_file(world) {
        Ok((name, text)) => {
            let file = rest.get(1).map_or_else(|| crate::level_editor::world_folder().join(format!("{name}.world")), std::path::PathBuf::from);
            if let Some(d) = file.parent().filter(|d| !d.as_os_str().is_empty()) {
                let _ = std::fs::create_dir_all(d);
            }
            match std::fs::write(&file, text) {
                Ok(()) => {
                    out!("{}", shown(&file));
                    0
                }
                Err(e) => {
                    eprintln!("{}: {e}", shown(&file));
                    1
                }
            }
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// `--level-shot WORLD [VIEW...] OUT.png [--before FILE.png] [--json] [--show]`: the world opened in the editor and
/// the picture taken (`take_shot`): for the plain views (top, all, camera ID, X Y Z X Y Z; part 65) each piece's id
/// written on, and for part 69's pictures for AIs (ai_pics.rs) `grid [X0 Z0 X1 Z1]` and `piece ID`. With `--before`,
/// an earlier picture and this one side by side. With `--json` only the picture's JSON line goes to standard output.
fn shot(rest: &[String]) -> i32 {
    let usage = "--level-shot WORLD [top|all|camera ID|X Y Z X Y Z|grid [X0 Z0 X1 Z1]|piece ID|reach [X0 Z0 X1 Z1]] OUT.png [--before FILE.png] [--json] [--show]";
    let json_out = rest.iter().any(|a| a == "--json");
    let show = rest.iter().any(|a| a == "--show");
    let mut words: Vec<&str> = Vec::new();
    let mut before = None;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--before" => before = it.next().map(String::as_str),
            a if a.starts_with("--") => {}
            a => words.push(a),
        }
    }
    let (Some(world), Some(out)) = (words.first().and_then(|w| w.parse::<u32>().ok()), words.last().filter(|w| w.ends_with(".png") && words.len() > 1)) else {
        if !json_out {
            eprintln!("{usage}");
            return 2;
        }
        return answer(Err(crate::ai_pics::failure("the world or the picture's file is missing", usage)), true);
    };
    let view = words[1..words.len() - 1].join(" ");
    let view = if view.is_empty() { "top".to_string() } else { view };
    // A plain picture for people: the game's output shown as it comes, as before part 65.
    if !json_out && before.is_none() && shot_view(&view).is_ok_and(|v| v == ShotView::Plain) {
        return run_script(&shot_script(world, &view, out), show);
    }
    answer(take_shot(world, &view, out, before, show, None), json_out)
}

/// What `--level-shot` and the MCP's pictures take: a plain view (the editor's, ids written on) or a picture for AIs
/// (part 69).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ShotView {
    Plain,
    Grid,
    Piece,
    /// Part 74: the grid picture tinted by where the hero can go.
    Reach,
}

/// A view's words read: top, all, camera ID, X Y Z X Y Z, grid, grid X0 Z0 X1 Z1, piece ID, reach or reach X0 Z0 X1 Z1.
pub(crate) fn shot_view(view: &str) -> Result<ShotView, String> {
    let w: Vec<&str> = view.split_whitespace().collect();
    let nums = |v: &[&str]| v.iter().all(|x| x.parse::<f32>().is_ok());
    match w.as_slice() {
        ["top"] | ["all"] => Ok(ShotView::Plain),
        ["camera", n] if n.parse::<u32>().is_ok() => Ok(ShotView::Plain),
        v if v.len() == 6 && nums(v) => Ok(ShotView::Plain),
        ["grid"] => Ok(ShotView::Grid),
        ["grid", r @ ..] if r.len() == 4 && nums(r) => Ok(ShotView::Grid),
        ["piece", n] if n.parse::<u32>().is_ok() => Ok(ShotView::Piece),
        ["reach"] => Ok(ShotView::Reach),
        ["reach", r @ ..] if r.len() == 4 && nums(r) => Ok(ShotView::Reach),
        _ => Err(format!("the view is top, all, camera ID, X Y Z X Y Z, grid, grid X0 Z0 X1 Z1, piece ID, reach or reach X0 Z0 X1 Z1, not \"{view}\"")),
    }
}

/// A picture of world `world` taken by the game run hidden (`--level-shot`, the MCP's picture tools), with `before`
/// put beside it when given: its JSON answer, `{world, view, picture, file, width, height, kind}` and for the
/// pictures for AIs what ai_pics.rs says of them (a grid's mapping, a piece's views, a pair's panels), or a failure
/// `{error, fix}`.
pub(crate) fn take_shot(world: u32, view: &str, out: &str, before: Option<&str>, show: bool, timeout: Option<std::time::Duration>) -> Result<Value, Value> {
    let failure = crate::ai_pics::failure;
    let kind = shot_view(view).map_err(|e| failure(e, "give one of those views"))?;
    if !out.ends_with(".png") {
        return Err(failure(format!("{out} isn't a .png file"), "give the picture a file ending .png"));
    }
    if let Some(b) = before.filter(|b| !Path::new(b).exists()) {
        return Err(failure(format!("{b} isn't there"), "take the before picture first (keep it in a file), then the after one with before"));
    }
    let text = match kind {
        ShotView::Plain => shot_script(world, view, out),
        ShotView::Grid => ai_script(world, &format!("gridshot {out}{}", view.strip_prefix("grid").unwrap_or(""))),
        ShotView::Piece => ai_script(world, &format!("pieceshot {} {out}", view.trim_start_matches("piece").trim())),
        ShotView::Reach => ai_script(world, &format!("reachshot {out}{}", view.strip_prefix("reach").unwrap_or(""))),
    };
    // A picture already there isn't taken for the new one.
    let _ = std::fs::remove_file(out);
    let done = run_script_captured(&text, show, timeout).map_err(|e| failure(e, "see that the game runs here (its ISO set: private/iso-path.txt); try again with a longer timeout"))?;
    let mut v = match kind {
        ShotView::Plain => {
            let mut v = shot_json(world, view, &done).map_err(|e| failure(e, "see that the world is there (--level-catalog world) and that the view is top, all, camera ID or X Y Z X Y Z"))?;
            v["file"] = json!(shown(Path::new(out)));
            v["kind"] = json!(view.split_whitespace().next().filter(|w| matches!(*w, "top" | "all" | "camera")).unwrap_or("view"));
            v
        }
        _ => match done.steps.iter().flat_map(|s| &s.answers).last() {
            Some(a) if a.get("error").is_some() => return Err(a.clone()),
            Some(a) => a.clone(),
            None => {
                let why = if done.errors.is_empty() { String::new() } else { format!(": {}", done.errors.lines().last().unwrap_or("")) };
                return Err(failure(format!("no picture was made (the game ended with {}{why})", done.exit), "see that the world is there (--level-check WORLD), then try again with show"));
            }
        },
    };
    v["world"] = json!(world);
    v["view"] = json!(view);
    v["picture"] = json!(shown(Path::new(out)));
    let Some(b) = before else { return Ok(v) };
    let mut p = crate::ai_pics::pair_files(b, out, out, Some(&v))?;
    p["world"] = json!(world);
    p["view"] = json!(view);
    p["picture"] = json!(shown(Path::new(out)));
    Ok(p)
}

/// The script of a picture for AIs (part 69): the world opened in the editor (a disc world warped to), the command.
fn ai_script(world: u32, take: &str) -> String {
    let open = if crate::play::quests::is_user_world(world) { format!("world open {world}") } else { format!("world warp {world}\neditor") };
    format!("{open}\n{take}\nquit\n")
}

/// `--level-sheet KIND [PACK|all] FILE.png [--page N] [--json]` (part 69): a page of a contact sheet of a catalogue
/// kind (`ai_pics::sheet`).
fn sheet(rest: &[String]) -> i32 {
    let usage = "--level-sheet KIND [PACK|all] FILE.png [--page N] [--json] (KIND: model, kit, character, item, effect, texture, foliage, or another of --level-catalog's kinds)";
    let json_out = rest.iter().any(|a| a == "--json");
    let mut page = 1;
    let mut words: Vec<&str> = Vec::new();
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--page" => page = it.next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(0),
            a if a.starts_with("--") => {}
            a => words.push(a),
        }
    }
    let (Some(kind), Some(file)) = (words.first().filter(|w| !w.ends_with(".png")), words.iter().find(|w| w.ends_with(".png"))) else {
        return answer(Err(crate::ai_pics::failure("the kind or the picture's file is missing", usage)), json_out);
    };
    let pack = match words.get(1).filter(|w| !w.ends_with(".png")) {
        None => None,
        Some(&"all") => None,
        Some(w) => match w.parse::<u32>() {
            Ok(p) => Some(p),
            Err(_) => return answer(Err(crate::ai_pics::failure(format!("{w} isn't a world's number"), usage)), json_out),
        },
    };
    let lines = match catalog_lines() {
        Ok(l) => l,
        Err(e) => return answer(Err(crate::ai_pics::failure(format!("the disc couldn't be read: {e}"), "check private/iso-path.txt names the game's ISO")), json_out),
    };
    answer(crate::ai_pics::sheet(&lines, kind, pack, file, page), json_out)
}

/// A picture tool's answer printed: its JSON line with `--json`, else a line for people; 0, or 1 on a failure.
fn answer(made: Result<Value, Value>, json_out: bool) -> i32 {
    let text = |v: &Value, k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    match made {
        Ok(v) if json_out => {
            out!("{v}");
            0
        }
        Ok(v) => {
            out!("picture {} ({} x {}, {})", text(&v, "file"), v["width"], v["height"], text(&v, "kind"));
            0
        }
        Err(e) => {
            if json_out {
                out!("{e}");
            } else {
                eprintln!("{} ({})", text(&e, "error"), text(&e, "fix"));
            }
            1
        }
    }
}

/// The script `--level-shot` runs: the world opened in the editor (a disc world warped to), ids on, the view, the
/// picture.
pub(crate) fn shot_script(world: u32, view: &str, out: &str) -> String {
    let open = if crate::play::quests::is_user_world(world) { format!("world open {world}") } else { format!("world warp {world}\neditor") };
    format!("{open}\nids on\nview {view}\nwait 1.5\nshot {out}\nquit\n")
}

/// `--level-shot --json`'s line: `{world, view, picture, width, height}` of the run's first picture.
pub(crate) fn shot_json(world: u32, view: &str, done: &ScriptDone) -> Result<Value, String> {
    let pic = done.steps.iter().flat_map(|s| &s.pictures).next().ok_or_else(|| format!("no picture was taken (the run ended with {})", done.exit))?;
    let (w, h) = pic.size.ok_or_else(|| format!("the picture {} wasn't made", shown(&pic.file)))?;
    Ok(json!({"world": world, "view": view, "picture": shown(&pic.file), "width": w, "height": h}))
}

/// A PNG's width and height, from its header.
pub(crate) fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let be = |i: usize| u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    Some((be(16), be(20)))
}

/// A picture a script took: its file, and its size once it is there.
pub(crate) struct Picture {
    pub(crate) file: PathBuf,
    pub(crate) size: Option<(u32, u32)>,
}

/// A script's line as it ran: its line number, its words, what it printed (`script: ...`), the pictures it took, and
/// the answers its pictures for AIs gave (`aipic {...}`, part 69: a grid's mapping, a piece's views, a pair's panels).
pub(crate) struct Step {
    pub(crate) step: usize,
    pub(crate) line: String,
    pub(crate) result: Vec<String>,
    pub(crate) pictures: Vec<Picture>,
    pub(crate) answers: Vec<Value>,
}

impl Step {
    pub(crate) fn json(&self) -> Value {
        let pictures: Vec<Value> = self
            .pictures
            .iter()
            .map(|p| match p.size {
                Some((w, h)) => json!({"file": shown(&p.file), "width": w, "height": h}),
                None => json!({"file": shown(&p.file), "error": "the picture wasn't made", "fix": "give the shot a file in a folder that can be written, ending .png"}),
            })
            .collect();
        let mut v = json!({"step": self.step, "line": self.line, "result": self.result, "pictures": pictures});
        if !self.answers.is_empty() {
            v["answers"] = json!(self.answers);
        }
        v
    }
}

/// A script's run with its output taken (`--level-script --json`, the MCP's tools): its steps and its exit code.
pub(crate) struct ScriptDone {
    pub(crate) exit: i32,
    pub(crate) steps: Vec<Step>,
    /// The end of what it wrote to standard error, when it failed.
    pub(crate) errors: String,
}

impl ScriptDone {
    pub(crate) fn totals(&self) -> Value {
        let mut o = json!({"exit": self.exit, "steps": self.steps.iter().filter(|s| s.step > 0).count(), "pictures": self.steps.iter().map(|s| s.pictures.len()).sum::<usize>()});
        if self.exit != 0 && !self.errors.is_empty() {
            o["errors"] = json!(self.errors);
        }
        o
    }
}

/// The game run with a script, as `run_script`, its output taken and read into steps (NEOPETS_SCRIPT_STEPS marks
/// each line's step), the pictures' sizes read once it has ended; stopped after `timeout`.
pub(crate) fn run_script_captured(text: &str, show: bool, timeout: Option<std::time::Duration>) -> Result<ScriptDone, String> {
    let mut cmd = script_command(text, show)?;
    cmd.env("NEOPETS_SCRIPT_STEPS", "1");
    let (exit, out, err) = run_child(cmd, timeout)?;
    let mut steps: Vec<Step> = Vec::new();
    let first = || Step { step: 0, line: String::new(), result: Vec::new(), pictures: Vec::new(), answers: Vec::new() };
    for l in out.lines() {
        if let Some(a) = l.strip_prefix("aipic ").and_then(|j| serde_json::from_str::<Value>(j).ok()) {
            if steps.is_empty() {
                steps.push(first());
            }
            steps.last_mut().expect("a step").answers.push(a);
            continue;
        }
        let Some(said) = l.strip_prefix("script: ") else { continue };
        if let Some((n, line)) = said.strip_prefix("step ").and_then(|r| r.split_once(": ")).and_then(|(n, line)| Some((n.parse::<usize>().ok()?, line))) {
            steps.push(Step { step: n, line: line.to_string(), result: Vec::new(), pictures: Vec::new(), answers: Vec::new() });
            continue;
        }
        if steps.is_empty() {
            steps.push(first());
        }
        let step = steps.last_mut().expect("a step");
        match said.strip_prefix("picture ") {
            Some(f) => step.pictures.push(Picture { file: PathBuf::from(f.trim()), size: None }),
            None => step.result.push(said.to_string()),
        }
    }
    for p in steps.iter_mut().flat_map(|s| &mut s.pictures) {
        p.size = std::fs::read(&p.file).ok().as_deref().and_then(png_size);
    }
    let tail: Vec<&str> = err.lines().rev().take(12).collect();
    let errors = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
    Ok(ScriptDone { exit, steps, errors })
}

/// A child of this program run to its end with no window of its own for a console, its standard input empty and its
/// output taken (never this program's own standard output: the MCP's); its exit code and output, or an error when it
/// can't start or runs past `timeout` (then it is stopped).
pub(crate) fn run_child(mut cmd: std::process::Command, timeout: Option<std::time::Duration>) -> Result<(i32, String, String), String> {
    use std::process::Stdio;
    fn drain<R: std::io::Read + Send + 'static>(r: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut v = Vec::new();
            if let Some(mut r) = r {
                let _ = r.read_to_end(&mut v);
            }
            v
        })
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // CREATE_NO_WINDOW: no console of its own pops up.
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| format!("this program couldn't be run again: {e}"))?;
    let (out, err) = (drain(child.stdout.take()), drain(child.stderr.take()));
    let start = std::time::Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break Some(s);
        }
        if timeout.is_some_and(|t| start.elapsed() > t) {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let text = |h: std::thread::JoinHandle<Vec<u8>>| String::from_utf8_lossy(&h.join().unwrap_or_default()).into_owned();
    let (out, err) = (text(out), text(err));
    match status {
        Some(s) => Ok((s.code().unwrap_or(1), out, err)),
        None => Err(format!("the run went on past {} seconds and was stopped", timeout.map_or(0, |t| t.as_secs()))),
    }
}

/// A playtest's length when `--ticks` doesn't say (ten minutes of game time), and the most places it got stuck that
/// get a picture.
pub(crate) const PLAYTEST_TICKS: u64 = 36_000;
const PLAYTEST_PICTURES: usize = 3;

/// `--level-playtest WORLD GOAL... [--ticks N] [--give ID]... [--solve] [--json]` (part 75): the player bot's answer
/// printed, as JSON lines (`playtest`) or in words.
fn playtest_command(rest: &[String]) -> i32 {
    const USAGE: &str = "--level-playtest WORLD GOAL... [--ticks N] [--give ID]... [--solve] [--json]";
    let json = rest.iter().any(|a| a == "--json");
    let solve = rest.iter().any(|a| a == "--solve");
    let (mut words, mut ticks, mut give, mut bad) = (Vec::new(), PLAYTEST_TICKS, Vec::new(), None);
    let mut k = 0;
    while k < rest.len() {
        match rest[k].as_str() {
            "--json" | "--solve" => {}
            "--ticks" => {
                k += 1;
                match rest.get(k).and_then(|n| n.parse::<u64>().ok()).filter(|&n| n > 0) {
                    Some(n) => ticks = n,
                    None => bad = Some("`--ticks` wants a number of ticks (60 a second)"),
                }
            }
            "--give" => {
                k += 1;
                match rest.get(k).and_then(|n| n.parse::<u16>().ok()) {
                    Some(n) => give.push(n),
                    None => bad = Some("`--give` wants an item's number (`--level-catalog item` lists them)"),
                }
            }
            w => words.push(w.to_string()),
        }
        k += 1;
    }
    let lines = match (bad, words.first().and_then(|w| w.parse::<u32>().ok())) {
        (Some(e), _) => vec![serde_json::json!({"error": e, "fix": USAGE})],
        (None, Some(world)) => playtest(world, &words[1..], ticks, &give, solve),
        (None, None) => vec![serde_json::json!({"error": "no world given", "fix": USAGE})],
    };
    for l in &lines {
        if json {
            out!("{l}");
        } else {
            out!("{}", playtest_words(l));
        }
    }
    i32::from(lines.iter().any(|l| l.get("error").is_some()))
}

/// The player bot (part 75) on one of the user's worlds, headless at full speed toward `goals` (their words, as
/// `neopets_sim::playbot::parse_goals` reads them) for at most `ticks`, from a new game's kit and the items `give`: this
/// program run again as `--play-trace` with the bot on (NEOPETS_PLAYTEST), its answer read back, and a picture from
/// above each place it got stuck (`--level-shot`'s script, up to three places) put in the levels folder's playtest
/// folder. With `solve`, part 73's solver gives the way through first and the bot follows its steps for its quest
/// goals. The answer, one JSON object a line: with `solve` first the way handed on (`way`); what it did (`did`), where
/// it got stuck (`stuck`, with `picture`), each goal (`goal`), and a summary (`world`); or `{"error", "fix"}`.
pub fn playtest(world: u32, goals: &[String], ticks: u64, give: &[u16], solve: bool) -> Vec<serde_json::Value> {
    playtest_with(world, goals, ticks, give, solve, true)
}

/// `playtest`, with a picture of each place it got stuck only when `pictures` (part 78's tests kept with a world take
/// none, to be quick).
pub fn playtest_with(world: u32, goals: &[String], ticks: u64, give: &[u16], solve: bool, pictures: bool) -> Vec<serde_json::Value> {
    use neopets_sim::playbot as pb;
    use serde_json::json;
    let fail = |e: String, fix: String| vec![json!({"error": e, "fix": fix})];
    if !crate::play::quests::is_user_world(world) {
        return fail(format!("world {world} isn't one of the user's worlds"), "give the number of one of your worlds (91000 and on; `--level-new` makes one)".into());
    }
    if !path(world).exists() {
        return fail(format!("world {world} has no level file ({})", shown(&path(world))), "make it with --level-new, or point NEOPETS_LEVELS_DIR at the folder that has it".into());
    }
    let goals = match pb::parse_goals(goals) {
        Ok(g) => g,
        Err(e) => return fail(e, format!("give goals: {}", pb::GOAL_WORDS)),
    };
    let edits = crate::level_editor::stored(world);
    let problems = pb::goal_problems(&edits, &goals);
    if !problems.is_empty() {
        return fail(problems.join("; "), "name the world's own quests and pieces (--level-check WORLD lists the file's pieces)".into());
    }
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return fail(format!("this program couldn't be found to run again: {e}"), "run it from its own folder".into()),
    };
    let goal_line: Vec<String> = goals.iter().map(pb::goal_words).collect();
    let give_line: Vec<String> = give.iter().map(u16::to_string).collect();
    let mut spec = format!("world {world}\ngive {}\ngoals {}", give_line.join(" "), goal_line.join(" "));
    // Part 73's way through, handed to the bot a step a line (`way KEY`).
    let mut way_line = None;
    if solve {
        use neopets_sim::level_solve as ls;
        let text = std::fs::read_to_string(path(world)).unwrap_or_default();
        let answers = ls::solve_text(world, &text, &SolveAtlas::new(), ls::MOST);
        let (needs, left) = pb::way_needs(&edits, world, &answers.way);
        if needs.is_empty() {
            let why = answers.findings.first().map_or_else(|| "its way through has no step the bot can do".to_string(), |f| f.message.clone());
            let fix = answers.findings.first().map_or_else(|| "play without --solve, or give goals the bot works out itself".to_string(), |f| f.fix.clone());
            return fail(format!("the solver gave no way to follow in world {world}: {why}"), fix);
        }
        spec.push('\n');
        spec.push_str(&needs.iter().map(|n| format!("way {}", n.key())).collect::<Vec<_>>().join("\n"));
        let keys: Vec<String> = needs.iter().map(pb::Need::key).collect();
        way_line = Some(json!({"way": keys, "left": left, "finished": answers.finished, "steps": answers.way.len()}));
    }
    let mut cmd = std::process::Command::new(&exe);
    cmd.args(["--play-trace", &ticks.to_string(), "--pack", "909", "--seed", "1"])
        .env("NEOPETS_PLAYTEST", &spec)
        .env("NEOPETS_LEVELS_DIR", folder())
        .env("NEOPETS_NO_MOVIES", "1")
        .env_remove("NEOPETS_TRACE_AUTO");
    // (About 2000 ticks a second here; the world's loading aside.)
    let (code, out, err) = match run_child(cmd, Some(std::time::Duration::from_secs(300 + ticks / 100))) {
        Ok(r) => r,
        Err(e) => return fail(format!("the playtest run didn't finish: {e}"), "check that the ISO is where private/iso-path.txt says; give fewer --ticks".into()),
    };
    let mut lines: Vec<serde_json::Value> = out.lines().filter_map(|l| l.strip_prefix("PLAYTEST ")).filter_map(|l| serde_json::from_str(l).ok()).collect();
    if lines.is_empty() {
        let last = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no message");
        return fail(format!("the playtest run ended without an answer (exit {code}): {last}"), "check that the ISO is where private/iso-path.txt says, and the world loads in the editor".into());
    }
    if let Some(w) = way_line {
        lines.insert(0, w);
    }
    // A picture from above each place it got stuck (places within 6 of one pictured share its picture).
    let dir = folder().join("playtest");
    let mut pictured: Vec<([f32; 3], String)> = Vec::new();
    for line in lines.iter_mut().filter(|l| pictures && l.get("stuck").is_some()) {
        let Some(at) = line.get("at").and_then(|a| a.as_array()).map(|a| a.iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect::<Vec<f32>>()).filter(|a| a.len() == 3) else { continue };
        let at = [at[0], at[1], at[2]];
        if let Some((_, pic)) = pictured.iter().find(|(p, _)| (p[0] - at[0]).hypot(p[2] - at[2]) < 6.0 && (p[1] - at[1]).abs() < 6.0) {
            line["picture"] = json!(pic);
            continue;
        }
        if pictured.len() >= PLAYTEST_PICTURES {
            continue;
        }
        let _ = std::fs::create_dir_all(&dir);
        let out = dir.join(format!("{world}-stuck-{}.png", pictured.len() + 1));
        let n = |v: f32| format!("{v:.2}");
        let view = format!("{} {} {} {} {} {}", n(at[0]), n(at[1] + 40.0), n(at[2] + 16.0), n(at[0]), n(at[1]), n(at[2]));
        let full = std::path::absolute(&out).unwrap_or(out.clone());
        match take_shot(world, &view, &full.display().to_string(), None, false, Some(std::time::Duration::from_secs(180))) {
            Ok(_) if full.exists() => {
                let pic = shown(&full);
                line["picture"] = json!(pic);
                pictured.push((at, pic));
            }
            Ok(_) => line["picture_error"] = json!(format!("the picture of this place wasn't made ({})", shown(&full))),
            Err(e) => line["picture_error"] = json!(format!("the picture of this place wasn't made: {}", e.get("error").and_then(|v| v.as_str()).unwrap_or("no reason given"))),
        }
    }
    lines
}

/// A line of the playtest's answer in words.
fn playtest_words(l: &serde_json::Value) -> String {
    let s = |k: &str| l.get(k).map_or(String::new(), |v| v.as_str().map_or_else(|| v.to_string(), str::to_string));
    let when = |l: &serde_json::Value| l.get("seconds").and_then(|v| v.as_f64()).map_or(String::new(), |v| format!("{v:>7.1} s  "));
    if l.get("error").is_some() {
        return format!("Error: {} ({})", s("error"), s("fix"));
    }
    if let Some(way) = l.get("way").and_then(|v| v.as_array()) {
        let keys: Vec<&str> = way.iter().filter_map(|v| v.as_str()).collect();
        let left: Vec<&str> = l.get("left").and_then(|v| v.as_array()).map_or(Vec::new(), |a| a.iter().filter_map(|v| v.as_str()).collect());
        let left = if left.is_empty() { String::new() } else { format!("; left to the game or not done by the bot: {}", left.join("; ")) };
        return format!("The solver's way ({} of its {} steps the bot follows{}): {}{left}", keys.len(), s("steps"), if l.get("finished").and_then(|v| v.as_bool()) == Some(true) { "" } else { "; it doesn't finish every quest" }, keys.join(", "));
    }
    if let Some(d) = l.get("did").and_then(|v| v.as_str()) {
        let what = match d {
            "target" => format!("goes for: {}", s("want")),
            "fight" => format!("fights {}", s("enemy")),
            "talk" => format!("talks with {}{}", s("with"), l.get("talk").filter(|v| !v.is_null()).map_or(String::new(), |t| format!(" (conversation {t})"))),
            "pickup" => format!("picks up {} {} x{}", s("item"), s("name"), s("count")),
            "door" => format!("goes from world {} to world {}", s("from"), s("to")),
            "quest" => format!("quest \"{}\" {} step {}", s("quest"), if l.get("done").and_then(|v| v.as_bool()) == Some(true) { "done at" } else { "on" }, s("step")),
            "chest" => format!("opens chest {}", s("chest")),
            "died" => "falls".into(),
            "goal" => format!("reaches the goal `{}`", s("goal")),
            "way" => format!("has done step {} of the way given ({})", s("step"), s("need")),
            "more" => return format!("... and {} more", s("count")),
            other => other.to_string(),
        };
        return format!("{}{what}  at {}", when(l), s("at"));
    }
    if let Some(why) = l.get("stuck").and_then(|v| v.as_str()) {
        let pic = l.get("picture").and_then(|v| v.as_str()).map_or(String::new(), |p| format!("; picture {p}"));
        return format!("{}STUCK ({why}) at {}: {}{pic}", when(l), s("at"), s("why"));
    }
    if l.get("goal").is_some() {
        return match l.get("reached").and_then(|v| v.as_bool()) {
            Some(true) => format!("Goal `{}`: reached after {} s", s("goal"), s("seconds")),
            _ => format!("Goal `{}`: not reached", s("goal")),
        };
    }
    format!("World {}: {} of {} goals reached; {} after {} s of game time ({} ticks); {} deaths, {} fights, {} talks, {} pickups", s("world"), s("reached"), s("goals"), s("ended"), s("seconds"), s("ticks"), s("deaths"), s("fights"), s("talks"), s("pickups"))
}

/// The game run with a script (`script_command`), its output shown as it comes.
fn run_script(text: &str, show: bool) -> i32 {
    let mut cmd = match script_command(text, show) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    match cmd.status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// This program again, to run the game with a script (`run_script`).
fn script_command(text: &str, show: bool) -> Result<std::process::Command, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = std::process::Command::new(exe);
    cmd.args(["--play", "--pack", "909"]).env("NEOPETS_EDITOR_SCRIPT", text).env("NEOPETS_REED_FIELD", "1").env("NEOPETS_NO_MOVIES", "1").env("NEOPETS_DEV_MODE", "1").env("NEOPETS_BACKGROUND_INPUT", "1");
    if !show {
        cmd.env("NEOPETS_HIDDEN_WINDOW", "1");
    }
    Ok(cmd)
}

/// The script `--level-import WORLD` runs: the world warped to, its characters given time to come, its land made into
/// a new world of the user's.
pub(crate) fn land_script(world: u32) -> String {
    format!("world warp {world}\nwait 10\neditor\nworld land\nwait 3\nquit\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_lines_and_problems_as_json() {
        let m = catalog_entry("model 70 5 about 2.1 x 3.0 x 2.1 solid clip 1.5 (Test Hill)");
        assert_eq!((m["world"].as_i64(), m["object"].as_i64(), m["solid"].as_bool(), m["clip"].as_f64(), m["area"].as_str()), (Some(70), Some(5), Some(true), Some(1.5), Some("Test Hill")));
        assert_eq!(m["size"], json!([2.1, 3.0, 2.1]));
        let c = catalog_entry("character 754 0 Grey guard (enemy)");
        assert_eq!((c["region"].as_i64(), c["record"].as_i64(), c["name"].as_str(), c["group"].as_str()), (Some(754), Some(0), Some("Grey guard"), Some("enemy")));
        let e = catalog_entry("entry 70 2 at 1.00 0.00 -3.50 turn 90.0 0 0 (Test Hill)");
        assert_eq!((e["entry"].as_i64(), e["at"].clone(), e["turn"].clone()), (Some(2), json!([1.0, 0.0, -3.5]), json!([90.0, 0.0, 0.0])));
        let s = catalog_entry("sky 70 dome 2 with its haze (Test Hill)");
        assert_eq!((s["world"].as_i64(), s["dome"].as_i64(), s["sky"].as_i64()), (Some(70), Some(2), None));
        assert_eq!(catalog_entry("sky 2")["sky"].as_i64(), Some(2));
        let w = catalog_entry("water look 70 (Test Hill)");
        assert_eq!((w["kind"].as_str(), w["world"].as_i64(), w["line"].as_str()), (Some("water look"), Some(70), Some("water look 70 (Test Hill)")));
        // A problem's fix: the hint in its brackets when it says what to do, else an error's line's form.
        let text = "neo-rs level 1\nfrob 1\nhazard 3 at 0 0 0\n";
        let p = |line, error, message: &str| le::Problem { line, error, message: message.into() };
        assert_eq!(problem_fix(text, &p(3, false, "hazard 3 does nothing to the hero (give it hurt N, status NAME, kill, deadly or drop)")).as_deref(), Some("give it hurt N, status NAME, kill, deadly or drop"));
        assert_eq!(problem_fix(text, &p(3, false, "event 4's text shows {a}, a value no event sets (it shows 0)")), None);
        assert!(problem_fix(text, &p(2, true, "unknown line \"frob\"")).unwrap().starts_with("a line starts with one of: name, ground"));
        assert!(problem_fix(text, &p(3, true, "a bad hazard")).unwrap().starts_with("write the line as hazard ID"));
        let v = problem_json("91000.txt", text, &p(2, true, "unknown line \"frob\""));
        assert_eq!((v["file"].as_str(), v["line"].as_u64(), v["level"].as_str()), (Some("91000.txt"), Some(2), Some("error")));
        assert_eq!(png_size(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x05\0\0\0\x02\xd0"), Some((1280, 720)));
        assert_eq!(png_size(b"GIF89a"), None);
        // The schema: one object, every table, the f32 numbers as written.
        let all = schema_part(None, None).unwrap();
        assert_eq!(all["format"], le::HEADER);
        assert_eq!(all["lines"].as_array().map(Vec::len), Some(le::LINE_FORMS.len()));
        let shop = schema_part(Some("lines"), Some("shop")).unwrap();
        let times = &shop["forms"][0]["fields"][1];
        assert_eq!((times["name"].as_str(), times["min"].clone(), times["default"].clone()), (Some("TIMES"), json!(0.1), json!(1)));
        assert!(schema_part(Some("spells"), None).is_err() && schema_part(Some("actions"), Some("frob")).is_err());
    }

    #[test]
    fn the_catalogue_finds_the_disc_problems() {
        let cat = Catalog {
            lines: ["world 909 Farm", "character 914 0 Lucy (npc)", "item 135 Coin (shown in every world)", "model 909 4 (Farm)", "chest 757 1 (Wood)", "breakable 732 3 (Glade)", "line 909 0 A: hi", "line 909 1 B: yo", "music 1207 (Farm)"]
                .map(str::to_string)
                .to_vec(),
        };
        let text = "neo-rs level 1
music 99
add 1 character 914 9 at 0 0 0
add 2 item 136 at 0 0 0
add 3 model 909 4 at 0 0 0
chest 4 757 2 at 0 0 0
breakable 5 732 3 item 999 1 at 0 0 0
event 6 enter do line 909 2; line 951 0; give 135 1; warp 1 0; go 91050 7
door 7 go 909 0 at 0 0 0 size 3 4 1
";
        // As a disc world's file (a user's world would also want a start line).
        let (edits, mut problems) = le::check(text, 91000, false);
        assert!(problems.is_empty(), "{problems:#?}");
        cat.problems(&edits, &le::piece_lines(text), 91000, &mut problems);
        let has = |line: usize, words: &str| problems.iter().any(|p| p.line == line && p.message.contains(words));
        assert!(has(0, "music 99"), "{problems:#?}");
        assert!(has(3, "region 914 record 9"), "{problems:#?}");
        assert!(has(4, "item 136"), "{problems:#?}");
        assert!(!problems.iter().any(|p| p.line == 5), "{problems:#?}");
        assert!(has(6, "chest 2 of world 757"), "{problems:#?}");
        assert!(has(7, "item 999"), "{problems:#?}");
        assert!(has(8, "which has lines 0 to 1"), "{problems:#?}");
        assert!(has(8, "world 951, which has no lines"), "{problems:#?}");
        assert!(has(8, "goes to world 1"), "{problems:#?}");
        assert!(has(8, "goes to world 91050"), "{problems:#?}");
        assert!(!problems.iter().any(|p| p.line == 9), "{problems:#?}");
        assert_eq!(cat.numbers("line", 2).len(), 2);
    }

    #[test]
    fn the_catalogue_checks_dig_sites_and_items_seen_nowhere() {
        let cat = Catalog {
            lines: ["world 909 Farm", "item 135 Coin (shown in every world)", "item 33 Letter (shown in every world; world 880's model)", "item 40 Thing (no model)", "item 175 Treasure Map (shown in every world)", "dig 880 3 (Wood)"]
                .map(str::to_string)
                .to_vec(),
        };
        let text = "neo-rs level 1
start at 0 0 0
add 1 item 33 at 0 0 0
add 2 item 40 at 0 0 0
add 3 item 175 at 0 0 0
dig 4 880 3 item 135 2 map 3 at 0 0 0
dig 5 880 4 money 50 at 0 0 0
event 6 enter do map 5
";
        let (edits, mut problems) = le::check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:#?}");
        cat.problems(&edits, &le::piece_lines(text), 91000, &mut problems);
        let has = |line: usize, words: &str| problems.iter().any(|p| p.line == line && p.message.contains(words));
        assert!(has(4, "item 40, which has no model"), "{problems:#?}");
        assert!(has(7, "dig site 4 of world 880"), "{problems:#?}");
        assert_eq!(problems.len(), 2, "{problems:#?}");
    }

    #[test]
    fn the_catalogue_warns_of_kit_pieces_that_stop_nothing() {
        let cat = Catalog {
            lines: [
                "world 909 Farm",
                "model 909 4 about 8 x 5 x 1 (Farm)",
                "model 909 5 about 8 x 5 x 1 solid (Farm)",
                "kit 909 wall scenery 0 12 3 about 8.0 x 5.0 x 0.5, 4 there (Farm)",
                "kit 909 wall model 4 about 8.0 x 5.0 x 1.0, 1 there (Farm)",
                "kit 909 floor model 5 about 8.0 x 0.3 x 8.0, 1 there (Farm)",
            ]
            .map(str::to_string)
            .to_vec(),
        };
        let text = "neo-rs level 1
start at 0 0 0
add 1 scenery 909 0 12 3 at 0 0 0
add 2 scenery 909 0 12 3 at 0 0 0 solid box
add 3 model 909 4 at 0 0 0
add 4 model 909 4 at 0 0 0 solid box
add 5 model 909 5 at 0 0 0
add 6 scenery 909 0 12 4 at 0 0 0
";
        let (edits, mut problems) = le::check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:#?}");
        cat.problems(&edits, &le::piece_lines(text), 91000, &mut problems);
        let has = |line: usize, words: &str| problems.iter().any(|p| p.line == line && p.message.contains(words) && !p.error);
        // The kit wall copy with nothing solid, and the kit model with no walls of its own; a box, or a model's own
        // walls and floors, stop the hero; scenery that isn't a kit piece isn't the kits' to say.
        assert!(has(3, "scenery 1 is a kit wall of world 909 that stops nothing"), "{problems:#?}");
        assert!(has(5, "model 3 is a kit wall of world 909 that stops nothing"), "{problems:#?}");
        assert_eq!(problems.len(), 2, "{problems:#?}");
    }

    #[test]
    fn the_catalogue_checks_ground_textures() {
        let cat = Catalog { lines: ["world 909 Farm", "texture 909 4 64x64, about 900 square units of ground, one copy every 6.0 units (Farm)"].map(str::to_string).to_vec() };
        let text = "neo-rs level 1
start at 0 0 0
terrain 2
layer 1 texture 909 4
layer 2 texture 909 5 repeat 4
layer 3 texture 77 1
paint 1 texture 909 4 at 0 0 0 size 4 1 4
paint 2 texture 12 3 at 0 0 0 size 4 1 4
";
        let (edits, mut problems) = le::check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:#?}");
        cat.problems(&edits, &le::piece_lines(text), 91000, &mut problems);
        let has = |error: bool, words: &str| problems.iter().any(|p| p.error == error && p.message.contains(words));
        assert!(has(false, "layer 2 takes texture 5 of world 909"), "{problems:#?}");
        assert!(has(true, "layer 3 takes world 77's ground texture 1"), "{problems:#?}");
        assert!(has(true, "paint 2 takes world 12's"), "{problems:#?}");
        assert!(problems.iter().any(|p| p.line == 8 && p.message.starts_with("paint 2")), "{problems:#?}");
        assert_eq!(problems.len(), 3, "{problems:#?}");
    }

    #[test]
    fn the_catalogue_checks_clips() {
        // Part 45: an added model's `animate` wants a clip of its own (`clip S` on its model line); a disc world's own
        // placed object too.
        let cat = Catalog { lines: ["world 909 Farm", "model 909 4 about 2.0 x 1.0 x 2.0 solid clip 1.5 (Farm)", "model 909 5 about 2.0 x 1.0 x 2.0 (Farm)"].map(str::to_string).to_vec() };
        let text = "neo-rs level 1
start at 0 0 0
add 1 model 909 4 at 0 0 0
add 2 model 909 5 at 0 0 0
event 3 enter do animate 1 loop; animate 2 play
";
        let (edits, mut problems) = le::check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:#?}");
        cat.problems(&edits, &le::piece_lines(text), 91000, &mut problems);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(problems[0].error && problems[0].message.contains("animates model 2, object 5 of world 909, which has no clip"), "{problems:#?}");
        let text = "neo-rs level 1\nevent 1 enter do animate object 4 play; animate object 5 play\n";
        let (edits, mut problems) = le::check(text, 909, false);
        cat.problems(&edits, &le::piece_lines(text), 909, &mut problems);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(problems[0].message.contains("animates object 5 of world 909"), "{problems:#?}");
    }

    #[test]
    fn the_summary_counts_the_kinds() {
        let (e, _) = Edits::parse("neo-rs level 1\nname \"Here\"\ncamera 1 at 0 0 0\ncamera 2 at 0 0 0\nevent 3 enter do heal; save\n");
        assert_eq!(summary(&e, 91000), "World 91000 \"Here\": 2 cameras, 1 event (2 event actions)");
    }
}
