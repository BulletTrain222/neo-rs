//! Changes to look at first (docs/EDITOR-ROADMAP.md part 85; this build's own, for AIs and people, not the game's): a
//! batch of operations (part 67, level_op.rs) kept beside the level as a proposal, `WORLD.proposal.json`, instead of
//! being written into it. The editor shows it over the world (proposal_view.rs) and the person accepts or rejects each
//! change; what is accepted is written as one batch (one undo step in the editor), what is rejected dropped.
//!
//! Each operation of the batch is one change. The batch is tried first as a dry run (part 79's `place_ops`: checked as
//! `world_change` checks it, nothing written), and each change kept as the operations that do exactly what the dry run
//! did: an add with the piece's own lines and id (a placed add's pieces where the placement put them, a ring's each
//! its own add), a placed move or turn as a move and a turn to where it went, a step's or a node's number as it was
//! given. So what is accepted later is what was shown, whichever of the others go in. Which changes need which (a talk
//! on a character another change adds) is `neopets_sim::proposal`'s: accepting one takes what it needs along, and
//! rejecting one takes along what needs it.

use crate::level_editor::{folder, now_secs, path};
use crate::level_tools::shown;
use neopets_sim::level_edit::{Edits, HEADER};
use neopets_sim::level_ops::{self as ops, Op};
use neopets_sim::level_place::Ground;
use neopets_sim::proposal as pr;
use serde_json::{json, Value as J};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A proposal file's format, its first key's value.
pub(crate) const FORMAT: &str = "neo-rs proposal 1";

/// The proposal waiting for world `world`: beside its level file.
pub(crate) fn file(world: u32) -> PathBuf {
    folder().join(format!("{world}.proposal.json"))
}

/// One change of a proposal: one operation as it was asked, and what it does.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Change {
    /// Its number, kept while the others are accepted or rejected.
    pub(crate) n: u32,
    /// What it does, in words.
    pub(crate) what: String,
    /// The operation as it was given.
    pub(crate) asked: J,
    /// The operations that do it (the ones accepting it writes).
    pub(crate) ops: Vec<J>,
    /// The pieces it adds, changes and takes away, and whether it changes the world's settings.
    pub(crate) adds: Vec<u32>,
    pub(crate) changes: Vec<u32>,
    pub(crate) removes: Vec<u32>,
    pub(crate) settings: bool,
    /// The changes it needs (their numbers), and why.
    pub(crate) needs: Vec<(u32, String)>,
    /// Its pieces' lines as they would be.
    pub(crate) lines: String,
}

/// A proposal: its changes in the order they were given.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct Proposal {
    pub(crate) world: u32,
    /// Who made it: mcp, cli or script.
    pub(crate) by: String,
    /// What it is for, in the maker's words.
    pub(crate) about: String,
    /// When (seconds since 1970).
    pub(crate) made: u64,
    pub(crate) allow_disc: bool,
    pub(crate) changes: Vec<Change>,
}

fn ids(v: &J, key: &str) -> Vec<u32> {
    v.get(key).and_then(J::as_array).map(|a| a.iter().filter_map(|x| x.as_u64().and_then(|x| u32::try_from(x).ok())).collect()).unwrap_or_default()
}

impl Change {
    pub(crate) fn to_json(&self) -> J {
        json!({
            "change": self.n,
            "what": self.what,
            "adds": self.adds,
            "changes": self.changes,
            "removes": self.removes,
            "settings": self.settings,
            "needs": self.needs.iter().map(|(n, why)| json!({"change": n, "why": why})).collect::<Vec<_>>(),
            "asked": self.asked,
            "ops": self.ops,
            "lines": self.lines,
        })
    }

    fn from_json(v: &J) -> Option<Change> {
        Some(Change {
            n: u32::try_from(v.get("change")?.as_u64()?).ok()?,
            what: v.get("what").and_then(J::as_str).unwrap_or("").to_string(),
            asked: v.get("asked").cloned().unwrap_or(J::Null),
            ops: v.get("ops")?.as_array()?.clone(),
            adds: ids(v, "adds"),
            changes: ids(v, "changes"),
            removes: ids(v, "removes"),
            settings: v.get("settings").and_then(J::as_bool).unwrap_or(false),
            needs: v
                .get("needs")
                .and_then(J::as_array)
                .map(|a| a.iter().filter_map(|x| Some((u32::try_from(x.get("change")?.as_u64()?).ok()?, x.get("why").and_then(J::as_str).unwrap_or("").to_string()))).collect())
                .unwrap_or_default(),
            lines: v.get("lines").and_then(J::as_str).unwrap_or("").to_string(),
        })
    }

