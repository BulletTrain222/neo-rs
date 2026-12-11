//! Quests as outlines (docs/EDITOR-ROADMAP.md part 81; this build's own, for AIs and scripts, not the game's):
//! `--level-quest WORLD read NAME [--json]` reads a quest of a world back as an outline, and `--level-quest WORLD write
//! FILE.json|-` compiles an outline into the world's own lines (docs/LEVEL-AI.md, "Quests as outlines"); the level
//! scripts' `quest read NAME` and `quest write {JSON}` and the MCP server's `quest_read` and `quest_write` do the same.
//! The outlines themselves are `neopets_sim::quest_outline`; here are their JSON, the file, its versions, and the
//! solver's answer after a write (part 73).
//!
//! A write is all or none, as part 67's operations are: the level is checked as they check it (`level_edit::check` and
//! the disc's things against the kept catalogue), and the file is written only when the outline brings no error, once,
//! through a temporary file, after a version of it is kept (part 64).

use crate::level_editor::{keep_version, land_path, path, received};
use crate::level_tools as lt;
use neopets_sim::level_edit::{self as le, Edits, Once};
use neopets_sim::level_solve::{self as ls, Atlas};
use neopets_sim::quest_outline::{self as qo, Choice, Giver, Line, Make, Needs, Outline, Pick, Refusal, Reading, Said, Spot, Step, Voice, Way, Who};
use serde_json::{Map, Value as J, json};

fn bad(part: &str, error: impl Into<String>, fix: impl Into<String>) -> Refusal {
    Refusal { part: part.to_string(), error: error.into(), fix: fix.into() }
}

/// The keys of an outline, of its giver, of a step, of its needs, of a line and of a choice.
const OUTLINE_KEYS: &[&str] = &["quest", "side", "about", "reward", "at", "make", "giver", "steps", "kept", "from", "world", "allow_disc"];
const GIVER_KEYS: &[&str] = &["who", "needs", "speaker", "say", "ask", "do", "after"];
const STEP_KEYS: &[&str] = &["n", "text", "marker", "reward", "needs", "speaker", "say", "ask", "do", "after"];
const NEEDS_KEYS: &[&str] = &["talk", "pickup", "defeat", "cleared", "wave", "reach", "size", "turn", "shape", "on", "if", "bring", "count", "need", "once", "anytime"];
const LINE_KEYS: &[&str] = &["speaker", "text", "emote", "hero", "do"];
const CHOICE_KEYS: &[&str] = &["choice", "say", "ask", "accept"];

/// The ways a giver or a step is set off: one of them in its needs.
const WAYS: &[&str] = &["talk", "pickup", "defeat", "cleared", "reach", "on"];

// ---------------------------------------------------------------------------------------------------------------
// JSON to an outline.

fn object<'a>(v: &'a J, part: &str, what: &str) -> Result<&'a Map<String, J>, Refusal> {
    v.as_object().ok_or_else(|| bad(part, format!("{what} is an object, not {v}"), format!("give {what} as {{...}} (docs/LEVEL-AI.md, Quests as outlines)")))
}

fn only(o: &Map<String, J>, allowed: &[&str], part: &str) -> Result<(), Refusal> {
    match o.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(k) => Err(bad(part, format!("\"{k}\" isn't one of its keys"), format!("its keys are {}{}", allowed.join(", "), if NEEDS_KEYS.contains(&k.as_str()) && allowed.contains(&"needs") { " (what it needs goes in \"needs\")" } else { "" }))),
        None => Ok(()),
    }
}

fn string(v: &J, part: &str, key: &str) -> Result<String, Refusal> {
    v.as_str().map(str::to_string).ok_or_else(|| bad(part, format!("{key} is a string, not {v}"), format!("give {key} in double quotes")))
}

fn whole(v: &J, part: &str, key: &str) -> Result<u32, Refusal> {
    v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(part, format!("{key} is a whole number, not {v}"), format!("give {key} as a number (0 or more)")))
}

fn flag(v: &J, part: &str, key: &str) -> Result<bool, Refusal> {
    v.as_bool().ok_or_else(|| bad(part, format!("{key} is true or false, not {v}"), format!("give {key}: true (or leave it out)")))
}

fn three(v: &J, part: &str, key: &str) -> Result<[f32; 3], Refusal> {
    let n: Vec<f32> = v.as_array().map(|a| a.iter().filter_map(J::as_f64).map(|x| x as f32).collect()).unwrap_or_default();
    match n.as_slice() {
        [x, y, z] if v.as_array().is_some_and(|a| a.len() == 3) => Ok([*x, *y, *z]),
        _ => Err(bad(part, format!("{key} is [x, y, z], not {v}"), format!("give {key} as three numbers: [0, 0, 5]"))),
    }
}

