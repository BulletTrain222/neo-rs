//! Characters with a voice (docs/EDITOR-ROADMAP.md part 82; this build's own, not the game's): a character's
//! conversation as an outline in JSON (`neopets_sim::talk_outline`), compiled into part 27's talk piece and its nodes
//! all or none, its lines measured as the game shows them (part 76, text_fit.rs) first; and a talk read back as one.
//!
//! - `--level-talk WORLD read CHARACTER [--json]` (a character's id or name, `talk ID`, or `town NAME`): its talks, as
//!   outlines (one JSON line each with `--json`), with the character's sheet from the story notes (part 84);
//! - `--level-talk WORLD write FILE.json|- [--allow-disc]`: an outline compiled into the world;
//! - the level scripts' `talk read|write` and the MCP server's `talk_read` and `talk_write` (in-process).

use crate::level_editor::{keep_version, land_path, path, received};
use crate::level_tools as lt;
use crate::text_fit::Place;
use neopets_sim::level_edit::{Edits, Once, Piece, TalkWho};
use neopets_sim::talk_outline::{self as to, Branch, Choice, Conversation, Line, Part, Pick, Refusal, Voice, Who};
use serde_json::{Map, Value as J, json};
use std::collections::BTreeMap;

fn bad(part: &str, error: impl Into<String>, fix: impl Into<String>) -> Refusal {
    Refusal { part: part.to_string(), error: error.into(), fix: fix.into() }
}

/// The keys of an outline, of a part, of a choice and of a line (`from` and `sheet` are read's, and ignored).
const TALK_KEYS: &[&str] = &["talk", "id", "if", "once", "at", "speaker", "say", "ask", "go", "do", "parts", "split", "world", "from", "sheet"];
const PART_KEYS: &[&str] = &["part", "say", "ask", "go", "do"];
const CHOICE_KEYS: &[&str] = &["choice", "say", "ask", "go", "do"];
const LINE_KEYS: &[&str] = &["speaker", "text", "emote", "hero", "do"];

/// How the outline's actions are written: the file's own words, or one of these.
pub(crate) const EFFECTS: &str = "{\"flag\": N} (on; \"on\": false clears it), {\"set\": NAME, \"to\": N}, {\"add\": NAME, \"by\": N}, {\"give\": ITEM, \"count\": N}, {\"take\": ITEM, \"count\": N}, {\"money\": N}, {\"quest\": NAME} (starts it on its first step), {\"quest\": NAME, \"step\": N|\"next\"}, {\"quest\": NAME, \"done\": true}, or an action as the file writes it (\"flag 300 on\")";

// ---------------------------------------------------------------------------------------------------------------
// JSON to an outline.

fn only(o: &Map<String, J>, allowed: &[&str], part: &str) -> Result<(), Refusal> {
    match o.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(k) => Err(bad(part, format!("\"{k}\" isn't one of its keys"), format!("its keys are {}", allowed.join(", ")))),
        None => Ok(()),
    }
}

fn string(v: &J, part: &str, key: &str) -> Result<String, Refusal> {
    v.as_str().map(str::to_string).ok_or_else(|| bad(part, format!("{key} is a string, not {v}"), format!("give {key} in double quotes")))
}

fn whole(v: &J, part: &str, key: &str) -> Result<u32, Refusal> {
    v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(part, format!("{key} is a whole number, not {v}"), format!("give {key} as a number (0 or more)")))
}

fn int(v: &J, part: &str, key: &str) -> Result<i64, Refusal> {
    v.as_i64().ok_or_else(|| bad(part, format!("{key} is a whole number, not {v}"), format!("give {key} as a number")))
}

fn strings(v: &J, part: &str, key: &str) -> Result<Vec<String>, Refusal> {
    match v {
        J::Null => Ok(Vec::new()),
        J::String(s) => Ok(vec![s.clone()]),
        J::Array(a) => a.iter().map(|x| string(x, part, key)).collect(),
        _ => Err(bad(part, format!("{key} is a string or a list of strings, not {v}"), format!("give {key} as [\"...\", \"...\"]"))),
    }
}

/// The world's quests by name, and each one's first step (for `{"quest": NAME}`, which starts it).
pub(crate) type Quests = BTreeMap<String, u32>;

fn quests_of(e: &Edits) -> Quests {
    e.pieces.values().filter_map(|p| if let Piece::Quest(q) = p { Some((q.name.clone(), q.steps.keys().next().copied().unwrap_or(1))) } else { None }).collect()
}

