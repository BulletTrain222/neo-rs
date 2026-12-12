//! The level report (docs/EDITOR-ROADMAP.md part 78; this build's own, for AIs and people): one report of a world, or
//! of a campaign's worlds, that brings together what the other tools find, each run once on one catalogue:
//!
//! - the world's pieces by kind, its quests and their steps (with how far the solver gets in each), and the story flags
//!   and values it sets, tests and shows (with the game's own words for a story flag and the user's notes, part 49;
//!   and each one's meaning in the story notes, part 84);
//! - `--level-check`'s problems (`level_tools::check_level_with`, its solver's and balance's findings taken from the
//!   runs below), the text that doesn't fit among them (part 76) apart;
//! - the solver's answer (part 73), the fights', prices' and time trials' verdicts (part 77);
//! - where the hero can go (part 74, play/reach.rs: the pieces he can't get to, the places that trap him, and its
//!   picture), its map made once a world and given to the check and the solver too;
//! - a grid picture of each world (part 69);
//! - the tests the world keeps (part 78, world_tests.rs), run with `tests`.
//!
//! `--level-report WORLD|campaign [FILE] [--json] [--out DIR] [--no-bot] [--no-picture] [--tests]` writes it as a
//! Markdown file and a JSON file (and the pictures) in the levels folder's `reports` folder, or DIR; the MCP server's
//! `report` and the script command `report` make the same sections.

use crate::level_editor::{folder, path};
use crate::level_tools::{self as lt, Catalog, Ran, SolveAtlas};
use neopets_sim::campaign::Campaign;
use neopets_sim::level_edit::{self as le, Edits, Piece, Prize};
use neopets_sim::level_solve::Atlas as _;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What a report is of.
pub(crate) enum Of {
    World(u32),
    /// A campaign's file (its worlds, its start first).
    Campaign(PathBuf),
}

/// What a report does besides reading: the player bot through the time trials (part 77), the grid pictures (into the
/// report's folder), and the world's tests run.
#[derive(Clone, Copy)]
pub(crate) struct Options {
    pub(crate) bot: bool,
    pub(crate) picture: bool,
    pub(crate) tests: bool,
}

/// A report made: its head (`{report, of, name, summary}`), its sections (each `{section, ...}`), and its pictures'
/// files.
pub(crate) struct Report {
    pub(crate) head: Value,
    pub(crate) sections: Vec<Value>,
    pub(crate) pictures: Vec<PathBuf>,
}

/// The levels folder's reports folder, where `--level-report` writes when no `--out` names one.
pub(crate) fn reports_folder() -> PathBuf {
    folder().join("reports")
}

/// A report's files' names in `out`: `WORLD` (or `campaign`) `.md` and `.json`.
pub(crate) fn file_stem(of: &Of) -> String {
    match of {
        Of::World(w) => w.to_string(),
        Of::Campaign(_) => "campaign".to_string(),
    }
}

/// The lands' walking meshes as the check reads them.
type Lands<'a> = &'a mut dyn FnMut(u32) -> Result<Vec<neopets_sim::nav::NavMesh>, String>;

/// Part 74's map of a world as the report and the tests use it: its answers (`Map::answers`: the head, then each piece
/// out of reach and each trap) and the pieces out of reach (for the check and the solver).
#[derive(Clone, Debug)]
pub(crate) struct Reach {
    pub(crate) answers: Vec<Value>,
    pub(crate) unreached: crate::play::reach::Unreached,
    /// Part 126's looks findings (`play::style::looks_of`), when the world was loaded for the map here (None for a map
    /// made already: the MCP server's, the editor's).
    pub(crate) looks: Option<Vec<Value>>,
}

impl Reach {
    pub(crate) fn of(map: &crate::play::reach::Map) -> Reach {
        Reach { answers: map.answers(), unreached: map.unreached(), looks: None }
    }

    /// The pieces he has to get to and gets to.
    pub(crate) fn reached(&self) -> Vec<u32> {
        self.answers.first().and_then(|h| h["reached"].as_array()).into_iter().flatten().filter_map(|v| v.as_u64().map(|n| n as u32)).collect()
    }

    /// The places that trap him (their JSON lines).
    pub(crate) fn traps(&self) -> Vec<&Value> {
        self.answers.iter().filter(|v| v["problem"] == "trap").collect()
    }
}

/// Part 74's map of world `world`, the world loaded without a window as its file is (`play::query::load`); Err says
/// why it couldn't be.
pub(crate) fn reach(world: u32) -> Result<Reach, String> {
    let scene = crate::play::query::load(world).map_err(|e| e["error"].as_str().unwrap_or("the world couldn't be loaded").to_string())?;
    let mut r = Reach::of(&crate::play::reach::of_scene(&scene));
    // Part 126: how it looks, from the same loaded world (one of the user's).
    if crate::play::quests::is_user_world(world) {
        r.looks = Some(crate::play::style::looks_of(&scene, None, None).0);
    }
    Ok(r)
}

/// Where the hero can go in a world, as the report's maker is given it (`reach`, or a map already made).
pub(crate) type Reaches<'a> = &'a mut dyn FnMut(u32) -> Result<Reach, String>;

/// A report of `of`, its pictures taken into `out` (with `opts.picture`), each world's map of where the hero can go
/// from `reaches`. Err: `{error, fix}`.
pub(crate) fn make(of: &Of, opts: Options, out: &Path, cat: Result<&Catalog, &str>, lands: Lands, reaches: Reaches) -> Result<Report, Value> {
    let mut atlas = SolveAtlas::of(cat.ok());
    let fail = |e: String, fix: &str| json!({"error": e, "fix": fix});
    // Each world's text, then its map (part 74), given to the solver as `--level-solve` gives it.
    let (worlds, name, campaign) = match of {
        Of::World(pack) => {
            let text = std::fs::read_to_string(path(*pack)).map_err(|e| fail(format!("{}: {e}", lt::shown(&path(*pack))), "give one of your worlds (--level-catalog userworld lists them)"))?;
            let name = Edits::parse(&text).0.level.as_ref().map(|l| l.name.clone()).unwrap_or_default();
            (vec![(*pack, text)], name, None)
        }
        Of::Campaign(file) => {
            let text = std::fs::read_to_string(file).map_err(|e| fail(format!("{}: {e}", lt::shown(file)), "write the campaign first (docs/LEVEL-AI.md, A campaign), or report one world"))?;
            let c = Campaign::parse(&text).0;
            let mut order: Vec<u32> = c.start.iter().map(|s| s.0).collect();
            order.extend(c.worlds.iter().copied().filter(|w| c.start.is_none_or(|s| s.0 != *w)));
            let worlds: Vec<(u32, String)> = order.iter().filter_map(|&w| atlas.level(w).map(|t| (w, t))).collect();
            if worlds.is_empty() {
                return Err(fail(format!("none of the campaign's worlds ({}) has a level file", order.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), "check the campaign (--campaign-check)"));
            }
            (worlds, c.name.clone(), Some(c))
        }
    };
    let maps: Vec<Result<Reach, String>> = worlds.iter().map(|(pack, _)| reaches(*pack)).collect();
    for ((pack, _), m) in worlds.iter().zip(&maps) {
        if let Ok(r) = m {
            atlas = atlas.with_reach(*pack, &r.unreached);
        }
    }
    let (solved, balanced) = match &campaign {
        None => {
            let (pack, text) = &worlds[0];
            let solved = neopets_sim::level_solve::solve_text(*pack, text, &atlas, neopets_sim::level_solve::MOST);
            (solved, crate::level_balance::judge_world(*pack, &Edits::parse(text).0, &atlas, opts.bot))
        }
        Some(c) => {
            let solved = neopets_sim::level_solve::solve_campaign(c, &atlas, neopets_sim::level_solve::MOST).map_err(|e| fail(e, "check the campaign (--campaign-check)"))?;
            let balanced = crate::level_balance::campaign(c, &atlas, opts.bot).map_err(|e| fail(e, "check the campaign (--campaign-check)"))?;
            (solved, balanced)
        }
    };
    let mut sections = Vec::new();
    let mut pictures = Vec::new();
    let notes = flag_notes();
    let story = crate::story_notes::of_report(of);
    let story = story.as_ref().map(|(n, f)| (n, f.as_path()));
    // Every world's level, for the quests across worlds (part 124).
    let all: Vec<(u32, Edits)> = worlds.iter().map(|(w, t)| (*w, Edits::parse(t).0)).collect();
    for ((pack, text), reach) in worlds.iter().zip(&maps) {
        let grid = opts.picture.then(|| out.join(format!("{pack}-grid.png")));
        let reach_png = opts.picture.then(|| out.join(format!("{pack}-reach.png")));
        let shots = Shots { grid: grid.as_deref(), reach: reach_png.as_deref() };
        sections.extend(world_sections(*pack, text, &atlas, cat, lands, (&solved, &all), &balanced, (&notes, story), reach, shots, opts.tests));
        pictures.extend([grid, reach_png].into_iter().flatten().filter(|p| p.exists()));
    }
    sections.push(solve_section(&solved));
    sections.push(balance_section(&balanced));
    // Part 86: a campaign's quest map, with its picture.
    if let Some(c) = &campaign {
        let file = opts.picture.then(|| out.join("quest-map.png"));
        sections.push(crate::quest_map::report_section(c, &all, &solved, &atlas, story.map(|(n, _)| n), file.as_deref()));
        pictures.extend(file.filter(|p| p.exists()));
    }
    let head = json!({
        "report": worlds.iter().map(|(w, _)| *w).collect::<Vec<_>>(),
        "of": if matches!(of, Of::World(_)) { "world" } else { "campaign" },
        "name": name,
        "summary": summary(&sections),
    });
    Ok(Report { head, sections, pictures })
}

