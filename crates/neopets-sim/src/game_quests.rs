//! How the game's own quests are shaped (docs/EDITOR-ROADMAP.md part 125): the quest rows (SPEC-0049 Quest rows,
//! table 1 of resource 533) put together into quests, with what this build can say of each. The rows and the names
//! come from the disc at run time (the app reads them; this module only works on what it is given, so its tests use
//! made-up rows): a quest is the rows that share a title (SPEC-0049: a multi-step quest repeats its title on each of
//! its rows), in table order; its flags are the rows' start and done flags; its places are the rows' scene ids (the
//! area its map marker shows in, SPEC-0058) and the disc's worlds of that area; the characters and items are the
//! names its journal words give.
//!
//! What a step is (talk, fetch, deliver, defeat, ...) is this build's own reading of the journal's words (`step_kind`),
//! not the game's: the quest rows have no such field. The game's rewards and the worlds whose scripts set each flag
//! are in its level scripts, which this build doesn't read as data, so they are not here.

use crate::mappage::Quest;
use std::collections::BTreeMap;

/// What the disc tells beside the quest rows, read by the app: the map areas' names (table 5, by area id), the disc's
/// worlds with their areas' names (the catalogue's `world` lines), the characters' names (the catalogue's characters,
/// townsfolk and speakers of lines), the items' names (table 0), and the flags the stage table's stages 0, 1 and 2 set
/// (SPEC-0058 Stage table as checkpoints: the ends of acts 1, 2 and 3).
#[derive(Clone, Debug, Default)]
pub struct Known {
    pub areas: Vec<String>,
    pub worlds: Vec<(u32, String)>,
    pub names: Vec<String>,
    pub items: Vec<(u16, String)>,
    pub act_ends: Vec<Vec<u16>>,
}

/// One quest row as a step of its quest.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The row's number in the quest table.
    pub row: usize,
    /// The journal's words for it (the objective text).
    pub text: String,
    /// What the step asks, read from its words (`step_kind`).
    pub kind: &'static str,
    /// Its start and done flags (none: -1 on the disc, and the journal never lists the row).
    pub start: Option<u16>,
    pub done: Option<u16>,
    /// Its map marker: "story" (the primary marker), "side" (the secondary), none (stage 0: journal only).
    pub marker: Option<&'static str>,
    /// The area its scene id names (none: -1), and that area's name.
    pub area: Option<i32>,
    pub area_name: Option<String>,
    /// Where its marker stands (world x and z; the row has no height).
    pub map: Option<[f32; 2]>,
    /// The disc's worlds of its area.
    pub worlds: Vec<u32>,
    /// The characters' and items' names its words give, and whether they speak of Neopoints.
    pub names: Vec<String>,
    pub items: Vec<u16>,
    pub money: bool,
}

/// A quest of the game: its rows that share a title, and what they tell together.
#[derive(Clone, Debug, PartialEq)]
pub struct GameQuest {
    pub name: String,
    pub side: bool,
    /// The act it is done in, by the stage table (the first of stages 0, 1 and 2 whose flags hold its first step's
    /// done flag gives acts 1, 2 and 3; a story quest in none of them is act 4); none for a side quest in none.
    pub act: Option<u8>,
    pub steps: Vec<Step>,
    /// The flags that start it (start flags no step of its own sets), move it on (done flags that start another of
    /// its steps) and finish it (done flags that start none of its steps).
    pub start: Vec<u16>,
    pub advance: Vec<u16>,
    pub finish: Vec<u16>,
    /// "one step", "chain" (each step's done flag starts the next), "parallel" (the steps share a start or a done
    /// flag: any order) or "mixed".
    pub shape: &'static str,
    /// The areas of its steps, each once, in the order first met; how many times it moves to another area from one
    /// step to the next; whether it comes back to an area it left.
    pub areas: Vec<String>,
    pub area_changes: usize,
    pub returns: bool,
    pub worlds: Vec<u32>,
    pub names: Vec<String>,
    pub items: Vec<u16>,
    pub money: bool,
    /// Steps whose words name only characters the step before didn't (one character handing on to the next).
    pub hand_ons: usize,
    /// The quests whose finishing flag starts it, those it starts while they go on (one of their advancing flags
    /// starts it), those its finishing flag starts, and those started by the same flag.
    pub after: Vec<String>,
    pub during: Vec<String>,
    pub leads_to: Vec<String>,
    pub opened_with: Vec<String>,
}

