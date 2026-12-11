//! Tests kept with a world (docs/EDITOR-ROADMAP.md part 78; this build's own, for AIs and people who change a world and
//! want to know they broke nothing): a world keeps its tests in a file beside its level file (the levels folder's
//! `91003.tests.txt` for world 91003), and `--level-test WORLD`, the MCP server's `world_test` and the editor's File >
//! Run this world's tests run them, each answered pass or fail with what happened.
//!
//! The file: its first line `neo-rs tests 1`, then a test a line (blank lines and `#` lines are skipped), each what to
//! run, `=>`, and what should come of it, with a name in quotes and a colon first if wanted (`"the gate": script ...`):
//!
//! - `playtest GOAL... [give ID...] [ticks N] [solve] => reached [within SECONDS] | not reached | stuck [WHY]`: the
//!   player bot (part 75, `level_tools::playtest_with`) toward the goals, headless, with no pictures.
//! - `solve [most N] => finished | not finished | quest NAME done|not done|started|not started | finding KIND |
//!   no finding KIND | no findings`: the solver (part 73).
//! - `script STEP; STEP; ... => TEST [and TEST...]`: the game run hidden with the world open in the editor, the steps
//!   (the script commands, `play` first to play it), then the level's tests looked at in the game as it is then (the
//!   script command `holds`).
//! - `check => no errors | no warnings`: `--level-check`.
//! - `reach => everything | ID... | not ID... | no traps`: where the hero can go (part 74, `--level-reach`): every
//!   piece he has to get to is got to, these pieces are (or aren't), or nothing traps him.

use crate::level_editor::path;
use crate::level_report::Reach;
use crate::level_tools::{self as lt, Catalog};
use neopets_sim::level_edit::{self as le, Edits, Piece, Test};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

/// The tests file's first line.
pub(crate) const HEADER: &str = "neo-rs tests 1";

/// Why the player bot gets stuck (part 75's `stuck` words), for `stuck WHY`.
const STUCK: &[&str] = &["no route", "blocked", "same spot", "nothing to do", "dead", "no progress", "out of time"];
/// The kinds of the solver's findings (part 73), for `finding KIND`.
const FINDINGS: &[&str] = &["step", "start", "lock", "flag", "item", "shop", "way", "bound"];
/// The most a script test's run takes before it is stopped.
const SCRIPT_SECONDS: u64 = 300;

/// World `pack`'s tests file: beside its level file.
pub(crate) fn file(pack: u32) -> PathBuf {
    path(pack).with_extension("tests.txt")
}

/// One test of the file: its line, its name, its words, and what it runs and expects.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WorldTest {
    pub(crate) line: usize,
    pub(crate) name: Option<String>,
    /// The line as written (without its name), and its words after `=>`.
    pub(crate) text: String,
    pub(crate) expect: String,
    pub(crate) kind: Kind,
}

/// What a test runs, and what should come of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    /// The player bot toward `goals` (their words, as `--level-playtest` takes them), from the kit and `give`, for at
    /// most `ticks`, following the solver's way with `solve`.
    Playtest { goals: Vec<String>, give: Vec<u16>, ticks: u64, solve: bool, expect: Bot },
    /// The solver, looking at `most` states at most.
    Solve { most: usize, expect: Solved },
    /// A play script's steps, then the level's tests looked at.
    Script { steps: Vec<String>, tests: Vec<Test> },
    /// `--level-check`.
    Check(Checks),
    /// Where the hero can go (part 74).
    Reach(Reaches),
}

impl Kind {
    pub(crate) fn word(&self) -> &'static str {
        match self {
            Kind::Playtest { .. } => "playtest",
            Kind::Solve { .. } => "solve",
            Kind::Script { .. } => "script",
            Kind::Check(_) => "check",
            Kind::Reach(_) => "reach",
        }
    }
}

/// What should come of the player bot's run.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Bot {
    /// Every goal reached (the last by these seconds of game time).
    Reached(Option<f32>),
    NotReached,
    /// Not every goal reached, and (if given) stuck for this reason at least once.
    Stuck(Option<&'static str>),
}

/// What the solver should answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Solved {
    /// The world's quests can be finished (or can't).
    Finished(bool),
    /// A quest can be finished (`done`) or started (not `done`), or not (`is`).
    Quest { name: String, done: bool, is: bool },
    /// A finding of this kind is there (or isn't).
    Finding { kind: &'static str, is: bool },
    NoFindings,
}

/// What the check should find.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Checks {
    NoErrors,
    NoWarnings,
}

/// What the map of where the hero can go should say.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Reaches {
    /// He gets to every piece he has to get to.
    Everything,
    /// He gets to each of these pieces (or, not `is`, to none of them).
    Pieces { ids: Vec<u32>, is: bool },
    /// No place traps him.
    NoTraps,
}

/// A line of the file that can't be read: its line, its words, what is wrong and how to write it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Unread {
    pub(crate) line: usize,
    pub(crate) text: String,
    pub(crate) error: String,
    pub(crate) fix: String,
}

/// A tests file read: its tests, and the lines that can't be read.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tests {
    pub(crate) tests: Vec<WorldTest>,
    pub(crate) unread: Vec<Unread>,
}

/// What a wrong line says: (what is wrong, how to write it).
type Wrong = (String, String);

fn wrong(e: impl Into<String>, fix: impl Into<String>) -> Wrong {
    (e.into(), fix.into())
}

/// The forms of a test, for the fixes.
const FORMS: &str = "playtest GOAL... [give ID...] [ticks N] [solve] => reached [within SECONDS] | not reached | stuck [WHY]; solve [most N] => finished | not finished | quest NAME done | finding KIND | no findings; script STEP; STEP => TEST [and TEST]; check => no errors | no warnings; reach => everything | ID... | not ID... | no traps";

/// A tests file's text read (`neo-rs tests 1` first).
pub(crate) fn parse(text: &str) -> Tests {
    let mut out = Tests::default();
    let mut header = false;
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let t = raw.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if !header {
            header = true;
            if t == HEADER {
                continue;
            }
            out.unread.push(Unread { line, text: t.to_string(), error: format!("the first line isn't `{HEADER}`"), fix: format!("put `{HEADER}` on the file's first line") });
            if t.starts_with("neo-rs ") {
                continue;
            }
        }
        match read_test(line, t) {
            Ok(test) => out.tests.push(test),
            Err((error, fix)) => out.unread.push(Unread { line, text: t.to_string(), error, fix }),
        }
    }
    if !header {
        out.unread.push(Unread { line: 1, text: String::new(), error: "the file is empty".into(), fix: format!("write `{HEADER}`, then a test a line: {FORMS}") });
    }
    out
}

