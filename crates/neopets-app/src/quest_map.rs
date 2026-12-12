//! The quest map (docs/EDITOR-ROADMAP.md part 86; this build's own, for AIs and people, not the game's): the graph of a
//! campaign's worlds or of the worlds given (`neopets_sim::quest_map`), read from their level files with the story
//! notes (part 84), what the game's own scripts do in the disc's worlds and in copies that keep them (part 102), and the
//! solver's answers (part 73); given as JSON lines, Markdown and a picture. Its front ends:
//!
//! - `--level-graph campaign|W1,W2|W [--quest NAME] [--flag N|VALUE] [--json] [--markdown [FILE.md]] [--picture
//!   OUT.png] [--no-solve] [--no-game]`;
//! - the level scripts' `graph ...` (with `graph open`, `graph click NODE`, `graph shown` and `graph close` for the
//!   editor's page), the MCP server's `quest_map` (its picture given back as an image), and the level report's "quest
//!   map" section of a campaign;
//! - the editor's Quest map page (File > Quest map, `level_editor::quest_map_view`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use neopets_sim::campaign::Campaign;
use neopets_sim::land_script::Hook;
use neopets_sim::level_edit::Edits;
use neopets_sim::level_solve::{self as ls, Answers, Atlas, Start};
use neopets_sim::quest_map::{self as qm, FixOp, GameHook, Kind, Link, Map};
use neopets_sim::story_notes::Notes;
use serde_json::{Value as J, json};

use crate::ai_pics::{Canvas, LABEL, SMALL, TITLE, fit, text_width, wrap2};
use crate::level_editor::path;
use crate::level_tools as lt;
use crate::quest_outline::Scope;

/// How the game's own scripts are read for the map: waited for (a few seconds a world the first time a run reads it),
/// taken only once read (the editor's page: each read on a thread of its own, the map made again when it is), or not
/// at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Game {
    Wait,
    Soon,
    No,
}

/// The worlds of a map, read: in the scope's order, the campaign when it is one, the levels there are files of, the
/// worlds' names, the game's hooks that touch story flags in each world whose script runs, whether a script is still
/// being read, and the story notes.
pub(crate) struct Loaded {
    pub(crate) worlds: Vec<u32>,
    pub(crate) campaign: Option<Campaign>,
    pub(crate) levels: Vec<(u32, Edits)>,
    names: BTreeMap<u32, String>,
    game: BTreeMap<u32, Vec<GameHook>>,
    pub(crate) waiting: bool,
    notes: Option<Notes>,
}

/// The scope a word names: `campaign`, worlds with commas between, or one world's number.
pub(crate) fn scope_word(w: &str) -> Option<Scope> {
    Scope::word(w).or_else(|| w.parse::<u32>().ok().map(|n| Scope::Worlds(vec![n])))
}

/// A scope's worlds read: their files, names, the game's hooks (`game`) and the notes (the campaign's, or the first
/// world's).
pub(crate) fn load(scope: &Scope, game: Game) -> Result<Loaded, (String, String)> {
    let (worlds, campaign) = scope.worlds()?;
    let levels: Vec<(u32, Edits)> = worlds.iter().filter_map(|w| std::fs::read_to_string(path(*w)).ok().map(|t| (*w, Edits::parse(&t).0))).collect();
    let notes = match scope {
        Scope::Campaign => crate::story_notes::load(&crate::story_notes::Whose::Campaign(crate::play::campaign::path())),
        Scope::Worlds(w) => w.first().and_then(|w| crate::story_notes::for_world(*w)).map(|(n, _)| n),
    };
    Ok(loaded(worlds, campaign, levels, notes, game))
}

/// The worlds of a map from levels already read (the level report's).
pub(crate) fn loaded(worlds: Vec<u32>, campaign: Option<Campaign>, levels: Vec<(u32, Edits)>, notes: Option<Notes>, game: Game) -> Loaded {
    let user = crate::play::quests::is_user_world;
    let mut names: BTreeMap<u32, String> = BTreeMap::new();
    for (w, e) in &levels {
        if let Some(l) = &e.level {
            names.insert(*w, l.name.clone());
        }
    }
    // A disc world's name from the catalogue (`world N AREA`), when it is kept.
    if worlds.iter().any(|w| !names.contains_key(w)) {
        if let Ok(cat) = lt::Catalog::get(false) {
            let missing: Vec<u32> = worlds.iter().copied().filter(|w| !names.contains_key(w)).collect();
            for w in missing {
                let head = format!("world {w} ");
                if let Some(l) = cat.lines.iter().find(|l| l.starts_with(&head)) {
                    names.insert(w, l[head.len()..].trim().to_string());
                }
            }
        }
    }
    let mut hooks: BTreeMap<u32, Vec<GameHook>> = BTreeMap::new();
    let mut waiting = false;
    for w in &worlds {
        let level = levels.iter().find(|(x, _)| x == w).map(|(_, e)| e);
        let nl = level.and_then(|e| e.level.as_ref());
        // The game's script runs in a world of the disc, and in a copy of one that keeps it (its land's).
        let land = if !user(*w) { Some(*w) } else { nl.filter(|l| l.keep_script).and_then(|l| l.base) };
        let Some(land) = land else { continue };
        let read = match game {
            Game::No => continue,
            Game::Wait => crate::script_info::read(land).ok(),
            Game::Soon => match crate::script_info::read_soon(land) {
                None => {
                    waiting = true;
                    None
                }
                Some(r) => r.ok(),
            },
        };
        let Some(s) = read else { continue };
        let off: BTreeSet<u32> = nl.map(|l| l.script_off.triggers.clone()).unwrap_or_default();
        let list = s
            .probe
            .hooks
            .iter()
            .filter(|h| !(h.reads.is_empty() && h.sets.is_empty() && h.clears.is_empty()))
            .map(|h| GameHook {
                name: h.hook.words(),
                does: s.does(h),
                reads: h.reads.iter().map(|&f| u32::from(f)).collect(),
                sets: h.sets.iter().map(|&f| u32::from(f)).collect(),
                clears: h.clears.iter().map(|&f| u32::from(f)).collect(),
                off: matches!(h.hook, Hook::Trigger { index, .. } if off.contains(&u32::from(index))),
            })
            .collect();
        hooks.insert(*w, list);
    }
    Loaded { worlds, campaign, levels, names, game: hooks, waiting, notes }
}

/// The solver's answers on the loaded worlds (the campaign's from its start; worlds given, from the first), None when
/// it couldn't run or stopped at its bound (then it says nothing sure of the steps).
pub(crate) fn solve(l: &Loaded, atlas: &lt::SolveAtlas) -> Option<Answers> {
    let a = match &l.campaign {
        Some(c) => ls::solve_campaign(c, atlas, ls::MOST).ok()?,
        None => {
            let worlds: BTreeMap<u32, Edits> = l.levels.iter().cloned().collect();
            ls::solve(&worlds, &Start::world(*l.worlds.first()?), atlas, ls::MOST)
        }
    };
    (!a.bounded).then_some(a)
}

/// The map of the loaded worlds.
pub(crate) fn map_of(l: &Loaded, story: &dyn Fn(u32) -> Option<String>, solved: Option<&Answers>) -> Map {
    let worlds = l
        .worlds
        .iter()
        .map(|w| qm::World { pack: *w, name: l.names.get(w).cloned().unwrap_or_default(), edits: l.levels.iter().find(|(x, _)| x == w).map(|(_, e)| e), game: l.game.get(w).cloned().unwrap_or_default() })
        .collect();
    let (start, flags, values) = match &l.campaign {
        Some(c) => (c.start.map(|s| s.0).or(l.worlds.first().copied()), c.flags.iter().filter(|(_, on)| *on).map(|(f, _)| *f).collect(), c.values.iter().map(|(n, _)| n.clone()).collect()),
        None => (l.worlds.first().copied(), Vec::new(), Vec::new()),
    };
    qm::build(&qm::Scope { worlds, start, flags, values, notes: l.notes.as_ref() }, story, solved)
}

/// A map made: narrowed as asked, what it is of (`"campaign"` or the worlds), its name (the campaign's), whether the
/// solver's answers are in it, what it was narrowed to, and whether a game's script was still being read.
pub(crate) struct Made {
    pub(crate) map: Map,
    pub(crate) of: J,
    pub(crate) name: String,
    pub(crate) solved: Option<bool>,
    pub(crate) quest: Option<String>,
    pub(crate) flag: Option<String>,
    pub(crate) waiting: bool,
}

/// What a map is asked for with.
#[derive(Clone, Debug)]
pub(crate) struct Ask {
    pub(crate) scope: Scope,
    pub(crate) quest: Option<String>,
    pub(crate) flag: Option<String>,
    pub(crate) solve: bool,
    pub(crate) game: Game,
}