/// What the quests have in common, counted: one of these for all of them, the story's and the side quests'.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Survey {
    pub quests: usize,
    pub steps: usize,
    /// How many quests have 1, 2, 3, ... steps; are in 0, 1, 2, ... areas; of each shape; by act.
    pub steps_per_quest: BTreeMap<usize, usize>,
    pub areas_per_quest: BTreeMap<usize, usize>,
    pub shapes: BTreeMap<&'static str, usize>,
    pub acts: BTreeMap<u8, usize>,
    /// How many steps of each kind, and with each marker ("none" for none).
    pub kinds: BTreeMap<&'static str, usize>,
    pub markers: BTreeMap<&'static str, usize>,
    /// Quests that come back to an area they left; started by another's finishing flag; started while another goes
    /// on; started by a flag that starts another too; leading to another.
    pub returning: usize,
    pub after_another: usize,
    pub during_another: usize,
    pub opened_together: usize,
    pub leading_on: usize,
    /// Quests whose words name characters, with a hand-on, name items, speak of Neopoints.
    pub with_names: usize,
    pub with_hand_ons: usize,
    pub with_items: usize,
    pub with_money: usize,
    /// The journal's words: the median and the most words of a title and of a step.
    pub title_words: (usize, usize),
    pub step_words: (usize, usize),
}

/// The kinds of step, by the words that ask for them (this build's own reading of the journal's English; the
/// earliest word of the text that is one of these decides, and two-word phrases before one word).
pub const STEP_KINDS: &[(&str, &[&str])] = &[
    ("reach", &["find a way", "find your way", "go to", "go back", "get to", "get into", "get out", "get past", "make your way", "return to", "head to", "head for", "go", "reach", "travel", "head", "enter", "escape", "climb", "cross", "flee", "ride", "walk", "leave", "sneak", "pass", "follow", "run", "hurry", "continue", "proceed", "journey"]),
    ("talk", &["go talk", "go speak", "go see", "talk", "speak", "join", "ask", "tell", "meet", "report", "visit", "see", "warn", "consult", "hear", "listen", "inform", "check"]),
    ("find", &["look for", "search", "find", "locate", "discover", "seek", "track", "explore", "investigate", "figure", "scour", "chase"]),
    ("fetch", &["looking for", "round up", "pick up", "needs", "wants", "collect", "gather", "get", "fetch", "pick", "retrieve", "obtain", "buy", "earn", "catch", "herd", "dig", "recover", "acquire", "steal"]),
    ("deliver", &["bring", "deliver", "give", "hand", "take", "return", "carry", "show", "trade", "sell", "pay"]),
    ("defeat", &["drive off", "fight off", "chase off", "defeat", "beat", "fight", "kill", "destroy", "stop", "battle", "slay", "vanquish", "defend", "protect", "survive", "clear", "rid", "attack", "hunt", "guard"]),
    ("rescue", &["free", "rescue", "save", "release", "cure", "heal", "revive", "wake", "awaken"]),
    ("task", &["use", "open", "unlock", "light", "solve", "repair", "fix", "mend", "push", "pull", "ring", "train", "practice", "learn", "help", "prove", "complete", "finish", "wear", "fill", "water", "unblock", "break", "assemble", "build", "play", "win", "clean", "feed", "shoot", "blast", "aim", "remove", "sign", "try"]),
    ("cutscene", &["watch", "wait", "rest", "sleep"]),
];