    /// Its mark in the editor's list: `+` it adds, `-` it takes away, `~` it changes (or does more than one).
    pub(crate) fn mark(&self) -> char {
        match (self.adds.is_empty(), self.changes.is_empty() && !self.settings, self.removes.is_empty()) {
            (false, true, true) => '+',
            (true, true, false) => '-',
            _ => '~',
        }
    }
}

impl Proposal {
    pub(crate) fn to_json(&self) -> J {
        json!({
            "proposal": FORMAT,
            "world": self.world,
            "by": self.by,
            "about": self.about,
            "made": self.made,
            "allow_disc": self.allow_disc,
            "changes": self.changes.iter().map(Change::to_json).collect::<Vec<_>>(),
        })
    }

    pub(crate) fn from_json(v: &J) -> Result<Proposal, String> {
        if v.get("proposal").and_then(J::as_str) != Some(FORMAT) {
            return Err(format!("it isn't a proposal (its \"proposal\" isn't \"{FORMAT}\")"));
        }
        let changes = v.get("changes").and_then(J::as_array).ok_or("it has no \"changes\"")?;
        Ok(Proposal {
            world: v.get("world").and_then(J::as_u64).and_then(|w| u32::try_from(w).ok()).unwrap_or(0),
            by: v.get("by").and_then(J::as_str).unwrap_or("").to_string(),
            about: v.get("about").and_then(J::as_str).unwrap_or("").to_string(),
            made: v.get("made").and_then(J::as_u64).unwrap_or(0),
            allow_disc: v.get("allow_disc").and_then(J::as_bool).unwrap_or(false),
            changes: changes.iter().enumerate().map(|(i, c)| Change::from_json(c).ok_or(format!("its change {} can't be read", i + 1))).collect::<Result<_, _>>()?,
        })
    }

    /// The changes' indices each change needs (the ones still in it).
    fn need_indices(&self) -> Vec<Vec<usize>> {
        self.changes.iter().map(|c| c.needs.iter().filter_map(|(n, _)| self.changes.iter().position(|d| d.n == *n)).collect()).collect()
    }

    /// The changes' indices of the numbers asked for (all of them for `Which::All`), or the numbers it hasn't.
    fn pick(&self, which: &Which) -> Result<BTreeSet<usize>, Vec<u32>> {
        match which {
            Which::All => Ok((0..self.changes.len()).collect()),
            Which::Some(ns) => {
                let missing: Vec<u32> = ns.iter().copied().filter(|n| !self.changes.iter().any(|c| c.n == *n)).collect();
                if missing.is_empty() {
                    Ok(self.changes.iter().enumerate().filter(|(_, c)| ns.contains(&c.n)).map(|(i, _)| i).collect())
                } else {
                    Err(missing)
                }
            }
        }
    }

    fn numbers(&self) -> String {
        self.changes.iter().map(|c| c.n.to_string()).collect::<Vec<_>>().join(", ")
    }
}

/// The proposal waiting for world `world` (None: there is none), or why its file can't be read.
pub(crate) fn read(world: u32) -> Result<Option<Proposal>, String> {
    let f = file(world);
    let text = match std::fs::read_to_string(&f) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", shown(&f))),
    };
    let v: J = serde_json::from_str(&text).map_err(|e| format!("{} isn't JSON: {e}", shown(&f)))?;
    Proposal::from_json(&v).map(Some).map_err(|e| format!("{}: {e}", shown(&f)))
}

/// The proposal written, or its file taken away when it has no changes left.
fn store(p: &Proposal) -> Result<(), String> {
    let f = file(p.world);
    if p.changes.is_empty() {
        return match std::fs::remove_file(&f) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", shown(&f))),
            _ => Ok(()),
        };
    }
    let text = serde_json::to_string_pretty(&p.to_json()).map_err(|e| e.to_string())?;
    crate::level_op::write(&f, &format!("{text}\n")).map_err(|e| format!("{}: {e}", shown(&f)))
}