/// One action of a `do`: the file's words, or one of the outline's own (`EFFECTS`).
fn effect(v: &J, part: &str, quests: &Quests) -> Result<String, Refusal> {
    let fix = || format!("give each action as {EFFECTS}");
    let o = match v {
        J::String(s) => return Ok(s.clone()),
        J::Object(o) => o,
        _ => return Err(bad(part, format!("an action is {v}"), fix())),
    };
    let get = |k: &str| o.get(k).filter(|v| !v.is_null());
    let one = |keys: &[&str]| only(o, keys, part);
    let q = to::quote;
    if let Some(f) = get("flag") {
        one(&["flag", "on"])?;
        let on = get("on").map(|x| x.as_bool().ok_or_else(|| bad(part, format!("on is true or false, not {x}"), "give \"on\": false to clear the flag"))).transpose()?.unwrap_or(true);
        return Ok(format!("flag {} {}", whole(f, part, "flag")?, if on { "on" } else { "off" }));
    }
    if let Some(n) = get("set") {
        one(&["set", "to"])?;
        return Ok(format!("set {} {}", string(n, part, "set")?, int(get("to").unwrap_or(&J::Null), part, "to")?));
    }
    if let Some(n) = get("add") {
        one(&["add", "by"])?;
        return Ok(format!("add {} {}", string(n, part, "add")?, get("by").map(|x| int(x, part, "by")).transpose()?.unwrap_or(1)));
    }
    for word in ["give", "take"] {
        if let Some(i) = get(word) {
            one(&[word, "count"])?;
            return Ok(format!("{word} {} {}", whole(i, part, word)?, get("count").map(|x| whole(x, part, "count")).transpose()?.unwrap_or(1)));
        }
    }
    if let Some(n) = get("money") {
        one(&["money"])?;
        return Ok(format!("money {}", int(n, part, "money")?));
    }
    if let Some(n) = get("quest") {
        one(&["quest", "step", "done"])?;
        let name = string(n, part, "quest")?;
        if get("done").and_then(J::as_bool) == Some(true) {
            return Ok(format!("done {}", q(&name)));
        }
        return match get("step") {
            Some(J::String(s)) if s == "next" => Ok(format!("step {} next", q(&name))),
            Some(s) => Ok(format!("step {} {}", q(&name), whole(s, part, "step")?)),
            None => match quests.get(&name) {
                Some(first) => Ok(format!("step {} {first}", q(&name))),
                None => {
                    let list: Vec<String> = quests.keys().map(|k| format!("\"{k}\"")).collect();
                    Err(bad(part, format!("the world has no quest \"{name}\" to start"), if list.is_empty() { "write the quest first (quest_write, or --level-quest WORLD write), then the talk that starts it".to_string() } else { format!("give one of its quests: {} (or write the quest first)", list.join(", ")) }))
                }
            },
        };
    }
    Err(bad(part, format!("{v} isn't an action"), fix()))
}

fn effects(v: Option<&J>, part: &str, quests: &Quests) -> Result<Vec<String>, Refusal> {
    match v {
        None | Some(J::Null) => Ok(Vec::new()),
        Some(J::Array(a)) => a.iter().map(|x| effect(x, part, quests)).collect(),
        Some(x) => Ok(vec![effect(x, part, quests)?]),
    }
}

fn voice(w: &str) -> Voice {
    match w {
        "hero" => Voice::Hero,
        "none" | "" => Voice::Nobody,
        n => Voice::Named(n.to_string()),
    }
}

fn line_from(v: &J, part: &str, quests: &Quests) -> Result<Line, Refusal> {
    let fix = "give a line as \"words\" (said by the speaker), [\"Who\", \"words\"] (\"hero\", \"none\" or a name), or {\"speaker\", \"text\", \"emote\", \"hero\", \"do\"}";
    match v {
        J::String(s) => Ok(Line::new(Voice::Default, s)),
        J::Array(a) if a.len() == 2 && a.iter().all(J::is_string) => Ok(Line::new(voice(a[0].as_str().unwrap_or("")), a[1].as_str().unwrap_or(""))),
        J::Object(o) => {
            only(o, LINE_KEYS, part)?;
            let get = |k: &str| o.get(k).filter(|v| !v.is_null());
            Ok(Line {
                voice: get("speaker").map(|s| string(s, part, "speaker")).transpose()?.map_or(Voice::Default, |s| voice(&s)),
                text: string(get("text").unwrap_or(&J::Null), part, "text")?,
                emote: get("emote").map(|x| whole(x, part, "emote")).transpose()?,
                hero: get("hero").map(|x| whole(x, part, "hero")).transpose()?,
                actions: effects(get("do"), part, quests)?,
            })
        }
        _ => Err(bad(part, format!("a line is {v}"), fix)),
    }
}

/// A branch from an object's say, ask, go and do.
fn branch_from(o: &Map<String, J>, part: &str, quests: &Quests) -> Result<Branch, Refusal> {
    let get = |k: &str| o.get(k).filter(|v| !v.is_null());
    let say = match get("say") {
        None => Vec::new(),
        Some(J::Array(a)) => a.iter().enumerate().map(|(i, l)| line_from(l, &format!("{part}.say[{i}]"), quests)).collect::<Result<_, _>>()?,
        Some(l) => vec![line_from(l, &format!("{part}.say"), quests)?],
    };
    let ask = match get("ask") {
        None => Vec::new(),
        Some(J::Array(a)) => a
            .iter()
            .enumerate()
            .map(|(k, c)| {
                let cp = format!("{part}.ask[{k}]");
                match c {
                    J::String(s) => Ok(Choice { label: s.clone(), then: Branch::default() }),
                    J::Object(co) => {
                        only(co, CHOICE_KEYS, &cp)?;
                        Ok(Choice { label: string(co.get("choice").unwrap_or(&J::Null), &cp, "choice")?, then: branch_from(co, &cp, quests)? })
                    }
                    _ => Err(bad(&cp, format!("a choice is {c}"), "give a choice as {\"choice\": \"Yes\", \"say\": [...], \"do\": [...], \"go\": \"PART\"}, or its words alone (it ends the talk)")),
                }
            })
            .collect::<Result<_, _>>()?,
        Some(x) => return Err(bad(part, format!("ask is a list of choices, not {x}"), "give ask as [{\"choice\": \"Yes\", ...}, {\"choice\": \"No\"}]")),
    };
    Ok(Branch { say, ask, go: get("go").map(|g| string(g, part, "go")).transpose()?, actions: effects(get("do"), part, quests)? })
}

