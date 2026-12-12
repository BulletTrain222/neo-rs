//! The game's own quests, listed from the disc (docs/EDITOR-ROADMAP.md part 125; `neopets_sim::game_quests`):
//!
//! - `--level-game-quests [story|side] [WORDS...] [--summary] [--json]`: each quest of the game (its rows of the quest
//!   table that share a title), with its steps in the journal's words, the flags that start, move on and finish it,
//!   the areas its markers show in and the disc's worlds of those areas, the characters and items its words name, and
//!   how it joins the others; then what they have in common (the survey), and what isn't known. `story` or `side`
//!   lists only those; WORDS only quests whose name has them all; `--summary` only the last line.
//! - the level scripts' `gamequests [story|side] [WORDS...] [--summary]` and the MCP server's `game_quests`
//!   (in-process, through `answers`).
//!
//! Everything comes from the disc at run time: the quest rows, area names, item names and stage table from the design
//! tables (resource 533), the worlds and names from the catalogue (`level_tools::Catalog`). Nothing of it is kept in
//! this build's source.

use crate::level_tools::Catalog;
use neopets_data::design::DesignTables;
use neopets_sim::game_quests as gq;
use serde_json::{Value, json};

/// A line to standard output; a reader that stops early (`| head`) just ends the listing.
macro_rules! out {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($t)*);
    }};
}

const USAGE: &str = "--level-game-quests [story|side] [WORDS...] [--summary] [--json] (docs/LEVEL-AI.md, How the game's quests are shaped)";

/// Which quests are listed: story or side ones only, ones whose name has all these words (any case), and whether only
/// the survey is wanted.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Filter {
    pub(crate) side: Option<bool>,
    pub(crate) words: Vec<String>,
    pub(crate) summary: bool,
}

impl Filter {
    /// From the command's (or the script's) words; a word starting `--` other than `--summary` and `--json` is refused.
    pub(crate) fn of(words: &[&str]) -> Result<Filter, String> {
        let mut f = Filter::default();
        for &w in words {
            match w {
                "--json" => {}
                "--summary" => f.summary = true,
                "story" if f.words.is_empty() && f.side.is_none() => f.side = Some(false),
                "side" if f.words.is_empty() && f.side.is_none() => f.side = Some(true),
                w if w.starts_with("--") => return Err(format!("{w} isn't a word of --level-game-quests")),
                w => f.words.push(w.to_lowercase()),
            }
        }
        Ok(f)
    }

    fn takes(&self, q: &gq::GameQuest) -> bool {
        let name = q.name.to_lowercase();
        self.side.is_none_or(|s| s == q.side) && self.words.iter().all(|w| name.contains(w.as_str()))
    }
}

/// The quest rows (table 1) as the map and journal read them.
fn rows(design: &DesignTables) -> Vec<neopets_sim::mappage::Quest> {
    let Some(t) = design.tables.get(1) else { return Vec::new() };
    let text = |p: u32| t.string(p).map(<[u8]>::to_vec).unwrap_or_default();
    (0..t.count).filter_map(|i| t.record(i)).filter_map(|r| neopets_sim::mappage::Quest::read(r, &text)).collect()
}

/// A name of the catalogue's that names someone: not the stand-ins this build writes for the nameless ("Unnamed,
/// type 102", "Wild petpet, kind 0", "World 685") and not the hero's "Hero".
fn a_name(n: &str) -> Option<String> {
    let n = n.trim();
    let stand_in = n.starts_with("Unnamed") || n.starts_with("Wild petpet") || n.contains(", type ") || n.contains(", kind ") || n.starts_with("World ") || n == "Hero";
    (!n.is_empty() && !stand_in).then(|| n.to_string())
}