/// What a step asks, read from the journal's words: the kind (`STEP_KINDS`) of the earliest word that asks for one,
/// "other" when none does. "Get" with a "to" after it ("get the letter to the mayor") is a delivery.
pub fn step_kind(text: &str) -> &'static str {
    let words: Vec<String> = text.split(|c: char| !c.is_alphabetic() && c != '\'').filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let kind = first_kind(&words);
    match words.iter().position(|w| w == "get") {
        Some(g) if kind.0 == "fetch" && kind.1 == g && words[g + 1..].iter().any(|w| w == "to") => "deliver",
        _ => kind.0,
    }
}

/// The kind of the earliest word (or phrase) that asks for one, and where it is.
fn first_kind(words: &[String]) -> (&'static str, usize) {
    for i in 0..words.len() {
        let two = words.get(i + 1).map(|n| format!("{} {n}", words[i]));
        let three = words.get(i + 2).map(|n| format!("{} {} {n}", words[i], words[i + 1]));
        for phrase in [three, two].into_iter().flatten() {
            if let Some((k, _)) = STEP_KINDS.iter().find(|(_, ws)| ws.contains(&phrase.as_str())) {
                return (k, i);
            }
        }
        if let Some((k, _)) = STEP_KINDS.iter().find(|(_, ws)| ws.contains(&words[i].as_str())) {
            return (k, i);
        }
    }
    ("other", words.len())
}

/// Whether `name` stands in `text` as whole words (no letter or digit right before or after it); with `any_case`,
/// in any case.
fn stands_in(text: &str, name: &str, any_case: bool) -> bool {
    let (t, n) = if any_case { (text.to_lowercase(), name.to_lowercase()) } else { (text.to_string(), name.to_string()) };
    if n.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(i) = t[from..].find(&n) {
        let at = from + i;
        let before = t[..at].chars().next_back();
        let after = t[at + n.len()..].chars().next();
        if !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric) {
            return true;
        }
        from = at + n.len().max(1);
        while !t.is_char_boundary(from) {
            from += 1;
        }
    }
    false
}

/// The names (each once, longest first kept: a name inside another one found is dropped) that stand in `text`.
pub fn names_in(text: &str, names: &[String]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for n in names {
        let n = n.trim();
        if n.chars().count() >= 3 && n.chars().any(char::is_uppercase) && !found.iter().any(|f| f == n) && stands_in(text, n, false) {
            found.push(n.to_string());
        }
    }
    let kept: Vec<String> = found.iter().filter(|n| !found.iter().any(|m| m != *n && m.contains(n.as_str()))).cloned().collect();
    kept
}

/// The items whose names (four letters or more, any case) stand in `text`, a name inside another one found dropped.
pub fn items_in(text: &str, items: &[(u16, String)]) -> Vec<u16> {
    let found: Vec<&(u16, String)> = items.iter().filter(|(_, n)| n.trim().chars().count() >= 4 && stands_in(text, n.trim(), true)).collect();
    let mut out: Vec<u16> = Vec::new();
    for (id, n) in &found {
        let inside = found.iter().any(|(_, m)| m.len() > n.len() && m.to_lowercase().contains(&n.trim().to_lowercase()));
        if !inside && !out.contains(id) {
            out.push(*id);
        }
    }
    out
}

/// Text of the disc's single-byte strings, trimmed.
fn text(b: &[u8]) -> String {
    b.iter().map(|&c| char::from(c)).collect::<String>().trim().to_string()
}

fn flag(f: i32) -> Option<u16> {
    u16::try_from(f).ok()
}

fn push<T: PartialEq>(v: &mut Vec<T>, x: T) {
    if !v.contains(&x) {
        v.push(x);
    }
}