/// The pictures a world's sections take: its grid picture and its map of where the hero can go, into these files.
#[derive(Clone, Copy, Default)]
struct Shots<'a> {
    grid: Option<&'a Path>,
    reach: Option<&'a Path>,
}

/// The report's sections of one world (`world`, `pieces`, `quests`, `flags`, `check`, `text`, `reach`, `picture` when
/// it is taken, `tests`), the check given the map of where the hero can go and the solver's and the balance's answers
/// already found.
#[allow(clippy::too_many_arguments)]
fn world_sections(pack: u32, text: &str, atlas: &SolveAtlas, cat: Result<&Catalog, &str>, lands: Lands, (solved, all): (&neopets_sim::level_solve::Answers, &[(u32, Edits)]), balanced: &neopets_sim::level_balance::Balance, notes: (&le::FlagNotes, Story), reach: &Result<Reach, String>, shots: Shots, run_tests: bool) -> Vec<Value> {
    let edits = Edits::parse(text).0;
    let unreached = Some(reach.as_ref().map(|r| &r.unreached).map_err(String::clone));
    let checked = lt::check_level_with(text, pack, &path(pack).with_extension("land"), cat, lands, unreached, Ran { solved: Some(solved), balanced: Some(balanced) });
    let file = lt::shown(&path(pack));
    let level = edits.level.as_ref();
    let mut out = vec![json!({
        "section": "world", "world": pack, "name": level.map(|l| l.name.clone()), "file": file,
        "base": level.and_then(|l| l.base), "start": edits.start.map(|s| at(s.at)), "summary": checked.summary,
    })];
    out.push(pieces_section(pack, &edits));
    out.push(quests_section(pack, &edits, solved, all));
    out.push(flags_section(pack, &edits, atlas, notes.0, notes.1));
    let problems: Vec<Value> = checked
        .problems
        .iter()
        .map(|p| {
            let mut v = checked.problem_json(&file, text, p);
            v["from"] = json!(checked.found_by(p));
            v
        })
        .collect();
    let errors = checked.errors();
    out.push(json!({"section": "check", "world": pack, "errors": errors, "warnings": checked.problems.len() - errors, "summary": checked.summary, "notes": checked.notes, "problems": problems}));
    let text_warnings: Vec<&Value> = problems.iter().filter(|p| p["from"] == "text").collect();
    out.push(json!({"section": "text", "world": pack, "warnings": text_warnings}));
    out.push(reach_section(pack, reach, shots.reach));
    out.push(looks_section(pack, reach));
    if let Some(p) = shots.grid {
        out.push(picture_section(pack, p));
    }
    out.push(tests_section(pack, run_tests, cat, lands, &mut |_| reach.clone()));
    out
}

/// The pieces by kind (`le::piece_word`), and each piece: `{id, kind, name, at}`.
fn pieces_section(pack: u32, edits: &Edits) -> Value {
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut list = Vec::new();
    for (&id, p) in &edits.pieces {
        let kind = le::piece_word(p);
        *kinds.entry(kind).or_default() += 1;
        let name = edits.names.get(&id).cloned().or_else(|| if let Piece::Quest(q) = p { Some(q.name.clone()) } else { None });
        list.push(json!({"id": id, "kind": kind, "name": name, "at": at(p.place().at)}));
    }
    json!({"section": "pieces", "world": pack, "count": edits.pieces.len(), "kinds": kinds, "pieces": list})
}

/// A place as the report gives it: to a thousandth.
fn at(p: [f32; 3]) -> Value {
    json!(p.map(|x| (f64::from(x) * 1000.0).round() / 1000.0))
}

/// A reward in the file's words after `reward`: `money 100`, `item 106 1`, `flag 600`.
fn prize_words(p: &Prize) -> String {
    match p {
        Prize::Money(n) => format!("money {n}"),
        Prize::Item { id, n } => format!("item {id} {n}"),
        Prize::Flag(f) => format!("flag {f}"),
    }
}

/// Each quest with its steps, and the solver's answer for it (`started`, `done`, the steps it `reached`). Part 124: each
/// step's `world` (where it is done), and the quest's `worlds` (those that hold its parts, read across `all`, the
/// report's worlds) and its giver's `{world, id}`; with each step the pieces that do it there (`pieces`).
fn quests_section(pack: u32, edits: &Edits, solved: &neopets_sim::level_solve::Answers, all: &[(u32, Edits)]) -> Value {
    let scope: Vec<(u32, &Edits)> = if all.iter().any(|(w, _)| *w == pack) { all.iter().map(|(w, e)| (*w, e)).collect() } else { vec![(pack, edits)] };
    let mut quests = Vec::new();
    for (&id, p) in &edits.pieces {
        let Piece::Quest(q) = p else { continue };
        let a = solved.quests.iter().find(|a| a.world == pack && (a.id == Some(id) || a.name == q.name));
        let at = neopets_sim::quest_span::locate(&scope, &q.name).filter(|w| w.home == pack && w.quest == id);
        let steps: Vec<Value> = q
            .steps
            .iter()
            .map(|(n, s)| {
                let mut v = json!({"step": n, "world": s.world.unwrap_or(pack), "text": s.text, "marker": s.marker, "reward": s.rewards.iter().map(prize_words).collect::<Vec<_>>()});
                if let Some((_, _, ids)) = at.as_ref().and_then(|w| w.steps.iter().find(|x| x.0 == *n)) {
                    v["pieces"] = json!(ids);
                }
                v
            })
            .collect();
        let mut worlds: Vec<u32> = at.as_ref().map_or_else(|| vec![pack], |w| w.worlds.clone());
        for s in q.steps.values() {
            if let Some(w) = s.world.filter(|w| !worlds.contains(w)) {
                worlds.push(w);
            }
        }
        quests.push(json!({
            "id": id, "name": q.name, "side": q.side, "about": q.about, "reward": q.rewards.iter().map(prize_words).collect::<Vec<_>>(), "steps": steps,
            "worlds": worlds, "giver": at.as_ref().and_then(|w| w.giver).map(|(w, id)| json!({"world": w, "id": id})),
            "started": a.map(|a| a.started), "done": a.map(|a| a.done), "reached": a.map(|a| a.reached.clone()),
        }));
    }
    json!({"section": "quests", "world": pack, "quests": quests})
}