/// The map asked for. Err: `(error, fix)`.
pub(crate) fn make(ask: &Ask) -> Result<Made, (String, String)> {
    let l = load(&ask.scope, ask.game)?;
    let atlas = lt::SolveAtlas::new();
    let solved = if ask.solve { solve(&l, &atlas) } else { None };
    let story = |f: u32| atlas.story_flag(f);
    let whole = map_of(&l, &story, solved.as_ref());
    made_of(whole, &l, ask, solved.is_some().then_some(true).or(ask.solve.then_some(false)))
}

/// A whole map narrowed as asked, with its words.
fn made_of(whole: Map, l: &Loaded, ask: &Ask, solved: Option<bool>) -> Result<Made, (String, String)> {
    if let Some(q) = &ask.quest {
        if whole.node(&qm::quest_id(q)).is_none() {
            let names: Vec<String> = whole.nodes.iter().filter(|n| n.kind == Kind::Quest).map(|n| format!("\"{}\"", n.label)).collect();
            return Err((format!("no quest \"{q}\" in these worlds"), if names.is_empty() { "these worlds have no quests".to_string() } else { format!("give one of {}", names.join(", ")) }));
        }
    }
    if let Some(f) = &ask.flag {
        let id = if f.chars().all(|c| c.is_ascii_digit()) { qm::flag_id(f.parse().unwrap_or(0)) } else { qm::value_id(f) };
        if whole.node(&id).is_none() {
            return Err((format!("nothing in these worlds uses {} {f}", if id.starts_with("flag:") { "flag" } else { "value" }), "give a flag's number or a value's name that an event, talk or quest of these worlds sets or tests".into()));
        }
    }
    let map = whole.narrow(ask.quest.as_deref(), ask.flag.as_deref());
    let of = match &ask.scope {
        Scope::Campaign => json!("campaign"),
        Scope::Worlds(w) => json!(w),
    };
    Ok(Made { map, of, name: l.campaign.as_ref().map(|c| c.name.clone()).unwrap_or_default(), solved, quest: ask.quest.clone(), flag: ask.flag.clone(), waiting: l.waiting })
}

// --- JSON ---------------------------------------------------------------------------------------------------------------

/// An operation of a fix as `--level-op` reads it, with its world.
pub(crate) fn op_json(o: &FixOp) -> J {
    match o {
        FixOp::AddAction { world, id, node: Some(n), action } => json!({"world": world, "op": "add_action", "id": id, "node": n, "action": action}),
        FixOp::AddAction { world, id, node: None, action } => json!({"world": world, "op": "add_action", "id": id, "action": action}),
        FixOp::AddLine { world, line } => json!({"world": world, "op": "add", "line": line}),
    }
}

/// A node's JSON line: `{node, kind, label, world, id, step, detail, meaning, game, inside, reached}` (what it hasn't
/// left out).
pub(crate) fn node_json(n: &qm::Node) -> J {
    let mut v = json!({"node": n.id, "kind": n.kind.word(), "label": n.label});
    let o = v.as_object_mut().expect("an object");
    if let Some(w) = n.world {
        o.insert("world".into(), json!(w));
    }
    if let Some(id) = n.piece {
        o.insert("id".into(), json!(id));
    }
    if let Some(s) = n.step {
        o.insert("step".into(), json!(s));
    }
    if !n.detail.is_empty() {
        o.insert("detail".into(), json!(n.detail));
    }
    if let Some(m) = &n.meaning {
        o.insert("meaning".into(), json!(m));
    }
    if n.game {
        o.insert("game".into(), json!(true));
    }
    if let Some(w) = n.outside {
        o.insert("inside".into(), json!(w));
    }
    if let Some(r) = n.reached {
        // A quest's is whether the solver finishes it; a step's, whether it gets the quest to it.
        o.insert(if n.kind == Kind::Quest { "finished" } else { "reached" }.into(), json!(r));
    }
    v
}

pub(crate) fn edge_json(e: &qm::Edge) -> J {
    json!({"edge": e.kind.word(), "from": e.from, "to": e.to, "label": e.label})
}

pub(crate) fn problem_json(p: &qm::Problem) -> J {
    json!({
        "problem": p.kind, "node": p.node, "world": p.world, "id": p.piece, "level": if p.error { "error" } else { "warning" },
        "message": p.message, "fix": p.fix, "ops": p.ops.iter().map(op_json).collect::<Vec<_>>(),
    })
}

/// The map's head line: `{graph, name, worlds, start, quest, flag, nodes, edges, problems, errors, solved, waiting}`.
pub(crate) fn head_json(m: &Made) -> J {
    json!({
        "graph": m.of, "name": m.name, "worlds": m.map.worlds, "start": m.map.start, "quest": m.quest, "flag": m.flag,
        "nodes": m.map.nodes.len(), "edges": m.map.edges.len(), "problems": m.map.problems.len(),
        "errors": m.map.problems.iter().filter(|p| p.error).count(), "solved": m.solved, "waiting": m.waiting,
    })
}

/// The map as JSON lines: its head, then each node, each edge and each problem.
pub(crate) fn answers(m: &Made) -> Vec<J> {
    let mut out = vec![head_json(m)];
    out.extend(m.map.nodes.iter().map(node_json));
    out.extend(m.map.edges.iter().map(edge_json));
    out.extend(m.map.problems.iter().map(problem_json));
    out
}

// --- Markdown -----------------------------------------------------------------------------------------------------------

/// A piece's node in words: "event 4 in world 91001".
fn said(map: &Map, id: &str) -> String {
    match map.node(id) {
        Some(n) if matches!(n.kind, Kind::Event | Kind::Talk | Kind::Mode | Kind::Game) => format!("{} in world {}", n.label, n.world.unwrap_or(0)),
        Some(n) => n.label.clone(),
        None => id.to_string(),
    }
}