/// Which changes a command is about.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Which {
    All,
    Some(Vec<u32>),
}

impl Which {
    /// `all`, or the changes' numbers.
    pub(crate) fn of(words: &[&str]) -> Result<Which, String> {
        match words {
            [] => Err("say which changes: their numbers, or all".into()),
            ["all"] => Ok(Which::All),
            _ => words.iter().map(|w| w.trim_matches(',').parse::<u32>().map_err(|_| format!("\"{w}\" isn't a change's number"))).collect::<Result<Vec<_>, _>>().map(Which::Some),
        }
    }
}

fn error(error: impl Into<String>, fix: impl Into<String>) -> J {
    json!({"error": error.into(), "fix": fix.into()})
}

/// A proposal that must be there, or the answer that says it isn't.
fn waiting(world: u32) -> Result<Proposal, Vec<J>> {
    match read(world) {
        Ok(Some(p)) => Ok(p),
        Ok(None) => Err(vec![error(format!("world {world} has no proposal waiting"), "make one with world_propose (or world_change with \"propose\": true), --level-op WORLD FILE --propose, or a script's propose")]),
        Err(e) => Err(vec![error(e, format!("clear it (--level-proposal {world} clear, proposal_clear) and propose again"))]),
    }
}

/// The operations that do what operation `o` did in the dry run, its answer `a`: an add as its pieces' lines with
/// their ids, a step or a node with its number, a placed move or turn as a move and a turn to where it went.
fn concrete(o: &J, a: &J) -> Vec<J> {
    let name = o.get("op").and_then(J::as_str).unwrap_or("");
    let mut plain = o.clone();
    if let Some(m) = plain.as_object_mut() {
        for k in ["place", "world", "allow_disc"] {
            m.remove(k);
        }
    }
    let placed: Vec<J> = a.get("placed").and_then(J::as_array).cloned().unwrap_or_default();
    // The pieces' lines as the dry run wrote them, read back.
    let after = Edits::parse(&format!("{HEADER}\n{}", a.get("line").and_then(J::as_str).unwrap_or(""))).0;
    match name {
        "add" | "add_quest" | "add_event" => {
            let mut made = ids(a, "ids");
            if made.is_empty() {
                made.extend(a.get("id").and_then(J::as_u64).and_then(|x| u32::try_from(x).ok()));
            }
            made.iter()
                .map(|&id| match ops::piece_block(&after, id) {
                    b if b.is_empty() => {
                        let mut p = plain.clone();
                        p["id"] = json!(id);
                        p
                    }
                    b => json!({"op": "add", "line": b}),
                })
                .collect()
        }
        "add_step" => {
            plain["step"] = a["step"].clone();
            vec![plain]
        }
        "add_node" => {
            plain["node"] = a["node"].clone();
            vec![plain]
        }
        "move" | "turn" if o.get("place").is_some_and(|p| !p.is_null()) && !placed.is_empty() => {
            let id = placed[0]["id"].clone();
            let (at, turn) = match id.as_u64().and_then(|i| after.pieces.get(&(i as u32))) {
                Some(p) => (json!(p.place().at), json!(p.place().turn)),
                None => (placed[0]["at"].clone(), placed[0]["turn"].clone()),
            };
            let mut v = Vec::new();
            if name == "move" {
                v.push(json!({"op": "move", "id": id, "to": at}));
            }
            v.push(json!({"op": "turn", "id": id, "to": turn}));
            v
        }
        _ => vec![plain],
    }
}

/// `[x, y, z]` as words.
fn xyz(v: [f32; 3]) -> String {
    v.iter().map(|x| format!("{}", (x * 100.0).round() / 100.0)).collect::<Vec<_>>().join(" ")
}