/// The quest rows put together into quests (rows that share a title and a kind, in the order their titles first
/// appear), each with what `known` lets this build say of it.
pub fn quests(rows: &[Quest], known: &Known) -> Vec<GameQuest> {
    let mut groups: Vec<(String, bool, Vec<usize>)> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let title = text(&r.title);
        let name = if title.is_empty() { format!("Row {i}") } else { title };
        let side = r.kind == 1;
        match groups.iter_mut().find(|g| g.0 == name && g.1 == side) {
            Some(g) => g.2.push(i),
            None => groups.push((name, side, vec![i])),
        }
    }
    let mut out: Vec<GameQuest> = groups.into_iter().map(|(name, side, rows_of)| one(&name, side, &rows_of, rows, known)).collect();
    // How they join: by their flags.
    let starts: Vec<Vec<u16>> = out.iter().map(|q| q.start.clone()).collect();
    for i in 0..out.len() {
        for j in 0..out.len() {
            if i == j {
                continue;
            }
            let name = out[j].name.clone();
            if starts[i].iter().any(|f| out[j].finish.contains(f)) {
                push(&mut out[i].after, name.clone());
            }
            if starts[i].iter().any(|f| out[j].advance.contains(f)) {
                push(&mut out[i].during, name.clone());
            }
            if starts[j].iter().any(|f| out[i].finish.contains(f)) {
                push(&mut out[i].leads_to, name.clone());
            }
            if starts[i].iter().any(|f| starts[j].contains(f)) {
                push(&mut out[i].opened_with, name);
            }
        }
    }
    out
}

/// One quest from its rows.
fn one(name: &str, side: bool, rows_of: &[usize], rows: &[Quest], known: &Known) -> GameQuest {
    let mut steps = Vec::new();
    for &i in rows_of {
        let r = &rows[i];
        let objective = text(&r.objective);
        let area = (r.scene >= 0).then_some(r.scene);
        let area_name = area.and_then(|a| known.areas.get(a as usize)).map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        let worlds = area_name.as_ref().map(|a| known.worlds.iter().filter(|(_, n)| n.trim() == a).map(|(w, _)| *w).collect()).unwrap_or_default();
        let words = format!("{name}. {objective}");
        steps.push(Step {
            row: i,
            kind: step_kind(&objective),
            start: flag(r.start),
            done: flag(r.done),
            marker: match r.stage {
                0 => None,
                1 => Some("story"),
                _ => Some("side"),
            },
            area,
            area_name,
            map: (r.x.is_finite() && r.z.is_finite() && (r.x != 0.0 || r.z != 0.0)).then_some([r.x, r.z]),
            worlds,
            names: names_in(&words, &known.names),
            items: items_in(&objective, &known.items),
            money: objective.to_lowercase().contains("neopoint"),
            text: objective,
        });
    }
    let starts: Vec<u16> = steps.iter().filter_map(|s| s.start).collect();
    let dones: Vec<u16> = steps.iter().filter_map(|s| s.done).collect();
    let mut q = GameQuest {
        name: name.to_string(),
        side,
        act: None,
        start: Vec::new(),
        advance: Vec::new(),
        finish: Vec::new(),
        shape: "one step",
        areas: Vec::new(),
        area_changes: 0,
        returns: false,
        worlds: Vec::new(),
        names: Vec::new(),
        items: Vec::new(),
        money: steps.iter().any(|s| s.money),
        hand_ons: 0,
        after: Vec::new(),
        during: Vec::new(),
        leads_to: Vec::new(),
        opened_with: Vec::new(),
        steps: Vec::new(),
    };
    for &f in &starts {
        if !dones.contains(&f) {
            push(&mut q.start, f);
        }
    }
    for &f in &dones {
        if starts.contains(&f) {
            push(&mut q.advance, f);
        } else {
            push(&mut q.finish, f);
        }
    }
    if steps.len() > 1 {
        let chained = steps.windows(2).all(|w| w[0].done.is_some() && w[0].done == w[1].start);
        let first_start = steps[0].start;
        let first_done = steps[0].done;
        q.shape = if chained {
            "chain"
        } else if steps.iter().all(|s| s.start.is_some() && s.start == first_start) || steps.iter().all(|s| s.done.is_some() && s.done == first_done) {
            "parallel"
        } else {
            "mixed"
        };
    }
    // Its places: the areas met (each once), the moves from one step's area to the next's, a way back.
    let mut path: Vec<&str> = Vec::new();
    for s in &steps {
        if let Some(a) = s.area_name.as_deref() {
            if path.last() != Some(&a) {
                path.push(a);
            }
            push(&mut q.areas, a.to_string());
        }
        for &w in &s.worlds {
            push(&mut q.worlds, w);
        }
        for n in &s.names {
            push(&mut q.names, n.clone());
        }
        for &i in &s.items {
            push(&mut q.items, i);
        }
    }
    q.area_changes = path.len().saturating_sub(1);
    q.returns = path.iter().enumerate().any(|(i, a)| path[..i].contains(a));
    q.hand_ons = steps.windows(2).filter(|w| !w[0].names.is_empty() && !w[1].names.is_empty() && w[1].names.iter().all(|n| !w[0].names.contains(n))).count();
    // Its act by the stage table.
    let done = steps.first().and_then(|s| s.done);
    q.act = known.act_ends.iter().take(3).position(|fl| done.is_some_and(|d| fl.contains(&d))).map(|k| k as u8 + 1).or((!side && !known.act_ends.is_empty()).then_some(4));
    q.steps = steps;
    q
}