/// The user's notes on the flags and values (part 49's flag browser, `flags.txt` beside the levels).
fn flag_notes() -> le::FlagNotes {
    le::read_flag_notes(&std::fs::read_to_string(crate::level_editor::ui::flags_panel::notes_path()).unwrap_or_default())
}

/// The story notes a report's worlds are in (part 84, story_notes.rs), and their file; None when there are none.
type Story<'a> = Option<(&'a neopets_sim::story_notes::Notes, &'a Path)>;

/// What a story flag or a value means in the story notes (part 84): its campaign's, or its world's own.
fn story_meaning(story: Story, flag: Option<u32>, value: Option<&str>) -> Option<String> {
    let (n, _) = story?;
    match (flag, value) {
        (Some(f), _) => n.flag(f).map(str::to_string),
        (None, Some(v)) => n.value(v).map(str::to_string),
        _ => None,
    }
}

/// The story flags and values the world uses (`Edits::uses`: "event 4 sets it on", "talk 6 tests it"), each with
/// whether it is set, cleared, tested or shown here, the game's own words for a story flag (its quest rows'), the
/// user's note (part 49) and its meaning in the story notes (part 84; null when they give none), and the notes' file
/// (`story_notes`, null when there are none).
fn flags_section(pack: u32, edits: &Edits, atlas: &SolveAtlas, notes: &le::FlagNotes, story: Story) -> Value {
    let uses = edits.uses();
    let has = |u: &[String], ends: &[&str]| u.iter().any(|w| ends.iter().any(|e| w.ends_with(e)));
    let flags: Vec<Value> = uses
        .flags
        .iter()
        .map(|(f, u)| {
            json!({
                "flag": f, "uses": u, "set": has(u, &["sets it on", "gives it"]), "cleared": has(u, &["clears it"]), "tested": u.iter().any(|w| w.contains(" tests it")),
                "game": atlas.story_flag(*f), "note": notes.flags.get(f), "meaning": story_meaning(story, Some(*f), None),
            })
        })
        .collect();
    let values: Vec<Value> = uses
        .values
        .iter()
        .map(|(name, u)| {
            json!({
                "value": name, "uses": u, "set": has(u, &["sets it", "adds to it"]), "tested": has(u, &["tests it"]), "shown": has(u, &["shows it", "shows it as a counter"]),
                "note": notes.values.get(name), "meaning": story_meaning(story, None, Some(name)),
            })
        })
        .collect();
    json!({"section": "flags", "world": pack, "flags": flags, "values": values, "story_notes": story.map(|(_, f)| lt::shown(f))})
}

/// Where the hero can go (part 74, `--level-reach`'s answers): `{section, world, checked: true, from, places, area,
/// ..., reached, unreached, traps, problems}` (each problem a piece he can't get to or a place that traps him, with its
/// fix), with its picture (`{file, width, height, grid, unreached}`) when `picture` names its file; `{section, world,
/// checked: false, why}` when the map couldn't be made.
fn reach_section(pack: u32, reach: &Result<Reach, String>, picture: Option<&Path>) -> Value {
    let r = match reach {
        Ok(r) => r,
        Err(e) => return json!({"section": "reach", "world": pack, "checked": false, "why": e}),
    };
    let mut v = r.answers.first().cloned().unwrap_or_else(|| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.remove("reach");
        o.insert("section".into(), json!("reach"));
        o.insert("world".into(), json!(pack));
        o.insert("checked".into(), json!(true));
        o.insert("problems".into(), json!(r.answers[1.min(r.answers.len())..]));
    }
    if let Some(p) = picture {
        v["picture"] = shot(pack, "reach", p);
    }
    v
}

/// How the world looks (part 126, `play::style::looks_of`): `{section, world, checked: true, findings, counts}` (each
/// finding as `--level-looks` gives it), or `{section, world, checked: false, why}`.
fn looks_section(pack: u32, reach: &Result<Reach, String>) -> Value {
    match reach {
        Ok(Reach { looks: Some(found), .. }) => json!({"section": "looks", "world": pack, "checked": true, "findings": found, "counts": crate::play::style::counts(found)}),
        Ok(_) => json!({"section": "looks", "world": pack, "checked": false, "why": "the world wasn't loaded here (its map was made already): --level-looks or world_looks checks it"}),
        Err(e) => json!({"section": "looks", "world": pack, "checked": false, "why": e}),
    }
}

/// A picture for the report (part 69's grid, part 74's reach: `level_tools::take_shot`) into `file`: its JSON line with
/// `file`, or `{error, fix}`.
fn shot(pack: u32, view: &str, file: &Path) -> Value {
    if let Some(d) = file.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let full = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
    match lt::take_shot(pack, view, &full.display().to_string(), None, false, Some(std::time::Duration::from_secs(240))) {
        Ok(mut v) => {
            if let Some(o) = v.as_object_mut() {
                o.remove("picture");
                o.remove("view");
                o.insert("file".into(), json!(lt::shown(file)));
            }
            v
        }
        Err(e) => json!({"world": pack, "error": e["error"], "fix": e["fix"]}),
    }
}

/// The world's grid picture (part 69, `level_tools::take_shot`'s `grid`): its file, size, grid mapping and pieces' pixels.
fn picture_section(pack: u32, file: &Path) -> Value {
    let mut v = shot(pack, "grid", file);
    v["section"] = json!("picture");
    v
}

/// The tests the world keeps (part 78): each, and the lines that can't be read; with `run`, each answered.
fn tests_section(pack: u32, run: bool, cat: Result<&Catalog, &str>, lands: Lands, reaches: Reaches) -> Value {
    let file = lt::shown(&crate::world_tests::file(pack));
    let tests = match crate::world_tests::read(pack) {
        Ok(t) => t,
        Err(_) => return json!({"section": "tests", "world": pack, "file": file, "kept": 0, "fix": "keep tests beside the level file (docs/LEVEL-AI.md, Tests kept with a world) and run them with --level-test after each change"}),
    };
    let listed: Vec<Value> = tests.tests.iter().map(|t| json!({"line": t.line, "test": t.text, "name": t.name, "kind": t.kind.word(), "expect": t.expect})).collect();
    let unread: Vec<Value> = tests.unread.iter().map(|u| json!({"line": u.line, "test": u.text, "error": u.error, "fix": u.fix})).collect();
    let mut v = json!({"section": "tests", "world": pack, "file": file, "kept": tests.tests.len(), "tests": listed, "unreadable": unread, "ran": run});
    if run {
        let answers = crate::world_tests::run_tests(pack, &tests, cat, lands, reaches);
        if let Some(t) = answers.last() {
            v["passed"] = t["passed"].clone();
            v["failed"] = t["failed"].clone();
        }
        v["results"] = json!(answers[..answers.len().saturating_sub(1)]);
    }
    v
}