/// What a change does, in words, from its operation and the level before and after it.
fn what(o: &J, before: &Edits, after: &Edits, e: &pr::Effect) -> String {
    let name = o.get("op").and_then(J::as_str).unwrap_or("");
    let id = o.get("id").and_then(J::as_u64).and_then(|x| u32::try_from(x).ok());
    let said = |id: Option<u32>| id.map_or("a piece".to_string(), |id| if before.pieces.contains_key(&id) || before.groups.contains_key(&id) { pr::piece_said(before, id) } else { pr::piece_said(after, id) });
    // A piece in words; an event with what it waits for (`event 11 (talk 10 once)`).
    let one = |e: &Edits, i: u32| match e.pieces.get(&i) {
        Some(neopets_sim::level_edit::Piece::Event(_)) => {
            let block = ops::piece_block(e, i);
            let line = block.lines().next().unwrap_or("");
            let rest = line.strip_prefix(&format!("event {i} ")).unwrap_or("");
            let trigger = rest.split(" do ").next().unwrap_or("").split(" if ").next().unwrap_or("").trim();
            if trigger.is_empty() { pr::piece_said(e, i) } else { format!("{} ({trigger})", pr::piece_said(e, i)) }
        }
        _ => pr::piece_said(e, i),
    };
    let list = |v: &[u32], e: &Edits| v.iter().map(|&i| one(e, i)).collect::<Vec<_>>().join(", ");
    let short = |v: &J| {
        let s = match v {
            J::String(s) => s.clone(),
            J::Array(a) => a.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string)).collect::<Vec<_>>().join(" "),
            v => v.to_string(),
        };
        if s.chars().count() > 40 { format!("{}...", s.chars().take(40).collect::<String>()) } else { s }
    };
    match name {
        "add" | "add_quest" | "add_event" if !e.added.is_empty() => format!("add {}", list(&e.added, after)),
        "move" => match id.and_then(|i| after.pieces.get(&i)) {
            Some(p) => format!("move {} to {}", said(id), xyz(p.place().at)),
            None => format!("move {}", said(id)),
        },
        "turn" => match id.and_then(|i| after.pieces.get(&i)) {
            Some(p) => format!("turn {} to {}", said(id), xyz(p.place().turn)),
            None => format!("turn {}", said(id)),
        },
        "delete" => {
            let others: Vec<u32> = e.removed.iter().copied().filter(|r| Some(*r) != id).collect();
            if others.is_empty() { format!("delete {}", said(id)) } else { format!("delete {} (and {})", said(id), list(&others, before)) }
        }
        "set" => {
            let field = o.get("field").and_then(J::as_str).map(str::to_string).or_else(|| o.as_object().and_then(|m| m.keys().find(|k| !matches!(k.as_str(), "op" | "id" | "step" | "node" | "allow_disc" | "world" | "value")).cloned())).unwrap_or_default();
            let value = o.get("value").or_else(|| o.get(&field)).map_or(String::new(), |v| format!(" {}", short(v)));
            match (id, o.get("step").and_then(J::as_u64), o.get("node").and_then(J::as_u64)) {
                (None, ..) => format!("set the world's {field}{value}"),
                (Some(_), Some(s), _) => format!("set step {s} of {}: {field}{value}", said(id)),
                (Some(_), _, Some(n)) => format!("set node {n} of {}: {field}{value}", said(id)),
                _ => format!("set {} {field}{value}", said(id)),
            }
        }
        "rename" => match o.get("name").and_then(J::as_str) {
            Some(n) => format!("name {} \"{n}\"", said(id)),
            None => format!("take {}'s name away", said(id)),
        },
        "add_action" => format!("add an action to {}", said(id)),
        "add_step" => format!("add a step to {}", said(id)),
        "add_node" => format!("add a node to {}", said(id)),
        _ => format!("{name} {}", list(&e.added.iter().chain(&e.changed).chain(&e.removed).copied().collect::<Vec<_>>(), after)),
    }
}