/// A string, or a list of them (actions, tests, rewards, kept lines).
fn strings(v: &J, part: &str, key: &str) -> Result<Vec<String>, Refusal> {
    match v {
        J::Null => Ok(Vec::new()),
        J::String(s) => Ok(vec![s.clone()]),
        J::Array(a) => a.iter().map(|x| string(x, part, key)).collect(),
        _ => Err(bad(part, format!("{key} is a string or a list of strings, not {v}"), format!("give {key} as [\"...\", \"...\"]"))),
    }
}

/// A piece: its id, or its name in the Hierarchy.
fn pick(v: &J, part: &str, key: &str) -> Result<Pick, Refusal> {
    match v {
        J::Number(_) => Ok(Pick::Id(whole(v, part, key)?)),
        J::String(s) if s.trim().is_empty() => Err(bad(part, format!("{key} is an empty name"), "give a piece's id or its name")),
        J::String(s) => Ok(Pick::Name(s.clone())),
        _ => Err(bad(part, format!("{key} is a piece's id or name, not {v}"), format!("give {key} as a number (the piece's id) or a string (its name in the Hierarchy)"))),
    }
}

fn picks(v: &J, part: &str, key: &str) -> Result<Vec<Pick>, Refusal> {
    match v {
        J::Array(a) => a.iter().map(|x| pick(x, part, key)).collect(),
        _ => Ok(vec![pick(v, part, key)?]),
    }
}

fn who(v: &J, part: &str, key: &str) -> Result<Who, Refusal> {
    match v {
        J::Object(o) => {
            only(o, &["town"], part)?;
            Ok(Who::Town(string(o.get("town").unwrap_or(&J::Null), part, "town")?))
        }
        _ => Ok(Who::Piece(pick(v, part, key)?)),
    }
}

fn once(v: &J, part: &str) -> Result<Once, Refusal> {
    match v {
        J::Bool(true) => Ok(Once::Visit),
        J::Bool(false) | J::Null => Ok(Once::Always),
        J::String(s) if s == "ever" => Ok(Once::Ever),
        J::String(s) if s == "visit" || s == "once" => Ok(Once::Visit),
        _ => Err(bad(part, format!("once is true or \"ever\", not {v}"), "give once: true (the first time each visit) or \"ever\" (the first time in the saved game)")),
    }
}

fn needs_from(v: &J, part: &str) -> Result<Needs, Refusal> {
    let part = &format!("{part}.needs");
    let o = object(v, part, "needs")?;
    only(o, NEEDS_KEYS, part)?;
    let ways: Vec<&str> = WAYS.iter().copied().filter(|k| o.contains_key(*k)).collect();
    if ways.len() > 1 {
        return Err(bad(part, format!("it has {}: needs has one of {}", ways.join(" and "), WAYS.join(", ")), "give one way it is set off, and put the other things that must hold in if (\"if\": [\"item 40 >= 1\"]) or bring"));
    }
    let mut n = Needs::default();
    let get = |k: &str| o.get(k).filter(|v| !v.is_null());
    n.way = match ways.first().copied() {
        Some("talk") => Way::Talk(who(&o["talk"], part, "talk")?),
        Some("pickup") => Way::Pickup(picks(&o["pickup"], part, "pickup")?),
        Some("defeat") => Way::Defeat(picks(&o["defeat"], part, "defeat")?),
        Some("cleared") => Way::Cleared(pick(&o["cleared"], part, "cleared")?, get("wave").map(|w| whole(w, part, "wave")).transpose()?),
        Some("reach") => Way::Reach(match &o["reach"] {
            J::Array(_) => Spot::At(three(&o["reach"], part, "reach")?),
            v => Spot::Piece(pick(v, part, "reach")?),
        }),
        Some("on") => Way::On(string(&o["on"], part, "on")?),
        _ if get("if").is_some() => Way::When,
        _ => Way::Nothing,
    };
    if get("wave").is_some() && !matches!(n.way, Way::Cleared(..)) {
        return Err(bad(part, "wave goes with cleared", "give cleared: the spawner, and wave: the wave"));
    }
    if let Some(t) = get("if") {
        n.tests = strings(t, part, "if")?;
    }
    if let Some(b) = get("bring") {
        let list = match b {
            J::Array(a) => a.clone(),
            _ => vec![b.clone()],
        };
        for x in &list {
            n.bring.push(match x {
                J::Array(p) if p.len() == 2 => (whole(&p[0], part, "bring's item")?, whole(&p[1], part, "bring's count")?),
                J::Number(_) => (whole(x, part, "bring")?, 1),
                _ => return Err(bad(part, format!("bring has {x}"), "give bring as a list of items, each an item's number or [item, how many]: [[40, 1], 43]")),
            });
        }
    }
    if let Some(c) = get("count") {
        n.count = Some(string(c, part, "count")?);
    }
    if let Some(k) = get("need") {
        n.need = Some(whole(k, part, "need")?);
    }
    if let Some(x) = get("once") {
        n.once = once(x, part)?;
    }
    if let Some(x) = get("anytime") {
        n.anytime = flag(x, part, "anytime")?;
    }
    if let Some(x) = get("size") {
        n.size = Some(three(x, part, "size")?);
    }
    if let Some(x) = get("turn") {
        n.turn = Some(three(x, part, "turn")?);
    }
    if let Some(x) = get("shape") {
        n.cylinder = match x.as_str() {
            Some("cylinder") => true,
            Some("box") => false,
            _ => return Err(bad(part, format!("shape is box or cylinder, not {x}"), "give shape: \"box\" or \"cylinder\"")),
        };
    }
    Ok(n)
}