/// The solver's answer (part 73, `level_tools::solve_json`) as one section: `{section, solve, start, finished, goals,
/// states, most, bound, way, quests, findings, notes}`.
fn solve_section(a: &neopets_sim::level_solve::Answers) -> Value {
    let lines = lt::solve_json(a);
    let pick = |k: &str| lines.iter().skip(1).filter(|l| l.get(k).is_some()).cloned().collect::<Vec<_>>();
    let mut v = lines.first().cloned().unwrap_or_default();
    v["section"] = json!("solve");
    v["way"] = json!(pick("step"));
    v["quests"] = json!(pick("quest"));
    v["findings"] = json!(pick("finding"));
    v["notes"] = json!(pick("note"));
    v
}

/// The fights, prices and time trials judged (part 77, `level_balance::json_lines`) as one section: `{section, worlds,
/// start, fights, prices, trials, findings, notes}`.
fn balance_section(b: &neopets_sim::level_balance::Balance) -> Value {
    let lines = crate::level_balance::json_lines(b);
    let pick = |k: &str| lines.iter().skip(1).filter(|l| l.get(k).is_some()).cloned().collect::<Vec<_>>();
    json!({"section": "balance", "worlds": b.worlds, "start": b.start, "fights": pick("fight"), "prices": pick("price"), "trials": pick("trial"), "findings": pick("finding"), "notes": pick("note")})
}

/// The report in numbers: pieces, quests, the check's errors and warnings, the text's warnings, the solver's verdict and
/// findings, the fights by verdict and the balance's warnings, the pieces the hero can't get to and the places that
/// trap him (null when no world's map was made), and the tests kept (and passed and failed when run).
fn summary(sections: &[Value]) -> Value {
    fn of<'a>(sections: &'a [Value], name: &'a str) -> impl Iterator<Item = &'a Value> {
        sections.iter().filter(move |s| s["section"] == name)
    }
    let of = |name: &'static str| of(sections, name);
    let sum = |name: &'static str, f: &dyn Fn(&Value) -> u64| of(name).map(f).sum::<u64>();
    let len = |v: &Value| v.as_array().map_or(0, Vec::len) as u64;
    let solve = of("solve").next().cloned().unwrap_or_default();
    let balance = of("balance").next().cloned().unwrap_or_default();
    let mut verdicts: BTreeMap<String, u64> = BTreeMap::new();
    for f in balance["fights"].as_array().into_iter().flatten() {
        *verdicts.entry(f["verdict"].as_str().unwrap_or("").to_string()).or_default() += 1;
    }
    let tests_ran = of("tests").any(|t| t["ran"] == true);
    let mapped = of("reach").any(|r| r["checked"] == true);
    let reach = |f: &dyn Fn(&Value) -> u64| if mapped { json!(of("reach").filter(|r| r["checked"] == true).map(f).sum::<u64>()) } else { Value::Null };
    let looked = of("looks").any(|r| r["checked"] == true);
    json!({
        "pieces": sum("pieces", &|s| s["count"].as_u64().unwrap_or(0)),
        "quests": sum("quests", &|s| len(&s["quests"])),
        "errors": sum("check", &|s| s["errors"].as_u64().unwrap_or(0)),
        "warnings": sum("check", &|s| s["warnings"].as_u64().unwrap_or(0)),
        "text_warnings": sum("text", &|s| len(&s["warnings"])),
        "finished": if len(&solve["goals"]) == 0 { Value::Null } else { solve["finished"].clone() },
        "solver_findings": len(&solve["findings"]),
        "fights": verdicts,
        "balance_warnings": len(&balance["findings"]),
        "unreached": reach(&|r| len(&r["unreached"])),
        "traps": reach(&|r| r["traps"].as_u64().unwrap_or(0)),
        "looks": if looked { json!(of("looks").filter(|r| r["checked"] == true).map(|r| len(&r["findings"])).sum::<u64>()) } else { Value::Null },
        "tests": sum("tests", &|s| s["kept"].as_u64().unwrap_or(0)),
        "tests_passed": if tests_ran { json!(sum("tests", &|s| s["passed"].as_u64().unwrap_or(0))) } else { Value::Null },
        "tests_failed": if tests_ran { json!(sum("tests", &|s| s["failed"].as_u64().unwrap_or(0))) } else { Value::Null },
    })
}

/// The report written into `out` as `STEM.md` and `STEM.json` (`{...head, markdown, json, pictures, sections}`); the
/// head given the files' names.
pub(crate) fn write(r: &mut Report, out: &Path, stem: &str) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", lt::shown(out)))?;
    let (md, js) = (out.join(format!("{stem}.md")), out.join(format!("{stem}.json")));
    r.head["markdown"] = json!(lt::shown(&md));
    r.head["json"] = json!(lt::shown(&js));
    r.head["pictures"] = json!(r.pictures.iter().map(|p| lt::shown(p)).collect::<Vec<_>>());
    std::fs::write(&md, markdown(r, out)).map_err(|e| format!("{}: {e}", lt::shown(&md)))?;
    let mut whole = r.head.clone();
    whole["sections"] = json!(r.sections);
    std::fs::write(&js, serde_json::to_string_pretty(&whole).unwrap_or_default() + "\n").map_err(|e| format!("{}: {e}", lt::shown(&js)))
}