/// A batch of operations (`world_change`'s `input`) on world `world` kept as a proposal instead of written: tried as a
/// dry run (`ground`: the world's, else it is loaded when an operation is placed by relation), each operation one
/// change. The answers: each operation's as `world_change`'s (each "written": false) with its change's number, words,
/// pieces, needs and operations; then the summary, with "proposed": true, the proposal's file, how many changes it has
/// and how many the proposal it replaced had, and (`link`) whether an editor open on the world through the live link
/// shows it now (null: no live link). A batch that wouldn't go in isn't kept: its answers say why.
pub(crate) fn propose(world: u32, input: &J, mut ground: Option<&mut dyn Ground>, by: &str, about: Option<&str>, link: bool) -> Vec<J> {
    let level = path(world);
    for _ in 0..3 {
        let text = std::fs::read_to_string(&level).unwrap_or_default();
        let mut answers = crate::level_op::place_ops(world, input, ground.as_mut().map(|g| &mut **g as &mut dyn Ground));
        let Some(mut summary) = answers.pop() else { return answers };
        if let Some(m) = summary.as_object_mut() {
            m.remove("dry");
            m.insert("proposed".into(), json!(false));
        }
        if summary["ok"] != json!(true) {
            answers.push(summary);
            return answers;
        }
        // Written by another program meanwhile: tried again on what it wrote.
        if std::fs::read_to_string(&level).unwrap_or_default() != text {
            continue;
        }
        let Ok((list, allow_disc)) = crate::level_op::split(input) else { return refused(summary, "the operations can't be read", "send them as world_change takes them") };
        let made: Vec<Vec<J>> = list.iter().zip(&answers).map(|(o, a)| concrete(o, a)).collect();
        let mut lists: Vec<Vec<Op>> = Vec::new();
        for (i, m) in made.iter().enumerate() {
            match m.iter().map(crate::level_op::to_op).collect::<Result<Vec<_>, _>>() {
                Ok(v) => lists.push(v.into_iter().map(|(_, op)| op).collect()),
                Err((e, fix)) => return refused(summary, format!("operation {i} can't be kept as a change: {e}"), fix),
            }
        }
        let user = crate::play::quests::is_user_world(world);
        let more = crate::level_tools::kept_catalog_check();
        let check = |t: &str, e: &Edits| more.as_ref().map_or_else(Vec::new, |f| f(t, e, world));
        let steps = match pr::steps(&text, world, user, &lists, &check) {
            Ok(s) => s,
            Err((i, f)) => return refused(summary, format!("operation {i} can't be kept as a change: {}", f.error), f.fix),
        };
        let needs = pr::needs(&steps, world);
        let changes: Vec<Change> = steps
            .iter()
            .enumerate()
            .map(|(i, (b, a))| {
                let e = pr::effect(b, a);
                Change {
                    n: i as u32 + 1,
                    what: what(&list[i], b, a, &e),
                    asked: list[i].clone(),
                    ops: made[i].clone(),
                    needs: needs[i].iter().map(|n| (n.on as u32 + 1, n.why.words(n.on as u32 + 1))).collect(),
                    lines: answers[i].get("line").and_then(J::as_str).unwrap_or("").to_string(),
                    adds: e.added,
                    changes: e.changed,
                    removes: e.removed,
                    settings: e.world,
                }
            })
            .collect();
        let replaced = read(world).ok().flatten().map_or(0, |p| p.changes.len());
        let p = Proposal { world, by: by.to_string(), about: about.unwrap_or("").to_string(), made: now_secs(), allow_disc, changes };
        if let Err(e) = store(&p) {
            return refused(summary, format!("the proposal couldn't be kept: {e}"), "check the levels folder");
        }
        let seen = if link { show_now(world) } else { J::Null };
        for (a, c) in answers.iter_mut().zip(&p.changes) {
            let cj = c.to_json();
            for k in ["change", "what", "adds", "changes", "removes", "settings", "needs", "ops"] {
                a[k] = cj[k].clone();
            }
        }
        summary["proposed"] = json!(true);
        summary["proposal"] = json!(shown(&file(world)));
        summary["changes"] = json!(p.changes.len());
        summary["replaced"] = json!(replaced);
        summary["shown"] = seen;
        answers.push(summary);
        return answers;
    }
    vec![error("the level file kept changing while the proposal was made (another program writing it)", "propose again once the other program is done")]
}

/// A proposal that couldn't be kept: why, then the batch's summary, not ok.
fn refused(mut summary: J, e: impl Into<String>, fix: impl Into<String>) -> Vec<J> {
    summary["ok"] = json!(false);
    vec![error(e, fix), summary]
}

/// Whether an editor open on world `world` shows its proposal now (told through the live link, part 70): null when
/// the live link isn't on.
fn show_now(world: u32) -> J {
    if !crate::level_editor::live_link::file().exists() {
        return J::Null;
    }
    match crate::level_editor::live_link::call(&json!({"do": "proposal"}), std::time::Duration::from_secs(5)) {
        Ok(v) if v.get("world").and_then(J::as_u64) == Some(u64::from(world)) => v.get("shown").cloned().unwrap_or(json!(false)),
        Ok(_) => json!(false),
        Err(_) => J::Null,
    }
}