/// One test's line read.
fn read_test(line: usize, t: &str) -> Result<WorldTest, Wrong> {
    // A name in quotes, then a colon.
    let (name, rest) = match t.strip_prefix('"') {
        Some(r) => {
            let end = r.find('"').ok_or_else(|| wrong("the name's quotes aren't closed", "write the name in quotes, then a colon: \"the gate opens\": script ..."))?;
            let after = r[end + 1..].trim_start();
            let Some(after) = after.strip_prefix(':') else {
                return Err(wrong("a name in quotes is followed by a colon", "\"the gate opens\": script play; wait 2 => flag 300 on"));
            };
            (Some(r[..end].to_string()), after.trim())
        }
        None => (None, t),
    };
    let Some((run, expect)) = split_arrow(rest) else {
        return Err(wrong("a test is what to run, then `=>`, then what should come of it", FORMS));
    };
    let (run, expect) = (run.trim(), expect.trim());
    if expect.is_empty() {
        return Err(wrong("nothing after `=>` says what should come of it", FORMS));
    }
    let ewords = words(expect).map_err(|e| wrong(e, "close the quotes"))?;
    let words = words(run).map_err(|e| wrong(e, "close the quotes"))?;
    // (A first word in quotes is no kind's.)
    let kind = match words.first().map(|(w, q)| if *q { "\"" } else { w.as_str() }) {
        Some("playtest") => read_playtest(&words[1..], &ewords)?,
        Some("solve") => read_solve(&words[1..], &ewords)?,
        Some("script") => read_script(run["script".len()..].trim(), expect)?,
        Some("check") if words.len() == 1 => Kind::Check(match lower(&ewords).as_str() {
            "no errors" => Checks::NoErrors,
            "no warnings" => Checks::NoWarnings,
            _ => return Err(wrong(format!("a check test expects `no errors` or `no warnings`, not `{expect}`"), "check => no errors")),
        }),
        Some("check") => return Err(wrong("`check` takes nothing more before `=>`", "check => no errors")),
        Some("reach") if words.len() == 1 => Kind::Reach(read_reach(&ewords)?),
        Some("reach") => return Err(wrong("`reach` takes nothing more before `=>`", "reach => everything")),
        Some(w) => return Err(wrong(format!("`{w}` isn't a kind of test (playtest, solve, script, check or reach)"), FORMS)),
        None => return Err(wrong("nothing before `=>` says what to run", FORMS)),
    };
    Ok(WorldTest { line, name, text: rest.to_string(), expect: expect.to_string(), kind })
}

/// The words of a test's expectation, unquoted and lowercase, one space between them (a quoted word as it is).
fn lower(w: &[(String, bool)]) -> String {
    w.iter().map(|(w, q)| if *q { w.clone() } else { w.to_ascii_lowercase() }).collect::<Vec<_>>().join(" ")
}

/// A line's words, each with whether it was in quotes (a quoted one is one word without its quotes; `\"` in it is a
/// quote).
fn words(s: &str) -> Result<Vec<(String, bool)>, String> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        if c == '"' {
            chars.next();
            let mut w = String::new();
            loop {
                match chars.next() {
                    None => return Err("a quote isn't closed".into()),
                    Some('\\') if chars.peek() == Some(&'"') => {
                        chars.next();
                        w.push('"');
                    }
                    Some('"') => break,
                    Some(ch) => w.push(ch),
                }
            }
            out.push((w, true));
        } else {
            let mut w = String::new();
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() {
                    break;
                }
                w.push(ch);
                chars.next();
            }
            out.push((w, false));
        }
    }
    Ok(out)
}

/// The text before and after the last `=>` outside quotes.
fn split_arrow(s: &str) -> Option<(&str, &str)> {
    let mut at = None;
    let mut quoted = false;
    let b = s.as_bytes();
    let mut k = 0;
    while k < b.len() {
        match b[k] {
            b'\\' if quoted => k += 1,
            b'"' => quoted = !quoted,
            b'=' if !quoted && b.get(k + 1) == Some(&b'>') => at = Some(k),
            _ => {}
        }
        k += 1;
    }
    at.map(|k| (&s[..k], &s[k + 2..]))
}

/// A script's steps: its text cut at each `;` outside quotes.
fn split_steps(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut step, mut quoted, mut escaped) = (String::new(), false, false);
    for c in s.chars() {
        match c {
            _ if escaped => {
                escaped = false;
                step.push(c);
            }
            '\\' if quoted => {
                escaped = true;
                step.push(c);
            }
            '"' => {
                quoted = !quoted;
                step.push(c);
            }
            ';' if !quoted => out.push(std::mem::take(&mut step)),
            _ => step.push(c),
        }
    }
    out.push(step);
    out.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