/// A conversation from its JSON (docs/LEVEL-AI.md, Characters with a voice), and whether its long lines may be split.
pub(crate) fn conversation_from(v: &J, quests: &Quests) -> Result<(Conversation, bool), Refusal> {
    let o = v.as_object().ok_or_else(|| bad("talk", format!("the outline is an object, not {v}"), "give the outline as {\"talk\": ..., \"say\": [...], \"ask\": [...]} (docs/LEVEL-AI.md, Characters with a voice)"))?;
    only(o, TALK_KEYS, "talk")?;
    let get = |k: &str| o.get(k).filter(|v| !v.is_null());
    let who = match get("talk") {
        Some(J::Number(_)) => Who::Piece(Pick::Id(whole(&o["talk"], "talk", "talk")?)),
        Some(J::String(s)) if !s.trim().is_empty() => Who::Piece(Pick::Name(s.clone())),
        Some(J::Object(t)) => {
            only(t, &["town"], "talk")?;
            Who::Town(string(t.get("town").unwrap_or(&J::Null), "talk", "town")?)
        }
        Some(x) => return Err(bad("talk", format!("talk is a character's id or name, or {{\"town\": NAME}}, not {x}"), "give \"talk\": the character's id (a number) or its name in the Hierarchy")),
        None => return Err(bad("talk", "whom the talk is with is missing", "give \"talk\": the character's id or its name in the Hierarchy ({\"town\": \"NAME\"} for a disc world's own townsfolk)")),
    };
    let once = match get("once") {
        None | Some(J::Bool(false)) => Once::Always,
        Some(J::Bool(true)) => Once::Visit,
        Some(J::String(s)) if s == "ever" => Once::Ever,
        Some(J::String(s)) if s == "visit" || s == "once" => Once::Visit,
        Some(x) => return Err(bad("once", format!("once is true or \"ever\", not {x}"), "give once: true (the first time each visit) or \"ever\" (the first time in the saved game)")),
    };
    let at = match get("at") {
        None => None,
        Some(x) => {
            let n: Vec<f32> = x.as_array().map(|a| a.iter().filter_map(J::as_f64).map(|v| v as f32).collect()).unwrap_or_default();
            match n.as_slice() {
                [a, b, c] if x.as_array().is_some_and(|a| a.len() == 3) => Some([*a, *b, *c]),
                _ => return Err(bad("at", format!("at is [x, y, z], not {x}"), "give at as three numbers, or leave it out (the talk is shown above the character)")),
            }
        }
    };
    let parts = match get("parts") {
        None => Vec::new(),
        Some(J::Array(a)) => a
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let pp = format!("parts[{k}]");
                let po = p.as_object().ok_or_else(|| bad(&pp, format!("a part is an object, not {p}"), "give a part as {\"part\": \"NAME\", \"say\": [...], \"ask\": [...]}"))?;
                only(po, PART_KEYS, &pp)?;
                let name = string(po.get("part").unwrap_or(&J::Null), &pp, "part")?;
                let then = branch_from(po, &format!("{pp} \"{name}\""), quests)?;
                Ok(Part { name, then })
            })
            .collect::<Result<_, _>>()?,
        Some(J::Object(m)) => m
            .iter()
            .map(|(name, p)| {
                let pp = format!("parts \"{name}\"");
                let po = p.as_object().ok_or_else(|| bad(&pp, format!("a part is an object, not {p}"), "give a part as {\"say\": [...], \"ask\": [...]}"))?;
                only(po, &PART_KEYS[1..], &pp)?;
                Ok(Part { name: name.clone(), then: branch_from(po, &pp, quests)? })
            })
            .collect::<Result<_, _>>()?,
        Some(x) => return Err(bad("parts", format!("parts is a list, not {x}"), "give parts as [{\"part\": \"NAME\", \"say\": [...]}, ...]")),
    };
    let split = match get("split") {
        None => false,
        Some(J::Bool(b)) => *b,
        Some(x) => return Err(bad("split", format!("split is true or false, not {x}"), "give split: true to have long lines split into several")),
    };
    let c = Conversation {
        who,
        id: get("id").map(|x| whole(x, "id", "id")).transpose()?,
        tests: get("if").map(|x| strings(x, "if", "if")).transpose()?.unwrap_or_default(),
        once,
        at,
        speaker: get("speaker").map(|x| string(x, "speaker", "speaker")).transpose()?,
        start: branch_from(o, to::START, quests)?,
        parts,
    };
    Ok((c, split))
}

// ---------------------------------------------------------------------------------------------------------------
// An outline to JSON.

fn voice_word(v: &Voice) -> Option<String> {
    match v {
        Voice::Default => None,
        Voice::Hero => Some("hero".into()),
        Voice::Nobody => Some("none".into()),
        Voice::Named(n) => Some(n.clone()),
    }
}

fn line_json(l: &Line) -> J {
    if l.emote.is_none() && l.hero.is_none() && l.actions.is_empty() {
        return match voice_word(&l.voice) {
            None => json!(l.text),
            Some(w) => json!([w, l.text]),
        };
    }
    let mut m = Map::new();
    if let Some(w) = voice_word(&l.voice) {
        m.insert("speaker".into(), json!(w));
    }
    m.insert("text".into(), json!(l.text));
    if let Some(e) = l.emote {
        m.insert("emote".into(), json!(e));
    }
    if let Some(e) = l.hero {
        m.insert("hero".into(), json!(e));
    }
    if !l.actions.is_empty() {
        m.insert("do".into(), json!(l.actions));
    }
    J::Object(m)
}

fn branch_into(m: &mut Map<String, J>, b: &Branch) {
    if !b.say.is_empty() {
        m.insert("say".into(), J::Array(b.say.iter().map(line_json).collect()));
    }
    if !b.ask.is_empty() {
        m.insert(
            "ask".into(),
            J::Array(
                b.ask
                    .iter()
                    .map(|c| {
                        let mut cm = Map::new();
                        cm.insert("choice".into(), json!(c.label));
                        branch_into(&mut cm, &c.then);
                        J::Object(cm)
                    })
                    .collect(),
            ),
        );
    }
    if !b.actions.is_empty() {
        m.insert("do".into(), json!(b.actions));
    }
    if let Some(g) = &b.go {
        m.insert("go".into(), json!(g));
    }
}