fn median(mut v: Vec<usize>) -> (usize, usize) {
    if v.is_empty() {
        return (0, 0);
    }
    v.sort_unstable();
    (v[v.len() / 2], v[v.len() - 1])
}

fn words(t: &str) -> usize {
    t.split_whitespace().count()
}

/// What the quests have in common (`Survey`).
pub fn survey<'a>(quests: impl IntoIterator<Item = &'a GameQuest>) -> Survey {
    let mut s = Survey::default();
    let mut titles = Vec::new();
    let mut texts = Vec::new();
    for q in quests {
        s.quests += 1;
        s.steps += q.steps.len();
        *s.steps_per_quest.entry(q.steps.len()).or_default() += 1;
        *s.areas_per_quest.entry(q.areas.len()).or_default() += 1;
        *s.shapes.entry(q.shape).or_default() += 1;
        if let Some(a) = q.act {
            *s.acts.entry(a).or_default() += 1;
        }
        for st in &q.steps {
            *s.kinds.entry(st.kind).or_default() += 1;
            *s.markers.entry(st.marker.unwrap_or("none")).or_default() += 1;
            texts.push(words(&st.text));
        }
        titles.push(words(&q.name));
        s.returning += q.returns as usize;
        s.after_another += !q.after.is_empty() as usize;
        s.during_another += !q.during.is_empty() as usize;
        s.opened_together += !q.opened_with.is_empty() as usize;
        s.leading_on += !q.leads_to.is_empty() as usize;
        s.with_names += !q.names.is_empty() as usize;
        s.with_hand_ons += (q.hand_ons > 0) as usize;
        s.with_items += !q.items.is_empty() as usize;
        s.with_money += q.money as usize;
    }
    s.title_words = median(titles);
    s.step_words = median(texts);
    s
}