/// The proposal waiting for world `world`: a line about it (`{"world", "proposal": its file, "by", "about", "made",
/// "changes": how many}`), then each change (`Change::to_json`). With none, `{"world", "proposal": null, "changes":
/// 0}`.
pub(crate) fn read_answers(world: u32) -> Vec<J> {
    match read(world) {
        Ok(None) => vec![json!({"world": world, "proposal": null, "changes": 0})],
        Ok(Some(p)) => {
            let mut out = vec![json!({"world": world, "proposal": shown(&file(world)), "by": p.by, "about": p.about, "made": p.made, "changes": p.changes.len()})];
            out.extend(p.changes.iter().map(Change::to_json));
            out
        }
        Err(e) => vec![error(e, format!("clear it (--level-proposal {world} clear, proposal_clear) and propose again"))],
    }
}

/// Changes of world `world`'s proposal accepted: they and the changes they need, written into the level as one batch
/// (`level_op::apply_ops`: checked, a version kept first, an open editor's one undo step), then taken out of the
/// proposal (its file taken away when none is left). `{"world", "accepted", "with" (the ones taken along), "written",
/// "file", "version", "warnings", "left", "proposal"}`; when they can't go in now (the level changed since), why, with
/// the change's number, and nothing written.
pub(crate) fn accept(world: u32, which: &Which) -> Vec<J> {
    let mut p = match waiting(world) {
        Ok(p) => p,
        Err(a) => return a,
    };
    let chosen = match p.pick(which) {
        Ok(c) => c,
        Err(missing) => return vec![error(format!("the proposal has no change {}", missing.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), format!("its changes are {} (proposal_read lists them)", p.numbers()))],
    };
    let open: BTreeSet<usize> = (0..p.changes.len()).collect();
    let set = pr::with_needs(&p.need_indices(), &open, &chosen);
    let mut list = Vec::new();
    let mut owner = Vec::new();
    for &i in &set {
        for o in &p.changes[i].ops {
            list.push(o.clone());
            owner.push(i);
        }
    }
    let answers = crate::level_op::apply_ops(world, &json!({"ops": list, "allow_disc": p.allow_disc}));
    let summary = answers.last().cloned().unwrap_or(J::Null);
    if summary["ok"] != json!(true) {
        let failed = answers.iter().find(|a| a.get("error").and_then(J::as_str).is_some_and(|e| !e.starts_with("not tried")));
        let (e, fix) = failed.map_or(("it was refused".to_string(), String::new()), |a| (a["error"].as_str().unwrap_or("").to_string(), a["fix"].as_str().unwrap_or("").to_string()));
        let n = failed.and_then(|a| a.get("op")).and_then(J::as_u64).and_then(|k| owner.get(k as usize)).map(|&i| p.changes[i].n);
        return vec![match n {
            Some(n) => json!({"error": format!("change {n} can't go in now: {e}"), "fix": format!("{fix}; or reject change {n}"), "change": n}),
            None => error(format!("the changes can't go in now: {e}"), fix),
        }];
    }
    let numbers = |s: &BTreeSet<usize>| s.iter().map(|&i| p.changes[i].n).collect::<Vec<u32>>();
    let (accepted, with) = (numbers(&chosen), numbers(&set.difference(&chosen).copied().collect()));
    let gone = numbers(&set);
    let warnings: Vec<J> = answers.iter().filter_map(|a| a.get("warnings").and_then(J::as_array)).flatten().cloned().collect();
    p.changes = p.changes.into_iter().enumerate().filter(|(i, _)| !set.contains(i)).map(|(_, c)| c).collect();
    for c in &mut p.changes {
        c.needs.retain(|(n, _)| !gone.contains(n));
    }
    let kept = store(&p);
    let mut out = vec![json!({
        "world": world,
        "accepted": accepted,
        "with": with,
        "written": summary["written"],
        "file": summary["file"],
        "version": summary.get("version").cloned().unwrap_or(J::Null),
        "warnings": warnings,
        "left": p.changes.len(),
        "proposal": if p.changes.is_empty() { J::Null } else { json!(shown(&file(world))) },
    })];
    if let Err(e) = kept {
        out.push(error(format!("the changes went in, but the proposal couldn't be kept without them: {e}"), format!("clear it (--level-proposal {world} clear)")));
    }
    out
}