/// An outline as JSON, as `conversation_from` reads it.
pub(crate) fn conversation_json(c: &Conversation) -> Map<String, J> {
    let mut m = Map::new();
    m.insert(
        "talk".into(),
        match &c.who {
            Who::Piece(Pick::Id(id)) => json!(id),
            Who::Piece(Pick::Name(n)) => json!(n),
            Who::Town(n) => json!({"town": n}),
        },
    );
    if let Some(id) = c.id {
        m.insert("id".into(), json!(id));
    }
    if !c.tests.is_empty() {
        m.insert("if".into(), json!(c.tests));
    }
    match c.once {
        Once::Always => {}
        Once::Visit => {
            m.insert("once".into(), json!(true));
        }
        Once::Ever => {
            m.insert("once".into(), json!("ever"));
        }
    }
    if let Some(a) = c.at {
        m.insert("at".into(), J::Array(a.iter().map(|v| json!((*v as f64 * 1000.0).round() / 1000.0)).collect()));
    }
    if let Some(s) = &c.speaker {
        m.insert("speaker".into(), json!(s));
    }
    branch_into(&mut m, &c.start);
    if !c.parts.is_empty() {
        m.insert(
            "parts".into(),
            J::Array(
                c.parts
                    .iter()
                    .map(|p| {
                        let mut pm = Map::new();
                        pm.insert("part".into(), json!(p.name));
                        branch_into(&mut pm, &p.then);
                        J::Object(pm)
                    })
                    .collect(),
            ),
        );
    }
    m
}

// ---------------------------------------------------------------------------------------------------------------
// Text that fits (part 76).

/// Where a word of the outline is shown: a line in the dialogue box (with its three or four choices listed under it),
/// one of a question's two choices, or the speaker's name over the box.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Spot {
    Line,
    Listed(Vec<String>),
    Choice(usize),
    Name,
}

/// What measuring found: whether it fits, why not, its pieces that each fit (a line), what of it fits (a one-line
/// place), and its characters the font doesn't draw.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Measured {
    pub(crate) fits: bool,
    pub(crate) over: String,
    pub(crate) split: Vec<String>,
    pub(crate) shorten: Option<String>,
    pub(crate) missing: Vec<String>,
}

pub(crate) type Measure<'a> = dyn Fn(&Spot, &str) -> Measured + 'a;

/// The game's own measures, from the disc's fonts and boxes.
pub(crate) fn disc_measure() -> Result<impl Fn(&Spot, &str) -> Measured, String> {
    let d = crate::text_fit::disc()?;
    Ok(move |spot: &Spot, t: &str| {
        let m = d.measures();
        let f = match spot {
            Spot::Line => crate::text_fit::fit(&m, Place::Dialogue, t),
            Spot::Listed(labels) => crate::text_fit::fit_listed(&m, t, labels),
            Spot::Choice(k) => crate::text_fit::fit(&m, Place::Choice(*k), t),
            Spot::Name => crate::text_fit::fit(&m, Place::Name, t),
        };
        Measured { fits: f.fits, over: f.over.unwrap_or_default(), split: f.split, shorten: f.shorten, missing: f.missing.iter().map(|x| format!("'{}' shows as {}", x.ch, x.shows)).collect() }
    })
}

/// What fitting the outline's words did: the refusals (`{error, fix, part, line}`), the lines split, the warnings.
#[derive(Default)]
struct Fitting {
    refused: Vec<J>,
    split: Vec<J>,
    warnings: Vec<String>,
}

fn quoted_list(v: &[String]) -> String {
    v.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(", ")
}

fn fit_branch(b: &mut Branch, part: &str, split: bool, m: &Measure, out: &mut Fitting) {
    let n = b.say.len();
    let labels: Vec<String> = b.ask.iter().map(|c| c.label.clone()).collect();
    let mut said = Vec::new();
    for (i, l) in b.say.iter().enumerate() {
        let lp = format!("{part}.say[{i}]");
        if l.text.trim().is_empty() {
            said.push(l.clone());
            continue;
        }
        let listed = i + 1 == n && labels.len() > 2;
        let f = m(&if listed { Spot::Listed(labels.clone()) } else { Spot::Line }, &l.text);
        if !f.missing.is_empty() {
            out.warnings.push(format!("{lp} has characters the game's font doesn't draw as written: {}", f.missing.join("; ")));
        }
        if f.fits {
            said.push(l.clone());
        } else if listed {
            out.refused.push(json!({"error": format!("{lp} doesn't fit in the dialogue box with its {} choices listed under it: {}", labels.len(), f.over), "fix": "say some of its words in a line before it (the line before the choices is best short)", "part": part, "line": l.text}));
            said.push(l.clone());
        } else if split && f.split.len() > 1 {
            let k = f.split.len();
            for (j, piece) in f.split.iter().enumerate() {
                said.push(Line { voice: l.voice.clone(), text: piece.clone(), emote: if j == 0 { l.emote } else { None }, hero: if j == 0 { l.hero } else { None }, actions: if j + 1 == k { l.actions.clone() } else { Vec::new() } });
            }
            out.split.push(json!({"part": part, "line": l.text, "into": f.split}));
        } else {
            let fix = if f.split.len() > 1 {
                format!("say it in {} lines, {} (or give \"split\": true and long lines are split so)", f.split.len(), quoted_list(&f.split))
            } else if let Some(s) = &f.shorten {
                format!("write it shorter, as \"{s}\"")
            } else {
                "write it shorter".to_string()
            };
            out.refused.push(json!({"error": format!("{lp} doesn't fit in the dialogue box: {}", f.over), "fix": fix, "part": part, "line": l.text}));
            said.push(l.clone());
        }
    }
    b.say = said;
    let two = b.ask.len() == 2;
    for (k, c) in b.ask.iter_mut().enumerate() {
        let cp = format!("{part}.ask[{k}]");
        if two && !c.label.trim().is_empty() {
            let f = m(&Spot::Choice(k), &c.label);
            if !f.fits {
                out.refused.push(json!({"error": format!("{cp}'s words \"{}\" don't fit beside the {} button: {}", c.label, if k == 0 { "Circle" } else { "Triangle" }, f.over), "fix": f.shorten.as_ref().map_or_else(|| "write them shorter".to_string(), |s| format!("write them shorter, as \"{s}\"")), "part": cp, "line": c.label}));
            }
        }
        fit_branch(&mut c.then, &cp, split, m, out);
    }
}