fn read_playtest(w: &[(String, bool)], expect: &[(String, bool)]) -> Result<Kind, Wrong> {
    let fix = "playtest quest \"The broken sword\" give 98 ticks 18000 => reached within 300";
    let (mut goals, mut give, mut ticks, mut solve) = (Vec::new(), Vec::new(), lt::PLAYTEST_TICKS, false);
    let mut k = 0;
    while k < w.len() {
        let (word, quoted) = (&w[k].0, w[k].1);
        k += 1;
        match word.to_ascii_lowercase().as_str() {
            "give" if !quoted => {
                let first = k;
                while let Some(n) = w.get(k).filter(|x| !x.1).and_then(|x| x.0.parse::<u16>().ok()) {
                    give.push(n);
                    k += 1;
                }
                if k == first {
                    return Err(wrong("`give` wants items' numbers", fix));
                }
            }
            "ticks" if !quoted => {
                ticks = w.get(k).and_then(|x| x.0.parse::<u64>().ok()).filter(|n| *n >= 60).ok_or_else(|| wrong("`ticks` wants a number of ticks, 60 or more (60 a second)", fix))?;
                k += 1;
            }
            "solve" if !quoted => solve = true,
            _ => goals.push(word.clone()),
        }
    }
    if goals.is_empty() {
        return Err(wrong(format!("a playtest test needs its goals ({})", neopets_sim::playbot::GOAL_WORDS), fix));
    }
    neopets_sim::playbot::parse_goals(&goals).map_err(|e| wrong(e, format!("goals: {} (a quest's name in quotes)", neopets_sim::playbot::GOAL_WORDS)))?;
    let said = lower(expect);
    let bot = match said.split_once(' ').map_or((said.as_str(), ""), |(a, b)| (a, b)) {
        ("reached", "") => Bot::Reached(None),
        ("reached", r) => {
            let r = r.strip_prefix("within ").ok_or_else(|| wrong(format!("after `reached` comes `within SECONDS`, not `{r}`"), "reached within 120"))?;
            let n = r.trim_end_matches("seconds").trim_end_matches('s').trim();
            Bot::Reached(Some(n.parse::<f32>().ok().filter(|v| *v > 0.0 && v.is_finite()).ok_or_else(|| wrong(format!("`within` wants seconds, not `{r}`"), "reached within 120"))?))
        }
        ("not", "reached") => Bot::NotReached,
        ("stuck", "") => Bot::Stuck(None),
        ("stuck", why) => Bot::Stuck(Some(STUCK.iter().find(|s| **s == why).copied().ok_or_else(|| wrong(format!("`{why}` isn't a way the bot gets stuck"), format!("stuck, or stuck and one of: {}", STUCK.join(", "))))?)),
        _ => return Err(wrong(format!("a playtest test expects reached, not reached or stuck, not `{said}`"), "reached within 120, not reached, stuck, stuck no route")),
    };
    Ok(Kind::Playtest { goals, give, ticks, solve, expect: bot })
}

fn read_solve(w: &[(String, bool)], expect: &[(String, bool)]) -> Result<Kind, Wrong> {
    let fix = "solve => finished";
    let most = match w {
        [] => neopets_sim::level_solve::MOST,
        [(m, false), (n, _)] if m == "most" => n.parse::<usize>().ok().filter(|n| *n > 0).ok_or_else(|| wrong("`most` wants a number of states", "solve most 500000 => finished"))?,
        _ => return Err(wrong("`solve` takes only `most N` before `=>`", fix)),
    };
    let quest_fix = "quest \"The broken sword\" done (or not done, started, not started)";
    let s = match expect {
        [(f, false)] if f == "finished" => Solved::Finished(true),
        [(n, false), (f, false)] if n == "not" && f == "finished" => Solved::Finished(false),
        [(q, false), (name, _), rest @ ..] if q == "quest" => {
            let rest: Vec<&str> = rest.iter().map(|(w, _)| w.as_str()).collect();
            let (done, is) = match rest.as_slice() {
                ["done"] => (true, true),
                ["not", "done"] => (true, false),
                ["started"] => (false, true),
                ["not", "started"] => (false, false),
                _ => return Err(wrong(format!("after the quest's name comes done, not done, started or not started, not `{}`", rest.join(" ")), quest_fix)),
            };
            Solved::Quest { name: name.clone(), done, is }
        }
        [(f, false), (k, false)] if f == "finding" => Solved::Finding { kind: finding_kind(k)?, is: true },
        [(n, false), (f, false), (k, false)] if n == "no" && f == "finding" => Solved::Finding { kind: finding_kind(k)?, is: false },
        [(n, false), (f, false)] if n == "no" && f == "findings" => Solved::NoFindings,
        _ => return Err(wrong(format!("a solve test expects finished, not finished, quest NAME done, finding KIND, no finding KIND or no findings, not `{}`", lower(expect)), fix)),
    };
    Ok(Kind::Solve { most, expect: s })
}

fn read_reach(expect: &[(String, bool)]) -> Result<Reaches, Wrong> {
    let fix = "reach => everything (or 12 14, not 30, no traps)";
    let said = lower(expect);
    let ids = |w: &str| -> Result<Vec<u32>, Wrong> {
        let ids: Vec<u32> = w.split_whitespace().map(|n| n.parse::<u32>().map_err(|_| wrong(format!("`{n}` isn't a piece's id"), fix))).collect::<Result<_, _>>()?;
        if ids.is_empty() {
            return Err(wrong("`not` wants pieces' ids", fix));
        }
        Ok(ids)
    };
    Ok(match said.as_str() {
        "everything" => Reaches::Everything,
        "no traps" => Reaches::NoTraps,
        w if w.starts_with(|c: char| c.is_ascii_digit()) => Reaches::Pieces { ids: ids(w)?, is: true },
        w if w == "not" || w.starts_with("not ") => Reaches::Pieces { ids: ids(&w[3..])?, is: false },
        _ => return Err(wrong(format!("a reach test expects everything, pieces' ids, not and pieces' ids, or no traps, not `{said}`"), fix)),
    })
}

fn finding_kind(k: &str) -> Result<&'static str, Wrong> {
    FINDINGS.iter().find(|f| **f == k).copied().ok_or_else(|| wrong(format!("`{k}` isn't a kind of the solver's findings"), format!("one of: {}", FINDINGS.join(", "))))
}

fn read_script(steps: &str, expect: &str) -> Result<Kind, Wrong> {
    let steps = split_steps(steps);
    if steps.is_empty() {
        return Err(wrong("a script test needs its steps, `;` between them", "script play; wait 2; pad JUMP => value jumps >= 1"));
    }
    let tests = read_tests(expect).map_err(|e| wrong(e, "write the tests as an event's `if` has them, `and` between them: flag 300 on and value gongs >= 3"))?;
    Ok(Kind::Script { steps, tests })
}

/// The level's tests in words, `and` between them, as an event's `if` has them (the script command `holds` reads them
/// too).
pub(crate) fn read_tests(text: &str) -> Result<Vec<Test>, String> {
    if text.trim().is_empty() {
        return Err("no tests given".into());
    }
    let (edits, errors) = Edits::parse(&format!("{}\nevent 1 when if {} do heal\n", le::HEADER, text.trim()));
    if let Some(e) = errors.first() {
        return Err(e.message.clone());
    }
    match edits.pieces.get(&1) {
        Some(Piece::Event(e)) if !e.tests.is_empty() => Ok(e.tests.clone()),
        _ => Err(format!("\"{text}\" isn't a test")),
    }
}