/// Changes of world `world`'s proposal rejected: they and the changes that need them dropped (its file taken away when
/// none is left), nothing written into the level. `{"world", "rejected", "with", "left", "proposal"}`.
pub(crate) fn reject(world: u32, which: &Which) -> Vec<J> {
    let mut p = match waiting(world) {
        Ok(p) => p,
        Err(a) => return a,
    };
    let chosen = match p.pick(which) {
        Ok(c) => c,
        Err(missing) => return vec![error(format!("the proposal has no change {}", missing.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), format!("its changes are {} (proposal_read lists them)", p.numbers()))],
    };
    let open: BTreeSet<usize> = (0..p.changes.len()).collect();
    let set = pr::with_needers(&p.need_indices(), &open, &chosen);
    let numbers = |s: &BTreeSet<usize>| s.iter().map(|&i| p.changes[i].n).collect::<Vec<u32>>();
    let (rejected, with) = (numbers(&chosen), numbers(&set.difference(&chosen).copied().collect()));
    p.changes = p.changes.into_iter().enumerate().filter(|(i, _)| !set.contains(i)).map(|(_, c)| c).collect();
    if let Err(e) = store(&p) {
        return vec![error(format!("the proposal couldn't be kept: {e}"), "check the levels folder")];
    }
    vec![json!({"world": world, "rejected": rejected, "with": with, "left": p.changes.len(), "proposal": if p.changes.is_empty() { J::Null } else { json!(shown(&file(world))) }})]
}

/// World `world`'s proposal dropped whole: `{"world", "cleared": how many changes it had}`.
pub(crate) fn clear(world: u32) -> Vec<J> {
    let n = read(world).ok().flatten().map_or(0, |p| p.changes.len());
    match std::fs::remove_file(file(world)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => vec![error(format!("{}: {e}", shown(&file(world))), "try again (another program may hold the file)")],
        _ => vec![json!({"world": world, "cleared": n})],
    }
}

/// The words after a world's number (`--level-proposal`) or a script's `proposal`: nothing or `read`, `accept N...|all`,
/// `reject N...|all`, `clear`.
pub(crate) fn command_words(world: u32, words: &[&str]) -> Vec<J> {
    let usage = "read, accept N...|all, reject N...|all, or clear";
    match words {
        [] | ["read"] => read_answers(world),
        ["clear"] => clear(world),
        ["accept" | "reject", rest @ ..] => match Which::of(rest) {
            Ok(w) if words[0] == "accept" => accept(world, &w),
            Ok(w) => reject(world, &w),
            Err(e) => vec![error(e, format!("{} N... (the changes' numbers, as proposal read lists them) or all", words[0]))],
        },
        _ => vec![error(format!("\"{}\" isn't a proposal command", words.join(" ")), usage)],
    }
}

/// `--level-proposal WORLD [read | accept N...|all | reject N...|all | clear]`: the proposal waiting for a world read,
/// changes of it accepted (written into the level) or rejected, or all of it dropped; JSON lines. Exit code 0 when it
/// was done, 1 when it was refused, 2 when the command can't be read.
pub(crate) fn command(rest: &[String]) -> i32 {
    use std::io::Write as _;
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{v}");
    };
    let Some(world) = rest.first().and_then(|w| w.parse::<u32>().ok()) else {
        say(&error("--level-proposal needs a world's number", "--level-proposal WORLD [read | accept N...|all | reject N...|all | clear]"));
        return 2;
    };
    let words: Vec<&str> = rest[1..].iter().map(String::as_str).collect();
    let answers = command_words(world, &words);
    for a in &answers {
        say(a);
    }
    i32::from(answers.iter().any(|a| a.get("error").is_some()))
}