fn names_of(b: &Branch, out: &mut Vec<String>) {
    for l in &b.say {
        if let Voice::Named(n) = &l.voice {
            if !out.contains(n) {
                out.push(n.clone());
            }
        }
    }
    for c in &b.ask {
        names_of(&c.then, out);
    }
}

/// The outline's words measured: its lines in the dialogue box (a line with three or four choices with its list),
/// two choices' words beside their buttons, the speakers' names over the box. A line too long is split into lines that
/// fit when `split`, else refused with the pieces that would; a name or a choice too long is refused with what fits.
fn fit(c: &mut Conversation, default_speaker: Option<&str>, split: bool, m: &Measure) -> Fitting {
    let mut out = Fitting::default();
    fit_branch(&mut c.start, to::START, split, m, &mut out);
    for (k, p) in c.parts.iter_mut().enumerate() {
        let pp = format!("parts[{k}] \"{}\"", p.name);
        fit_branch(&mut p.then, &pp, split, m, &mut out);
    }
    let mut names: Vec<String> = default_speaker.map(str::to_string).into_iter().collect();
    names_of(&c.start, &mut names);
    for p in &c.parts {
        names_of(&p.then, &mut names);
    }
    for n in names {
        let f = m(&Spot::Name, &n);
        if !f.fits {
            out.refused.push(json!({"error": format!("the speaker's name \"{n}\" doesn't fit over the dialogue box: {}", f.over), "fix": f.shorten.as_ref().map_or_else(|| "give a shorter name".to_string(), |s| format!("give a shorter name, as \"{s}\"")), "part": "speaker", "line": n}));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The tools.

fn level_text(world: u32) -> Result<String, (String, String)> {
    let file = path(world);
    std::fs::read_to_string(&file).map_err(|e| (format!("{}: {e}", lt::shown(&file)), "name one of the user's worlds (--level-catalog userworld lists them), or a disc world whose file of changes has talks".into()))
}

/// The story notes' sheet of a character (part 84's notes, its sheet part 82's), as JSON.
fn sheet(world: u32, name: &str) -> Option<J> {
    let (n, _) = crate::story_notes::for_world(world)?;
    n.character(name).map(crate::story_notes::character_json)
}

/// The talks `what` names in world `e`: `talk ID`, a talk's or a character's id, a character's name in the Hierarchy,
/// or `town NAME` (a disc world's townsfolk); or what is wrong.
fn talks_named(e: &Edits, what: &str) -> Result<Vec<u32>, (String, String)> {
    let what = what.trim();
    let list = || {
        let mut v: Vec<String> = e.pieces.iter().filter_map(|(id, p)| if let Piece::Talk(t) = p { Some(format!("talk {id} with {}", talk_who(e, &t.who))) } else { None }).collect();
        if v.is_empty() {
            v.push("none yet".into());
        }
        v.join("; ")
    };
    let found = |ids: Vec<u32>, who: &str| if ids.is_empty() { Err((format!("{who} has no talk yet"), format!("write one (talk_write, --level-talk WORLD write); the world's talks: {}", list()))) } else { Ok(ids) };
    if let Some(id) = what.strip_prefix("talk ").and_then(|w| w.trim().parse::<u32>().ok()) {
        return match e.pieces.get(&id) {
            Some(Piece::Talk(_)) => Ok(vec![id]),
            _ => Err((format!("there is no talk {id}"), format!("the world's talks: {}", list()))),
        };
    }
    if let Some(n) = what.strip_prefix("town ") {
        let n = n.trim().trim_matches('"');
        return found(to::talks_with(e, &TalkWho::Town(n.to_string())), &format!("\"{n}\""));
    }
    if let Ok(id) = what.parse::<u32>() {
        return match e.pieces.get(&id) {
            Some(Piece::Talk(_)) => Ok(vec![id]),
            Some(_) => found(to::talks_with(e, &TalkWho::Added(id)), &format!("piece {id}")),
            None => Err((format!("there is no piece {id}"), format!("give a character's id or name, or talk ID; the world's talks: {}", list()))),
        };
    }
    let name = what.trim_matches('"');
    let hits: Vec<u32> = e.names.iter().filter(|(id, n)| n.eq_ignore_ascii_case(name) && e.pieces.contains_key(id)).map(|(id, _)| *id).collect();
    match hits.as_slice() {
        [id] => found(to::talks_with(e, &TalkWho::Added(*id)), &format!("\"{name}\"")),
        [] => found(to::talks_with(e, &TalkWho::Town(name.to_string())), &format!("\"{name}\"")).map_err(|(_, fix)| (format!("no piece is named \"{name}\", and no talk is with a townsfolk of that name"), fix)),
        _ => Err((format!("{} pieces are named \"{name}\"", hits.len()), "give the character's id".into())),
    }
}

fn talk_who(e: &Edits, w: &TalkWho) -> String {
    match w {
        TalkWho::Added(c) => e.names.get(c).map_or(format!("character {c}"), |n| format!("\"{n}\" ({c})")),
        TalkWho::Town(n) => format!("townsfolk \"{n}\""),
    }
}

/// A talk read back as JSON: its outline, then `from` (`{world, id, nodes, character: {id, name}}`) and the
/// character's `sheet` from the story notes when they have one.
fn reading_json(e: &Edits, world: u32, id: u32, c: &Conversation) -> J {
    let mut m = conversation_json(c);
    let nodes = match e.pieces.get(&id) {
        Some(Piece::Talk(t)) => t.nodes.len(),
        _ => 0,
    };
    let (character, name) = match &c.who {
        Who::Piece(Pick::Id(cid)) => (json!({"id": cid, "name": e.names.get(cid)}), e.names.get(cid).cloned()),
        Who::Town(n) => (json!({"town": n}), Some(n.clone())),
        Who::Piece(Pick::Name(n)) => (json!({"name": n}), Some(n.clone())),
    };
    m.insert("from".into(), json!({"world": world, "id": id, "nodes": nodes, "character": character}));
    if let Some(s) = name.or_else(|| c.speaker.clone()).and_then(|n| sheet(world, &n)) {
        m.insert("sheet".into(), s);
    }
    J::Object(m)
}

/// The talks `what` names in world `world` read back, a JSON line each, or `{"error", "fix"}`. For the MCP server and
/// the level scripts.
pub(crate) fn read_talk(world: u32, what: &str) -> Vec<J> {
    let text = match level_text(world) {
        Ok(t) => t,
        Err((error, fix)) => return vec![json!({"error": error, "fix": fix})],
    };
    let (e, _) = Edits::parse(&text);
    match talks_named(&e, what) {
        Ok(ids) => ids.into_iter().map(|id| to::read(&e, id).map_or_else(|(error, fix)| json!({"error": error, "fix": fix}), |c| reading_json(&e, world, id, &c))).collect(),
        Err((error, fix)) => vec![json!({"error": error, "fix": fix})],
    }
}

/// An outline written into world `world` (`input` its JSON), its words measured with `measure` (None: the disc's;
/// unmeasured, with a warning, when the disc can't be read): `{"talk": ID, "ok": true, "world", "written", "replaced",
/// "nodes", "parts": [{"part", "node"}], "split": [{"part", "line", "into"}], "warnings", "errors", "file",
/// "version"}`; or each refusal `{"error", "fix", "part", "line"}`, then `{"talk": ID|null, "ok": false, "world",
/// "written": false}`. For the MCP server (in-process), the command line and the level scripts.
pub(crate) fn write_talk(world: u32, input: &J, allow_disc: bool, measure: Option<&Measure>) -> Vec<J> {
    let id_given = input.get("id").and_then(J::as_u64);
    let refused_json = |errs: Vec<J>| -> Vec<J> { errs.into_iter().chain([json!({"talk": id_given, "ok": false, "world": world, "written": false})]).collect() };
    let refused = |errs: Vec<Refusal>| refused_json(errs.iter().map(|r| json!({"error": r.error, "fix": r.fix, "part": r.part})).collect());
    let user = crate::play::quests::is_user_world(world);
    if !user && !allow_disc {
        return refused(vec![bad("world", format!("world {world} isn't one of the user's (91000 to 91999)"), "give one of the user's worlds (--level-new \"NAME\" makes one), or allow_disc to write into the file of changes to a world of the disc")]);
    }
    if world == crate::play::race::RACE_WORLD {
        return refused(vec![bad("world", "the Whinny races' racetrack is built in code", "write the talk in another world")]);
    }
    if received().is_some() {
        return refused(vec![bad("world", "this computer is in the host's game, whose levels are the host's", "write the talk on the host's computer")]);
    }
    let file = path(world);
    let more = lt::kept_catalog_check();
    let check = |t: &str, e: &Edits| more.as_ref().map_or_else(Vec::new, |f| f(t, e, world));
    let disc;
    let mut warnings = Vec::new();
    let measure: Option<&Measure> = match measure {
        Some(m) => Some(m),
        None => match disc_measure() {
            Ok(m) => {
                disc = m;
                Some(&disc)
            }
            Err(e) => {
                warnings.push(format!("the words weren't measured (the disc's fonts couldn't be read: {e}); check them with --level-check"));
                None
            }
        },
    };
    for _ in 0..3 {
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !user => String::new(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return refused(vec![bad("world", format!("there is no world {world} of the user's (no {})", lt::shown(&file)), "--level-new \"NAME\" makes one, and prints its number")]);
            }
            Err(e) => return refused(vec![bad("world", format!("{}: {e}", lt::shown(&file)), "check the levels folder")]),
        };
        let (e, _) = Edits::parse(&text);
        let (mut c, split) = match conversation_from(input, &quests_of(&e)) {
            Ok(x) => x,
            Err(r) => return refused(vec![r]),
        };
        let mut split_done = Vec::new();
        if let Some(m) = measure {
            let default = c.speaker.clone().or_else(|| match &c.who {
                Who::Piece(Pick::Id(id)) => e.names.get(id).cloned(),
                Who::Piece(Pick::Name(n)) => Some(n.clone()),
                Who::Town(n) => Some(n.clone()),
            });
            let f = fit(&mut c, default.as_deref(), split, m);
            if !f.refused.is_empty() {
                return refused_json(f.refused);
            }
            split_done = f.split;
            warnings.extend(f.warnings);
        }
        let done = match to::compile(&text, world, user, &c, &check) {
            Ok(d) => d,
            Err(r) => return refused(r),
        };
        let mut version = None;
        if done.changed {
            if std::fs::read_to_string(&file).unwrap_or_default() != text {
                continue;
            }
            if !text.is_empty() {
                match keep_version(world, &(text.clone(), std::fs::read(land_path(world)).ok()), false) {
                    Ok(v) => version = v,
                    Err(e) => return refused(vec![bad("world", format!("a version of the world couldn't be kept ({e}), so nothing was written"), "check the levels folder's versions folder")]),
                }
            }
            if let Err(e) = crate::level_op::write(&file, &done.text) {
                return refused(vec![bad("world", format!("{}: {e}; nothing was written", lt::shown(&file)), "try again (another program may hold the file)")]);
            }
        }
        warnings.extend(done.warnings.iter().cloned());
        let mut s = json!({
            "talk": done.id,
            "ok": true,
            "world": world,
            "written": done.changed,
            "replaced": done.replaced,
            "nodes": done.nodes,
            "parts": done.heads.iter().map(|(p, n)| json!({"part": p, "node": n})).collect::<Vec<_>>(),
            "split": split_done,
            "warnings": warnings,
            "errors": done.problems.iter().filter(|p| p.error).count(),
            "file": lt::shown(&file),
        });
        if let Some(v) = version {
            s["version"] = json!(lt::shown(&v));
        }
        return vec![s];
    }
    refused(vec![bad("world", "the file kept changing while the talk was written (another program writing it)", "write it again once the other program is done")])
}

const USAGE: &str = "--level-talk WORLD read CHARACTER [--json] (a character's id or name, talk ID, or town NAME), or --level-talk WORLD write FILE.json|- [--allow-disc] (docs/LEVEL-AI.md, Characters with a voice)";

/// `--level-talk WORLD read CHARACTER [--json]` and `--level-talk WORLD write FILE.json|- [--allow-disc]`.
pub(crate) fn run(rest: &[String]) -> i32 {
    use std::io::{Read as _, Write as _};
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{v}");
    };
    let json = rest.iter().any(|a| a == "--json");
    let allow_disc = rest.iter().any(|a| a == "--allow-disc");
    let words: Vec<&str> = rest.iter().map(String::as_str).filter(|a| *a != "--json" && *a != "--allow-disc").collect();
    let fail = |error: String, fix: &str, code: i32| {
        if json || words.get(1) == Some(&"write") {
            say(&json!({"error": error, "fix": fix}));
        } else {
            eprintln!("{error} ({fix})");
        }
        code
    };
    let Some(world) = words.first().and_then(|w| w.parse::<u32>().ok()) else { return fail("--level-talk needs a world's number".into(), USAGE, 2) };
    match words.get(1).copied() {
        Some("read") => {
            let what = words[2..].join(" ");
            if what.trim().is_empty() {
                return fail("read needs the character (its id or name), talk ID, or town NAME".into(), USAGE, 2);
            }
            if json {
                let out = read_talk(world, &what);
                out.iter().for_each(&say);
                return i32::from(out.iter().any(|v| v.get("error").is_some()));
            }
            let text = match level_text(world) {
                Ok(t) => t,
                Err((error, fix)) => return fail(error, &fix, 1),
            };
            let (e, _) = Edits::parse(&text);
            match talks_named(&e, &what) {
                Ok(ids) => {
                    for id in ids {
                        match to::read(&e, id) {
                            Ok(c) => {
                                let _ = write!(std::io::stdout(), "{}", c.text(&e.names));
                            }
                            Err((error, fix)) => return fail(error, &fix, 1),
                        }
                    }
                    0
                }
                Err((error, fix)) => fail(error, &fix, 1),
            }
        }
        Some("write") => {
            let text = match words.get(2).copied() {
                None | Some("-") => {
                    let mut s = String::new();
                    std::io::stdin().read_to_string(&mut s).map(|_| s).map_err(|e| format!("standard input: {e}"))
                }
                Some(f) => std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}")),
            };
            let input = match text.and_then(|t| serde_json::from_str::<J>(&t).map_err(|e| format!("the outline isn't JSON: {e}"))) {
                Ok(v) => v,
                Err(e) => {
                    say(&json!({"error": e, "fix": "give the outline as one JSON object (docs/LEVEL-AI.md, Characters with a voice; --level-talk WORLD read CHARACTER --json gives one to start from)"}));
                    return 2;
                }
            };
            let answers = write_talk(world, &input, allow_disc, None);
            answers.iter().for_each(&say);
            i32::from(!answers.iter().any(|a| a.get("ok") == Some(&J::Bool(true))))
        }
        _ => fail("--level-talk needs read or write after the world".into(), USAGE, 2),
    }
}