fn voice(w: &str) -> Voice {
    match w {
        "hero" => Voice::Hero,
        "none" | "" => Voice::Nobody,
        n => Voice::Named(n.to_string()),
    }
}

fn line_from(v: &J, part: &str) -> Result<Line, Refusal> {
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
                actions: get("do").map(|x| strings(x, part, "do")).transpose()?.unwrap_or_default(),
            })
        }
        _ => Err(bad(part, format!("a line is {v}"), fix)),
    }
}

fn lines_from(v: Option<&J>, part: &str) -> Result<Vec<Line>, Refusal> {
    match v {
        None | Some(J::Null) => Ok(Vec::new()),
        Some(J::Array(a)) => a.iter().enumerate().map(|(i, l)| line_from(l, &format!("{part}.say[{i}]"))).collect(),
        Some(l) => Ok(vec![line_from(l, &format!("{part}.say"))?]),
    }
}

fn choices_from(v: Option<&J>, part: &str) -> Result<Vec<Choice>, Refusal> {
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(Vec::new()) };
    let J::Array(a) = v else { return Err(bad(part, format!("ask is a list of choices, not {v}"), "give ask as [{\"choice\": \"Yes\", \"accept\": true}, {\"choice\": \"No\"}]")) };
    a.iter()
        .enumerate()
        .map(|(i, c)| {
            let part = &format!("{part}.ask[{i}]");
            match c {
                J::String(s) => Ok(Choice { label: s.clone(), ..Choice::default() }),
                J::Object(o) => {
                    only(o, CHOICE_KEYS, part)?;
                    Ok(Choice {
                        label: string(o.get("choice").unwrap_or(&J::Null), part, "choice")?,
                        say: lines_from(o.get("say"), part)?,
                        ask: choices_from(o.get("ask"), part)?,
                        accept: o.get("accept").filter(|v| !v.is_null()).map(|x| flag(x, part, "accept")).transpose()?.unwrap_or(false),
                    })
                }
                _ => Err(bad(part, format!("a choice is {c}"), "give a choice as {\"choice\": \"Yes\", \"say\": [...], \"accept\": true}")),
            }
        })
        .collect()
}

fn said_from(o: &Map<String, J>, part: &str) -> Result<Said, Refusal> {
    let get = |k: &str| o.get(k).filter(|v| !v.is_null());
    Ok(Said {
        speaker: get("speaker").map(|s| string(s, part, "speaker")).transpose()?,
        say: lines_from(get("say"), part)?,
        ask: choices_from(get("ask"), part)?,
        actions: get("do").map(|x| strings(x, part, "do")).transpose()?.unwrap_or_default(),
        after: get("after").map(|x| strings(x, part, "after")).transpose()?.unwrap_or_default(),
    })
}