/// The map as Markdown: its worlds and their ways, each quest's steps with what starts and moves them, the flags and
/// values with what sets and reads them, then the problems with their fixes (and the picture, when there is one, by
/// `picture`, a path relative to the Markdown).
pub(crate) fn markdown(m: &Made, picture: Option<&str>) -> String {
    use std::fmt::Write as _;
    let map = &m.map;
    let mut s = String::new();
    let of = if m.of == "campaign" { format!("campaign{}", if m.name.is_empty() { String::new() } else { format!(" \"{}\"", m.name) }) } else { format!("worlds {}", map.worlds.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")) };
    let _ = writeln!(s, "# Quest map: {of}\n");
    let narrowed = match (&m.quest, &m.flag) {
        (Some(q), _) => format!(" Narrowed to quest \"{q}\"."),
        (_, Some(f)) => format!(" Narrowed to {}.", flag_words(f)),
        _ => String::new(),
    };
    let _ = writeln!(s, "Made by `neopets-app --level-graph` (docs/LEVEL-AI.md, The quest map).{narrowed} {} nodes, {} edges, {} problems.\n", map.nodes.len(), map.edges.len(), map.problems.len());
    if let Some(p) = picture {
        let _ = writeln!(s, "![The quest map]({p})\n");
    }
    let _ = writeln!(s, "## Worlds\n");
    for w in &map.worlds {
        let Some(n) = map.node(&qm::world_id(*w)) else { continue };
        let ways: Vec<String> = map.edges.iter().filter(|e| e.from == n.id && matches!(e.kind, Link::Door | Link::Trip | Link::Join)).map(|e| format!("{} to {}", e.label, said(map, &e.to))).collect();
        let _ = writeln!(s, "- World {w} \"{}\"{}{}: {}", n.label, n.outside.map_or(String::new(), |o| format!(" (inside world {o})")), if n.game { " (the game's)" } else { "" }, if ways.is_empty() { "no ways out".to_string() } else { ways.join(", ") });
    }
    s.push('\n');
    let quests: Vec<&qm::Node> = map.nodes.iter().filter(|n| n.kind == Kind::Quest).collect();
    if !quests.is_empty() {
        let _ = writeln!(s, "## Quests\n");
    }
    for q in quests {
        let steps: Vec<&qm::Node> = map.nodes.iter().filter(|n| n.kind == Kind::Step && n.id.starts_with(&format!("step:{}:", q.label))).collect();
        let starts: Vec<String> = map.edges.iter().filter(|e| e.kind == Link::Starts && (e.to == q.id || steps.iter().any(|st| st.id == e.to))).map(|e| said(map, &e.from)).collect();
        let finished = match q.reached {
            Some(true) => " The solver finishes it.",
            Some(false) => " The solver can't finish it (`--level-solve` says why).",
            None => "",
        };
        let _ = writeln!(s, "### \"{}\" (world {})\n\nStarted by {}.{finished}\n", q.label, q.world.unwrap_or(0), if starts.is_empty() { "nothing".to_string() } else { starts.join(", ") });
        for st in steps {
            let moved: Vec<String> = map.edges.iter().filter(|e| e.kind == Link::Moves && (e.to == st.id || e.to == q.id)).map(|e| said(map, &e.from)).collect();
            let reached = match st.reached {
                Some(true) => "; the solver gets there",
                Some(false) => "; the solver doesn't get there",
                None => "",
            };
            let _ = writeln!(s, "- {} (world {}): moved on by {}{reached}", st.label, st.world.unwrap_or(0), if moved.is_empty() { "nothing".to_string() } else { moved.join(", ") });
        }
        s.push('\n');
    }
    let story: Vec<&qm::Node> = map.nodes.iter().filter(|n| matches!(n.kind, Kind::Flag | Kind::Value)).collect();
    if !story.is_empty() {
        let _ = writeln!(s, "## Flags and values\n\n| Flag or value | Means | Set by | Read by |\n| --- | --- | --- | --- |");
        for n in story {
            let set: Vec<String> = map.edges.iter().filter(|e| e.to == n.id && matches!(e.kind, Link::Sets | Link::Clears)).map(|e| format!("{} ({})", said(map, &e.from), e.label)).collect();
            let read: Vec<String> = map.edges.iter().filter(|e| e.from == n.id && e.kind == Link::Reads).map(|e| said(map, &e.to)).collect();
            let cell = |v: Vec<String>| if v.is_empty() { "nothing".to_string() } else { v.join(", ").replace('|', "\\|") };
            let _ = writeln!(s, "| {} | {} | {} | {} |", n.label, n.meaning.clone().unwrap_or_default().replace('|', "\\|"), cell(set), cell(read));
        }
        s.push('\n');
    }
    let _ = writeln!(s, "## Problems\n");
    if map.problems.is_empty() {
        let _ = writeln!(s, "None.\n");
    }
    for (i, p) in map.problems.iter().enumerate() {
        let _ = writeln!(s, "{}. **{}** ({}): {} Fix: {}", i + 1, if p.error { "Error" } else { "Warning" }, p.kind, p.message, p.fix);
        for o in &p.ops {
            let _ = writeln!(s, "   - `{}`", op_json(o));
        }
    }
    s
}

// --- The picture --------------------------------------------------------------------------------------------------------

/// A world's column, and the gap after it (where the flags and values go).
const COL: f32 = 330.0;
const GAP: f32 = 180.0;
const PAD: f32 = 20.0;
/// A world box's header, a node's box and the space between nodes.
const HEAD: f32 = 40.0;
const NODE_H: f32 = 58.0;
const NODE_GAP: f32 = 12.0;
/// The space a node box leaves at its world box's left (where the lines between nodes of one world run) and right.
const NODE_L: f32 = 30.0;
const NODE_R: f32 = 10.0;
/// The ways between worlds run in lanes over the boxes.
const LANE: f32 = 18.0;
/// A flag's or value's circle.
const DISC_R: f32 = 14.0;

const BG: [u8; 3] = [24, 26, 30];
const WHITE: [u8; 3] = [240, 242, 246];
const GREY: [u8; 3] = [160, 166, 176];
const BOX: [u8; 3] = [36, 39, 46];
const BOX_EDGE: [u8; 3] = [86, 92, 106];
const RED: [u8; 3] = [245, 70, 60];
const GOLD: [u8; 3] = [240, 200, 70];
const BLUE: [u8; 3] = [110, 160, 255];
const GREEN: [u8; 3] = [100, 215, 120];
const VIOLET: [u8; 3] = [195, 140, 255];
const ORANGE: [u8; 3] = [255, 160, 50];
const TEAL: [u8; 3] = [80, 205, 200];
const PINK: [u8; 3] = [240, 120, 220];
const CYAN: [u8; 3] = [70, 215, 235];

fn kind_colour(k: Kind) -> [u8; 3] {
    match k {
        Kind::World => GREY,
        Kind::Quest | Kind::Step => GOLD,
        Kind::Event => BLUE,
        Kind::Talk => GREEN,
        Kind::Mode => GREY,
        Kind::Game => VIOLET,
        Kind::Flag => ORANGE,
        Kind::Value => TEAL,
    }
}

fn link_colour(k: Link) -> [u8; 3] {
    match k {
        Link::Door => [205, 208, 216],
        Link::Trip => VIOLET,
        Link::Join => TEAL,
        Link::Next => GOLD,
        Link::Sets => GREEN,
        Link::Clears => ORANGE,
        Link::Reads => BLUE,
        Link::Starts => PINK,
        Link::Moves => CYAN,
    }
}

/// Where everything of a map's picture is: its size, each world's box, each node's box (a flag's or value's: the
/// square round its circle), each circle's middle, the lanes of the ways between worlds, and where the problems' list
/// starts.
pub(crate) struct Layout {
    pub(crate) w: f32,
    pub(crate) h: f32,
    worlds: Vec<(u32, [f32; 4])>,
    pub(crate) boxes: Vec<(String, [f32; 4])>,
    discs: BTreeMap<String, [f32; 2]>,
    lanes: Vec<((u32, u32), f32)>,
    columns: BTreeMap<u32, usize>,
    list_top: f32,
    problem_lines: Vec<(usize, String, String)>,
    /// The edges between nodes two or more columns apart (which go round under the worlds, each in a lane of its own
    /// from `low` down, so they cross no world between), and where those lanes start.
    long: Vec<(String, String)>,
    low: f32,
}

fn centre(r: [f32; 4]) -> [f32; 2] {
    [(r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5]
}

/// The order of a world's nodes: its quests, the steps done there, then the pieces by the first step they start, move
/// or read, then the game's hooks.
fn world_nodes<'a>(map: &'a Map, w: u32) -> Vec<&'a qm::Node> {
    let steps: Vec<&str> = map.nodes.iter().filter(|n| n.kind == Kind::Step).map(|n| n.id.as_str()).collect();
    let rank = |n: &qm::Node| -> (u8, usize) {
        match n.kind {
            Kind::Quest => (0, 0),
            Kind::Step => (1, steps.iter().position(|s| *s == n.id).unwrap_or(0)),
            Kind::Game => (3, 0),
            _ => {
                let first = map.edges.iter().filter(|e| (e.from == n.id && matches!(e.kind, Link::Starts | Link::Moves)) || (e.to == n.id && e.kind == Link::Reads)).filter_map(|e| steps.iter().position(|s| *s == e.to || *s == e.from)).min();
                (2, first.unwrap_or(usize::MAX))
            }
        }
    };
    let mut list: Vec<&qm::Node> = map.nodes.iter().filter(|n| n.world == Some(w) && !matches!(n.kind, Kind::World | Kind::Flag | Kind::Value)).collect();
    list.sort_by_key(|n| rank(n));
    list
}

/// Where everything goes.
pub(crate) fn layout(map: &Map) -> Layout {
    // The columns: each outdoor world one, an interior under the world its door is in.
    let mut columns: BTreeMap<u32, usize> = BTreeMap::new();
    let mut count = 0;
    for &w in &map.worlds {
        let inside = map.node(&qm::world_id(w)).and_then(|n| n.outside).and_then(|o| columns.get(&o).copied());
        match inside {
            Some(c) => {
                columns.insert(w, c);
            }
            None => {
                columns.insert(w, count);
                count += 1;
            }
        }
    }
    let count = count.max(1);
    // The lanes: one for each pair of worlds in different columns with a way between them.
    let mut pairs: Vec<(u32, u32)> = Vec::new();
    for e in map.edges.iter().filter(|e| matches!(e.kind, Link::Door | Link::Trip | Link::Join)) {
        let (Some(a), Some(b)) = (e.from.strip_prefix("world:").and_then(|x| x.parse::<u32>().ok()), e.to.strip_prefix("world:").and_then(|x| x.parse::<u32>().ok())) else { continue };
        let pair = (a.min(b), a.max(b));
        if columns.get(&a) != columns.get(&b) && !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }
    let title_h = 58.0;
    let lanes_top = title_h + 10.0;
    let lanes: Vec<((u32, u32), f32)> = pairs.iter().enumerate().map(|(i, p)| (*p, lanes_top + i as f32 * LANE)).collect();
    let boxes_top = lanes_top + pairs.len() as f32 * LANE + 22.0;
    let col_x = |c: usize| PAD + c as f32 * (COL + GAP);
    let mut worlds = Vec::new();
    let mut boxes: Vec<(String, [f32; 4])> = Vec::new();
    let mut col_y: Vec<f32> = vec![boxes_top; count];
    for &w in &map.worlds {
        let c = columns[&w];
        let x = col_x(c);
        let y = col_y[c];
        let nodes = world_nodes(map, w);
        let h = HEAD + nodes.len().max(1) as f32 * (NODE_H + NODE_GAP) + 6.0;
        worlds.push((w, [x, y, x + COL, y + h]));
        for (i, n) in nodes.iter().enumerate() {
            let ny = y + HEAD + i as f32 * (NODE_H + NODE_GAP);
            boxes.push((n.id.clone(), [x + NODE_L, ny, x + COL - NODE_R, ny + NODE_H]));
        }
        col_y[c] = y + h + 44.0;
    }
    let rect_of = |id: &str, boxes: &[(String, [f32; 4])]| boxes.iter().find(|(b, _)| b == id).map(|(_, r)| *r);
    // The flags and values: each in the gap nearest the middle of what sets and reads it, at their height, pushed
    // down past the one above.
    let mut wants: Vec<(usize, f32, String)> = Vec::new();
    for n in map.nodes.iter().filter(|n| matches!(n.kind, Kind::Flag | Kind::Value)) {
        let ends: Vec<[f32; 4]> = map.edges.iter().filter_map(|e| if e.to == n.id { rect_of(&e.from, &boxes) } else if e.from == n.id { rect_of(&e.to, &boxes) } else { None }).collect();
        if ends.is_empty() {
            wants.push((count - 1, boxes_top, n.id.clone()));
            continue;
        }
        let cols: Vec<usize> = ends.iter().map(|r| (((r[0] - PAD) / (COL + GAP)).floor().max(0.0) as usize).min(count - 1)).collect();
        let (lo, hi) = (*cols.iter().min().unwrap_or(&0), *cols.iter().max().unwrap_or(&0));
        let mean = cols.iter().sum::<usize>() as f32 / cols.len() as f32;
        let gap = if lo == hi { lo } else { ((mean - 0.5).round().max(lo as f32) as usize).min(hi - 1) };
        let y = ends.iter().map(|r| (r[1] + r[3]) * 0.5).sum::<f32>() / ends.len() as f32;
        wants.push((gap, y, n.id.clone()));
    }
    wants.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut discs: BTreeMap<String, [f32; 2]> = BTreeMap::new();
    // Each pushed down past the words under the one above it (its label, and its meaning in up to two lines).
    let mut last: BTreeMap<usize, f32> = BTreeMap::new();
    for (gap, y, id) in wants {
        let y = last.get(&gap).map_or(y.max(boxes_top + DISC_R), |under| y.max(under + DISC_R + 20.0));
        let meaning = map.node(&id).and_then(|n| n.meaning.as_deref()).map_or(0.0, |m| if wrap2(m, SMALL, GAP - 12.0).1.is_empty() { 1.0 } else { 2.0 });
        last.insert(gap, y + DISC_R + 17.0 + 15.0 * meaning);
        let x = col_x(gap) + COL + GAP * 0.5;
        discs.insert(id.clone(), [x, y]);
        boxes.push((id, [x - DISC_R - 4.0, y - DISC_R - 4.0, x + DISC_R + 4.0, y + DISC_R + 4.0]));
    }
    // The edges that go round under the worlds.
    let col_of = |id: &str| map.node(id).and_then(|n| n.world).and_then(|w| columns.get(&w).copied());
    let mut long: Vec<(String, String)> = Vec::new();
    for e in map.edges.iter().filter(|e| !matches!(e.kind, Link::Door | Link::Trip | Link::Join)) {
        if let (Some(a), Some(b)) = (col_of(&e.from), col_of(&e.to)) {
            let pair = (e.from.clone(), e.to.clone());
            if a.abs_diff(b) >= 2 && rect_of(&e.from, &boxes).is_some() && rect_of(&e.to, &boxes).is_some() && !long.contains(&pair) {
                long.push(pair);
            }
        }
    }
    let low = worlds.iter().map(|(_, r)| r[3]).fold(boxes_top, f32::max) + 16.0;
    let w = (PAD * 2.0 + count as f32 * (COL + GAP)).max(900.0);
    let bottom = col_y.iter().copied().fold(boxes_top, f32::max).max(discs.values().map(|d| d[1] + 56.0).fold(0.0, f32::max)).max(low + long.len() as f32 * 8.0 + 20.0);
    // The problems' list: each its number, its words and its fix, in two lines.
    let width = w - PAD * 2.0 - 30.0;
    let problem_lines: Vec<(usize, String, String)> = map
        .problems
        .iter()
        .enumerate()
        .map(|(i, p)| (i + 1, p.message.clone(), format!("Fix: {}", p.fix)))
        .collect();
    let list_top = bottom + 6.0;
    let rows = |t: &str| if text_width(t, SMALL) > width { 2.0 } else { 1.0 };
    let lines_h: f32 = problem_lines.iter().map(|(_, m, f)| (rows(m) + rows(f)) * 16.0 + 6.0).sum();
    let h = list_top + 26.0 + lines_h + 40.0 + legend_rows(w) as f32 * LEGEND_ROW;
    Layout { w, h, worlds, boxes, discs, lanes, columns, list_top, problem_lines, long, low }
}

/// An arrow: a line, and its head at `to` when `head`.
fn arrow(c: &mut Canvas, from: [f32; 2], to: [f32; 2], width: f32, col: [u8; 3], alpha: f32, head: bool) {
    c.line(from, to, width, col, alpha);
    if head {
        let d = [to[0] - from[0], to[1] - from[1]];
        let l = d[0].hypot(d[1]).max(0.001);
        let u = [d[0] / l, d[1] / l];
        let n = [-u[1], u[0]];
        let s = 9.0;
        let back = [to[0] - u[0] * s, to[1] - u[1] * s];
        c.poly(&[to, [back[0] + n[0] * s * 0.45, back[1] + n[1] * s * 0.45], [back[0] - n[0] * s * 0.45, back[1] - n[1] * s * 0.45]], col, alpha);
    }
}

/// A line through several points, its head at the last.
fn path_arrow(c: &mut Canvas, pts: &[[f32; 2]], width: f32, col: [u8; 3], alpha: f32) {
    for (i, w) in pts.windows(2).enumerate() {
        arrow(c, w[0], w[1], width, col, alpha, i + 2 == pts.len());
    }
}

/// The point on a box's edge toward `p`: its left or right side at its middle's height when `p` is beside it, else
/// its top or bottom.
fn side_toward(r: [f32; 4], p: [f32; 2]) -> [f32; 2] {
    let m = centre(r);
    if p[0] > r[2] {
        [r[2], m[1]]
    } else if p[0] < r[0] {
        [r[0], m[1]]
    } else if p[1] < r[1] {
        [m[0], r[1]]
    } else {
        [m[0], r[3]]
    }
}

/// The map's picture, and where it put everything (for clicks).
pub(crate) fn picture(m: &Made) -> (Canvas, Layout) {
    let map = &m.map;
    let lay = layout(map);
    let mut c = Canvas::new(lay.w.ceil() as u32, lay.h.ceil() as u32, BG);
    // The title.
    let of = if m.of == "campaign" { format!("Quest map of the campaign{}", if m.name.is_empty() { String::new() } else { format!(" \"{}\"", m.name) }) } else { format!("Quest map of worlds {}", map.worlds.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")) };
    c.bold(PAD, 12.0, &fit(&of, TITLE, lay.w - PAD * 2.0), TITLE, WHITE);
    let narrowed = match (&m.quest, &m.flag) {
        (Some(q), _) => format!("Only quest \"{q}\" and what touches it. "),
        (_, Some(f)) => format!("Only {} and what touches it. ", flag_words(f)),
        _ => String::new(),
    };
    let errors = map.problems.iter().filter(|p| p.error).count();
    let sub = format!(
        "{narrowed}{}, {}, {} ({}){}",
        count(map.worlds.len(), "world"),
        count(map.nodes.len(), "node"),
        count(map.problems.len(), "problem"),
        count(errors, "error"),
        if m.waiting { "; the game's scripts are still being read" } else { "" }
    );
    c.text(PAD, 36.0, &fit(&sub, SMALL, lay.w - PAD * 2.0), SMALL, if errors > 0 { RED } else { GREY });
    let world_rect = |w: u32| lay.worlds.iter().find(|(x, _)| *x == w).map(|(_, r)| *r);
    let rect = |id: &str| lay.boxes.iter().find(|(b, _)| b == id).map(|(_, r)| *r);
    let problem_nodes: BTreeMap<&str, usize> = map.problems.iter().enumerate().rev().map(|(i, p)| (p.node.as_str(), i + 1)).collect();
    // The world boxes.
    for (w, r) in &lay.worlds {
        let Some(n) = map.node(&qm::world_id(*w)) else { continue };
        c.rect(r[0], r[1], r[2], r[3], BOX, 1.0);
        c.frame(r[0], r[1], r[2], r[3], if n.game { VIOLET } else { BOX_EDGE }, 1.0);
        c.rect(r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[1] + HEAD - 8.0, [46, 50, 60], 1.0);
        let label = format!("{}  ", n.label);
        let lw = c.bold(r[0] + 8.0, r[1] + 5.0, &fit(&label, LABEL, COL - 120.0), LABEL, WHITE);
        let words = if n.game { format!("world {w} (the game's)") } else if let Some(o) = n.outside { format!("world {w}, inside {o}") } else { format!("world {w}") };
        c.text(r[0] + 8.0 + lw, r[1] + 8.0, &fit(&words, SMALL, COL - lw - 16.0), SMALL, GREY);
        if world_nodes(map, *w).is_empty() {
            c.text(r[0] + NODE_L, r[1] + HEAD + 8.0, "nothing of the story here", SMALL, GREY);
        }
    }
    // The ways between worlds: over the boxes in their lanes; an interior's in the space between it and its outside.
    let mut ways: BTreeMap<(u32, u32), Vec<&qm::Edge>> = BTreeMap::new();
    for e in map.edges.iter().filter(|e| matches!(e.kind, Link::Door | Link::Trip | Link::Join)) {
        let (Some(a), Some(b)) = (e.from.strip_prefix("world:").and_then(|x| x.parse::<u32>().ok()), e.to.strip_prefix("world:").and_then(|x| x.parse::<u32>().ok())) else { continue };
        ways.entry((a.min(b), a.max(b))).or_default().push(e);
    }
    for (k, ((a, b), list)) in ways.iter().enumerate() {
        let (Some(ra), Some(rb)) = (world_rect(*a), world_rect(*b)) else { continue };
        let colour = link_colour(list[0].kind);
        let to_b = list.iter().any(|e| e.to == qm::world_id(*b));
        let to_a = list.iter().any(|e| e.to == qm::world_id(*a));
        let label = {
            let mut seen: Vec<String> = Vec::new();
            for e in list {
                // Whose way it is: "Village door 3" (the arrows say where it goes).
                let from = map.node(&e.from).map_or_else(|| e.from.clone(), |n| if n.label.is_empty() { e.from.replace(':', " ") } else { n.label.clone() });
                let words = format!("{from} {}", e.label);
                if !seen.contains(&words) {
                    seen.push(words);
                }
            }
            seen.join(", ")
        };
        if lay.columns.get(a) == lay.columns.get(b) {
            // One under the other: a line on the box's right, between them.
            let (top, bottom) = if ra[1] < rb[1] { (ra, rb) } else { (rb, ra) };
            let x = top[2] - 40.0;
            let (y0, y1) = (top[3] + 2.0, bottom[1] - 2.0);
            let down = if ra[1] < rb[1] { to_b } else { to_a };
            let up = if ra[1] < rb[1] { to_a } else { to_b };
            arrow(&mut c, [x, y0 + 1.0], [x, y1], 2.0, colour, 0.95, down);
            if up {
                arrow(&mut c, [x, y1 - 1.0], [x, y0], 2.0, colour, 0.95, true);
            }
            c.text(top[0] + 8.0, y0 + 10.0, &fit(&label, SMALL, COL - 60.0), SMALL, colour);
            continue;
        }
        let Some(&(_, y)) = lay.lanes.iter().find(|(p, _)| *p == (*a, *b)) else { continue };
        let off = 12.0 * (k % 5) as f32;
        let (xa, xb) = (centre(ra)[0] - 40.0 + off, centre(rb)[0] - 40.0 + off);
        c.line([xa, ra[1]], [xa, y], 2.0, colour, 0.9);
        c.line([xa, y], [xb, y], 2.0, colour, 0.9);
        c.line([xb, y], [xb, rb[1]], 2.0, colour, 0.9);
        if to_b {
            arrow(&mut c, [xb, y], [xb, rb[1]], 2.0, colour, 1.0, true);
        }
        if to_a {
            arrow(&mut c, [xa, y], [xa, ra[1]], 2.0, colour, 1.0, true);
        }
        let mid = (xa.min(xb) + xa.max(xb)) * 0.5;
        let words = fit(&label, SMALL, (xa - xb).abs().max(120.0) - 10.0);
        let tw = text_width(&words, SMALL);
        c.rect(mid - tw * 0.5 - 3.0, y - 8.0, mid + tw * 0.5 + 3.0, y + 8.0, BG, 1.0);
        c.text(mid - tw * 0.5, y - 8.0, &words, SMALL, colour);
    }
    // The edges between nodes, under the nodes' boxes.
    let mut drawn: BTreeSet<(String, String, Link)> = BTreeSet::new();
    let mut lane_of: BTreeMap<String, usize> = BTreeMap::new();
    for e in map.edges.iter().filter(|e| !matches!(e.kind, Link::Door | Link::Trip | Link::Join)) {
        if !drawn.insert((e.from.clone(), e.to.clone(), e.kind)) {
            continue;
        }
        let colour = link_colour(e.kind);
        let (from_disc, to_disc) = (lay.discs.get(&e.from).copied(), lay.discs.get(&e.to).copied());
        match (from_disc, to_disc, rect(&e.from), rect(&e.to)) {
            (Some(d), None, _, Some(r)) => {
                let end = side_toward(r, d);
                let dir = [end[0] - d[0], end[1] - d[1]];
                let l = dir[0].hypot(dir[1]).max(0.001);
                arrow(&mut c, [d[0] + dir[0] / l * DISC_R, d[1] + dir[1] / l * DISC_R], end, 1.6, colour, 0.85, true);
            }
            (None, Some(d), Some(r), _) => {
                let start = side_toward(r, d);
                let dir = [d[0] - start[0], d[1] - start[1]];
                let l = dir[0].hypot(dir[1]).max(0.001);
                arrow(&mut c, start, [d[0] - dir[0] / l * (DISC_R + 1.0), d[1] - dir[1] / l * (DISC_R + 1.0)], 1.6, colour, 0.85, true);
            }
            (None, None, Some(a), Some(b)) => {
                let same = (a[0] - b[0]).abs() < 1.0;
                let round = lay.long.iter().position(|(f, t)| *f == e.from && *t == e.to);
                let world_of = |id: &str| map.node(id).and_then(|n| n.world).and_then(|w| lay.worlds.iter().find(|(x, _)| *x == w)).map(|(_, r)| *r);
                if let (Some(i), Some(wa), Some(wb)) = (round, world_of(&e.from), world_of(&e.to)) {
                    // Two or more columns apart: out to the gap beside its world, down under the worlds, along its
                    // lane, up the gap beside the other world and into it.
                    let (ya, yb, y) = (centre(a)[1], centre(b)[1], lay.low + i as f32 * 8.0);
                    let off = 8.0 + (i % 6) as f32 * 5.0;
                    let pts = if a[0] < b[0] {
                        [[a[2], ya], [wa[2] + off, ya], [wa[2] + off, y], [wb[0] - off, y], [wb[0] - off, yb], [b[0], yb]]
                    } else {
                        [[a[0], ya], [wa[0] - off, ya], [wa[0] - off, y], [wb[2] + off, y], [wb[2] + off, yb], [b[2], yb]]
                    };
                    path_arrow(&mut c, &pts, 1.6, colour, 0.85);
                } else if same {
                    // In one world's column: along its left, each line in a lane of its own.
                    let n = lane_of.len();
                    let k = *lane_of.entry(format!("{}>{}", e.from, e.to)).or_insert(n) % 5;
                    let x = a[0] - 6.0 - k as f32 * 5.0;
                    let (ya, yb) = (centre(a)[1] + (k as f32 - 2.0) * 3.0, centre(b)[1] + (k as f32 - 2.0) * 3.0);
                    path_arrow(&mut c, &[[a[0], ya], [x, ya], [x, yb], [b[0], yb]], 1.6, colour, 0.9);
                } else {
                    let (s, t) = (side_toward(a, centre(b)), side_toward(b, centre(a)));
                    arrow(&mut c, s, t, 1.8, colour, 0.85, true);
                }
            }
            _ => {}
        }
    }
    // The nodes.
    for (id, r) in &lay.boxes {
        let Some(n) = map.node(id) else { continue };
        let colour = kind_colour(n.kind);
        let bad = problem_nodes.get(id.as_str()).copied();
        if let Some(d) = lay.discs.get(id) {
            c.disc(*d, DISC_R + if bad.is_some() { 3.0 } else { 0.0 }, if bad.is_some() { RED } else { BG }, 1.0);
            c.disc(*d, DISC_R, colour, 1.0);
            let short = if n.kind == Kind::Flag { n.label.trim_start_matches("flag ").to_string() } else { "v".to_string() };
            let tw = text_width(&short, SMALL);
            c.text(d[0] - tw * 0.5, d[1] - 8.0, &short, SMALL, [20, 20, 24]);
            let label = if n.kind == Kind::Flag { n.label.clone() } else { format!("value {}", n.label) };
            let lw = text_width(&fit(&label, SMALL, GAP - 12.0), SMALL);
            c.rect(d[0] - lw * 0.5 - 2.0, d[1] + DISC_R + 2.0, d[0] + lw * 0.5 + 2.0, d[1] + DISC_R + 17.0, BG, 0.85);
            c.text(d[0] - lw * 0.5, d[1] + DISC_R + 2.0, &fit(&label, SMALL, GAP - 12.0), SMALL, colour);
            if let Some(mean) = &n.meaning {
                // What it means, in two lines at most.
                let (a, b) = wrap2(mean, SMALL, GAP - 12.0);
                for (i, words) in [a, b].iter().enumerate().filter(|(_, w)| !w.is_empty()) {
                    let (mw, y) = (text_width(words, SMALL), d[1] + DISC_R + 17.0 + i as f32 * 15.0);
                    c.rect(d[0] - mw * 0.5 - 2.0, y, d[0] + mw * 0.5 + 2.0, y + 15.0, BG, 0.85);
                    c.text(d[0] - mw * 0.5, y, words, SMALL, GREY);
                }
            }
            if let Some(k) = bad {
                c.bold(d[0] + DISC_R + 3.0, d[1] - DISC_R - 12.0, &format!("!{k}"), SMALL, RED);
            }
            continue;
        }
        let fill = if n.kind == Kind::Quest { [64, 56, 30] } else { [28, 30, 36] };
        c.rect(r[0], r[1], r[2], r[3], fill, 1.0);
        c.rect(r[0], r[1], r[0] + 4.0, r[3], colour, 1.0);
        c.frame(r[0], r[1], r[2], r[3], if bad.is_some() { RED } else { colour }, 1.0);
        if bad.is_some() {
            c.frame(r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0, RED, 1.0);
        }
        let inner = r[2] - r[0] - 16.0;
        let kind = match n.kind {
            Kind::Quest => "quest ",
            Kind::Step => "step ",
            _ => "",
        };
        let mut label = format!("{kind}{}", n.label);
        match (n.kind, n.reached) {
            (Kind::Quest, Some(false)) => label.push_str("  (not finished)"),
            (_, Some(false)) => label.push_str("  (not reached)"),
            _ => {}
        }
        let tag = bad.map(|k| format!("!{k}"));
        let tag_w = tag.as_ref().map_or(0.0, |t| text_width(t, LABEL) + 6.0);
        if let Some(t) = &tag {
            c.bold(r[2] - tag_w - 2.0, r[1] + 4.0, t, LABEL, RED);
        }
        let detail = n.detail.join("  ");
        if matches!(n.kind, Kind::Step | Kind::Quest) && text_width(&label, LABEL) > inner - tag_w {
            // A step's or quest's words over two lines (they matter more than its detail, which gets one).
            let (a, b) = wrap2(&label, LABEL, inner - tag_w);
            c.bold(r[0] + 9.0, r[1] + 4.0, &a, LABEL, WHITE);
            c.text(r[0] + 9.0, r[1] + 21.0, &fit(&b, LABEL, inner), LABEL, WHITE);
            c.text(r[0] + 9.0, r[1] + 39.0, &fit(&detail, SMALL, inner), SMALL, GREY);
        } else {
            c.bold(r[0] + 9.0, r[1] + 4.0, &fit(&label, LABEL, inner - tag_w), LABEL, WHITE);
            let (a, b) = wrap2(&detail, SMALL, inner);
            c.text(r[0] + 9.0, r[1] + 23.0, &a, SMALL, GREY);
            c.text(r[0] + 9.0, r[1] + 38.0, &b, SMALL, GREY);
        }
    }
    // The problems, then what the colours mean.
    let mut y = lay.list_top;
    c.bold(PAD, y, if lay.problem_lines.is_empty() { "No problems." } else { "Problems:" }, LABEL, if lay.problem_lines.is_empty() { GREEN } else { RED });
    y += 24.0;
    let width = lay.w - PAD * 2.0 - 30.0;
    for (k, message, fix) in &lay.problem_lines {
        c.bold(PAD, y, &format!("{k}."), SMALL, RED);
        for (words, colour) in [(message, WHITE), (fix, GREY)] {
            let (a, b) = wrap2(words, SMALL, width);
            c.text(PAD + 26.0, y, &a, SMALL, colour);
            y += 16.0;
            if !b.is_empty() {
                c.text(PAD + 26.0, y, &b, SMALL, colour);
                y += 16.0;
            }
        }
        y += 6.0;
    }
    let mut x = PAD;
    let mut ly = lay.h - 10.0 - legend_rows(lay.w) as f32 * LEGEND_ROW;
    for item in &LEGEND {
        let wide = legend_width(item);
        if x + wide > lay.w - PAD && x > PAD {
            x = PAD;
            ly += LEGEND_ROW;
        }
        match item {
            Legend::Link(k, words) => {
                arrow(&mut c, [x, ly + 7.0], [x + 24.0, ly + 7.0], 2.0, link_colour(*k), 1.0, true);
                c.text(x + 30.0, ly, words, SMALL, GREY);
            }
            Legend::Kind(k, words) => {
                c.rect(x, ly + 2.0, x + 10.0, ly + 12.0, kind_colour(*k), 1.0);
                c.text(x + 14.0, ly, words, SMALL, GREY);
            }
        }
        x += wide;
    }
    (c, lay)
}

/// What the colours mean, at the foot of the picture.
enum Legend {
    Link(Link, &'static str),
    Kind(Kind, &'static str),
}

const LEGEND: [Legend; 15] = [
    Legend::Link(Link::Door, "door"),
    Legend::Link(Link::Trip, "trip"),
    Legend::Link(Link::Join, "join"),
    Legend::Link(Link::Next, "next step"),
    Legend::Link(Link::Starts, "starts"),
    Legend::Link(Link::Moves, "moves on"),
    Legend::Link(Link::Sets, "sets"),
    Legend::Link(Link::Clears, "clears"),
    Legend::Link(Link::Reads, "tests or shows"),
    Legend::Kind(Kind::Event, "event"),
    Legend::Kind(Kind::Talk, "talk"),
    Legend::Kind(Kind::Step, "quest, step"),
    Legend::Kind(Kind::Game, "the game's script"),
    Legend::Kind(Kind::Flag, "flag"),
    Legend::Kind(Kind::Value, "value"),
];
const LEGEND_ROW: f32 = 20.0;

fn legend_width(item: &Legend) -> f32 {
    match item {
        Legend::Link(_, words) => 30.0 + text_width(words, SMALL) + 18.0,
        Legend::Kind(_, words) => 14.0 + text_width(words, SMALL) + 14.0,
    }
}

/// How many rows the legend takes in a picture `w` wide.
fn legend_rows(w: f32) -> usize {
    let mut rows = 1;
    let mut x = PAD;
    for item in &LEGEND {
        let wide = legend_width(item);
        if x + wide > w - PAD && x > PAD {
            rows += 1;
            x = PAD;
        }
        x += wide;
    }
    rows
}

/// "3 worlds", "1 world".
fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// What `--flag` named: a flag's number as "flag 300", a value's name as "value gongs".
fn flag_words(f: &str) -> String {
    if f.parse::<u32>().is_ok() { format!("flag {f}") } else { format!("value {f}") }
}

/// The picture saved to `file`: its JSON line `{picture, width, height}`.
pub(crate) fn save_picture(m: &Made, file: &Path) -> Result<J, (String, String)> {
    let (c, _) = picture(m);
    c.save(file).map_err(|e| (format!("{}: {e}", lt::shown(file)), "give a .png file in a folder that can be written".to_string()))?;
    Ok(json!({"picture": lt::shown(file), "width": c.w, "height": c.h}))
}

// --- The command line, the scripts and the report ---------------------------------------------------------------------

/// The asks of `--level-graph`'s words (and a script's `graph`): the scope, `--quest NAME`, `--flag N|VALUE`,
/// `--picture FILE`, `--markdown [FILE]`, `--no-solve`, `--no-game`.
pub(crate) struct Words {
    pub(crate) ask: Ask,
    pub(crate) picture: Option<PathBuf>,
    pub(crate) markdown: Option<Option<PathBuf>>,
    pub(crate) json: bool,
}

pub(crate) const USAGE: &str = "--level-graph campaign|W1,W2|W [--quest NAME] [--flag N|VALUE] [--json] [--markdown [FILE.md]] [--picture OUT.png] [--no-solve] [--no-game]";

pub(crate) fn words(rest: &[String]) -> Result<Words, (String, String)> {
    let mut scope = None;
    let (mut quest, mut flag, mut picture, mut markdown) = (None, None, None, None);
    let (mut json_out, mut solve, mut game) = (false, true, Game::Wait);
    let mut i = 0;
    let next = |i: &mut usize, what: &str| -> Result<String, (String, String)> {
        *i += 1;
        rest.get(*i).cloned().ok_or_else(|| (format!("{} needs {what}", rest[*i - 1]), USAGE.to_string()))
    };
    while i < rest.len() {
        match rest[i].as_str() {
            "--quest" => quest = Some(next(&mut i, "the quest's name")?),
            "--flag" | "--value" => flag = Some(next(&mut i, "a flag's number or a value's name")?),
            "--picture" => picture = Some(PathBuf::from(next(&mut i, "a .png file")?)),
            "--markdown" => {
                markdown = Some(rest.get(i + 1).filter(|f| !f.starts_with("--")).map(PathBuf::from));
                if matches!(markdown, Some(Some(_))) {
                    i += 1;
                }
            }
            "--json" => json_out = true,
            "--no-solve" => solve = false,
            "--no-game" => game = Game::No,
            w if scope.is_none() && !w.starts_with("--") => scope = Some(scope_word(w).ok_or_else(|| (format!("{w} isn't campaign or worlds' numbers"), USAGE.to_string()))?),
            w => return Err((format!("{w} isn't one of --level-graph's words"), USAGE.to_string())),
        }
        i += 1;
    }
    let scope = scope.ok_or_else(|| ("no worlds given".to_string(), USAGE.to_string()))?;
    Ok(Words { ask: Ask { scope, quest, flag, solve, game }, picture, markdown, json: json_out })
}

/// What `--level-graph` (and a script's `graph`) answers, as JSON lines: the map's (its head given its picture and
/// Markdown files when asked for), or `{error, fix}`; the Markdown when it is asked for without a file; and the map in
/// words.
pub(crate) fn run_words(w: &Words) -> (Vec<J>, Option<String>, Vec<String>) {
    let m = match make(&w.ask) {
        Ok(m) => m,
        Err((e, fix)) => return (vec![json!({"error": e, "fix": fix})], None, Vec::new()),
    };
    let mut lines = answers(&m);
    if let Some(file) = &w.picture {
        match save_picture(&m, file) {
            Ok(p) => lines[0]["picture"] = p["picture"].clone(),
            Err((e, fix)) => return (vec![json!({"error": e, "fix": fix})], None, Vec::new()),
        }
    }
    let rel = |md: &Path| w.picture.as_ref().map(|p| link_from(md, p));
    let mut text = None;
    match &w.markdown {
        Some(Some(file)) => {
            if let Err(e) = std::fs::write(file, markdown(&m, rel(file).as_deref())) {
                return (vec![json!({"error": format!("{}: {e}", lt::shown(file)), "fix": "give a .md file in a folder that can be written"})], None, Vec::new());
            }
            lines[0]["markdown"] = json!(lt::shown(file));
        }
        Some(None) => text = Some(markdown(&m, w.picture.as_deref().map(lt::shown).as_deref())),
        None => {}
    }
    (lines, text, m.map.lines())
}

/// The path from a Markdown file's folder to a picture, for its link (`../shots/map.png`); the picture's whole path when
/// they share nothing (another drive).
fn link_from(md: &Path, pic: &Path) -> String {
    let whole = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let (dir, file) = (whole(md.parent().unwrap_or(Path::new(""))), whole(pic));
    let (d, f): (Vec<_>, Vec<_>) = (dir.components().collect(), file.components().collect());
    let same = d.iter().zip(&f).take_while(|(a, b)| a == b).count();
    if same == 0 {
        return lt::shown(&file);
    }
    let mut out = PathBuf::new();
    for _ in same..d.len() {
        out.push("..");
    }
    for c in &f[same..] {
        out.push(c);
    }
    lt::shown(&out)
}

/// `--level-graph ...`: the map as JSON lines (`--json`), as Markdown (`--markdown` with no file), or in words; 0 when
/// it was made, 2 when it couldn't be.
pub(crate) fn command(rest: &[String]) -> i32 {
    use std::io::Write as _;
    let w = match words(rest) {
        Ok(w) => w,
        Err((e, fix)) => {
            if rest.iter().any(|a| a == "--json") {
                let _ = writeln!(std::io::stdout(), "{}", json!({"error": e, "fix": fix}));
            } else {
                eprintln!("{e} ({fix})");
            }
            return 2;
        }
    };
    let (lines, text, words) = run_words(&w);
    let failed = lines.first().is_some_and(|l| l.get("error").is_some());
    let mut out = std::io::stdout();
    if w.json {
        for l in &lines {
            let _ = writeln!(out, "{l}");
        }
        if let Some(t) = text {
            eprint!("{t}");
        }
    } else if failed {
        eprintln!("{} ({})", lines[0]["error"].as_str().unwrap_or(""), lines[0]["fix"].as_str().unwrap_or(""));
    } else if let Some(t) = text {
        let _ = write!(out, "{t}");
    } else {
        // In words: the map's lines from the sim, then the files.
        for l in words {
            let _ = writeln!(out, "{l}");
        }
        for k in ["picture", "markdown"] {
            if let Some(f) = lines[0][k].as_str() {
                let _ = writeln!(out, "{}: {f}", if k == "picture" { "Picture" } else { "Markdown" });
            }
        }
    }
    if failed { 2 } else { 0 }
}

/// The level report's "quest map" section of a campaign (part 78): its head's numbers, the nodes, edges and problems,
/// and its picture's file (taken into `picture` when given). The levels, the solver's answers and the notes are the
/// report's own.
pub(crate) fn report_section(c: &Campaign, levels: &[(u32, Edits)], solved: &Answers, atlas: &lt::SolveAtlas, notes: Option<&Notes>, picture: Option<&Path>) -> J {
    let mut worlds: Vec<u32> = c.start.iter().map(|s| s.0).collect();
    let more: Vec<u32> = c.worlds.iter().copied().filter(|w| !worlds.contains(w)).collect();
    worlds.extend(more);
    let l = loaded(worlds, Some(c.clone()), levels.to_vec(), notes.cloned(), Game::Wait);
    let story = |f: u32| atlas.story_flag(f);
    let ok = (!solved.bounded).then_some(solved);
    let map = map_of(&l, &story, ok);
    let m = Made { map, of: json!("campaign"), name: c.name.clone(), solved: Some(ok.is_some()), quest: None, flag: None, waiting: false };
    let mut v = head_json(&m);
    v["section"] = json!("quest map");
    v["nodes"] = json!(m.map.nodes.iter().map(node_json).collect::<Vec<_>>());
    v["edges"] = json!(m.map.edges.iter().map(edge_json).collect::<Vec<_>>());
    v["problems"] = json!(m.map.problems.iter().map(problem_json).collect::<Vec<_>>());
    v["lines"] = json!(m.map.lines());
    if let Some(file) = picture {
        if let Ok(p) = save_picture(&m, file) {
            v["picture"] = p["picture"].clone();
        }
    }
    v
}

/// A level script's `graph [campaign|W,W|W] [--quest NAME] [--flag N] [--picture FILE] [--markdown FILE] [--no-solve]`
/// (no scope: the campaign when it holds world `pack`, else `pack` and the user's worlds its ways lead to): the map's
/// JSON lines.
pub(crate) fn script(rest: &str, pack: u32) -> Vec<J> {
    let mut words = match neopets_sim::story_notes::split_words(rest) {
        Ok(w) => w,
        Err(e) => return vec![json!({"error": e, "fix": "graph [campaign|W1,W2] [--quest \"NAME\"] [--flag N] [--picture FILE.png]"})],
    };
    if words.first().is_none_or(|w| w.starts_with("--")) {
        words.insert(0, scope_text(&editor_scope(pack)));
    }
    match self::words(&words) {
        Ok(mut w) => {
            w.markdown = w.markdown.filter(Option::is_some);
            w.ask.game = if w.ask.game == Game::No { Game::No } else { Game::Wait };
            run_words(&w).0
        }
        Err((e, fix)) => vec![json!({"error": e, "fix": fix})],
    }
}

/// A scope as the command line writes it.
pub(crate) fn scope_text(s: &Scope) -> String {
    match s {
        Scope::Campaign => "campaign".into(),
        Scope::Worlds(w) => w.iter().map(u32::to_string).collect::<Vec<_>>().join(","),
    }
}

/// The map the editor shows for world `pack`: the campaign's when the levels folder's campaign holds it, else the world
/// and the user's worlds its ways lead to (and theirs, as far as they go).
pub(crate) fn editor_scope(pack: u32) -> Scope {
    if let Ok(t) = std::fs::read_to_string(crate::play::campaign::path()) {
        let c = Campaign::parse(&t).0;
        if c.worlds.contains(&pack) || c.start.is_some_and(|s| s.0 == pack) {
            return Scope::Campaign;
        }
    }
    let mut out = vec![pack];
    let mut i = 0;
    while i < out.len() && out.len() < 24 {
        if let Ok(t) = std::fs::read_to_string(path(out[i])) {
            for (_, w, _) in neopets_sim::campaign::links(&Edits::parse(&t).0) {
                if crate::play::quests::is_user_world(w) && path(w).exists() && !out.contains(&w) {
                    out.push(w);
                }
            }
        }
        i += 1;
    }
    Scope::Worlds(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Three worlds of the user's (synthetic numbers) with a quest across them, an event in the wood that tests a flag
    // nothing sets, and an interior of the village.
    const VILLAGE: &str = "neo-rs level 1\nname \"Village\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 character 914 0 at 4 0 8\nname 2 \"Mayor\"\ndoor 3 go 91001 1 touch at 20 0 0 size 2 4 6\ndoor 4 go 91002 1 touch at -20 0 0 size 2 4 6\nquest 5 \"The mayor's hay\" about \"Hay\" at 4 2 8\nstep 5 1 \"Fetch the hay\" in 91001 marker 2\nstep 5 2 \"Chase the wolf\" in 91002 marker 2\nstep 5 3 \"Bring the hay\" marker 2\ntalk 6 2 at 4 2.5 8 if quest \"The mayor's hay\" new\nnode 6 1 \"Mayor\" \"Fetch me hay?\" do step \"The mayor's hay\" 1\ntalk 7 2 at 4 2.5 8 if item 153 >= 1 and step \"The mayor's hay\" = 3\nnode 7 1 \"Mayor\" \"Thank you!\" do take 153 1; step \"The mayor's hay\" next\ndoor 8 go 91003 0 at 5 0 5 size 3 4 1\n";
    const FARM: &str = "neo-rs level 1\nname \"Farm\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 item 153 at 6 0 6\nname 2 \"Hay\"\ndoor 3 go 91000 1 touch at -20 0 0 size 2 4 6\nevent 4 pickup 2 at 6 0 6 if step \"The mayor's hay\" = 1 do step \"The mayor's hay\" next\nevent 5 enter do set coins 3\n";
    const WOOD: &str = "neo-rs level 1\nname \"Wood\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 character 700 1 at 0 0 20\nname 2 \"Wolf\"\ndoor 3 go 91000 1 touch at 20 0 0 size 2 4 6\nevent 4 defeat 2 at 0 0 20 if step \"The mayor's hay\" = 2 do step \"The mayor's hay\" next\nevent 5 box at 0 0 10 size 4 4 4 if step \"The mayor's hay\" = 2 and flag 300 on and value coins >= 2 do text \"The wolf is gone\"\n";
    const HOUSE: &str = "neo-rs level 1\nname \"House\"\ninterior\nstart at 0 0 0\ndoor 3 go 91000 0 at 0 0 -3 size 3 4 1\nevent 4 enter if step \"The mayor's hay\" = 3 do flag 301 on\n";

    fn made() -> Made {
        let levels: Vec<(u32, Edits)> = [(91000, VILLAGE), (91001, FARM), (91002, WOOD), (91003, HOUSE)].iter().map(|(w, t)| (*w, Edits::parse(t).0)).collect();
        let l = Loaded { worlds: vec![91000, 91001, 91002, 91003], campaign: None, names: levels.iter().map(|(w, e)| (*w, e.level.as_ref().map(|l| l.name.clone()).unwrap_or_default())).collect(), levels, game: BTreeMap::new(), waiting: false, notes: None };
        let map = map_of(&l, &|_| None, None);
        Made { map, of: json!([91000, 91001, 91002, 91003]), name: String::new(), solved: None, quest: None, flag: None, waiting: false }
    }

    fn meet(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
    }

    #[test]
    fn the_json_lines_have_the_head_nodes_edges_and_problems_with_their_operations() {
        let m = made();
        let lines = answers(&m);
        let head = &lines[0];
        assert_eq!((head["graph"].clone(), head["worlds"].clone(), head["start"].clone()), (json!([91000, 91001, 91002, 91003]), json!([91000, 91003, 91001, 91002]), json!(91000)));
        assert_eq!(head["problems"], json!(m.map.problems.len()));
        let unset = lines.iter().find(|l| l["problem"] == "unset" && l["node"] == "flag:300").expect("flag 300 unset");
        assert_eq!(unset["ops"], json!([{"world": 91001, "op": "add_action", "id": 4, "action": "flag 300 on"}]));
        assert_eq!(unset["level"], "error");
        // Flag 301 is set in the house and read by nothing: a warning.
        assert!(lines.iter().any(|l| l["problem"] == "unread" && l["node"] == "flag:301" && l["level"] == "warning"));
        // The house is inside the village; the value set on the farm and read in the wood.
        assert!(lines.iter().any(|l| l["node"] == "world:91003" && l["inside"] == 91000));
        assert!(lines.iter().any(|l| l["edge"] == "sets" && l["from"] == "event:91001:5" && l["to"] == "value:coins" && l["label"] == "= 3"));
        assert!(lines.iter().any(|l| l["edge"] == "reads" && l["from"] == "value:coins" && l["to"] == "event:91002:5"));
        let md = markdown(&m, Some("map.png"));
        for want in ["# Quest map: worlds 91000, 91003, 91001, 91002", "![The quest map](map.png)", "### \"The mayor's hay\" (world 91000)", "| flag 300 |", "**Error** (unset)", "`{\"action\":\"flag 300 on\",\"id\":4,\"op\":\"add_action\",\"world\":91001}`"] {
            assert!(md.contains(want), "no {want} in\n{md}");
        }
    }

    #[test]
    fn the_markdown_links_its_picture_from_its_own_folder() {
        assert_eq!(link_from(Path::new("out/report/map.md"), Path::new("out/shots/map.png")), "../shots/map.png");
        assert_eq!(link_from(Path::new("out/map.md"), Path::new("out/map.png")), "map.png");
    }

    #[test]
    fn the_picture_puts_nothing_over_anything_else() {
        let m = made();
        let lay = layout(&m.map);
        // Every node has a box, and no two boxes meet.
        for n in &m.map.nodes {
            assert!(n.kind == Kind::World || lay.boxes.iter().any(|(id, _)| *id == n.id), "no box for {}", n.id);
        }
        for (i, (a, ra)) in lay.boxes.iter().enumerate() {
            for (b, rb) in &lay.boxes[i + 1..] {
                assert!(!meet(*ra, *rb), "{a} {ra:?} meets {b} {rb:?}");
            }
            // Inside the picture, below the title.
            assert!(ra[0] >= 0.0 && ra[2] <= lay.w && ra[1] >= 50.0 && ra[3] <= lay.list_top, "{a} {ra:?} outside");
        }
        // The worlds' boxes don't meet either, and the house is under the village.
        for (i, (a, ra)) in lay.worlds.iter().enumerate() {
            for (b, rb) in &lay.worlds[i + 1..] {
                assert!(!meet(*ra, *rb), "world {a} meets world {b}");
            }
        }
        let at = |w: u32| lay.worlds.iter().find(|(x, _)| *x == w).map(|(_, r)| *r).unwrap();
        assert!(at(91003)[0] == at(91000)[0] && at(91003)[1] > at(91000)[3]);
        // The flags and values sit in the gaps between the worlds' columns, not on a world.
        for (id, d) in &lay.discs {
            assert!(lay.worlds.iter().all(|(_, r)| !(d[0] >= r[0] && d[0] <= r[2] && d[1] >= r[1] && d[1] <= r[3])), "{id} at {d:?} is on a world");
        }
        let (c, _) = picture(&m);
        assert_eq!((c.w, c.h), (lay.w.ceil() as u32, lay.h.ceil() as u32));
        // Narrowed to the flag: only its world.
        let f = Made { map: m.map.narrow(None, Some("300")), flag: Some("300".into()), ..made() };
        assert_eq!(f.map.worlds, vec![91002]);
        let (small, _) = picture(&f);
        assert!(small.w < c.w);
    }
}