/// What the disc tells beside the rows (`gq::Known`), and the catalogue's talk lines' lengths in words.
fn known(design: &DesignTables, cat: Option<&Catalog>) -> (gq::Known, Vec<usize>) {
    let mut k = gq::Known {
        areas: (0..neopets_sim::mappage::AREAS).map(|m| design.location_name(m).map(|b| b.iter().map(|&c| char::from(c)).collect::<String>().trim().to_string()).unwrap_or_default()).collect(),
        act_ends: gq::ACT_END_STAGES.iter().map(|&s| design.stage_flags(s)).collect(),
        ..gq::Known::default()
    };
    let items = design.tables.first().map_or(0, |t| t.count);
    k.items = (0..items.min(u16::MAX as usize)).filter_map(|i| Some((i as u16, design.item_name(i as u16)?.iter().map(|&c| char::from(c)).collect::<String>().trim().to_string()))).filter(|(_, n)| !n.is_empty()).collect();
    let mut line_words = Vec::new();
    let Some(cat) = cat else { return (k, line_words) };
    let mut names: Vec<String> = Vec::new();
    let mut add = |n: Option<String>| {
        if let Some(n) = n.filter(|n| !names.contains(n)) {
            names.push(n);
        }
    };
    for l in &cat.lines {
        let mut w = l.splitn(2, ' ');
        let (kind, rest) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
        match kind {
            // `world PACK NAME`
            "world" => {
                if let Some((p, n)) = rest.split_once(' ').and_then(|(p, n)| Some((p.parse::<u32>().ok()?, n))) {
                    k.worlds.push((p, n.trim().to_string()));
                }
            }
            // `character REGION RECORD NAME (GROUP)`
            "character" => {
                let n = rest.splitn(3, ' ').nth(2).unwrap_or("");
                add(a_name(n.rsplit_once(" (").map_or(n, |(n, _)| n)));
            }
            // `townsfolk PACK NAME (AREA)`
            "townsfolk" => {
                let n = rest.split_once(' ').map_or("", |(_, n)| n);
                add(a_name(n.rsplit_once(" (").map_or(n, |(n, _)| n)));
            }
            // `line PACK N SPEAKER: WORDS` (or the words alone)
            "line" => {
                let t = rest.splitn(3, ' ').nth(2).unwrap_or("");
                let (speaker, said) = match t.split_once(": ") {
                    Some((s, said)) if s.len() <= 40 => (Some(s), said),
                    _ => (None, t),
                };
                add(speaker.and_then(a_name));
                line_words.push(said.split_whitespace().count());
            }
            _ => {}
        }
    }
    k.names = names;
    (k, line_words)
}

/// The median and the most of some counts.
fn middle(mut v: Vec<usize>) -> Value {
    if v.is_empty() {
        return Value::Null;
    }
    v.sort_unstable();
    json!({"median": v[v.len() / 2], "most": v[v.len() - 1], "count": v.len()})
}

/// What isn't known of a quest from the disc's data, said once in the summary.
const UNKNOWN: &[&str] = &[
    "what each quest gives: the game's rewards (items, Neopoints, opened ways) are given by its level scripts, which this build doesn't read as data; items lists the items a quest's words name, which may be fetched, delivered or given",
    "which world's script sets each flag: the steps' worlds are the disc's worlds of the area each step's map marker shows in (its scene id), the step may be done in a neighbouring world of that area or of another, and a step with no area (-1) has none",
    "who gives each step: characters lists the names of the catalogue's characters, townsfolk and speakers that a quest's journal words give; a step that names no one may still be a talk",
    "what a step asks: kind is this build's reading of the step's words (talk, fetch, deliver, defeat, reach, find, rescue, task, cutscene, other), not a field of the disc's",
    "whether a quest can be played: the rows are listed as the disc has them, and some of the game's quests can't be started from a new game, or have steps done out of order (SPEC-0049 says which, where it knows)",
];