/// A JSON value as the Markdown shows it: a string as it is, null as a dash, anything else as JSON.
fn md(v: &Value) -> String {
    match v {
        Value::String(s) => s.replace('|', "\\|").replace('\n', " "),
        Value::Null => "-".into(),
        Value::Array(a) => a.iter().map(md).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// The report as Markdown for people: a summary, then each world's pieces, quests, flags and values, problems, text,
/// reach, picture and tests, then the solver's and the balance's answers. Pictures are linked from `out`.
pub(crate) fn markdown(r: &Report, out: &Path) -> String {
    use std::fmt::Write as _;
    let mut s = String::new();
    let worlds = md(&r.head["report"]);
    let name = r.head["name"].as_str().unwrap_or("");
    let _ = writeln!(s, "# Level report: {} {worlds}{}\n", if r.head["of"] == "campaign" { "campaign" } else { "world" }, if name.is_empty() { String::new() } else { format!(" \"{name}\"") });
    let _ = writeln!(s, "Made by `neopets-app --level-report` (docs/LEVEL-AI.md, The level report). The JSON beside it has every field.\n");
    let sm = &r.head["summary"];
    let solver_notes: Vec<&Value> = r.sections.iter().filter(|v| v["section"] == "solve").flat_map(|v| v["notes"].as_array().into_iter().flatten()).map(|n| &n["note"]).collect();
    let _ = writeln!(s, "## Summary\n");
    let _ = writeln!(s, "- Pieces: {}; quests: {}", sm["pieces"], sm["quests"]);
    let _ = writeln!(s, "- `--level-check`: {} errors, {} warnings ({} of them text that doesn't fit)", sm["errors"], sm["warnings"], sm["text_warnings"]);
    let finished = match sm["finished"].as_bool() {
        Some(true) => "can be finished",
        Some(false) => "can't be finished",
        None => "has no quests to finish",
    };
    let _ = writeln!(s, "- Can it be finished: {finished} ({} findings)", sm["solver_findings"]);
    let fights: Vec<String> = sm["fights"].as_object().into_iter().flatten().map(|(k, n)| format!("{n} {k}")).collect();
    let _ = writeln!(s, "- Fights: {}; balance warnings: {}", if fights.is_empty() { "none".to_string() } else { fights.join(", ") }, sm["balance_warnings"]);
    let reach = match (sm["unreached"].as_u64(), sm["traps"].as_u64()) {
        (Some(0), Some(0)) => "he gets to every piece he has to, and nothing traps him".to_string(),
        (Some(u), Some(t)) => format!("{u} piece{} out of reach, {t} place{} that trap{} him", if u == 1 { "" } else { "s" }, if t == 1 { "" } else { "s" }, if t == 1 { "s" } else { "" }),
        _ => "not worked out (see below)".to_string(),
    };
    let _ = writeln!(s, "- Where the hero can go: {reach}");
    if let Some(n) = sm["looks"].as_u64() {
        let _ = writeln!(s, "- How it looks: {n} finding{} (bare, floating, sunken, inside another, grid rows, dark)", if n == 1 { "" } else { "s" });
    }
    let _ = writeln!(s, "- Tests kept: {}{}\n", sm["tests"], if sm["tests_passed"].is_null() { " (not run: --level-test, or --tests here)".to_string() } else { format!(", {} passed, {} failed", sm["tests_passed"], sm["tests_failed"]) });
    for v in &r.sections {
        match v["section"].as_str().unwrap_or("") {
            "world" => {
                let _ = writeln!(s, "## World {} \"{}\"\n", v["world"], md(&v["name"]));
                let _ = writeln!(s, "File `{}`{}; start {}. {}\n", md(&v["file"]), if v["base"].is_null() { String::new() } else { format!(", on world {}'s land", v["base"]) }, md(&v["start"]), md(&v["summary"]));
            }
            "pieces" => {
                let _ = writeln!(s, "### Pieces by kind\n\n| Kind | How many | Ids |\n| --- | --- | --- |");
                for (kind, n) in v["kinds"].as_object().into_iter().flatten() {
                    let ids: Vec<String> = v["pieces"].as_array().into_iter().flatten().filter(|p| p["kind"] == kind.as_str()).map(|p| match p["name"].as_str() {
                        Some(n) => format!("{} \"{}\"", p["id"], n.replace('|', "\\|")),
                        None => p["id"].to_string(),
                    }).collect();
                    let _ = writeln!(s, "| {kind} | {n} | {} |", ids.join(", "));
                }
                s.push('\n');
            }
            "quests" => {
                let _ = writeln!(s, "### Quests\n");
                let qs = v["quests"].as_array().cloned().unwrap_or_default();
                if qs.is_empty() {
                    let _ = writeln!(s, "None.\n");
                }
                for q in qs {
                    let solver = match (q["started"].as_bool(), q["done"].as_bool()) {
                        (_, Some(true)) => "The solver finishes it".to_string(),
                        (Some(true), _) => format!("The solver starts it and reaches steps {}", md(&q["reached"])),
                        (Some(false), _) => "The solver can't start it".to_string(),
                        _ => "The solver doesn't know it".to_string(),
                    };
                    // Part 124: a quest across worlds says so, and each step done elsewhere its world.
                    let worlds: Vec<String> = q["worlds"].as_array().into_iter().flatten().map(Value::to_string).collect();
                    let across = if worlds.len() > 1 {
                        let giver = if q["giver"].is_null() { String::new() } else { format!("; given in world {} (piece {})", q["giver"]["world"], q["giver"]["id"]) };
                        format!(" Across worlds {}{giver}.", worlds.join(", "))
                    } else {
                        String::new()
                    };
                    let _ = writeln!(s, "**\"{}\"** (id {}{}): {} Reward: {}. {solver}.{across}\n", md(&q["name"]), q["id"], if q["side"] == true { ", side" } else { "" }, md(&q["about"]), if md(&q["reward"]).is_empty() { "none".into() } else { md(&q["reward"]) });
                    for st in q["steps"].as_array().into_iter().flatten() {
                        let elsewhere = if worlds.len() > 1 { format!(" (in world {})", st["world"]) } else { String::new() };
                        let _ = writeln!(s, "{}. {}{elsewhere}{}{}", st["step"], md(&st["text"]), if st["marker"].is_null() { String::new() } else { format!(" (marker {})", st["marker"]) }, if md(&st["reward"]).is_empty() { String::new() } else { format!(" (reward {})", md(&st["reward"])) });
                    }
                    s.push('\n');
                }
            }
            "flags" => {
                let _ = writeln!(s, "### Story flags and values\n");
                let (fl, vl) = (v["flags"].as_array().cloned().unwrap_or_default(), v["values"].as_array().cloned().unwrap_or_default());
                if fl.is_empty() && vl.is_empty() {
                    let _ = writeln!(s, "None used.\n");
                }
                if !fl.is_empty() {
                    let _ = writeln!(s, "| Flag | Set | Tested | The game's | Meaning (story notes) | Note | Uses |\n| --- | --- | --- | --- | --- | --- | --- |");
                    for f in fl {
                        let _ = writeln!(s, "| {} | {} | {} | {} | {} | {} | {} |", f["flag"], yes(&f["set"]), yes(&f["tested"]), md(&f["game"]), md(&f["meaning"]), md(&f["note"]), md(&f["uses"]));
                    }
                    s.push('\n');
                }
                if !vl.is_empty() {
                    let _ = writeln!(s, "| Value | Set | Tested | Shown | Meaning (story notes) | Note | Uses |\n| --- | --- | --- | --- | --- | --- | --- |");
                    for x in vl {
                        let _ = writeln!(s, "| {} | {} | {} | {} | {} | {} | {} |", md(&x["value"]), yes(&x["set"]), yes(&x["tested"]), yes(&x["shown"]), md(&x["meaning"]), md(&x["note"]), md(&x["uses"]));
                    }
                    s.push('\n');
                }
            }
            "check" => {
                let _ = writeln!(s, "### Problems (`--level-check`)\n\n{} errors, {} warnings.\n", v["errors"], v["warnings"]);
                for p in v["problems"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- line {}, {} ({}): {}{}", p["line"], md(&p["level"]), md(&p["from"]), md(&p["message"]), if p["fix"].is_null() { String::new() } else { format!(" **Fix:** {}", md(&p["fix"])) });
                }
                for n in v["notes"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- (not checked: {})", md(n));
                }
                s.push('\n');
            }
            "text" => {
                let n = v["warnings"].as_array().map_or(0, Vec::len);
                let _ = writeln!(s, "### Text that fits\n\n{}\n", if n == 0 { "Every line fits where it is shown.".to_string() } else { format!("{n} warning{} (among the problems above, from `text`).", if n == 1 { "" } else { "s" }) });
            }
            "reach" => {
                let _ = writeln!(s, "### Where the hero can go\n");
                if v["checked"] != true {
                    let _ = writeln!(s, "Not worked out: {}.\n", md(&v["why"]));
                    continue;
                }
                let from: Vec<String> = v["from"].as_array().into_iter().flatten().map(|f| format!("{} at {}", md(&f["name"]), md(&f["at"]))).collect();
                let ways: Vec<String> = v["ways"].as_object().into_iter().flatten().map(|(k, n)| format!("{n} {k}")).collect();
                let _ = writeln!(
                    s,
                    "He gets to {} places 2 apart (about {} square units) from {}, by {}. He gets to {} of the {} pieces he has to get to; {} place{} trap{} him.\n",
                    v["places"],
                    v["area"],
                    if from.is_empty() { "nowhere".to_string() } else { from.join(" and ") },
                    if ways.is_empty() { "nothing".to_string() } else { ways.join(", ") },
                    len(&v["reached"]),
                    v["pieces"],
                    v["traps"],
                    if v["traps"] == 1 { "" } else { "s" },
                    if v["traps"] == 1 { "s" } else { "" }
                );
                // (Each message names its piece or place.)
                for p in v["problems"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- **{}**: {} **Fix:** {}", if p["problem"] == "trap" { "trap" } else { "out of reach" }, md(&p["message"]), md(&p["fix"]));
                }
                for n in v["notes"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- note: {}", md(n));
                }
                if len(&v["problems"]) + len(&v["notes"]) > 0 {
                    s.push('\n');
                }
                match v["picture"]["file"].as_str() {
                    Some(f) if v["picture"].get("error").is_none() => {
                        let _ = writeln!(s, "![Where the hero can go in world {}]({})\n\nFrom straight above, north up: green where he gets to, red ground he can stand on but doesn't get to, orange where he can't get back out, red rings on the pieces out of reach.\n", v["world"], relative(f, out));
                    }
                    _ if !v["picture"].is_null() => {
                        let _ = writeln!(s, "The picture wasn't taken: {} ({}).\n", md(&v["picture"]["error"]), md(&v["picture"]["fix"]));
                    }
                    _ => {}
                }
            }
            "looks" => {
                let _ = writeln!(s, "### How it looks\n");
                if v["checked"] != true {
                    let _ = writeln!(s, "Not checked: {}.\n", md(&v["why"]));
                    continue;
                }
                if len(&v["findings"]) == 0 {
                    let _ = writeln!(s, "Nothing bare, floating, sunken, inside another, in grid rows or dark.\n");
                    continue;
                }
                for f in v["findings"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- **{}** at {}: {} **Fix:** {}", md(&f["finding"]).replace('_', " "), md(&f["at"]), md(&f["about"]), md(&f["fix"]));
                }
                s.push('\n');
            }
            "picture" => {
                let _ = writeln!(s, "### Picture\n");
                match v["file"].as_str() {
                    Some(f) if v.get("error").is_none() => {
                        let rel = relative(f, out);
                        let g = &v["grid"];
                        let _ = writeln!(s, "![World {} from above]({rel})\n\nFrom straight above, north up; grid lines every {} units; pixel (px, py) is at x = (px - {}) x {}, z = (py - {}) x {}.\n", v["world"], g["step"], g["origin_px"][0], g["units_per_pixel"], g["origin_px"][1], g["units_per_pixel"]);
                    }
                    _ => {
                        let _ = writeln!(s, "Not taken: {} ({}).\n", md(&v["error"]), md(&v["fix"]));
                    }
                }
            }
            "tests" => {
                let _ = writeln!(s, "### Tests kept with the world\n");
                if v["kept"] == 0 && v["unreadable"].as_array().is_none_or(Vec::is_empty) {
                    let _ = writeln!(s, "None (`{}`).\n", md(&v["file"]));
                    continue;
                }
                let results = v["results"].as_array().cloned().unwrap_or_default();
                for t in v["tests"].as_array().into_iter().flatten() {
                    let r = results.iter().find(|r| r["line"] == t["line"]);
                    let said = r.map_or(String::new(), |r| format!(" **{}**: {}", if r["pass"] == true { "pass" } else { "fail" }, md(&r["got"])));
                    let _ = writeln!(s, "- line {}{}: `{}`{said}", t["line"], t["name"].as_str().map_or(String::new(), |n| format!(" \"{n}\"")), md(&t["test"]));
                }
                for u in v["unreadable"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- line {}: can't be read: {} ({})", u["line"], md(&u["error"]), md(&u["fix"]));
                }
                s.push('\n');
            }
            "solve" => {
                let _ = writeln!(s, "## Can it be finished (the solver)\n");
                let verdict = if len(&v["goals"]) == 0 {
                    "Nothing to finish (no quests)"
                } else if v["finished"] == true {
                    "It can be finished"
                } else if v["bound"] == true {
                    "It wasn't finished within the search's bound"
                } else {
                    "It can't be finished"
                };
                let _ = writeln!(s, "{verdict} ({} states looked at).{}\n", v["states"], if len(&v["way"]) > 0 { " The way through:" } else { "" });
                for st in v["way"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "{}. {}", st["step"], md(&st["text"]));
                }
                if len(&v["way"]) > 0 {
                    s.push('\n');
                }
                for f in v["findings"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- **{}** (world {}, piece {}): {} **Fix:** {}", md(&f["finding"]), f["world"], md(&f["id"]), md(&f["message"]), md(&f["fix"]));
                }
                for n in v["notes"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- note: {}", md(&n["note"]));
                }
                s.push('\n');
            }
            "balance" => {
                let _ = writeln!(s, "## Fair fights and prices\n\nThe hero starts with {}.\n", md(&v["start"]));
                let fights = v["fights"].as_array().cloned().unwrap_or_default();
                if !fights.is_empty() {
                    let _ = writeln!(s, "| Fight | World | Verdict | Why | He has |\n| --- | --- | --- | --- | --- |");
                    for f in fights {
                        let _ = writeln!(s, "| {} | {} | {} | {} | {} |", md(&f["what"]), f["world"], md(&f["verdict"]), md(&f["why"]), md(&f["kit"]));
                    }
                    s.push('\n');
                }
                for p in v["prices"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- price: {} for {} NP (piece {}, world {}): {}", md(&p["name"]), p["price"], p["id"], p["world"], if p["when"].is_null() { "never found".to_string() } else { format!("there are that many NeoPoints {}", md(&p["when"])) });
                }
                for t in v["trials"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- time trial {} (world {}), limit {} s: {}: {}", t["trial"], t["world"], t["limit"], md(&t["verdict"]), md(&t["why"]));
                }
                for f in v["findings"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- **{}** (world {}, piece {}): {} **Fix:** {}", md(&f["finding"]), f["world"], md(&f["id"]), md(&f["message"]), md(&f["fix"]));
                }
                // (A note the solver gave too is said once, under it.)
                for n in v["notes"].as_array().into_iter().flatten().filter(|n| !solver_notes.contains(&&n["note"])) {
                    let _ = writeln!(s, "- note: {}", md(&n["note"]));
                }
                s.push('\n');
            }
            // Part 86: the campaign's quest map (quest_map.rs): its picture, the map in words, its problems.
            "quest map" => {
                let _ = writeln!(s, "## Quest map\n\n{} nodes, {} edges, {} problems ({} errors). `--level-graph campaign` gives it alone (`--quest`, `--flag` narrow it).\n", len(&v["nodes"]), len(&v["edges"]), len(&v["problems"]), v["errors"]);
                if let Some(f) = v["picture"].as_str() {
                    let _ = writeln!(s, "![The campaign's quest map]({})\n", relative(f, out));
                }
                for l in v["lines"].as_array().into_iter().flatten() {
                    let _ = writeln!(s, "- {}", md(l));
                }
                s.push('\n');
            }
            _ => {}
        }
    }
    s
}

fn len(v: &Value) -> usize {
    v.as_array().map_or(0, Vec::len)
}

/// A picture's file as the Markdown in `out` links it: from `out`, or its name.
fn relative(f: &str, out: &Path) -> String {
    Path::new(f).strip_prefix(out).map_or_else(|_| Path::new(f).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), |p| p.display().to_string())
}