/// World `pack`'s tests file read, or why not as `{error, fix}`.
pub(crate) fn read(pack: u32) -> Result<Tests, Value> {
    if !path(pack).exists() {
        return Err(json!({"error": format!("world {pack} has no level file ({})", lt::shown(&path(pack))), "fix": "give one of your worlds (--level-catalog userworld lists them)"}));
    }
    let f = file(pack);
    let text = std::fs::read_to_string(&f).map_err(|e| {
        json!({"error": format!("world {pack} has no tests file ({}: {e})", lt::shown(&f)), "fix": format!("write one beside its level file: `{HEADER}`, then a test a line (docs/LEVEL-AI.md, Tests kept with a world), for example `solve => finished`")})
    })?;
    Ok(parse(&text))
}

/// Whether running these tests asks the catalogue (a check, or the solver, which knows the disc's worlds by it).
pub(crate) fn needs_catalog(t: &Tests) -> bool {
    t.tests.iter().any(|t| matches!(t.kind, Kind::Check(_) | Kind::Solve { .. }))
}

/// Whether running these tests on world `pack` asks where the hero can go (part 74): a reach test, or a check or the
/// solver on a level they ask it for (`play::reach::asked`).
pub(crate) fn needs_reach(t: &Tests, pack: u32) -> bool {
    t.tests.iter().any(|t| matches!(t.kind, Kind::Reach(_)))
        || (t.tests.iter().any(|t| matches!(t.kind, Kind::Check(_) | Kind::Solve { .. })) && crate::play::reach::asked(&Edits::parse(&std::fs::read_to_string(path(pack)).unwrap_or_default()).0))
}

/// The map of where the hero can go, made the first time a test asks it.
fn mapped<'a>(m: &'a mut Option<Result<Reach, String>>, reaches: &mut dyn FnMut(u32) -> Result<Reach, String>, pack: u32) -> &'a Result<Reach, String> {
    m.get_or_insert_with(|| reaches(pack))
}

/// Each test run and answered, one JSON object a line in the file's order (`{line, test, name, kind, expect, pass,
/// got, seconds, ...}`, a line that can't be read `{line, test, pass: false, error, fix}`), then `{world, file, tests,
/// passed, failed, unreadable, seconds}`. Where the hero can go (part 74) comes from `reaches` the first time a test
/// asks it: a reach test, and the check and the solver on a level that asks it (as `--level-check` and `--level-solve`).
pub(crate) fn run_tests(pack: u32, tests: &Tests, cat: Result<&Catalog, &str>, lands: &mut dyn FnMut(u32) -> Result<Vec<neopets_sim::nav::NavMesh>, String>, reaches: &mut dyn FnMut(u32) -> Result<Reach, String>) -> Vec<Value> {
    let start = std::time::Instant::now();
    let text = std::fs::read_to_string(path(pack)).unwrap_or_default();
    let asked = crate::play::reach::asked(&Edits::parse(&text).0);
    let mut map: Option<Result<Reach, String>> = None;
    let mut atlas: Option<lt::SolveAtlas> = None;
    let mut solved: BTreeMap<usize, neopets_sim::level_solve::Answers> = BTreeMap::new();
    let mut checked: Option<lt::Checked> = None;
    let mut answers: Vec<(usize, Value)> = tests.unread.iter().map(|u| (u.line, json!({"line": u.line, "test": u.text, "pass": false, "error": u.error, "fix": u.fix}))).collect();
    for t in &tests.tests {
        let began = std::time::Instant::now();
        let (pass, got, more) = match &t.kind {
            Kind::Playtest { goals, give, ticks, solve, expect } => playtest(pack, goals, give, *ticks, *solve, expect),
            Kind::Solve { most, expect } => {
                if atlas.is_none() {
                    let a = lt::SolveAtlas::of(cat.ok());
                    atlas = Some(match asked.then(|| mapped(&mut map, reaches, pack)) {
                        Some(Ok(r)) => a.with_reach(pack, &r.unreached),
                        _ => a,
                    });
                }
                let atlas = atlas.as_ref().expect("made above");
                let a = solved.entry(*most).or_insert_with(|| neopets_sim::level_solve::solve_text(pack, &text, atlas, *most));
                solve(a, expect)
            }
            Kind::Script { steps, tests } => script(pack, steps, tests),
            Kind::Check(c) => {
                if checked.is_none() {
                    let reach = asked.then(|| mapped(&mut map, reaches, pack).as_ref().map(|r| &r.unreached).map_err(String::clone));
                    checked = Some(lt::check_level(&text, pack, &path(pack).with_extension("land"), cat, lands, reach));
                }
                check(checked.as_ref().expect("made above"), *c)
            }
            Kind::Reach(want) => reach(mapped(&mut map, reaches, pack), want),
        };
        let mut v = json!({"line": t.line, "test": t.text, "name": t.name, "kind": t.kind.word(), "expect": t.expect, "pass": pass, "got": got, "seconds": tenth(began.elapsed().as_secs_f64())});
        if let (Some(o), Value::Object(m)) = (v.as_object_mut(), more) {
            o.extend(m);
        }
        answers.push((t.line, v));
    }
    answers.sort_by_key(|(l, _)| *l);
    let passed = answers.iter().filter(|(_, v)| v["pass"] == true).count();
    let unreadable = tests.unread.len();
    let total = json!({"world": pack, "file": lt::shown(&file(pack)), "tests": tests.tests.len(), "passed": passed, "failed": answers.len() - passed - unreadable, "unreadable": unreadable, "seconds": tenth(start.elapsed().as_secs_f64())});
    answers.into_iter().map(|(_, v)| v).chain([total]).collect()
}