/// The answers: one JSON object a quest that `filter` takes (unless it wants the summary only), then the summary. The
/// catalogue gives the worlds and the names; without it they are left empty and the summary says why.
pub(crate) fn answers(design: &DesignTables, cat: Result<&Catalog, &str>, filter: &Filter) -> Vec<Value> {
    let rows = rows(design);
    if rows.is_empty() {
        return vec![json!({"error": "the disc's quest table (resource 533, table 1) has no rows", "fix": "check the game's ISO (Set-ISO.cmd; --level-catalog reads it too)"})];
    }
    let (known, line_words) = known(design, cat.ok());
    let all = gq::quests(&rows, &known);
    let listed: Vec<&gq::GameQuest> = all.iter().filter(|q| filter.takes(q)).collect();
    let item_name = |i: u16| known.items.iter().find(|(id, _)| *id == i).map(|(_, n)| n.clone());
    let mut out = Vec::new();
    if !filter.summary {
        for q in &listed {
            out.push(quest_json(q, &item_name));
        }
    }
    let survey = |qs: Vec<&gq::GameQuest>| survey_json(&gq::survey(qs));
    let mut notes: Vec<String> = Vec::new();
    if let Err(e) = cat {
        notes.push(format!("the catalogue couldn't be read ({e}), so no quest has worlds or characters (--level-catalog reads the disc's worlds once)"));
    }
    if listed.is_empty() {
        notes.push(format!("no quest is {}{}", filter.side.map_or("", |s| if s { "a side quest " } else { "a story quest " }), if filter.words.is_empty() { String::new() } else { format!("named with \"{}\"", filter.words.join(" ")) }));
    }
    out.push(json!({
        "quests": listed.len(),
        "story": listed.iter().filter(|q| !q.side).count(),
        "side": listed.iter().filter(|q| q.side).count(),
        "steps": listed.iter().map(|q| q.steps.len()).sum::<usize>(),
        "of": all.len(),
        "survey": {
            "all": survey(listed.clone()),
            "story": survey(listed.iter().copied().filter(|q| !q.side).collect()),
            "side": survey(listed.iter().copied().filter(|q| q.side).collect()),
        },
        "lines": middle(line_words),
        "known": [
            "name, steps and their words: the quest table's rows (one quest is the rows that share a title, in table order)",
            "flags: each row's start and done flags; start, advance and finish say which start it, move it on and finish it",
            "marker, area, map and worlds: the row's map marker, its scene id's area name and place, and the disc's worlds of that area (the catalogue's)",
            "act: the stage table's stages that end acts 1, 2 and 3 (a story quest in none is act 4)",
            "after, during, leads_to and opened_with: quests joined by their flags",
            "lines: the words of the game's talk lines (the catalogue's), for their length",
        ],
        "unknown": UNKNOWN,
        "notes": notes,
    }));
    out
}

/// One quest's JSON line.
fn quest_json(q: &gq::GameQuest, item_name: &dyn Fn(u16) -> Option<String>) -> Value {
    let steps: Vec<Value> = q
        .steps
        .iter()
        .map(|s| {
            json!({
                "row": s.row,
                "text": s.text,
                "kind": s.kind,
                "start": s.start,
                "done": s.done,
                "listed": s.start.is_some() && s.done.is_some(),
                "marker": s.marker,
                "area": s.area,
                "area_name": s.area_name,
                "map": s.map,
                "worlds": s.worlds,
                "characters": s.names,
                "items": s.items,
            })
        })
        .collect();
    json!({
        "quest": q.name,
        "side": q.side,
        "act": q.act,
        "rows": q.steps.iter().map(|s| s.row).collect::<Vec<_>>(),
        "shape": q.shape,
        "flags": {"start": q.start, "advance": q.advance, "finish": q.finish},
        "steps": steps,
        "areas": q.areas,
        "area_changes": q.area_changes,
        "returns": q.returns,
        "worlds": q.worlds,
        "characters": q.names,
        "hand_ons": q.hand_ons,
        "items": q.items.iter().map(|&i| json!({"item": i, "name": item_name(i)})).collect::<Vec<_>>(),
        "money": q.money,
        "gives": Value::Null,
        "after": q.after,
        "during": q.during,
        "leads_to": q.leads_to,
        "opened_with": q.opened_with,
    })
}

fn survey_json(s: &gq::Survey) -> Value {
    let keyed = |m: &std::collections::BTreeMap<usize, usize>| m.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<String, Value>>();
    json!({
        "quests": s.quests,
        "steps": s.steps,
        "steps_per_quest": keyed(&s.steps_per_quest),
        "areas_per_quest": keyed(&s.areas_per_quest),
        "shapes": s.shapes,
        "acts": s.acts.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<String, Value>>(),
        "step_kinds": s.kinds,
        "markers": s.markers,
        "returning": s.returning,
        "after_another": s.after_another,
        "during_another": s.during_another,
        "opened_together": s.opened_together,
        "leading_on": s.leading_on,
        "with_characters": s.with_names,
        "with_hand_ons": s.with_hand_ons,
        "with_items": s.with_items,
        "with_money": s.with_money,
        "title_words": {"median": s.title_words.0, "most": s.title_words.1},
        "step_words": {"median": s.step_words.0, "most": s.step_words.1},
    })
}

/// The design tables read from the disc (resource 533), as `--level-catalog` reads the disc.
fn design_from_disc() -> Result<DesignTables, String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let iso = neopets_data::iso_path(&root, None)?;
    let mut disc = neopets_data::Disc::open(&iso)?;
    disc.verify_neopets()?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
    DesignTables::parse(&index.read(&mut disc, neopets_data::design::RESOURCE)?)
}