fn yes(v: &Value) -> &'static str {
    if v == true { "yes" } else { "no" }
}

/// The script command `report`: the open world's report as the editor has it now, its sections a JSON line each (no
/// pictures, no player bot, the world's tests listed but not run), with `reach`, the map of where the hero can go in it
/// as it is being played (`play::reach::of_play`).
pub(crate) fn script_report(pack: u32, edits: &Edits, reach: Reach) -> Vec<Value> {
    let text = edits.write();
    let cat = Catalog::get(false);
    let cat = cat.as_ref().map_err(String::as_str);
    let atlas = SolveAtlas::of(cat.ok()).with_reach(pack, &reach.unreached);
    let solved = neopets_sim::level_solve::solve_text(pack, &text, &atlas, neopets_sim::level_solve::MOST);
    let balanced = crate::level_balance::judge_world(pack, edits, &atlas, false);
    let story = crate::story_notes::for_world(pack);
    let mut sections = world_sections(pack, &text, &atlas, cat, &mut lt::land_meshes, (&solved, &[]), &balanced, (&flag_notes(), story.as_ref().map(|(n, f)| (n, f.as_path()))), &Ok(reach), Shots::default(), false);
    sections.push(solve_section(&solved));
    sections.push(balance_section(&balanced));
    let head = json!({"report": [pack], "of": "world", "name": edits.level.as_ref().map(|l| l.name.clone()), "summary": summary(&sections)});
    std::iter::once(head).chain(sections).collect()
}