fn tenth(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// A test's answer: whether it passed, what happened in words, and more fields for its JSON line.
type Answer = (bool, String, Value);

fn playtest(pack: u32, goals: &[String], give: &[u16], ticks: u64, solve: bool, expect: &Bot) -> Answer {
    let lines = lt::playtest_with(pack, goals, ticks, give, solve, false);
    if let Some(e) = lines.iter().find(|l| l.get("error").is_some()) {
        return (false, format!("the bot couldn't play it: {}", e["error"].as_str().unwrap_or("")), json!({"error": e["error"], "fix": e["fix"]}));
    }
    let end = lines.iter().rev().find(|l| l.get("ended").is_some()).cloned().unwrap_or_default();
    let (reached, of) = (end["reached"].as_u64().unwrap_or(0), end["goals"].as_u64().unwrap_or(0));
    let last = lines.iter().filter(|l| l.get("goal").is_some() && l.get("reached").is_some()).filter_map(|l| l["seconds"].as_f64()).fold(None, |m: Option<f64>, s| Some(m.map_or(s, |m| m.max(s))));
    let stuck: Vec<Value> = lines.iter().filter(|l| l.get("stuck").is_some()).map(|l| json!({"stuck": l["stuck"], "why": l["why"], "at": l["at"], "seconds": l["seconds"]})).collect();
    let all = of > 0 && reached == of;
    let said = if all {
        format!("all {of} goals reached{}", last.map_or(String::new(), |s| format!(", the last after {s:.1} s")))
    } else {
        let why = stuck.last().map_or(String::new(), |s| format!("; stuck ({}): {}", s["stuck"].as_str().unwrap_or(""), s["why"].as_str().unwrap_or("")));
        format!("{reached} of {of} goals reached, ended {}{why}", end["ended"].as_str().unwrap_or("without an answer"))
    };
    let pass = match expect {
        Bot::Reached(within) => all && within.is_none_or(|w| last.is_some_and(|s| s <= f64::from(w))),
        Bot::NotReached => !all,
        Bot::Stuck(why) => !all && why.is_none_or(|w| stuck.iter().any(|s| s["stuck"] == *w)),
    };
    (pass, said, json!({"ended": end["ended"], "reached": reached, "goals": of, "game_seconds": end["seconds"], "stuck": stuck}))
}

fn solve(a: &neopets_sim::level_solve::Answers, expect: &Solved) -> Answer {
    let verdict = if a.goals.is_empty() {
        "has no quests to finish".to_string()
    } else if a.finished {
        "can be finished".to_string()
    } else if a.bounded {
        "wasn't finished within the search's bound".to_string()
    } else {
        "can't be finished".to_string()
    };
    let first = a.findings.first().map_or(String::new(), |f| format!("; first finding ({}): {}", f.kind, f.message));
    let findings: Vec<Value> = a.findings.iter().map(|f| json!({"finding": f.kind, "id": f.id, "message": f.message, "fix": f.fix})).collect();
    let more = json!({"finished": a.finished, "findings": findings});
    match expect {
        Solved::Finished(want) => (a.finished == *want, format!("{verdict}{first}"), more),
        Solved::Quest { name, done, is } => match a.quests.iter().find(|q| q.name == *name) {
            Some(q) => {
                let has = if *done { q.done } else { q.started };
                let what = if *done { "can be finished" } else { "can be started" };
                (has == *is, format!("quest \"{name}\" {}{}", if has { what.to_string() } else { format!("{what}: no") }, if q.done { String::new() } else { format!(" (its steps reached: {:?})", q.reached) }), more)
            }
            None => (false, format!("the solver knows no quest \"{name}\" ({})", a.quests.iter().map(|q| format!("\"{}\"", q.name)).collect::<Vec<_>>().join(", ")), more),
        },
        Solved::Finding { kind, is } => {
            let of: Vec<&str> = a.findings.iter().filter(|f| f.kind == *kind).map(|f| f.message.as_str()).collect();
            (of.is_empty() != *is, if of.is_empty() { format!("no {kind} finding") } else { format!("{} {kind} finding{}: {}", of.len(), if of.len() == 1 { "" } else { "s" }, of[0]) }, more)
        }
        Solved::NoFindings => (a.findings.is_empty(), if a.findings.is_empty() { format!("{verdict}, no findings") } else { format!("{} findings{first}", a.findings.len()) }, more),
    }
}

fn check(c: &lt::Checked, want: Checks) -> Answer {
    let errors = c.errors();
    let warnings = c.problems.len() - errors;
    let first = |error: bool| c.problems.iter().find(|p| p.error == error).map_or(String::new(), |p| format!("; line {}: {}", p.line, p.message));
    let more = json!({"errors": errors, "warnings": warnings});
    match want {
        Checks::NoErrors => (errors == 0, format!("{errors} errors, {warnings} warnings{}", first(true)), more),
        Checks::NoWarnings => (warnings == 0, format!("{errors} errors, {warnings} warnings{}", first(false)), more),
    }
}

/// A reach test: what the map of where the hero can go says against what it should.
fn reach(map: &Result<Reach, String>, want: &Reaches) -> Answer {
    let r = match map {
        Ok(r) => r,
        Err(e) => return (false, format!("where the hero can go wasn't worked out: {e}"), json!({"error": e})),
    };
    let reached = r.reached();
    let lost: Vec<u32> = r.unreached.keys().copied().collect();
    let traps = r.traps();
    let more = json!({"reached": reached, "unreached": lost, "traps": traps.len()});
    let trapped = match traps.first() {
        None => "nothing traps him".to_string(),
        Some(t) => format!("{} place{} trap{} him: {}", traps.len(), if traps.len() == 1 { "" } else { "s" }, if traps.len() == 1 { "s" } else { "" }, t["message"].as_str().unwrap_or("")),
    };
    match want {
        Reaches::Everything => match r.unreached.iter().next() {
            None => (true, format!("he gets to every piece he has to get to ({}); {trapped}", reached.len()), more),
            Some((_, (why, _))) => (false, format!("he can't get to {} of the {} pieces he has to get to ({}); out of reach: {why}", lost.len(), lost.len() + reached.len(), lost.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), more),
        },
        Reaches::NoTraps => (traps.is_empty(), trapped, more),
        Reaches::Pieces { ids, is } => {
            let mut said = Vec::new();
            let mut pass = true;
            for id in ids {
                let got = if reached.contains(id) {
                    Some(true)
                } else {
                    lost.contains(id).then_some(false)
                };
                match got {
                    Some(g) => {
                        pass &= g == *is;
                        said.push(if g { format!("he gets to piece {id}") } else { format!("out of reach: {}", r.unreached[id].0) });
                    }
                    None => {
                        pass = false;
                        let mut all: Vec<u32> = reached.iter().chain(&lost).copied().collect();
                        all.sort_unstable();
                        said.push(format!("piece {id} isn't one he has to get to (the pieces he has to: {})", all.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")));
                    }
                }
            }
            (pass, said.join("; "), more)
        }
    }
}

/// A script test: the game run hidden, world `pack` opened in the editor, the steps, then `holds` the tests (`script:
/// holds {...}` a line each).
fn script(pack: u32, steps: &[String], tests: &[Test]) -> Answer {
    let words: Vec<String> = tests.iter().map(le::test_text).collect();
    // (`world open` opens the editor once the world is there: a moment for it before the steps.)
    let text = format!("world open {pack}\nwait 2\n{}\nholds {}\nquit\n", steps.join("\n"), words.join(" and "));
    let done = match lt::run_script_captured(&text, false, Some(std::time::Duration::from_secs(SCRIPT_SECONDS))) {
        Ok(d) => d,
        Err(e) => return (false, format!("the script couldn't run: {e}"), json!({})),
    };
    let held: Vec<Value> = done.steps.iter().flat_map(|s| &s.result).filter_map(|r| r.strip_prefix("holds ")).filter_map(|j| serde_json::from_str::<Value>(j).ok()).collect();
    if held.len() != tests.len() || held.iter().any(|h| h.get("error").is_some()) {
        let why = held.iter().find_map(|h| h.get("error").and_then(Value::as_str)).map(str::to_string).unwrap_or_else(|| {
            let tail = done.errors.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").to_string();
            format!("the run ended (exit {}) before its tests were looked at{}", done.exit, if tail.is_empty() { String::new() } else { format!(": {tail}") })
        });
        return (false, why, json!({"exit": done.exit, "holds": held}));
    }
    let pass = held.iter().all(|h| h["holds"] == true);
    let said: Vec<String> = held.iter().map(|h| format!("{} {}{}", h["test"].as_str().unwrap_or(""), if h["holds"] == true { "holds" } else { "doesn't hold" }, h["now"].as_str().filter(|n| !n.is_empty()).map_or(String::new(), |n| format!(" ({n})")))).collect();
    (pass, said.join("; "), json!({"exit": done.exit, "holds": held}))
}

/// A test's answer in words: PASS or FAIL, its line, name and words, what happened.
pub(crate) fn words_line(v: &Value) -> String {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if v.get("tests").is_some() {
        return format!("World {}: {} tests, {} passed, {} failed{} ({} s)", v["world"], v["tests"], v["passed"], v["failed"], if v["unreadable"].as_u64().unwrap_or(0) > 0 { format!(", {} lines that can't be read", v["unreadable"]) } else { String::new() }, v["seconds"]);
    }
    if v.get("line").is_none() {
        return format!("Error: {} ({})", s("error"), s("fix"));
    }
    let name = v.get("name").and_then(Value::as_str).map_or(String::new(), |n| format!(" \"{n}\""));
    if v.get("kind").is_none() {
        return format!("FAIL line {}: {}: can't be read: {} ({})", v["line"], s("test"), s("error"), s("fix"));
    }
    format!("{} line {}{name}: {}: {}", if v["pass"] == true { "PASS" } else { "FAIL" }, v["line"], s("test"), s("got"))
}

/// `--level-test WORLD [--json]`: the world's tests run (`run`), each answered PASS or FAIL with what happened (with
/// `--json` the JSON lines and nothing else on standard output). 0 when every test passed, 1 when one didn't (or a
/// line can't be read), 2 when there was nothing to run.
pub(crate) fn command(rest: &[String]) -> i32 {
    let json_out = rest.iter().any(|a| a == "--json");
    let say = |v: &Value| {
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), "{}", if json_out { v.to_string() } else { words_line(v) });
    };
    let Some(pack) = rest.iter().find(|a| !a.starts_with("--")).and_then(|w| w.parse::<u32>().ok()) else {
        say(&json!({"error": "--level-test needs a world's number", "fix": "--level-test WORLD [--json]"}));
        return 2;
    };
    let tests = match read(pack) {
        Ok(t) => t,
        Err(e) => {
            say(&e);
            return 2;
        }
    };
    // The catalogue only when a test asks it (its first reading takes a minute).
    let cat = if needs_catalog(&tests) { Catalog::get(false) } else { Err("not needed".into()) };
    let lines = run_tests(pack, &tests, cat.as_ref().map_err(String::as_str), &mut lt::land_meshes, &mut crate::level_report::reach);
    for v in &lines {
        say(v);
    }
    i32::from(lines.last().is_none_or(|t| t["failed"] != 0 || t["unreadable"] != 0))
}

/// The editor's File > Run this world's tests (part 78): a run of `--level-test` in the background, and how it stands.
enum Menu {
    Idle,
    Running(u32, std::time::Instant),
    Done(String),
}

static MENU: Mutex<Menu> = Mutex::new(Menu::Idle);

/// The File menu's entry clicked: world `pack`'s tests run by this program again in the background (no window), what
/// was done said in the editor's status line; its words then say how the run stands.
pub(crate) fn start(pack: u32) -> String {
    let mut m = MENU.lock().unwrap_or_else(|e| e.into_inner());
    if let Menu::Running(p, _) = *m {
        return format!("World {p}'s tests are running: File > Tests says how they went when they end");
    }
    if !file(pack).exists() {
        return format!("World {pack} keeps no tests: write {} (a first line `{HEADER}`, then a test a line; docs/LEVEL-AI.md, Tests kept with a world)", lt::shown(&file(pack)));
    }
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return format!("The tests couldn't be run: {e}"),
    };
    *m = Menu::Running(pack, std::time::Instant::now());
    std::thread::spawn(move || {
        let mut cmd = std::process::Command::new(exe);
        cmd.args(["--level-test", &pack.to_string(), "--json"]).env("NEOPETS_LEVELS_DIR", crate::level_editor::folder());
        let said = match lt::run_child(cmd, Some(std::time::Duration::from_secs(3600))) {
            Ok((_, out, _)) => {
                let lines: Vec<Value> = out.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
                match lines.last() {
                    Some(t) if t.get("tests").is_some() => {
                        let failed: Vec<String> = lines.iter().filter(|v| v.get("line").is_some() && v["pass"] != true).map(|v| v["line"].to_string()).collect();
                        let of = t["tests"].as_u64().unwrap_or(0) + t["unreadable"].as_u64().unwrap_or(0);
                        match failed.as_slice() {
                            [] => format!("all {of} passed"),
                            [l] => format!("{}/{of} passed, line {l} failed", t["passed"]),
                            [l, ..] => format!("{}/{of} passed, line {l}... failed", t["passed"]),
                        }
                    }
                    Some(e) => format!("not run: {}", e["error"].as_str().unwrap_or("no answer")),
                    None => "not run: no answer".into(),
                }
            }
            Err(e) => format!("not run: {e}"),
        };
        *MENU.lock().unwrap_or_else(|e| e.into_inner()) = Menu::Done(said);
    });
    format!("Running world {pack}'s tests ({}) in the background: File > Tests says how they went when they end (--level-test {pack} gives each test's answer)", lt::shown(&file(pack)))
}