/// A level script's `propose {JSON}` (world_change's operations, on the world being edited or the one named as
/// "world"): kept as a proposal; its answers, each a line of JSON. Placed operations read the ground of the world being
/// played.
pub(crate) fn script_propose(text: &str, play: &crate::play::Play) -> Vec<String> {
    let answers = match serde_json::from_str::<J>(text) {
        Ok(v) => {
            let world = v.get("world").and_then(J::as_u64).and_then(|w| u32::try_from(w).ok()).unwrap_or(play.edit_pack());
            let about = v.get("about").and_then(J::as_str).map(str::to_string);
            crate::level_op::live_ground(play, world, |g| propose(world, &v, g, "script", about.as_deref(), false))
        }
        Err(e) => vec![error(format!("the operations aren't JSON: {e}"), "write propose then one operation object, or a list of them, or {\"ops\": [...], \"about\": \"...\"}, as JSON, on one line")],
    };
    answers.iter().map(J::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proposal_reads_back_as_it_was_written() {
        let c = Change {
            n: 2,
            what: "add event 8".into(),
            asked: json!({"op": "add_event", "line": "event _ talk 7 do say \"Lucy\" \"Hi\""}),
            ops: vec![json!({"op": "add", "line": "event 8 talk 7 do say \"Lucy\" \"Hi\""})],
            adds: vec![8],
            changes: vec![],
            removes: vec![],
            settings: false,
            needs: vec![(1, "it names piece 7, which change 1 adds".into())],
            lines: "event 8 talk 7 do say \"Lucy\" \"Hi\"".into(),
        };
        let p = Proposal { world: 91000, by: "cli".into(), about: "a friend".into(), made: 5, allow_disc: false, changes: vec![c.clone()] };
        assert_eq!(Proposal::from_json(&p.to_json()), Ok(p.clone()));
        assert_eq!(c.mark(), '+');
        assert!(Proposal::from_json(&json!({"proposal": "something else"})).is_err());
        assert_eq!(p.pick(&Which::Some(vec![2])), Ok(BTreeSet::from([0])));
        assert_eq!(p.pick(&Which::Some(vec![1, 2])), Err(vec![1]));
        assert_eq!(Which::of(&["1", "3"]), Ok(Which::Some(vec![1, 3])));
        assert_eq!(Which::of(&["all"]), Ok(Which::All));
        assert!(Which::of(&["x"]).is_err());
    }

    #[test]
    fn a_change_is_kept_as_what_the_dry_run_did() {
        // An add: its piece's lines with its id.
        let o = json!({"op": "add", "kind": "character", "character": [910, 3], "at": [4, 0, 4], "name": "Lucy"});
        let a = json!({"ok": true, "op": "add", "id": 7, "line": "add 7 character 910 3 at 4 0 4\nname 7 \"Lucy\"", "written": false});
        assert_eq!(concrete(&o, &a), vec![json!({"op": "add", "line": "add 7 character 910 3 at 4 0 4\nname 7 \"Lucy\""})]);
        // A ring: each piece its own add.
        let o = json!({"op": "add", "line": "lamp _ at 0 0 0", "place": {"ring": 2, "round": [0, 0, 0], "radius": 3}});
        let a = json!({"ok": true, "op": "add", "id": 9, "ids": [9, 10], "line": "lamp 9 at 0 0 3\nlamp 10 at 0 0 -3", "placed": [{"id": 9, "at": [0, 0, 3], "turn": [0, 0, 0]}, {"id": 10, "at": [0, 0, -3], "turn": [0, 0, 0]}]});
        let made = concrete(&o, &a);
        assert_eq!(made.len(), 2);
        assert!(made[1]["line"].as_str().unwrap().starts_with("lamp 10 at 0 0 -3"), "{made:?}");
        // A placed move: to where it went, and turned as it was turned.
        let o = json!({"op": "move", "id": 2, "place": {"near": 5, "side": "front"}});
        let a = json!({"ok": true, "op": "move", "id": 2, "line": "solid 2 box at 1 0 2 turn 90 0 0 size 2 2 2", "placed": [{"id": 2, "at": [1, 0, 2], "turn": [90, 0, 0]}]});
        assert_eq!(concrete(&o, &a), vec![json!({"op": "move", "id": 2, "to": [1.0, 0.0, 2.0]}), json!({"op": "turn", "id": 2, "to": [90.0, 0.0, 0.0]})]);
        // A node with its number; anything else as it was asked.
        let o = json!({"op": "add_node", "id": 4, "speaker": "Lucy", "text": "Hi"});
        assert_eq!(concrete(&o, &json!({"ok": true, "node": 3}))[0]["node"], 3);
        let o = json!({"op": "set", "id": 2, "field": "size", "value": [3, 3, 3], "world": 91000});
        assert_eq!(concrete(&o, &json!({"ok": true})), vec![json!({"op": "set", "id": 2, "field": "size", "value": [3, 3, 3]})]);
    }
}