/// `--level-report WORLD|campaign [FILE] [--json] [--out DIR] [--no-bot] [--no-picture] [--tests]`: the report made and
/// written (`make`, `write`); with `--json` its head (with the files written) and its sections as JSON lines and
/// nothing else on standard output, else the summary and the files in words. 0 when it was written, 2 when it couldn't
/// be made.
pub(crate) fn command(rest: &[String]) -> i32 {
    let usage = "--level-report WORLD|campaign [FILE] [--json] [--out DIR] [--no-bot] [--no-picture] [--tests]";
    let json_out = rest.iter().any(|a| a == "--json");
    let say = |v: &Value| {
        use std::io::Write as _;
        if json_out {
            let _ = writeln!(std::io::stdout(), "{v}");
        } else {
            eprintln!("{} ({})", v["error"].as_str().unwrap_or(""), v["fix"].as_str().unwrap_or(""));
        }
    };
    let mut words: Vec<&str> = Vec::new();
    let mut out: Option<PathBuf> = None;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => match it.next() {
                Some(d) => out = Some(PathBuf::from(d)),
                None => {
                    say(&json!({"error": "--out needs a folder", "fix": usage}));
                    return 2;
                }
            },
            a if a.starts_with("--") => {}
            a => words.push(a),
        }
    }
    let opts = Options { bot: !rest.iter().any(|a| a == "--no-bot"), picture: !rest.iter().any(|a| a == "--no-picture"), tests: rest.iter().any(|a| a == "--tests") };
    let of = match words.as_slice() {
        ["campaign"] => Of::Campaign(crate::play::campaign::path()),
        ["campaign", f] => Of::Campaign(PathBuf::from(f)),
        [w] => match w.parse::<u32>() {
            Ok(p) => Of::World(p),
            Err(_) => {
                say(&json!({"error": format!("\"{w}\" isn't a world's number or campaign"), "fix": usage}));
                return 2;
            }
        },
        _ => {
            say(&json!({"error": "--level-report needs one world, or campaign", "fix": usage}));
            return 2;
        }
    };
    let out = out.unwrap_or_else(reports_folder);
    let cat = Catalog::get(false);
    let made = make(&of, opts, &out, cat.as_ref().map_err(String::as_str), &mut lt::land_meshes, &mut reach);
    let mut r = match made {
        Ok(r) => r,
        Err(e) => {
            say(&e);
            return 2;
        }
    };
    if let Err(e) = write(&mut r, &out, &file_stem(&of)) {
        say(&json!({"error": e, "fix": "give --out a folder that can be written"}));
        return 2;
    }
    if json_out {
        say(&r.head);
        for v in &r.sections {
            say(v);
        }
    } else {
        use std::io::Write as _;
        let sm = &r.head["summary"];
        let _ = writeln!(
            std::io::stdout(),
            "Report of {} {}: {} pieces, {} quests; {} errors, {} warnings ({} text); {}; {} balance warnings; {}; {} tests kept\n{}\n{}{}",
            r.head["of"].as_str().unwrap_or(""),
            md(&r.head["report"]),
            sm["pieces"],
            sm["quests"],
            sm["errors"],
            sm["warnings"],
            sm["text_warnings"],
            match sm["finished"].as_bool() {
                Some(true) => "can be finished",
                Some(false) => "can't be finished",
                None => "no quests to finish",
            },
            sm["balance_warnings"],
            match (sm["unreached"].as_u64(), sm["traps"].as_u64()) {
                (Some(u), Some(t)) => format!("{u} pieces out of reach, {t} traps"),
                _ => "where the hero can go not worked out".to_string(),
            },
            sm["tests"],
            md(&r.head["markdown"]),
            md(&r.head["json"]),
            r.pictures.iter().map(|p| format!("\n{}", lt::shown(p))).collect::<String>()
        );
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> Edits {
        Edits::parse(
            "neo-rs level 1\nname \"Report test\"\nstart at 0 0 0\npoint 1 at 4 0 4\nname 1 \"Gate\"\nquest 2 \"Bells\" side about \"Ring them.\" reward money 50 at 0 2 0\nstep 2 1 \"Ring the bell ({rung}/1)\" marker 1\nevent 3 enter once do step \"Bells\" 1\nevent 4 box at 4 0 4 size 4 4 4 if step \"Bells\" = 1 do add rung 1; flag 300 on; step \"Bells\" next\nevent 5 when if flag 301 on do heal\n",
        )
        .0
    }

    #[test]
    fn sorts_the_pieces_and_quests_and_flags() {
        let e = world();
        let p = pieces_section(91000, &e);
        assert_eq!((p["count"].as_u64(), p["kinds"]["event"].as_u64(), p["kinds"]["quest"].as_u64()), (Some(5), Some(3), Some(1)));
        assert_eq!(p["pieces"][0], json!({"id": 1, "kind": "point", "name": "Gate", "at": [4.0, 0.0, 4.0]}));
        assert_eq!(p["pieces"][1]["name"], "Bells");
        let a = neopets_sim::level_solve::solve_world(91000, &e, &neopets_sim::level_solve::NoAtlas, 1000);
        let q = quests_section(91000, &e, &a, &[]);
        let bells = &q["quests"][0];
        assert_eq!((bells["name"].as_str(), bells["side"].as_bool(), bells["reward"].clone()), (Some("Bells"), Some(true), json!(["money 50"])));
        // Each step's world, and the pieces that move it on there (part 124).
        assert_eq!(bells["steps"], json!([{"step": 1, "text": "Ring the bell ({rung}/1)", "marker": 1, "reward": [], "world": 91000, "pieces": [4]}]));
        assert_eq!((bells["started"].as_bool(), bells["done"].as_bool()), (Some(true), Some(true)));
        let f = flags_section(91000, &e, &SolveAtlas::of(None), &le::FlagNotes { flags: [(301, "the bell rang".to_string())].into(), values: BTreeMap::new() }, None);
        let flags = f["flags"].as_array().unwrap();
        assert_eq!(flags.iter().map(|x| x["flag"].as_u64().unwrap()).collect::<Vec<_>>(), [300, 301]);
        assert_eq!((flags[0]["set"].as_bool(), flags[0]["tested"].as_bool()), (Some(true), Some(false)));
        assert_eq!((flags[1]["set"].as_bool(), flags[1]["tested"].as_bool(), flags[1]["note"].as_str()), (Some(false), Some(true), Some("the bell rang")));
        assert!(flags[1]["meaning"].is_null() && f["story_notes"].is_null());
        let v = &f["values"][0];
        assert_eq!((v["value"].as_str(), v["set"].as_bool(), v["shown"].as_bool()), (Some("rung"), Some(true), Some(true)));
        // Part 84: the meanings from the story notes, beside the user's notes.
        let story = neopets_sim::story_notes::Notes::read("## Flags and values\n- flag 300 \"the bell is rung\"\n- value rung \"bells rung so far\"\n");
        let f = flags_section(91000, &e, &SolveAtlas::of(None), &le::FlagNotes::default(), Some((&story, Path::new("x/campaign.notes.md"))));
        assert_eq!((f["flags"][0]["meaning"].as_str(), f["flags"][1]["meaning"].as_str(), f["values"][0]["meaning"].as_str()), (Some("the bell is rung"), None, Some("bells rung so far")));
        assert_eq!(f["story_notes"].as_str(), Some("x/campaign.notes.md"));
    }

    /// A map as part 74's answers give it: piece 3 got to, piece 2 too high, a pit.
    fn reach() -> Reach {
        Reach {
            answers: vec![
                json!({"reach": 91000, "from": [{"name": "start", "at": [0, 0, 0], "on_map": true}], "places": 100, "area": 400, "ways": {"walk": 99}, "pieces": 2, "reached": [3], "unreached": [2], "traps": 1}),
                json!({"problem": "unreached", "id": 2, "kind": "item", "message": "too high", "fix": "lower it"}),
                json!({"problem": "trap", "at": [1, 0, 1], "message": "a pit", "fix": "add steps"}),
            ],
            unreached: [(2, ("too high".to_string(), "lower it".to_string()))].into(),
            looks: Some(vec![json!({"finding": "bare", "at": [1, 0, 1], "ids": [], "about": "nothing there", "fix": "dress it"})]),
        }
    }

    #[test]
    fn says_where_the_hero_can_go() {
        let r = reach();
        assert_eq!((r.reached(), r.traps().len()), (vec![3], 1));
        let v = reach_section(91000, &Ok(r), None);
        assert_eq!((v["section"].as_str(), v["world"].as_u64(), v["checked"].as_bool(), v.get("reach")), (Some("reach"), Some(91000), Some(true), None));
        assert_eq!((v["unreached"].clone(), v["problems"].as_array().map(Vec::len)), (json!([2]), Some(2)));
        // Part 126: its looks.
        let l = looks_section(91000, &Ok(reach()));
        assert_eq!((l["checked"].as_bool(), l["counts"]["bare"].as_u64(), l["findings"].as_array().map(Vec::len)), (Some(true), Some(1), Some(1)));
        let lr = Report { head: json!({"report": [91000], "of": "world", "name": "", "summary": summary(std::slice::from_ref(&l))}), sections: vec![l], pictures: vec![] };
        assert!(markdown(&lr, Path::new("out")).contains("- **bare** at 1, 0, 1: nothing there **Fix:** dress it"));
        assert_eq!(looks_section(91000, &Err("no disc".into()))["checked"], json!(false));
        let e = reach_section(91000, &Err("it couldn't be loaded".into()), None);
        assert_eq!(e, json!({"section": "reach", "world": 91000, "checked": false, "why": "it couldn't be loaded"}));
        let sm = summary(std::slice::from_ref(&e));
        assert!(sm["unreached"].is_null() && sm["traps"].is_null());
        let r = Report { head: json!({"report": [91000], "of": "world", "name": "", "summary": sm}), sections: vec![e], pictures: vec![] };
        let text = markdown(&r, Path::new("out"));
        assert!(text.contains("Not worked out: it couldn't be loaded.") && text.contains("- Where the hero can go: not worked out"), "{text}");
    }

    #[test]
    fn sums_up_and_writes_markdown() {
        let e = world();
        let a = neopets_sim::level_solve::solve_world(91000, &e, &neopets_sim::level_solve::NoAtlas, 1000);
        let mut sections = vec![
            json!({"section": "world", "world": 91000, "name": "Report test", "file": "x/91000.txt", "base": null, "start": [0.0, 0.0, 0.0], "summary": "World 91000"}),
            pieces_section(91000, &e),
            quests_section(91000, &e, &a, &[]),
            json!({"section": "check", "world": 91000, "errors": 0, "warnings": 1, "summary": "", "notes": [], "problems": [{"file": "x", "line": 9, "level": "warning", "message": "too long", "fix": "split it", "from": "text"}]}),
            json!({"section": "text", "world": 91000, "warnings": [{"line": 9}]}),
            reach_section(91000, &Ok(reach()), None),
            json!({"section": "tests", "world": 91000, "file": "x", "kept": 2, "tests": [{"line": 2, "test": "solve => finished", "name": null, "kind": "solve", "expect": "finished"}], "unreadable": [], "ran": false}),
        ];
        sections.push(solve_section(&a));
        sections.push(json!({"section": "balance", "worlds": [91000], "start": "a new game's kit", "fights": [{"fight": "spawner", "id": 7, "world": 91000, "what": "3 bandits", "verdict": "fair", "why": "ok", "kit": "a sword"}], "prices": [], "trials": [], "findings": [], "notes": []}));
        let sm = summary(&sections);
        assert_eq!((sm["pieces"].as_u64(), sm["quests"].as_u64(), sm["warnings"].as_u64(), sm["text_warnings"].as_u64(), sm["finished"].as_bool(), sm["tests"].as_u64()), (Some(5), Some(1), Some(1), Some(1), Some(true), Some(2)));
        assert_eq!(sm["fights"], json!({"fair": 1}));
        assert!(sm["tests_passed"].is_null());
        assert_eq!((sm["unreached"].as_u64(), sm["traps"].as_u64()), (Some(1), Some(1)));
        let r = Report { head: json!({"report": [91000], "of": "world", "name": "Report test", "summary": sm}), sections, pictures: vec![] };
        let text = markdown(&r, Path::new("out"));
        for want in ["# Level report: world 91000 \"Report test\"", "## Summary", "### Pieces by kind", "| event | 3 |", "**\"Bells\"** (id 2, side)", "1. Ring the bell", "### Problems", "**Fix:** split it", "### Where the hero can go", "He gets to 100 places 2 apart (about 400 square units) from start at 0, 0, 0, by 99 walk. He gets to 1 of the 2 pieces he has to get to; 1 place traps him.", "- **out of reach**: too high **Fix:** lower it", "- **trap**: a pit **Fix:** add steps", "- Where the hero can go: 1 piece out of reach, 1 place that traps him", "## Can it be finished", "It can be finished", "## Fair fights and prices", "| 3 bandits | 91000 | fair |", "states looked at). The way through:", "- line 2: `solve => finished`"] {
            assert!(text.contains(want), "no {want:?} in:\n{text}");
        }
    }
}