/// The File menu entry's words: how the last run stands.
pub(crate) fn menu_label() -> String {
    match &*MENU.lock().unwrap_or_else(|e| e.into_inner()) {
        Menu::Idle => "Run this world's tests".to_string(),
        Menu::Running(_, at) => format!("Tests running... {} s", at.elapsed().as_secs()),
        Menu::Done(said) => format!("Tests: {said}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(line: &str) -> Result<WorldTest, Wrong> {
        read_test(2, line)
    }

    #[test]
    fn reads_each_kind_of_test() {
        let text = "neo-rs tests 1\n# the quest\n\n\"the quest\": playtest quest \"The broken sword\" give 98 58 ticks 18000 solve => reached within 300\nplaytest reach 22 => stuck no route\nplaytest reach 1 2 3 chests => not reached\nsolve => finished\nsolve most 5000 => quest \"The broken sword\" not done\nsolve => no finding lock\nsolve => no findings\nscript play; wait 2; fire 28 => value pieces = 1 and flag 300 off\ncheck => no errors\nreach => everything\nreach => 12 14\nreach => not 30\nreach => no traps\n";
        let t = parse(text);
        assert!(t.unread.is_empty(), "{:?}", t.unread);
        assert_eq!(t.tests.len(), 13);
        let q = &t.tests[0];
        assert_eq!((q.line, q.name.as_deref(), q.expect.as_str()), (4, Some("the quest"), "reached within 300"));
        assert_eq!(q.kind, Kind::Playtest { goals: vec!["quest".into(), "The broken sword".into()], give: vec![98, 58], ticks: 18000, solve: true, expect: Bot::Reached(Some(300.0)) });
        assert_eq!(t.tests[1].kind, Kind::Playtest { goals: vec!["reach".into(), "22".into()], give: vec![], ticks: lt::PLAYTEST_TICKS, solve: false, expect: Bot::Stuck(Some("no route")) });
        assert!(matches!(&t.tests[2].kind, Kind::Playtest { goals, expect: Bot::NotReached, .. } if goals.len() == 5));
        assert_eq!(t.tests[3].kind, Kind::Solve { most: neopets_sim::level_solve::MOST, expect: Solved::Finished(true) });
        assert_eq!(t.tests[4].kind, Kind::Solve { most: 5000, expect: Solved::Quest { name: "The broken sword".into(), done: true, is: false } });
        assert_eq!(t.tests[5].kind, Kind::Solve { most: neopets_sim::level_solve::MOST, expect: Solved::Finding { kind: "lock", is: false } });
        assert_eq!(t.tests[6].kind, Kind::Solve { most: neopets_sim::level_solve::MOST, expect: Solved::NoFindings });
        let Kind::Script { steps, tests } = &t.tests[7].kind else { panic!("{:?}", t.tests[7]) };
        assert_eq!(steps, &["play", "wait 2", "fire 28"]);
        assert_eq!(tests.iter().map(le::test_text).collect::<Vec<_>>(), ["value pieces = 1", "flag 300 off"]);
        assert_eq!(t.tests[8].kind, Kind::Check(Checks::NoErrors));
        assert_eq!(t.tests[8].text, "check => no errors");
        assert_eq!(t.tests[9].kind, Kind::Reach(Reaches::Everything));
        assert_eq!(t.tests[10].kind, Kind::Reach(Reaches::Pieces { ids: vec![12, 14], is: true }));
        assert_eq!(t.tests[11].kind, Kind::Reach(Reaches::Pieces { ids: vec![30], is: false }));
        assert_eq!((t.tests[12].kind.clone(), t.tests[12].kind.word()), (Kind::Reach(Reaches::NoTraps), "reach"));
    }

    #[test]
    fn says_what_is_wrong_with_a_line() {
        let wrong = |line: &str, has: &str| {
            let e = one(line).expect_err(line);
            assert!(e.0.contains(has), "{line}: {e:?}");
            assert!(!e.1.is_empty(), "{line}: no fix");
        };
        wrong("solve finished", "`=>`");
        wrong("solve =>", "nothing after");
        wrong("fly => high", "isn't a kind of test");
        wrong("playtest => reached", "needs its goals");
        wrong("playtest fly 3 => reached", "goal");
        wrong("playtest reach 22 give => reached", "`give` wants");
        wrong("playtest reach 22 ticks 5 => reached", "`ticks`");
        wrong("playtest reach 22 => reached soon", "within");
        wrong("playtest reach 22 => stuck in mud", "isn't a way the bot gets stuck");
        wrong("playtest reach 22 => won", "expects reached");
        wrong("solve fast => finished", "only `most N`");
        wrong("reach 12 => everything", "nothing more");
        wrong("reach => somewhere", "expects everything");
        wrong("reach => not", "wants pieces' ids");
        wrong("reach => 12 x", "isn't a piece's id");
        wrong("solve => done", "expects finished");
        wrong("solve => quest \"A\" over", "done, not done");
        wrong("solve => finding dragons", "isn't a kind of the solver's findings");
        wrong("script => flag 1 on", "needs its steps");
        wrong("script play => flag on", "");
        wrong("script play => sky blue", "");
        wrong("check now => no errors", "takes nothing more");
        wrong("check => fine", "no errors");
        wrong("\"named script play => flag 1 on", "quotes");
        wrong("\"named\" script play => flag 1 on", "colon");
        wrong("playtest quest \"A => reached", "");
    }

    #[test]
    fn the_file_needs_its_first_line() {
        let t = parse("solve => finished\ncheck => no errors\n");
        assert_eq!((t.tests.len(), t.unread.len(), t.unread[0].line), (2, 1, 1));
        assert!(t.unread[0].fix.contains(HEADER));
        let t = parse("neo-rs tests 9\nsolve => finished\nnot a test\n");
        assert_eq!(t.tests.len(), 1);
        assert_eq!(t.unread.iter().map(|u| u.line).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(parse("\n# nothing\n").unread.len(), 1);
    }

    #[test]
    fn script_steps_keep_quoted_semicolons_and_arrows() {
        assert_eq!(split_steps(r#"play; op {"op": "set", "id": 3, "field": "do", "value": "text \"a; b\"; heal"}; wait 1"#), ["play", r#"op {"op": "set", "id": 3, "field": "do", "value": "text \"a; b\"; heal"}"#, "wait 1"]);
        let t = one(r#"script play; log "a => b" => value x >= 0"#).expect("reads");
        assert_eq!(t.expect, "value x >= 0");
        let Kind::Script { steps, .. } = t.kind else { panic!() };
        assert_eq!(steps, ["play", "log \"a => b\""]);
        assert_eq!(split_arrow("a => b => c"), Some(("a => b ", " c")));
        assert_eq!(words(r#"quest "say \"hi\"" x"#).unwrap(), [("quest".to_string(), false), ("say \"hi\"".to_string(), true), ("x".to_string(), false)]);
    }

    #[test]
    fn reads_the_levels_tests() {
        let t = read_tests("flag 300 on and value gongs >= 3 and quest \"A b\" done").expect("reads");
        assert_eq!(t.iter().map(le::test_text).collect::<Vec<_>>(), ["flag 300 on", "value gongs >= 3", "quest \"A b\" done"]);
        assert!(read_tests("").is_err());
        assert!(read_tests("flag on").is_err());
        assert!(read_tests("weather sunny").is_err());
    }

    #[test]
    fn answers_a_solve_and_a_check() {
        use neopets_sim::level_solve::{Answers, Finding, QuestAnswer};
        let mut a = Answers { goals: vec!["quest \"A\" done".into()], finished: true, ..Answers::default() };
        a.quests.push(QuestAnswer { name: "A".into(), started: true, done: true, ..QuestAnswer::default() });
        assert!(solve(&a, &Solved::Finished(true)).0);
        assert!(!solve(&a, &Solved::Finished(false)).0);
        assert!(solve(&a, &Solved::Quest { name: "A".into(), done: true, is: true }).0);
        assert!(!solve(&a, &Solved::Quest { name: "B".into(), done: true, is: true }).0);
        assert!(solve(&a, &Solved::NoFindings).0);
        a.finished = false;
        a.quests[0].done = false;
        a.findings.push(Finding { kind: "lock", world: 91000, id: Some(3), message: "it locks".into(), fix: "don't".into() });
        let (pass, got, more) = solve(&a, &Solved::Finished(true));
        assert!(!pass && got.contains("can't be finished") && got.contains("it locks"), "{got}");
        assert_eq!(more["findings"][0]["finding"], "lock");
        assert!(solve(&a, &Solved::Finding { kind: "lock", is: true }).0);
        assert!(!solve(&a, &Solved::Finding { kind: "lock", is: false }).0);
        assert!(solve(&a, &Solved::Quest { name: "A".into(), done: true, is: false }).0);
        assert!(solve(&a, &Solved::Quest { name: "A".into(), done: false, is: true }).0);
        let c = lt::Checked { problems: vec![le::Problem { line: 3, error: false, message: "hm".into() }], fixes: BTreeMap::new(), from: BTreeMap::new(), notes: vec![], summary: String::new() };
        assert!(check(&c, Checks::NoErrors).0);
        let (pass, got, _) = check(&c, Checks::NoWarnings);
        assert!(!pass && got.contains("line 3: hm"), "{got}");
    }

    #[test]
    fn answers_a_reach_test() {
        // Piece 3 got to, piece 2 too high, a pit.
        let r = Ok(Reach {
            answers: vec![
                json!({"reach": 91000, "reached": [3], "unreached": [2], "traps": 1}),
                json!({"problem": "unreached", "id": 2, "message": "too high", "fix": "lower it"}),
                json!({"problem": "trap", "message": "a pit", "fix": "add steps"}),
            ],
            unreached: [(2, ("too high".to_string(), "lower it".to_string()))].into(),
            looks: None,
        });
        let (pass, got, more) = reach(&r, &Reaches::Everything);
        assert!(!pass && got.contains("can't get to 1 of the 2") && got.contains("out of reach: too high"), "{got}");
        assert_eq!(more, json!({"reached": [3], "unreached": [2], "traps": 1}));
        assert!(reach(&r, &Reaches::Pieces { ids: vec![3], is: true }).0);
        assert!(reach(&r, &Reaches::Pieces { ids: vec![2], is: false }).0);
        assert!(!reach(&r, &Reaches::Pieces { ids: vec![2, 3], is: true }).0);
        let (pass, got, _) = reach(&r, &Reaches::Pieces { ids: vec![9], is: false });
        assert!(!pass && got.contains("isn't one he has to get to"), "{got}");
        let (pass, got, _) = reach(&r, &Reaches::NoTraps);
        assert!(!pass && got.contains("a pit"), "{got}");
        let none = Ok(Reach { answers: vec![json!({"reached": [3], "unreached": [], "traps": 0})], unreached: BTreeMap::new(), looks: None });
        let (pass, got, _) = reach(&none, &Reaches::Everything);
        assert!(pass && got == "he gets to every piece he has to get to (1); nothing traps him", "{got}");
        assert!(reach(&none, &Reaches::NoTraps).0);
        assert!(!reach(&Err("no disc".into()), &Reaches::NoTraps).0);
    }

    #[test]
    fn says_each_answer_in_words() {
        assert_eq!(words_line(&json!({"line": 3, "test": "solve => finished", "name": "done", "kind": "solve", "pass": true, "got": "can be finished"})), "PASS line 3 \"done\": solve => finished: can be finished");
        assert_eq!(words_line(&json!({"line": 4, "test": "fly", "pass": false, "error": "no", "fix": "yes"})), "FAIL line 4: fly: can't be read: no (yes)");
        assert!(words_line(&json!({"world": 91000, "tests": 2, "passed": 1, "failed": 1, "unreadable": 0, "seconds": 1.5})).starts_with("World 91000: 2 tests, 1 passed, 1 failed"));
    }
}