/// An outline from its JSON (docs/LEVEL-AI.md, "Quests as outlines").
pub(crate) fn outline_from(v: &J) -> Result<Outline, Refusal> {
    let o = object(v, "outline", "the outline")?;
    only(o, OUTLINE_KEYS, "outline")?;
    let get = |k: &str| o.get(k).filter(|v| !v.is_null());
    let mut out = Outline { name: string(get("quest").unwrap_or(&J::Null), "quest", "quest (the quest's name)")?, ..Outline::default() };
    if let Some(x) = get("side") {
        out.side = flag(x, "side", "side")?;
    }
    if let Some(x) = get("about") {
        out.about = string(x, "about", "about")?;
    }
    if let Some(x) = get("reward") {
        out.reward = strings(x, "reward", "reward")?;
    }
    if let Some(x) = get("at") {
        out.at = Some(three(x, "at", "at")?);
    }
    if let Some(x) = get("make") {
        let list = match x {
            J::Array(a) => a.clone(),
            _ => vec![x.clone()],
        };
        for (i, m) in list.iter().enumerate() {
            let part = format!("make[{i}]");
            let mo = object(m, &part, "a piece made")?;
            let name = string(mo.get("name").unwrap_or(&J::Null), &part, "name (the name the outline gives it by)")?;
            let mut op = m.clone();
            if let Some(x) = op.as_object_mut() {
                x.entry("op").or_insert_with(|| json!("add"));
            }
            if op.get("op").and_then(J::as_str) != Some("add") {
                return Err(bad(&part, "make has add operations alone", "give each piece made as part 67's add operation: {\"kind\": \"point\", \"at\": [0, 0, 5], \"name\": \"The well\"} or {\"line\": \"point _ at 0 0 5\", \"name\": \"The well\"}"));
            }
            let (_, op) = crate::level_op::to_op(&op).map_err(|(e, f)| bad(&part, e, f))?;
            out.make.push(Make { name, op });
        }
    }
    if let Some(g) = get("giver") {
        let go = object(g, "giver", "giver")?;
        only(go, GIVER_KEYS, "giver")?;
        let mut needs = match go.get("needs").filter(|v| !v.is_null()) {
            Some(n) => needs_from(n, "giver")?,
            None => Needs::default(),
        };
        if let Some(w) = go.get("who").filter(|v| !v.is_null()) {
            if needs.way != Way::Nothing && needs.way != Way::When {
                return Err(bad("giver", "it has who and another way in needs", "give who (a character to talk to) or needs' way, not both"));
            }
            needs.way = Way::Talk(who(w, "giver", "who")?);
        }
        out.giver = Some(Giver { needs, said: said_from(go, "giver")? });
    }
    let steps = match get("steps") {
        Some(J::Array(a)) => a.clone(),
        Some(x) => return Err(bad("steps", format!("steps is a list, not {x}"), "give steps as [{\"text\": ..., \"needs\": {...}}, ...]")),
        None => Vec::new(),
    };
    for (i, s) in steps.iter().enumerate() {
        let part = format!("steps[{i}]");
        let so = object(s, &part, "a step")?;
        only(so, STEP_KEYS, &part)?;
        let sget = |k: &str| so.get(k).filter(|v| !v.is_null());
        out.steps.push(Step {
            n: sget("n").map(|x| whole(x, &part, "n")).transpose()?,
            text: string(sget("text").unwrap_or(&J::Null), &part, "text")?,
            marker: sget("marker").map(|x| pick(x, &part, "marker")).transpose()?,
            reward: sget("reward").map(|x| strings(x, &part, "reward")).transpose()?.unwrap_or_default(),
            needs: sget("needs").map(|x| needs_from(x, &part)).transpose()?.unwrap_or_default(),
            said: said_from(so, &part)?,
        });
    }
    if let Some(x) = get("kept") {
        out.kept = strings(x, "kept", "kept")?;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------
// An outline to JSON.

/// A number as the file writes it (an f32 as it reads, not its f64's digits).
fn num(v: f32) -> J {
    let s = format!("{v}");
    match s.parse::<i64>() {
        Ok(i) => json!(i),
        Err(_) => s.parse::<f64>().map_or(json!(v), |f| json!(f)),
    }
}

fn xyz(v: [f32; 3]) -> J {
    J::Array(v.iter().map(|x| num(*x)).collect())
}

fn pick_json(p: &Pick) -> J {
    match p {
        Pick::Id(id) => json!(id),
        Pick::Name(n) => json!(n),
    }
}

fn needs_json(n: &Needs) -> Map<String, J> {
    let mut m = Map::new();
    let list = |l: &[Pick]| if l.len() == 1 { pick_json(&l[0]) } else { J::Array(l.iter().map(pick_json).collect()) };
    match &n.way {
        Way::Nothing | Way::When => {}
        Way::Talk(Who::Piece(p)) => {
            m.insert("talk".into(), pick_json(p));
        }
        Way::Talk(Who::Town(t)) => {
            m.insert("talk".into(), json!({"town": t}));
        }
        Way::Pickup(l) => {
            m.insert("pickup".into(), list(l));
        }
        Way::Defeat(l) => {
            m.insert("defeat".into(), list(l));
        }
        Way::Cleared(p, w) => {
            m.insert("cleared".into(), pick_json(p));
            if let Some(w) = w {
                m.insert("wave".into(), json!(w));
            }
        }
        Way::Reach(Spot::At(a)) => {
            m.insert("reach".into(), xyz(*a));
        }
        Way::Reach(Spot::Piece(p)) => {
            m.insert("reach".into(), pick_json(p));
        }
        Way::On(w) => {
            m.insert("on".into(), json!(w));
        }
    }
    if let Some(c) = &n.count {
        m.insert("count".into(), json!(c));
    }
    if let Some(k) = n.need {
        m.insert("need".into(), json!(k));
    }
    if !n.bring.is_empty() {
        m.insert("bring".into(), J::Array(n.bring.iter().map(|(i, k)| json!([i, k])).collect()));
    }
    if !n.tests.is_empty() || n.way == Way::When {
        m.insert("if".into(), json!(n.tests));
    }
    match n.once {
        Once::Always => {}
        Once::Visit => {
            m.insert("once".into(), json!(true));
        }
        Once::Ever => {
            m.insert("once".into(), json!("ever"));
        }
    }
    if n.anytime {
        m.insert("anytime".into(), json!(true));
    }
    if let Some(s) = n.size {
        m.insert("size".into(), xyz(s));
    }
    if let Some(t) = n.turn {
        m.insert("turn".into(), xyz(t));
    }
    if n.cylinder {
        m.insert("shape".into(), json!("cylinder"));
    }
    m
}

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

fn choice_json(c: &Choice) -> J {
    let mut m = Map::new();
    m.insert("choice".into(), json!(c.label));
    if !c.say.is_empty() {
        m.insert("say".into(), J::Array(c.say.iter().map(line_json).collect()));
    }
    if !c.ask.is_empty() {
        m.insert("ask".into(), J::Array(c.ask.iter().map(choice_json).collect()));
    }
    if c.accept {
        m.insert("accept".into(), json!(true));
    }
    J::Object(m)
}

fn said_into(m: &mut Map<String, J>, s: &Said) {
    if let Some(w) = &s.speaker {
        m.insert("speaker".into(), json!(w));
    }
    if !s.say.is_empty() {
        m.insert("say".into(), J::Array(s.say.iter().map(line_json).collect()));
    }
    if !s.ask.is_empty() {
        m.insert("ask".into(), J::Array(s.ask.iter().map(choice_json).collect()));
    }
    if !s.actions.is_empty() {
        m.insert("do".into(), json!(s.actions));
    }
    if !s.after.is_empty() {
        m.insert("after".into(), json!(s.after));
    }
}

/// An outline as JSON, as `outline_from` reads it.
pub(crate) fn outline_json(o: &Outline) -> Map<String, J> {
    let mut m = Map::new();
    m.insert("quest".into(), json!(o.name));
    if o.side {
        m.insert("side".into(), json!(true));
    }
    if !o.about.is_empty() {
        m.insert("about".into(), json!(o.about));
    }
    if !o.reward.is_empty() {
        m.insert("reward".into(), json!(o.reward));
    }
    if let Some(a) = o.at {
        m.insert("at".into(), xyz(a));
    }
    if let Some(g) = &o.giver {
        let mut gm = Map::new();
        let needs = needs_json(&g.needs);
        if !needs.is_empty() {
            gm.insert("needs".into(), J::Object(needs));
        }
        said_into(&mut gm, &g.said);
        m.insert("giver".into(), J::Object(gm));
    }
    let mut last = 0;
    let steps: Vec<J> = o
        .steps
        .iter()
        .map(|s| {
            let mut sm = Map::new();
            let n = s.n.unwrap_or(last + 1);
            if n != last + 1 {
                sm.insert("n".into(), json!(n));
            }
            last = n;
            sm.insert("text".into(), json!(s.text));
            if let Some(p) = &s.marker {
                sm.insert("marker".into(), pick_json(p));
            }
            if !s.reward.is_empty() {
                sm.insert("reward".into(), json!(s.reward));
            }
            let needs = needs_json(&s.needs);
            if !needs.is_empty() {
                sm.insert("needs".into(), J::Object(needs));
            }
            said_into(&mut sm, &s.said);
            J::Object(sm)
        })
        .collect();
    m.insert("steps".into(), J::Array(steps));
    if !o.kept.is_empty() {
        m.insert("kept".into(), json!(o.kept));
    }
    m
}

/// A quest read back, as its JSON line: the outline, and `from` (not read when it is written back): the world, the
/// quest's id, each part's pieces, the pieces kept as they are, and what each piece the outline names is.
fn reading_json(r: &Reading, e: &Edits, world: u32) -> J {
    let mut m = outline_json(&r.outline);
    let mut parts: Vec<(String, Vec<u32>)> = Vec::new();
    for (role, id) in &r.roles {
        let part = match role {
            qo::Role::Quest => "quest".to_string(),
            qo::Role::Giver | qo::Role::Feed(0, _) => "giver".to_string(),
            qo::Role::Main(n) | qo::Role::Feed(n, _) => format!("step {n}"),
        };
        match parts.iter_mut().find(|(p, _)| *p == part) {
            Some((_, ids)) => ids.push(*id),
            None => parts.push((part, vec![*id])),
        }
    }
    for (_, ids) in &mut parts {
        ids.sort_unstable();
    }
    let refs: Vec<J> = r
        .refs
        .iter()
        .map(|id| {
            let line = le::Edits { pieces: e.pieces.get(id).map(|p| [(*id, p.clone())].into()).unwrap_or_default(), ..Edits::default() };
            let first = neopets_sim::level_ops::piece_block(&line, *id).lines().next().unwrap_or("").to_string();
            let mut x = json!({"id": id, "line": first});
            if let Some(n) = e.names.get(id) {
                x["name"] = json!(n);
            }
            x
        })
        .collect();
    m.insert(
        "from".into(),
        json!({
            "world": world,
            "id": r.quest,
            "parts": parts.iter().map(|(p, ids)| json!({"part": p, "ids": ids})).collect::<Vec<_>>(),
            "kept": r.kept,
            "refs": refs,
        }),
    );
    J::Object(m)
}

// ---------------------------------------------------------------------------------------------------------------
// The tools.

fn level_text(world: u32) -> Result<String, (String, String)> {
    let file = path(world);
    std::fs::read_to_string(&file).map_err(|e| (format!("{}: {e}", lt::shown(&file)), "name one of the user's worlds (--level-catalog userworld lists them), or a disc world whose file of changes has quests".into()))
}

/// Quest `name` of world `world` read back: one JSON line, the outline (with `from`), or `{"error", "fix"}`. For the
/// MCP server and the level scripts.
pub(crate) fn read_quest(world: u32, name: &str) -> Vec<J> {
    let text = match level_text(world) {
        Ok(t) => t,
        Err((error, fix)) => return vec![json!({"error": error, "fix": fix})],
    };
    let (e, _) = Edits::parse(&text);
    match qo::read(&e, name) {
        Ok(r) => vec![reading_json(&r, &e, world)],
        Err((error, fix)) => vec![json!({"error": error, "fix": fix})],
    }
}

/// An outline written over world `world` (`input` its JSON): the outline's answer line, `{"outline": NAME, "ok":
/// true, "world", "written", "replaced", "id", "giver", "steps": [{"step", "id", "counts"}], "made", "reused", "kept",
/// "removed", "warnings", "errors", "finished", "file", "version"}`, then the solver's lines on the world as written
/// (`level_tools::solve_json`); or each refusal `{"error", "fix", "part"}`, then `{"outline": NAME, "ok": false,
/// "written": false}`. For the MCP server (which calls it in-process) and the level scripts.
pub(crate) fn write_quest(world: u32, input: &J, allow_disc: bool, atlas: &dyn Atlas) -> Vec<J> {
    let name = input.get("quest").and_then(J::as_str).unwrap_or("").to_string();
    let refused = |errs: Vec<Refusal>| -> Vec<J> { errs.iter().map(|r| json!({"error": r.error, "fix": r.fix, "part": r.part})).chain([json!({"outline": name, "ok": false, "world": world, "written": false})]).collect() };
    let allow_disc = allow_disc || input.get("allow_disc").and_then(J::as_bool) == Some(true);
    let user = crate::play::quests::is_user_world(world);
    if !user && !allow_disc {
        return refused(vec![bad("world", format!("world {world} isn't one of the user's (91000 to 91999)"), "give one of the user's worlds (--level-new \"NAME\" makes one), or allow_disc to write into the file of changes to a world of the disc")]);
    }
    if world == crate::play::race::RACE_WORLD {
        return refused(vec![bad("world", "the Whinny races' racetrack is built in code", "write the quest in another world")]);
    }
    if received().is_some() {
        return refused(vec![bad("world", "this computer is in the host's game, whose levels are the host's", "write the quest on the host's computer")]);
    }
    let o = match outline_from(input) {
        Ok(o) => o,
        Err(r) => return refused(vec![r]),
    };
    let file = path(world);
    let more = lt::kept_catalog_check();
    let check = |t: &str, e: &Edits| more.as_ref().map_or_else(Vec::new, |f| f(t, e, world));
    // Another program (the editor) may write the file meanwhile: then the outline goes over what that wrote.
    for _ in 0..3 {
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !user => String::new(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return refused(vec![bad("world", format!("there is no world {world} of the user's (no {})", lt::shown(&file)), "--level-new \"NAME\" makes one, and prints its number")]);
            }
            Err(e) => return refused(vec![bad("world", format!("{}: {e}", lt::shown(&file)), "check the levels folder")]),
        };
        let c = match qo::compile(&text, world, user, &o, &check) {
            Ok(c) => c,
            Err(r) => return refused(r),
        };
        let mut version = None;
        if c.changed {
            if std::fs::read_to_string(&file).unwrap_or_default() != text {
                continue;
            }
            if !text.is_empty() {
                match keep_version(world, &(text.clone(), std::fs::read(land_path(world)).ok()), false) {
                    Ok(v) => version = v,
                    Err(e) => return refused(vec![bad("world", format!("a version of the world couldn't be kept ({e}), so nothing was written"), "check the levels folder's versions folder")]),
                }
            }
            if let Err(e) = crate::level_op::write(&file, &c.text) {
                return refused(vec![bad("world", format!("{}: {e}; nothing was written", lt::shown(&file)), "try again (another program may hold the file)")]);
            }
        }
        let solved = ls::solve_text(world, &c.text, atlas, ls::MOST);
        let pairs = |v: &[(String, u32)]| v.iter().map(|(n, id)| json!({"name": n, "id": id})).collect::<Vec<_>>();
        let mut s = json!({
            "outline": o.name,
            "ok": true,
            "world": world,
            "written": c.changed,
            "replaced": c.replaced,
            "id": c.quest,
            "giver": c.giver,
            "steps": c.steps.iter().map(|s| json!({"step": s.n, "id": s.main, "counts": s.feeders})).collect::<Vec<_>>(),
            "made": pairs(&c.made),
            "reused": pairs(&c.reused),
            "kept": c.kept,
            "removed": c.removed,
            "warnings": c.warnings,
            "errors": c.problems.iter().filter(|p| p.error).count(),
            "finished": solved.finished,
            "file": lt::shown(&file),
        });
        if !c.giver_feeders.is_empty() {
            s["giver_counts"] = json!(c.giver_feeders);
        }
        if let Some(v) = version {
            s["version"] = json!(lt::shown(&v));
        }
        let mut out = vec![s];
        out.extend(lt::solve_json(&solved));
        return out;
    }
    refused(vec![bad("world", "the file kept changing while the outline was written (another program writing it)", "write it again once the other program is done")])
}

/// `--level-quest WORLD read NAME [--json]` and `--level-quest WORLD write FILE.json|- [--allow-disc]`.
pub(crate) fn run(rest: &[String]) -> i32 {
    use std::io::{Read as _, Write as _};
    let say = |v: &J| {
        let _ = writeln!(std::io::stdout(), "{v}");
    };
    let json = rest.iter().any(|a| a == "--json");
    let allow_disc = rest.iter().any(|a| a == "--allow-disc");
    let words: Vec<&str> = rest.iter().map(String::as_str).filter(|a| *a != "--json" && *a != "--allow-disc").collect();
    let usage = "--level-quest WORLD read NAME [--json], or --level-quest WORLD write FILE.json|- [--allow-disc] (docs/LEVEL-AI.md, Quests as outlines)";
    let fail = |error: String, fix: &str, code: i32| {
        if json || words.get(1) == Some(&"write") {
            say(&json!({"error": error, "fix": fix}));
        } else {
            eprintln!("{error} ({fix})");
        }
        code
    };
    let Some(world) = words.first().and_then(|w| w.parse::<u32>().ok()) else { return fail("--level-quest needs a world's number".into(), usage, 2) };
    match words.get(1).copied() {
        Some("read") => {
            let name = words[2..].join(" ");
            let name = name.trim().trim_matches('"');
            if name.is_empty() {
                let quests = level_text(world).map(|t| Edits::parse(&t).0.pieces.values().filter_map(|p| if let le::Piece::Quest(q) = p { Some(format!("\"{}\"", q.name)) } else { None }).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                return fail("read needs the quest's name".into(), &format!("--level-quest {world} read \"NAME\" (its quests: {})", if quests.is_empty() { "none".into() } else { quests }), 2);
            }
            if json {
                let out = read_quest(world, name);
                out.iter().for_each(&say);
                return i32::from(out.first().is_some_and(|v| v.get("error").is_some()));
            }
            let text = match level_text(world) {
                Ok(t) => t,
                Err((error, fix)) => return fail(error, &fix, 1),
            };
            let (e, _) = Edits::parse(&text);
            match qo::read(&e, name) {
                Ok(r) => {
                    let _ = write!(std::io::stdout(), "{}", r.outline.text(&e.names));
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
                    say(&json!({"error": e, "fix": "give the outline as one JSON object (docs/LEVEL-AI.md, Quests as outlines; --level-quest WORLD read NAME --json gives one to start from)"}));
                    return 2;
                }
            };
            let answers = write_quest(world, &input, allow_disc, &lt::SolveAtlas::new());
            answers.iter().for_each(&say);
            i32::from(!answers.iter().any(|a| a.get("outline").is_some() && a.get("ok") == Some(&J::Bool(true))))
        }
        _ => fail("--level-quest needs read or write after the world".into(), usage, 2),
    }
}

/// A level script's `quest read NAME` and `quest write {JSON}` (docs/LEVEL-AI.md, Scripts): on the world being edited
/// (`pack`), or for a write the one its outline names as "world". The answers, each a line of JSON.
pub(crate) fn script_quest(rest: &str, pack: u32) -> Vec<String> {
    let rest = rest.trim();
    let answers = if let Some(name) = rest.strip_prefix("read") {
        let name = name.trim().trim_matches('"');
        if name.is_empty() { vec![json!({"error": "quest read needs the quest's name", "fix": "quest read The broken sword"})] } else { read_quest(pack, name) }
    } else if let Some(text) = rest.strip_prefix("write") {
        match serde_json::from_str::<J>(text.trim()) {
            Ok(v) => {
                let world = v.get("world").and_then(J::as_u64).and_then(|w| u32::try_from(w).ok()).unwrap_or(pack);
                write_quest(world, &v, false, &lt::SolveAtlas::new())
            }
            Err(e) => vec![json!({"error": format!("the outline isn't JSON: {e}"), "fix": "write quest write then the outline as one JSON object, on one line"})],
        }
    } else {
        vec![json!({"error": format!("quest {rest}: quest read NAME or quest write {{JSON}}"), "fix": "quest read The broken sword, or quest write {\"quest\": ..., \"steps\": [...]}"})]
    };
    answers.iter().map(J::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_reads_as_an_outline_and_back() {
        let v = json!({
            "quest": "Lucy's neggs",
            "side": true,
            "reward": "money 50",
            "make": [{"kind": "point", "at": [20, 0, 20], "name": "The well"}],
            "giver": {"who": "Lucy", "say": ["Will you help?"], "ask": [{"choice": "Yes", "say": ["Thank you!"], "accept": true}, "No"]},
            "steps": [
                {"text": "Go to the well", "marker": "The well", "needs": {"reach": "The well", "size": [4, 4, 4]}, "say": [["none", "The well is dry."]]},
                {"text": "Find 2 neggs", "needs": {"pickup": [2, 3], "count": "neggs"}},
                {"n": 5, "text": "Bring them to Lucy", "marker": 1, "reward": ["item 60 2"], "needs": {"talk": 1, "bring": [[153, 2]], "once": "ever"}, "say": ["My neggs!", {"speaker": "hero", "text": "Here you are.", "hero": 3}], "after": "heal"}
            ]
        });
        let o = outline_from(&v).unwrap();
        assert_eq!(o.reward, vec!["money 50".to_string()]);
        assert_eq!(o.make[0].name, "The well");
        let g = o.giver.as_ref().unwrap();
        assert_eq!(g.needs.way, Way::Talk(Who::Piece(Pick::Name("Lucy".into()))));
        assert!(g.said.ask[0].accept && !g.said.ask[1].accept && g.said.ask[1].label == "No");
        assert_eq!(o.steps[0].needs.way, Way::Reach(Spot::Piece(Pick::Name("The well".into()))));
        assert_eq!(o.steps[0].said.say[0], Line::new(Voice::Nobody, "The well is dry."));
        assert_eq!((o.steps[1].needs.count.as_deref(), o.steps[2].n, o.steps[2].needs.once), (Some("neggs"), Some(5), Once::Ever));
        assert_eq!(o.steps[2].said.say[1].hero, Some(3));
        // Back to JSON and read again: the same outline (make isn't written back: a reading names pieces by id).
        let back = outline_from(&J::Object(outline_json(&o))).unwrap();
        assert_eq!(back, Outline { make: Vec::new(), ..o });
    }

    #[test]
    fn mistakes_in_the_json_are_named() {
        let e = outline_from(&json!({"quest": "Q", "steps": [{"text": "A", "pickup": 3}]})).unwrap_err();
        assert!(e.part == "steps[0]" && e.fix.contains("needs"), "{e:?}");
        let e = outline_from(&json!({"quest": "Q", "steps": [{"text": "A", "needs": {"talk": 1, "pickup": 3}}]})).unwrap_err();
        assert!(e.part == "steps[0].needs" && e.error.contains("talk and pickup"), "{e:?}");
        let e = outline_from(&json!({"steps": []})).unwrap_err();
        assert_eq!(e.part, "quest");
        let e = outline_from(&json!({"quest": "Q", "make": [{"op": "move", "id": 1, "name": "X"}]})).unwrap_err();
        assert_eq!(e.part, "make[0]");
    }
}