/// A level script's `talk read CHARACTER` and `talk write {JSON}` (docs/LEVEL-AI.md, Scripts): on the world being
/// edited (`pack`), or for a write the one its outline names as "world". The answers, each a line of JSON.
pub(crate) fn script(rest: &str, pack: u32) -> Vec<String> {
    let rest = rest.trim();
    let answers = if let Some(what) = rest.strip_prefix("read") {
        if what.trim().is_empty() { vec![json!({"error": "talk read needs the character", "fix": "talk read Lucy (its name or id), talk read talk 12, or talk read town Guard"})] } else { read_talk(pack, what) }
    } else if let Some(text) = rest.strip_prefix("write") {
        match serde_json::from_str::<J>(text.trim()) {
            Ok(v) => {
                let world = v.get("world").and_then(J::as_u64).and_then(|w| u32::try_from(w).ok()).unwrap_or(pack);
                write_talk(world, &v, false, None)
            }
            Err(e) => vec![json!({"error": format!("the outline isn't JSON: {e}"), "fix": "write talk write then the outline as one JSON object, on one line"})],
        }
    } else {
        vec![json!({"error": format!("talk {rest}: talk read CHARACTER or talk write {{JSON}}"), "fix": "talk read Lucy, or talk write {\"talk\": \"Lucy\", \"say\": [...], \"ask\": [...]}"})]
    };
    answers.iter().map(J::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A measure of the tests' own: a line fits in 40 letters (pieces of 40), a choice in 10, a name in 12.
    fn letters(spot: &Spot, t: &str) -> Measured {
        let n = t.chars().count();
        let most = match spot {
            Spot::Line => 40,
            Spot::Listed(l) => 40 - l.len() * 5,
            Spot::Choice(_) => 10,
            Spot::Name => 12,
        };
        if n <= most {
            return Measured { fits: true, ..Measured::default() };
        }
        let mut split = Vec::new();
        let mut cur = String::new();
        for w in t.split(' ') {
            if !cur.is_empty() && cur.len() + 1 + w.len() > most {
                split.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
        split.push(cur);
        Measured { fits: false, over: format!("{n} letters; it holds {most}"), split, shorten: Some(t.chars().take(most).collect()), missing: Vec::new() }
    }

    fn quests() -> Quests {
        [("Lucy's neggs".to_string(), 1)].into()
    }

    #[test]
    fn json_reads_as_an_outline_and_back() {
        let v = json!({
            "talk": "Lucy", "if": ["flag 300 off"], "once": "ever", "speaker": "Lucy",
            "say": ["Hello, love.", ["hero", "Hello."], {"text": "What will it be?", "emote": 3}],
            "ask": [
                {"choice": "The bell", "say": ["I'll ring it."], "do": [{"flag": 300}, {"set": "rung", "to": 1}], "go": "thanks"},
                {"choice": "A negg", "do": [{"give": 153, "count": 2}, {"money": 20}], "go": "thanks"},
                {"choice": "Work", "do": [{"quest": "Lucy's neggs"}, {"quest": "Lucy's neggs", "step": "next"}, {"add": "asked"}, {"flag": 7, "on": false}, "heal"]}
            ],
            "parts": [{"part": "thanks", "say": "There you are.", "do": {"take": 9}}]
        });
        let (c, split) = conversation_from(&v, &quests()).unwrap();
        assert!(!split);
        assert_eq!((c.who.clone(), c.once, c.tests.clone()), (Who::Piece(Pick::Name("Lucy".into())), Once::Ever, vec!["flag 300 off".to_string()]));
        assert_eq!(c.start.say[1].voice, Voice::Hero);
        assert_eq!(c.start.say[2].emote, Some(3));
        assert_eq!(c.start.ask[0].then.actions, vec!["flag 300 on", "set rung 1"]);
        assert_eq!(c.start.ask[1].then.actions, vec!["give 153 2", "money 20"]);
        assert_eq!(c.start.ask[2].then.actions, vec!["step \"Lucy's neggs\" 1", "step \"Lucy's neggs\" next", "add asked 1", "flag 7 off", "heal"]);
        assert_eq!(c.parts[0].then.actions, vec!["take 9 1"]);
        // Back to JSON and read again: the same.
        let back = conversation_from(&J::Object(conversation_json(&c)), &quests()).unwrap().0;
        assert_eq!(back, c);
        // Mistakes are named.
        let e = conversation_from(&json!({"talk": 1, "say": "Hi", "ask": [{"choice": "A", "do": [{"quest": "Nobody's"}]}, "B"]}), &quests()).unwrap_err();
        assert!(e.part == "start.ask[0]" && e.error.contains("no quest \"Nobody's\"") && e.fix.contains("\"Lucy's neggs\""), "{e:?}");
        let e = conversation_from(&json!({"talk": 1, "say": "Hi", "colour": "red"}), &quests()).unwrap_err();
        assert!(e.error.contains("\"colour\""), "{e:?}");
        let e = conversation_from(&json!({"say": "Hi"}), &quests()).unwrap_err();
        assert_eq!(e.part, "talk");
        let e = conversation_from(&json!({"talk": 1, "say": "Hi", "do": [{"flag": 3, "colour": 1}]}), &quests()).unwrap_err();
        assert!(e.error.contains("\"colour\""), "{e:?}");
    }

    #[test]
    fn long_lines_are_refused_with_a_fix_or_split() {
        let long = "This line is far too long for the little box of the tests to hold.";
        let v = json!({"talk": 1, "say": [long], "ask": [{"choice": "Yes", "say": "Good."}, {"choice": "Not this time", "say": "Oh."}]});
        let (mut c, _) = conversation_from(&v, &quests()).unwrap();
        let f = fit(&mut c, Some("Lucy"), false, &letters);
        assert_eq!(f.refused.len(), 2, "{:?}", f.refused);
        assert_eq!(f.refused[0]["part"], "start");
        assert_eq!(f.refused[0]["line"], long);
        assert!(f.refused[0]["fix"].as_str().unwrap().starts_with("say it in 2 lines, \"This line is far too long for the little\", \"box of the tests to hold.\""), "{}", f.refused[0]);
        assert!(f.refused[1]["error"].as_str().unwrap().contains("start.ask[1]'s words \"Not this time\"") && f.refused[1]["fix"] == "write them shorter, as \"Not this t\"", "{}", f.refused[1]);
        // Split: the long line said in two, the choices after the second.
        let (mut c, _) = conversation_from(&json!({"talk": 1, "say": [{"text": long, "emote": 2, "do": "heal"}]}), &quests()).unwrap();
        let f = fit(&mut c, None, true, &letters);
        assert!(f.refused.is_empty() && f.split.len() == 1, "{:?} {:?}", f.refused, f.split);
        assert_eq!(c.start.say.len(), 2);
        assert_eq!((c.start.say[0].emote, c.start.say[1].emote), (Some(2), None));
        assert_eq!((c.start.say[0].actions.len(), c.start.say[1].actions.clone()), (0, vec!["heal".to_string()]));
        // A line over its list of three isn't split: it is refused.
        let (mut c, _) = conversation_from(&json!({"talk": 1, "say": ["Which one of these will you have?"], "ask": ["Red", "Green", "Blue"]}), &quests()).unwrap();
        let f = fit(&mut c, None, true, &letters);
        assert!(f.refused.len() == 1 && f.refused[0]["error"].as_str().unwrap().contains("with its 3 choices"), "{:?}", f.refused);
        // A speaker's name too long.
        let (mut c, _) = conversation_from(&json!({"talk": 1, "say": [["Sir Aldwin of the Bridge", "Halt."]]}), &quests()).unwrap();
        let f = fit(&mut c, None, false, &letters);
        assert!(f.refused.len() == 1 && f.refused[0]["part"] == "speaker", "{:?}", f.refused);
    }
}