/// The answers read from the disc and the catalogue, for the command line and the MCP server (`cat`: its catalogue).
pub(crate) fn from_disc(cat: Result<&Catalog, &str>, filter: &Filter) -> Vec<Value> {
    match design_from_disc() {
        Ok(d) => answers(&d, cat, filter),
        Err(e) => vec![json!({"error": format!("the disc couldn't be read: {e}"), "fix": "set the game's ISO (Set-ISO.cmd, or private/iso-path.txt)"})],
    }
}

/// The answers as words for people: each quest a few lines, then the summary.
fn as_text(answers: &[Value]) {
    for a in answers {
        if let Some(e) = a.get("error") {
            out!("{}\n  fix: {}", e.as_str().unwrap_or(""), a["fix"].as_str().unwrap_or(""));
            continue;
        }
        let list = |v: &Value| v.as_array().map(|a| a.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string)).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        if let Some(name) = a.get("quest").and_then(Value::as_str) {
            let act = a["act"].as_u64().map_or(String::new(), |n| format!(", act {n}"));
            let areas = list(&a["areas"]);
            out!(
                "{} \"{name}\" ({}{act}): {} step{}, {}{}",
                if a["side"] == true { "Side quest" } else { "Story quest" },
                if a["side"] == true { "side" } else { "story" },
                a["steps"].as_array().map_or(0, Vec::len),
                if a["steps"].as_array().map_or(0, Vec::len) == 1 { "" } else { "s" },
                a["shape"].as_str().unwrap_or(""),
                if areas.is_empty() { String::new() } else { format!(", in {areas}") }
            );
            for (i, s) in a["steps"].as_array().into_iter().flatten().enumerate() {
                let f = |k: &str| s[k].as_u64().map_or("-".to_string(), |n| n.to_string());
                let place = match (s["area_name"].as_str(), s["marker"].as_str()) {
                    (Some(n), Some(m)) => format!("; {m} marker in {n}"),
                    (Some(n), None) => format!("; in {n}, no marker"),
                    (None, Some(m)) => format!("; {m} marker, no area"),
                    (None, None) => String::new(),
                };
                let worlds = list(&s["worlds"]);
                out!("  {}. [{}] {} (flags {} -> {}{place}{})", i + 1, s["kind"].as_str().unwrap_or(""), s["text"].as_str().unwrap_or(""), f("start"), f("done"), if worlds.is_empty() { String::new() } else { format!(", worlds {worlds}") });
            }
            let mut joins = Vec::new();
            for (k, said) in [("after", "after"), ("during", "during"), ("leads_to", "leads to"), ("opened_with", "opened with")] {
                let l = list(&a[k]);
                if !l.is_empty() {
                    joins.push(format!("{said} {l}"));
                }
            }
            let or_none = |v: &Value| Some(list(v)).filter(|l| !l.is_empty()).unwrap_or_else(|| "none".into());
            out!("  flags: starts {}, moves on {}, finishes {}{}", or_none(&a["flags"]["start"]), or_none(&a["flags"]["advance"]), or_none(&a["flags"]["finish"]), if joins.is_empty() { String::new() } else { format!("; {}", joins.join("; ")) });
            let chars = list(&a["characters"]);
            let items: Vec<String> = a["items"].as_array().into_iter().flatten().map(|i| i["name"].as_str().map_or_else(|| format!("item {}", i["item"]), str::to_string)).collect();
            if !chars.is_empty() || !items.is_empty() {
                out!("  its words name: {}", [chars, items.join(", ")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; "));
            }
            continue;
        }
        // The summary.
        let s = &a["survey"]["all"];
        out!(
            "\n{} quests ({} story, {} side; {} steps) of the game's {}.",
            a["quests"], a["story"], a["side"], a["steps"], a["of"]
        );
        let map = |v: &Value| v.as_object().map(|m| m.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        out!("Steps a quest: {}.", map(&s["steps_per_quest"]));
        out!("Areas a quest: {}.", map(&s["areas_per_quest"]));
        out!("Shapes: {}.", map(&s["shapes"]));
        out!("Kinds of step (read from their words): {}.", map(&s["step_kinds"]));
        out!(
            "Joined: {} start when another finishes, {} while another goes on, {} start with another, {} lead on to another; {} come back to an area they left.",
            s["after_another"], s["during_another"], s["opened_together"], s["leading_on"], s["returning"]
        );
        out!("Words: a title {} words at the median, a step {} (at most {}); the game's talk lines {} words at the median.", s["title_words"]["median"], s["step_words"]["median"], s["step_words"]["most"], a["lines"]["median"]);
        for n in a["notes"].as_array().into_iter().flatten() {
            out!("Note: {}", n.as_str().unwrap_or(""));
        }
        out!("Not known:");
        for u in a["unknown"].as_array().into_iter().flatten() {
            out!("- {}", u.as_str().unwrap_or(""));
        }
    }
}

/// `--level-game-quests [story|side] [WORDS...] [--summary] [--json]`.
pub(crate) fn command(rest: &[String]) -> i32 {
    let json = rest.iter().any(|a| a == "--json");
    let words: Vec<&str> = rest.iter().map(String::as_str).collect();
    let filter = match Filter::of(&words) {
        Ok(f) => f,
        Err(e) => {
            let v = json!({"error": e, "fix": USAGE});
            if json {
                out!("{v}");
            } else {
                eprintln!("{e}\n{USAGE}");
            }
            return 2;
        }
    };
    let cat = Catalog::get(false);
    let answers = from_disc(cat.as_ref().map_err(String::as_str), &filter);
    let failed = answers.first().is_some_and(|a| a.get("error").is_some());
    if json {
        for a in &answers {
            out!("{a}");
        }
    } else {
        as_text(&answers);
    }
    i32::from(failed)
}

/// The script's `gamequests [story|side] [WORDS...] [--summary]`: the answers from the game's own tables (no second
/// read of the disc) and the catalogue.
pub(crate) fn script(words: &str, design: &DesignTables) -> Vec<Value> {
    let w: Vec<&str> = words.split_whitespace().collect();
    match Filter::of(&w) {
        Ok(f) => {
            let cat = Catalog::get(false);
            answers(design, cat.as_ref().map_err(String::as_str), &f)
        }
        Err(e) => vec![json!({"error": e, "fix": "gamequests [story|side] [WORDS...] [--summary]"})],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_words_choose_the_quests() {
        assert_eq!(Filter::of(&["side", "Neggs", "--json"]).unwrap(), Filter { side: Some(true), words: vec!["neggs".into()], summary: false });
        assert_eq!(Filter::of(&["--summary"]).unwrap(), Filter { summary: true, ..Filter::default() });
        // "side" after a word is a word of the name.
        assert_eq!(Filter::of(&["the", "side"]).unwrap().side, None);
        assert!(Filter::of(&["--rows"]).is_err());
        let q = |name: &str, side: bool| gq::GameQuest { name: name.into(), side, ..gq::quests(&[neopets_sim::mappage::Quest { title: b"x".to_vec(), ..Default::default() }], &gq::Known::default())[0].clone() };
        let f = Filter::of(&["story", "nell"]).unwrap();
        assert!(f.takes(&q("Nell's Neggs", false)));
        assert!(!f.takes(&q("Nell's Neggs", true)));
        assert!(!f.takes(&q("Mill", false)));
    }

    #[test]
    fn the_catalogue_names_people_not_stand_ins() {
        assert_eq!(a_name(" Master Gale "), Some("Master Gale".into()));
        for n in ["Unnamed, type 102 variant 0", "Wild petpet, kind 0 (type 100 variant 0)", "World 685", "Hero", ""] {
            assert_eq!(a_name(n), None, "{n}");
        }
        let cat = Catalog {
            lines: vec![
                "world 91500 Reed Village".into(),
                "world 91501 World 91501".into(),
                "character 534 0 Wild petpet, kind 0 (type 100 variant 0) (Boss/other)".into(),
                "character 536 1 Miller Brand (NPC)".into(),
                "townsfolk 91500 Nell (Reed Village)".into(),
                "line 91500 0 Nell: Have you seen my neggs?".into(),
                "line 91500 1 Hero: Not yet.".into(),
                "line 91500 2 Just words".into(),
                "model 91500 3 about 1.0 x 1.0 x 1.0 (Reed Village)".into(),
            ],
        };
        let (k, words) = known(&DesignTables::default(), Some(&cat));
        assert_eq!(k.worlds, vec![(91500, "Reed Village".to_string()), (91501, "World 91501".to_string())]);
        assert_eq!(k.names, vec!["Miller Brand".to_string(), "Nell".to_string()]);
        assert_eq!(words, vec![5, 2, 2]);
        assert_eq!(k.areas.len(), neopets_sim::mappage::AREAS);
    }

    #[test]
    fn no_quest_table_is_an_error_with_a_fix() {
        let a = answers(&DesignTables::default(), Err("no disc"), &Filter::default());
        assert_eq!(a.len(), 1);
        assert!(a[0]["error"].as_str().unwrap().contains("quest table"));
        assert!(a[0]["fix"].is_string());
    }
}