/// The flags of the stage table's stages that end acts 1, 2 and 3 (SPEC-0058 Stage table as checkpoints: stage 0 is
/// "Act 1 done", 1 "Act 2 done", 2 "Act 3 done").
pub const ACT_END_STAGES: [u16; 3] = [0, 1, 2];

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up row: kind, start and done flags, title, words, stage and area.
    fn row(kind: u32, start: i32, done: i32, title: &str, objective: &str, stage: u32, scene: i32) -> Quest {
        Quest { kind, start, done, title: title.as_bytes().to_vec(), objective: objective.as_bytes().to_vec(), stage, x: 10.0, z: -20.0, scene }
    }

    fn known() -> Known {
        Known {
            areas: vec!["Reed Village".into(), "Old Mill".into(), "Bramble Wood".into()],
            worlds: vec![(91000, "Reed Village".into()), (91001, "Old Mill".into()), (91002, "Old Mill".into()), (91003, "World 91003".into())],
            names: vec!["Nell".into(), "Miller Brand".into(), "Brand".into(), "Hero".into(), "Unnamed, type 5".into(), "ab".into()],
            items: vec![(7, "Mill Key".into()), (8, "Key".into()), (9, "Neggs".into())],
            act_ends: vec![vec![6], vec![30], vec![]],
        }
    }

    #[test]
    fn a_step_is_read_from_its_words() {
        assert_eq!(step_kind("Talk to Nell at the well"), "talk");
        assert_eq!(step_kind("Bring the bucket back to Nell"), "deliver");
        assert_eq!(step_kind("Go to the mill"), "reach");
        assert_eq!(step_kind("Get to the top of the tower"), "reach");
        assert_eq!(step_kind("Get three apples"), "fetch");
        assert_eq!(step_kind("Defeat the raiders"), "defeat");
        assert_eq!(step_kind("Drive off the crows"), "defeat");
        assert_eq!(step_kind("Look for the lost lamb"), "find");
        assert_eq!(step_kind("Free the four knights"), "rescue");
        assert_eq!(step_kind("Rest in the barracks"), "cutscene");
        assert_eq!(step_kind("Unblock the drains"), "task");
        // The earliest word decides: "find" comes before "bring".
        assert_eq!(step_kind("Find the key and bring it here"), "find");
        assert_eq!(step_kind("Something odd happens"), "other");
        assert_eq!(step_kind("Get the letter to the mayor"), "deliver");
        assert_eq!(step_kind("Find a way into the cellar"), "reach");
        assert_eq!(step_kind("Go talk to the smith"), "talk");
        assert_eq!(step_kind("The baker is looking for flour"), "fetch");
        assert_eq!(step_kind(""), "other");
    }

    #[test]
    fn names_and_items_stand_as_whole_words() {
        let k = known();
        // "Brand" is inside "Miller Brand", so only the longer is kept; "Hero" has no place in the text.
        assert_eq!(names_in("Ask Miller Brand about Nell's neggs", &k.names), vec!["Nell".to_string(), "Miller Brand".to_string()]);
        assert_eq!(names_in("Nellie waits", &k.names), Vec::<String>::new());
        // Items in any case; "Key" inside "Mill Key" dropped.
        assert_eq!(items_in("Take the mill key to the gate", &k.items), vec![7]);
        assert_eq!(items_in("Keys everywhere", &k.items), Vec::<u16>::new());
    }

    #[test]
    fn rows_of_one_title_are_one_quest_and_join_by_their_flags() {
        let rows = vec![
            row(0, 5, 6, "Nell's Neggs", "Talk to Nell", 1, 0),
            row(0, 6, 7, "Nell's Neggs", "Find the Neggs at the mill", 1, 1),
            row(0, 7, 8, "Nell's Neggs", "Bring the Neggs to Nell", 0, 0),
            row(1, 8, 20, "Mill Errand", "Take the Mill Key to Miller Brand", 2, 1),
            row(1, 8, 21, "Wood Errand", "Go to Bramble Wood", 2, 2),
            row(1, 30, 31, "Chores", "Get the eggs", 2, -1),
            row(1, 30, 31, "Chores", "Get the milk", 2, -1),
            row(0, -1, 40, "", "Nothing", 0, 9),
        ];
        let q = quests(&rows, &known());
        assert_eq!(q.iter().map(|q| q.name.as_str()).collect::<Vec<_>>(), ["Nell's Neggs", "Mill Errand", "Wood Errand", "Chores", "Row 7"]);
        let n = &q[0];
        assert_eq!((n.side, n.shape, n.act), (false, "chain", Some(1)));
        assert_eq!((n.start.clone(), n.advance.clone(), n.finish.clone()), (vec![5], vec![6, 7], vec![8]));
        assert_eq!(n.steps.iter().map(|s| s.kind).collect::<Vec<_>>(), ["talk", "find", "deliver"]);
        assert_eq!(n.steps.iter().map(|s| s.marker).collect::<Vec<_>>(), [Some("story"), Some("story"), None]);
        // Village, mill, village: two moves and a way back; the mill's two worlds.
        assert_eq!(n.areas, ["Reed Village", "Old Mill"]);
        assert_eq!((n.area_changes, n.returns), (2, true));
        assert_eq!(n.worlds, [91000, 91001, 91002]);
        assert_eq!(n.steps[1].map, Some([10.0, -20.0]));
        assert_eq!(n.items, [9]);
        assert_eq!(n.leads_to, ["Mill Errand", "Wood Errand"]);
        // One flag opens both errands; the mill errand hands Nell's quest on to the miller.
        let m = &q[1];
        assert_eq!((m.side, m.shape, m.act), (true, "one step", None));
        assert_eq!(m.after, ["Nell's Neggs"]);
        assert_eq!(m.opened_with, ["Wood Errand"]);
        assert_eq!(m.names, ["Miller Brand"]);
        assert_eq!(n.hand_ons, 0);
        // Two steps of one start and done flag: either order.
        let c = &q[3];
        assert_eq!((c.shape, c.act, c.areas.len(), c.worlds.len()), ("parallel", None, 0, 0));
        assert_eq!(c.steps[0].area, None);
        // A row with flag -1: no start flag, no area name past the table's end.
        let r = &q[4];
        assert_eq!((r.steps[0].start, r.steps[0].done, r.steps[0].area, r.steps[0].area_name.clone()), (None, Some(40), Some(9), None));
        assert_eq!(r.act, Some(4));
    }

    #[test]
    fn a_hand_on_is_a_step_naming_someone_new() {
        let mut k = known();
        k.names.push("Sir Aldwin".into());
        let rows = vec![
            row(1, 1, 2, "Favours", "Ask Nell what she needs", 2, 0),
            row(1, 2, 3, "Favours", "Help Miller Brand at the mill", 2, 1),
            row(1, 3, 4, "Favours", "Tell Miller Brand the news", 2, 1),
            row(1, 4, 5, "Favours", "Find Sir Aldwin", 2, 2),
        ];
        let q = quests(&rows, &k);
        assert_eq!(q[0].hand_ons, 2);
        assert_eq!(q[0].names, ["Nell", "Miller Brand", "Sir Aldwin"]);
        assert_eq!((q[0].area_changes, q[0].returns), (2, false));
    }

    #[test]
    fn the_survey_counts_shapes_kinds_and_joins() {
        let rows = vec![
            row(0, 5, 6, "A", "Talk to Nell", 1, 0),
            row(0, 6, 7, "A", "Go to the mill", 1, 1),
            row(1, 7, 9, "B", "Defeat the crows", 2, 1),
            row(1, 7, 10, "C", "Buy a Neopoint bun", 0, -1),
        ];
        let q = quests(&rows, &known());
        let s = survey(&q);
        assert_eq!((s.quests, s.steps), (3, 4));
        assert_eq!(s.steps_per_quest, BTreeMap::from([(1, 2), (2, 1)]));
        assert_eq!(s.areas_per_quest, BTreeMap::from([(0, 1), (1, 1), (2, 1)]));
        assert_eq!(s.shapes, BTreeMap::from([("chain", 1), ("one step", 2)]));
        assert_eq!(s.kinds, BTreeMap::from([("talk", 1), ("reach", 1), ("defeat", 1), ("fetch", 1)]));
        assert_eq!(s.markers, BTreeMap::from([("story", 2), ("side", 1), ("none", 1)]));
        assert_eq!((s.after_another, s.opened_together, s.leading_on, s.with_money), (2, 2, 1, 1));
        assert_eq!(s.title_words, (1, 1));
        assert_eq!(s.step_words.1, 4);
        let side = survey(q.iter().filter(|q| q.side));
        assert_eq!((side.quests, side.steps), (2, 2));
    }
}
