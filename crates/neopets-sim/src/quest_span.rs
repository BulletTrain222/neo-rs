//! Quests across worlds (docs/EDITOR-ROADMAP.md part 124; this build's own, for AIs and people, not the game's): one
//! quest outline (part 81, `quest_outline`) whose giver and steps are in different worlds of a campaign, as the
//! original game's quests go from one area to another.
//!
//! The quest is declared once. Its `quest` line and all its `step` lines are in one world's level, its home (the
//! giver's world unless the outline says another), and a step done in another world says so on its line (`step 4 2
//! "Fetch the hay" in 91001 marker 3`), its marker a piece of that world. The talks and events that start the quest and
//! move it on are in the worlds where they happen, each testing and moving it by its name. Nothing new runs them: the
//! game already reads every level's quest lines when a world is entered (play/quests.rs `quest_book`), so the journal
//! knows the quest's steps wherever the hero is, and the saved game keeps its step by its name.
//!
//! Compiling writes each world's part with `quest_outline::compile_in`, as part 81 writes a quest of one world: the
//! other worlds first, then the home, whose step lines take the other worlds' markers by their ids there. It is all or
//! none: any world's mistake refuses the whole outline (with the world and the part), and the caller writes the files
//! only once every world's part has gone in. Reading back reads each world's part and puts them together as one
//! outline, each part with its world; what an outline can't say is kept as it is, with its world.

use std::collections::{BTreeMap, BTreeSet};

use crate::level_edit::{Edits, Piece, Problem, UserQuest};
use crate::level_ops as ops;
use crate::quest_outline::{self as qo, Compiled, Giver, Make, Needs, Outline, Pick, Refusal, Role, Said, Share, Step, refuse};

/// One world of the quest's scope (a campaign's worlds, or the worlds given): its pack, its level's text, and whether it
/// is one of the user's.
#[derive(Clone, Copy, Debug)]
pub struct Level<'a> {
    pub pack: u32,
    pub text: &'a str,
    pub user: bool,
}

/// A refusal and the world whose part it is in (None: the outline as a whole).
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub world: Option<u32>,
    pub refusal: Refusal,
}

/// What compiling made: the quest's home world and its quest line's id there, each world's part compiled (the scope's
/// order; a world it touched and left as it was too, `changed` false), and the warnings about the whole quest.
#[derive(Clone, Debug, PartialEq)]
pub struct SpanCompiled {
    pub home: u32,
    pub quest: u32,
    pub worlds: Vec<(u32, Compiled)>,
    pub warnings: Vec<String>,
}

/// What one world holds of a quest read back: each piece's role, the quest's own pieces, those kept as they are, and
/// the pieces of the world the outline names by id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpanPart {
    pub roles: BTreeMap<Role, u32>,
    pub owned: BTreeSet<u32>,
    pub kept: Vec<u32>,
    pub refs: BTreeSet<u32>,
}

/// A quest across worlds read back: its outline (`home` set, the giver and each step with its world, the lines kept
/// in `kept_in` with theirs), the home, the quest line's id there, and each world that holds something of it.
#[derive(Clone, Debug, PartialEq)]
pub struct SpanReading {
    pub outline: Outline,
    pub home: u32,
    pub quest: u32,
    pub worlds: Vec<(u32, SpanPart)>,
}

/// The world that holds an outline's quest line: its `home`, else its giver's world, else its first step's.
pub fn home_of(o: &Outline) -> Option<u32> {
    o.home.or_else(|| o.giver.as_ref().and_then(|g| g.world)).or_else(|| o.steps.first().and_then(|s| s.world))
}

/// The worlds an outline's parts are in (its home first), as it names them.
pub fn worlds_of(o: &Outline) -> Vec<u32> {
    let Some(home) = home_of(o) else { return Vec::new() };
    let mut out = vec![home];
    let at = |w: Option<u32>| w.unwrap_or(home);
    let all = o.giver.iter().map(|g| at(g.world)).chain(o.steps.iter().map(|s| at(s.world))).chain(o.make.iter().map(|m| at(m.world))).chain(o.kept_in.iter().map(|(w, _)| *w));
    for w in all {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

/// The outline as world `w` compiles it (`home` the quest line's world): the pieces made there, the giver if it is
/// there, every step (those done elsewhere as their lines alone, `in` their worlds), and the lines kept there. Also
/// where each of its `make` and `kept` came from in the whole outline.
fn per_world(o: &Outline, w: u32, home: u32) -> (Outline, Vec<usize>, Vec<usize>) {
    let at = |x: Option<u32>| x.unwrap_or(home);
    let mut out = Outline { name: o.name.clone(), side: o.side, about: o.about.clone(), reward: o.reward.clone(), at: o.at, ..Outline::default() };
    let mut makes = Vec::new();
    for (i, m) in o.make.iter().enumerate().filter(|(_, m)| at(m.world) == w) {
        out.make.push(Make { world: None, ..m.clone() });
        makes.push(i);
    }
    out.giver = o.giver.as_ref().filter(|g| at(g.world) == w).map(|g| Giver { world: None, ..g.clone() });
    out.steps = o
        .steps
        .iter()
        .map(|s| if at(s.world) == w { Step { world: None, ..s.clone() } } else { Step { world: Some(at(s.world)), needs: Needs::default(), said: Said::default(), ..s.clone() } })
        .collect();
    let mut kept = Vec::new();
    if w == home {
        out.kept = o.kept.clone();
        kept.extend(0..o.kept.len());
    }
    for (j, (kw, k)) in o.kept_in.iter().enumerate().filter(|(_, (kw, _))| *kw == w) {
        let _ = kw;
        out.kept.push(k.clone());
        kept.push(o.kept.len() + j);
    }
    (out, makes, kept)
}

/// A part's name as one world's compile gives it, put back as the whole outline names it (`make[i]` and `kept[i]` of
/// that world's lists to the whole outline's).
fn whole_part(part: &str, makes: &[usize], kept: &[usize]) -> String {
    let renumber = |word: &str, list: &[usize]| -> Option<String> {
        let rest = part.strip_prefix(word)?.strip_prefix('[')?;
        let (n, tail) = rest.split_once(']')?;
        let i: usize = n.parse().ok()?;
        Some(format!("{word}[{}]{tail}", list.get(i).copied().unwrap_or(i)))
    };
    renumber("make", makes).or_else(|| renumber("kept", kept)).unwrap_or_else(|| part.to_string())
}

/// A piece of a world by its id or its name there (a step's marker).
fn resolve(e: &Edits, p: &Pick, w: u32) -> Result<u32, (String, String)> {
    match p {
        Pick::Id(id) if e.pieces.contains_key(id) => Ok(*id),
        Pick::Id(id) => Err((format!("world {w} has no piece {id} (the step's marker)"), format!("give the id of a piece of world {w} (world_read lists them), its name there, or make it in \"make\" with \"world\": {w}"))),
        Pick::Name(n) => {
            let hits: Vec<u32> = e.names.iter().filter(|(id, m)| m.as_str() == n && e.pieces.contains_key(id)).map(|(id, _)| *id).collect();
            match hits.as_slice() {
                [id] => Ok(*id),
                [] => Err((format!("no piece of world {w} is named \"{n}\" (the step's marker)"), format!("give the marker's id in world {w}, the name it has there, or make it in \"make\" with \"world\": {w}"))),
                _ => Err((format!("{} pieces of world {w} are named \"{n}\" (the step's marker)", hits.len()), "give the id of the one you mean".into())),
            }
        }
    }
}

/// Whether a checker's warning only says that this world's part of a quest across worlds has its quest line, or its
/// start, in another world (as it does: those are the span's).
fn span_warning(message: &str, name: &str) -> bool {
    let quoted = format!("\"{name}\"");
    message.contains(&quoted) && (message.contains("no quest line of this level gives it steps") || message.contains("which no event starts") || message.contains("is never started"))
}

/// Outline `o` compiled into the worlds of `scope` (part 124): each world its part, all or none. The worlds it touches
/// are those its parts name and those that hold anything of the quest now (whose old pieces the outline replaces or
/// takes away). `more` adds the caller's checks of a world's level (the disc's things).
pub fn compile(scope: &[Level], o: &Outline, more: &dyn Fn(u32, &str, &Edits) -> Vec<Problem>) -> Result<SpanCompiled, Vec<Refused>> {
    let whole = |r: Refusal| vec![Refused { world: None, refusal: r }];
    if o.name.trim().is_empty() {
        return Err(whole(refuse("quest", "the quest has no name", "give \"quest\": its name, as the journal shows it")));
    }
    if o.steps.is_empty() {
        return Err(whole(refuse("steps", "the quest has no steps", "give steps: a list of {\"world\": ..., \"text\": ..., \"needs\": ...}")));
    }
    let numbers = qo::numbers(o).map_err(whole)?;
    let Some(home) = home_of(o) else {
        return Err(whole(refuse("home", "the outline names no world", "give \"home\" (the world whose level holds the quest's line), or \"world\" on the giver and each step")));
    };
    let packs: Vec<u32> = scope.iter().map(|l| l.pack).collect();
    let mut errs = Vec::new();
    let mut out_of_scope = |w: u32, part: String| {
        if !packs.contains(&w) {
            errs.push(Refused {
                world: Some(w),
                refusal: refuse(&part, format!("world {w} isn't one of the quest's worlds ({})", packs.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), "give a world of the campaign (campaign.txt's world lines), or name it in worlds"),
            });
        }
    };
    out_of_scope(home, "home".into());
    let at = |x: Option<u32>| x.unwrap_or(home);
    if let Some(g) = &o.giver {
        out_of_scope(at(g.world), "giver".into());
    }
    for (s, n) in o.steps.iter().zip(&numbers) {
        out_of_scope(at(s.world), format!("step {n}"));
    }
    for (i, m) in o.make.iter().enumerate() {
        out_of_scope(at(m.world), format!("make[{i}]"));
    }
    for (j, (w, _)) in o.kept_in.iter().enumerate() {
        out_of_scope(*w, format!("kept[{}]", o.kept.len() + j));
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let parsed: BTreeMap<u32, Edits> = scope.iter().map(|l| (l.pack, Edits::parse(l.text).0)).collect();
    // The quest's line as it stands: the first world of the scope that holds one (its steps' worlds tell where the old
    // pieces are).
    let old: Option<(u32, UserQuest)> = scope.iter().find_map(|l| qo::quest_line(&parsed[&l.pack], &o.name).map(|(_, q)| (l.pack, q.clone())));
    let mut touched: BTreeSet<u32> = worlds_of(o).into_iter().collect();
    touched.extend(scope.iter().filter(|l| qo::touches(&parsed[&l.pack], &o.name)).map(|l| l.pack));
    // The other worlds first, in the scope's order, then the home: its step lines take their markers' ids there.
    let order: Vec<&Level> = scope.iter().filter(|l| touched.contains(&l.pack) && l.pack != home).chain(scope.iter().filter(|l| l.pack == home)).collect();
    let mut done: Vec<(u32, Compiled)> = Vec::new();
    for l in order {
        let w = l.pack;
        let (mut mine, makes, kept) = per_world(o, w, home);
        if w == home {
            for (s, n) in mine.steps.iter_mut().zip(&numbers) {
                let (Some(sw), Some(m)) = (s.world, s.marker.clone()) else { continue };
                let there = done.iter().find(|(p, _)| *p == sw).map_or_else(|| parsed[&sw].clone(), |(_, c)| Edits::parse(&c.text).0);
                match resolve(&there, &m, sw) {
                    Ok(id) => s.marker = Some(Pick::Id(id)),
                    Err((error, fix)) => errs.push(Refused { world: Some(sw), refusal: refuse(&format!("step {n}"), error, fix) }),
                }
            }
        }
        let share = Share { home: w == home, old: old.as_ref().map(|(p, q)| (*p, q)), span: true };
        match qo::compile_in(l.text, w, l.user, &mine, share, &|t, e| more(w, t, e)) {
            Ok(c) => done.push((w, c)),
            Err(rs) => errs.extend(rs.into_iter().map(|r| Refused { world: Some(w), refusal: Refusal { part: whole_part(&r.part, &makes, &kept), ..r } })),
        }
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let started = o.giver.as_ref().is_some_and(|g| g.needs.way != qo::Way::Nothing);
    for (_, c) in &mut done {
        if started {
            c.warnings.retain(|m| !span_warning(m, &o.name));
        }
    }
    let mut warnings = Vec::new();
    if !started && o.kept.is_empty() && o.kept_in.is_empty() {
        warnings.push(format!("nothing in the outline starts quest \"{}\" (give a giver)", o.name));
    }
    let quest = done.iter().find(|(w, _)| *w == home).map_or(0, |(_, c)| c.quest);
    done.sort_by_key(|(w, _)| packs.iter().position(|p| p == w));
    Ok(SpanCompiled { home, quest, worlds: done, warnings })
}

/// Quest `name` read back across the worlds of `scope` (in its order) as one outline (part 124): its line from the
/// first world that holds one (the home; another world's line of the same name is kept as it is there), the giver from
/// the first world that has one (the home's first), each step's part from the world its line says it is done in, and
/// the quest's other pieces in each world kept as they are, with their world. Fails (with how to put it right) when
/// no world of the scope has a quest line of that name.
pub fn read(scope: &[(u32, &Edits)], name: &str) -> Result<SpanReading, (String, String)> {
    let Some((home, qid, quest)) = scope.iter().find_map(|(w, e)| qo::quest_line(e, name).map(|(id, q)| (*w, id, q))) else {
        let mut names: Vec<String> = Vec::new();
        for (w, e) in scope {
            for p in e.pieces.values() {
                if let Piece::Quest(x) = p {
                    names.push(format!("\"{}\" (world {w})", x.name));
                }
            }
        }
        let worlds = scope.iter().map(|(w, _)| w.to_string()).collect::<Vec<_>>().join(", ");
        return Err(if names.is_empty() {
            (format!("no world of {worlds} has a quest line named \"{name}\" (they have no quest lines)"), "write the quest as an outline across worlds (quest_write with campaign or worlds) to make it".into())
        } else {
            (format!("no world of {worlds} has a quest line named \"{name}\""), format!("give one of their quests' names exactly: {}", names.join(", ")))
        });
    };
    let mut outline = qo::head_of(name, quest);
    outline.home = Some(home);
    let order: Vec<&(u32, &Edits)> = scope.iter().filter(|(w, _)| *w == home).chain(scope.iter().filter(|(w, _)| *w != home)).collect();
    let mut parts: BTreeMap<u32, (Needs, Said)> = BTreeMap::new();
    let mut worlds = Vec::new();
    for &&(w, e) in &order {
        let f = qo::find(e, name, (w == home).then_some(qid), quest, &|n| quest.steps.get(&n).is_some_and(|s| s.world.unwrap_or(home) == w), outline.giver.is_none());
        let (mut owned, mut kept) = (f.owned, f.kept);
        // Another line of the quest's name in this world is kept as it is.
        if let Some((dup, _)) = qo::quest_line(e, name).filter(|_| w != home) {
            owned.insert(dup);
            kept.push(dup);
            kept.sort_unstable();
        }
        if owned.is_empty() {
            continue;
        }
        if let Some(g) = f.giver {
            outline.giver = Some(Giver { world: Some(w), ..g });
        }
        parts.extend(f.parts);
        outline.kept_in.extend(kept.iter().map(|id| (w, ops::piece_block(e, *id))));
        worlds.push((w, SpanPart { roles: f.roles, owned, kept, refs: BTreeSet::new() }));
    }
    outline.steps = qo::steps_of(quest, &mut parts);
    for s in &mut outline.steps {
        s.world = Some(s.world.unwrap_or(home));
    }
    for (w, part) in &mut worlds {
        let w = *w;
        part.refs = outline.picks_of(&|x| x == Some(w)).into_iter().filter_map(|p| if let Pick::Id(id) = p { Some(id) } else { None }).collect();
    }
    worlds.sort_by_key(|(w, _)| scope.iter().position(|(p, _)| p == w));
    Ok(SpanReading { outline, home, quest: qid, worlds })
}

/// Where a quest's parts are, across the worlds of `scope` (for the report, part 78): its home and quest line's id, the
/// world its giver is in, and each step's world (its line's `in`, else the home), with the pieces that do it there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Where {
    pub home: u32,
    pub quest: u32,
    pub giver: Option<(u32, u32)>,
    pub steps: Vec<(u32, u32, Vec<u32>)>,
    pub worlds: Vec<u32>,
}

/// `Where` quest `name` is in these worlds; None when none of them has its line.
pub fn locate(scope: &[(u32, &Edits)], name: &str) -> Option<Where> {
    let r = read(scope, name).ok()?;
    let mut out = Where { home: r.home, quest: r.quest, worlds: r.worlds.iter().map(|(w, _)| *w).collect(), ..Where::default() };
    if !out.worlds.contains(&r.home) {
        out.worlds.insert(0, r.home);
    }
    for (w, part) in &r.worlds {
        if let Some(&id) = part.roles.get(&Role::Giver) {
            out.giver = Some((*w, id));
        }
    }
    let numbers = qo::numbers(&r.outline).unwrap_or_default();
    for (s, &n) in r.outline.steps.iter().zip(&numbers) {
        let w = s.world.unwrap_or(r.home);
        let ids: Vec<u32> = r.worlds.iter().filter(|(x, _)| *x == w).flat_map(|(_, p)| p.roles.iter().filter(|(role, _)| matches!(role, Role::Main(k) | Role::Feed(k, _) if *k == n)).map(|(_, id)| *id)).collect();
        out.steps.push((n, w, ids));
    }
    Some(out)
}

/// The ways out of a level: each piece that leads to another world (a door, or an event or talk whose actions go, exit
/// or warp; `campaign::links`) and that world, by the piece's id.
pub fn ways_out(e: &Edits) -> Vec<(u32, u32)> {
    crate::campaign::links(e).into_iter().map(|(id, w, _)| (id, w)).collect()
}

/// The way from world `from` toward world `to` (part 124: the journal's marker for a step done in another world):
/// of `from`'s ways out (`first`, as `ways_out` gives them), the one that leads to `to`, else the one that leads to the
/// first world of the shortest way there through the worlds' ways out (`links`: the worlds each world's ways lead to;
/// None when it has no level), and the world it leads to. None when there is none within `most` worlds.
pub fn way_toward(from: u32, to: u32, first: &[(u32, u32)], links: &dyn Fn(u32) -> Option<Vec<u32>>, most: usize) -> Option<(u32, u32)> {
    if from == to {
        return None;
    }
    if let Some(&(id, w)) = first.iter().find(|(_, w)| *w == to) {
        return Some((id, w));
    }
    let mut seen: BTreeSet<u32> = [from].into();
    let mut queue: std::collections::VecDeque<(u32, (u32, u32))> = first.iter().map(|&(id, w)| (w, (id, w))).collect();
    while let Some((w, hop)) = queue.pop_front() {
        if !seen.insert(w) || seen.len() > most {
            continue;
        }
        for x in links(w).unwrap_or_default() {
            if x == to {
                return Some(hop);
            }
            if !seen.contains(&x) {
                queue.push_back((x, hop));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_solve::{self as ls, NoAtlas, Start};
    use crate::quest_outline::{Spot, Way, Who};

    // A village, a farm and a wood (synthetic numbers): doors between them, the mayor in the village, hay on the farm,
    // a wolf in the wood.
    const VILLAGE: &str = "neo-rs level 1\nname \"Village\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 character 914 0 at 4 0 8\nname 2 \"Mayor\"\ndoor 3 go 91001 1 touch at 20 0 0 size 2 4 6\ndoor 4 go 91002 1 touch at -20 0 0 size 2 4 6\n";
    const FARM: &str = "neo-rs level 1\nname \"Farm\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 item 153 at 6 0 6\nname 2 \"Hay\"\ndoor 3 go 91000 1 touch at -20 0 0 size 2 4 6\n";
    const WOOD: &str = "neo-rs level 1\nname \"Wood\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 character 700 1 at 0 0 20\nname 2 \"Wolf\"\ndoor 3 go 91000 1 touch at 20 0 0 size 2 4 6\n";

    fn none(_: u32, _: &str, _: &Edits) -> Vec<Problem> {
        Vec::new()
    }

    fn scope<'a>(texts: &'a [(u32, String)]) -> Vec<Level<'a>> {
        texts.iter().map(|(w, t)| Level { pack: *w, text: t, user: true }).collect()
    }

    fn talk(who: &str) -> Needs {
        Needs { way: Way::Talk(Who::Piece(Pick::Name(who.into()))), ..Needs::default() }
    }

    /// The quest: given by the mayor in the village, the hay fetched on the farm, the wolf defeated in the wood, then the
    /// hay brought back to him.
    fn outline() -> Outline {
        Outline {
            name: "The mayor's hay".into(),
            about: "The mayor needs hay and a safe road.".into(),
            reward: vec!["money 100".into()],
            giver: Some(Giver {
                world: Some(91000),
                needs: talk("Mayor"),
                said: Said { say: vec![qo::Line::new(qo::Voice::Default, "Fetch me hay from the farm?")], ..Said::default() },
            }),
            steps: vec![
                Step { world: Some(91001), text: "Fetch the hay at the farm".into(), marker: Some(Pick::Name("Hay".into())), needs: Needs { way: Way::Pickup(vec![Pick::Name("Hay".into())]), ..Needs::default() }, ..Step::default() },
                Step { world: Some(91002), text: "Chase the wolf from the wood".into(), marker: Some(Pick::Name("Wolf".into())), needs: Needs { way: Way::Defeat(vec![Pick::Name("Wolf".into())]), ..Needs::default() }, ..Step::default() },
                Step {
                    world: Some(91000),
                    text: "Bring the hay to the mayor".into(),
                    marker: Some(Pick::Name("Mayor".into())),
                    needs: Needs { bring: vec![(153, 1)], ..talk("Mayor") },
                    said: Said { say: vec![qo::Line::new(qo::Voice::Default, "Thank you!")], ..Said::default() },
                    ..Step::default()
                },
            ],
            ..Outline::default()
        }
    }

    fn texts() -> Vec<(u32, String)> {
        vec![(91000, VILLAGE.to_string()), (91001, FARM.to_string()), (91002, WOOD.to_string())]
    }

    fn written(c: &SpanCompiled) -> Vec<(u32, String)> {
        c.worlds.iter().map(|(w, x)| (*w, x.text.clone())).collect()
    }

    #[test]
    fn a_quest_across_worlds_compiles_into_each_world() {
        let t = texts();
        let c = compile(&scope(&t), &outline(), &none).unwrap();
        assert_eq!((c.home, c.quest, c.warnings.clone()), (91000, 5, Vec::<String>::new()));
        let text = |w: u32| c.worlds.iter().find(|(x, _)| *x == w).map(|(_, x)| x.text.clone()).unwrap();
        let v = text(91000);
        for want in [
            "quest 5 \"The mayor's hay\" about \"The mayor needs hay and a safe road.\" reward money 100 at 4 2 8\nstep 5 1 \"Fetch the hay at the farm\" in 91001 marker 2\nstep 5 2 \"Chase the wolf from the wood\" in 91002 marker 2\nstep 5 3 \"Bring the hay to the mayor\" marker 2",
            "talk 6 2 at 4 2.5 8 if quest \"The mayor's hay\" new\nnode 6 1 \"Mayor\" \"Fetch me hay from the farm?\" do step \"The mayor's hay\" 1",
            "talk 7 2 at 4 2.5 8 if item 153 >= 1 and step \"The mayor's hay\" = 3\nnode 7 1 \"Mayor\" \"Thank you!\" do take 153 1; step \"The mayor's hay\" next",
        ] {
            assert!(v.contains(want), "no\n{want}\nin\n{v}");
        }
        assert!(text(91001).ends_with("event 4 pickup 2 at 6 0 6 if step \"The mayor's hay\" = 1 do step \"The mayor's hay\" next\n"), "{}", text(91001));
        assert!(text(91002).ends_with("event 4 defeat 2 at 0 0 20 if step \"The mayor's hay\" = 2 do step \"The mayor's hay\" next\n"), "{}", text(91002));
        // No world's check has an error, and the warnings that the quest's line is another world's are left out.
        for (w, x) in &c.worlds {
            assert!(x.problems.iter().all(|p| !p.error), "{w}: {:?}", x.problems);
            assert!(x.warnings.is_empty(), "{w}: {:?}", x.warnings);
        }
        // The solver finishes it across the worlds, from the village, through the doors.
        let worlds: BTreeMap<u32, Edits> = written(&c).iter().map(|(w, t)| (*w, Edits::parse(t).0)).collect();
        let a = ls::solve(&worlds, &Start::world(91000), &NoAtlas, ls::MOST);
        assert!(a.finished, "{:?}", a.lines());
        assert!(a.way.iter().any(|s| s.world == 91002 && s.text.contains("Wolf")) && a.way.iter().any(|s| s.world == 91001), "{:?}", a.lines());
    }

    #[test]
    fn read_back_across_worlds_and_written_again_changes_nothing() {
        let t = texts();
        let c = compile(&scope(&t), &outline(), &none).unwrap();
        let now = written(&c);
        let parsed: Vec<(u32, Edits)> = now.iter().map(|(w, t)| (*w, Edits::parse(t).0)).collect();
        let refs: Vec<(u32, &Edits)> = parsed.iter().map(|(w, e)| (*w, e)).collect();
        let r = read(&refs, "The mayor's hay").unwrap();
        let o = &r.outline;
        assert_eq!((r.home, r.quest, o.home), (91000, 5, Some(91000)));
        assert_eq!(o.giver.as_ref().map(|g| (g.world, g.needs.way.clone())), Some((Some(91000), Way::Talk(Who::Piece(Pick::Id(2))))));
        assert_eq!(o.steps.iter().map(|s| (s.world, s.marker.clone(), s.needs.way.clone())).collect::<Vec<_>>(), vec![
            (Some(91001), Some(Pick::Id(2)), Way::Pickup(vec![Pick::Id(2)])),
            (Some(91002), Some(Pick::Id(2)), Way::Defeat(vec![Pick::Id(2)])),
            (Some(91000), Some(Pick::Id(2)), Way::Talk(Who::Piece(Pick::Id(2)))),
        ]);
        assert_eq!(o.steps[2].needs.bring, vec![(153, 1)]);
        assert!(o.kept.is_empty() && o.kept_in.is_empty(), "{:?}", o.kept_in);
        assert_eq!(r.worlds.iter().map(|(w, p)| (*w, p.owned.iter().copied().collect::<Vec<_>>())).collect::<Vec<_>>(), vec![(91000, vec![5, 6, 7]), (91001, vec![4]), (91002, vec![4])]);
        assert_eq!(r.worlds[1].1.refs, [2].into());
        // Written back over itself: no world changes.
        let again = compile(&scope(&now), o, &none).unwrap();
        for (w, x) in &again.worlds {
            assert!(!x.changed, "{w} changed:\n{}", x.text);
        }
        // Where its parts are, for the report.
        let at = locate(&refs, "The mayor's hay").unwrap();
        assert_eq!((at.home, at.giver, at.worlds.clone()), (91000, Some((91000, 6)), vec![91000, 91001, 91002]));
        assert_eq!(at.steps, vec![(1, 91001, vec![4]), (2, 91002, vec![4]), (3, 91000, vec![7])]);
        // A line of the quest's own the outline can't say is kept with its world, and written back where it was.
        let mut wood = now[2].1.clone();
        wood.push_str("event 9 enter once if quest \"The mayor's hay\" done do text \"The wood is quiet.\"\n");
        let with = vec![now[0].clone(), now[1].clone(), (91002, wood.clone())];
        let parsed: Vec<(u32, Edits)> = with.iter().map(|(w, t)| (*w, Edits::parse(t).0)).collect();
        let refs: Vec<(u32, &Edits)> = parsed.iter().map(|(w, e)| (*w, e)).collect();
        let r = read(&refs, "The mayor's hay").unwrap();
        assert_eq!(r.outline.kept_in, vec![(91002, "event 9 enter once if quest \"The mayor's hay\" done do text \"The wood is quiet.\"".to_string())]);
        let again = compile(&scope(&with), &r.outline, &none).unwrap();
        assert!(again.worlds.iter().all(|(_, x)| !x.changed));
    }

    #[test]
    fn one_worlds_mistake_refuses_the_whole_outline() {
        let t = texts();
        let mut o = outline();
        o.steps[1].needs.way = Way::Defeat(vec![Pick::Name("Bear".into())]);
        let r = compile(&scope(&t), &o, &none).unwrap_err();
        assert!(r.iter().any(|x| x.world == Some(91002) && x.refusal.part == "step 2" && x.refusal.error.contains("no piece is named \"Bear\"")), "{r:?}");
        // A marker named in a world that hasn't it.
        let mut o = outline();
        o.steps[0].marker = Some(Pick::Name("Mayor".into()));
        let r = compile(&scope(&t), &o, &none).unwrap_err();
        assert!(r.iter().any(|x| x.world == Some(91001) && x.refusal.part == "step 1" && x.refusal.error.contains("no piece of world 91001 is named \"Mayor\"")), "{r:?}");
        // A world that isn't one of the scope's.
        let mut o = outline();
        o.steps[1].world = Some(91005);
        let r = compile(&scope(&t), &o, &none).unwrap_err();
        assert!(r[0].world == Some(91005) && r[0].refusal.part == "step 2" && r[0].refusal.error.contains("isn't one of the quest's worlds"), "{r:?}");
        // A piece made in the wood, by its world, and the marker named there.
        let mut o = outline();
        o.make = vec![Make { name: "Den".into(), op: ops::Op::AddLine { text: "point _ at 0 0 30".into(), id: None }, world: Some(91002) }];
        o.steps[1].marker = Some(Pick::Name("Den".into()));
        let c = compile(&scope(&t), &o, &none).unwrap();
        let wood = &c.worlds.iter().find(|(w, _)| *w == 91002).unwrap().1;
        assert_eq!(wood.made, vec![("Den".to_string(), 4)]);
        assert!(c.worlds[0].1.text.contains("step 5 2 \"Chase the wolf from the wood\" in 91002 marker 4"), "{}", c.worlds[0].1.text);
    }

    #[test]
    fn the_solver_names_the_world_a_step_sticks_in() {
        let t = texts();
        let c = compile(&scope(&t), &outline(), &none).unwrap();
        // The farm's pickup event taken away: step 1 is never done, and the finding names step 2 and its world.
        let mut worlds: BTreeMap<u32, Edits> = written(&c).iter().map(|(w, t)| (*w, Edits::parse(t).0)).collect();
        worlds.get_mut(&91001).unwrap().pieces.remove(&4);
        let a = ls::solve(&worlds, &Start::world(91000), &NoAtlas, ls::MOST);
        assert!(!a.finished);
        let f = a.findings.iter().find(|f| f.kind == "step").unwrap_or_else(|| panic!("{:?}", a.lines()));
        assert!(f.message.contains("can't reach step 2 (\"Chase the wolf from the wood\") in world 91002"), "{f:?}");
        // Nothing left that moves it on (the wood's event and the giver's last talk gone too): the finding is put in
        // the farm's world, where what ends step 1 belongs.
        worlds.get_mut(&91002).unwrap().pieces.remove(&4);
        worlds.get_mut(&91000).unwrap().pieces.remove(&7);
        let a = ls::solve(&worlds, &Start::world(91000), &NoAtlas, ls::MOST);
        let f = a.findings.iter().find(|f| f.kind == "step").unwrap_or_else(|| panic!("{:?}", a.lines()));
        assert_eq!((f.world, f.id), (91001, None), "{f:?}");
        assert!(f.message.contains("can't reach step 2 (\"Chase the wolf from the wood\") in world 91002: nothing moves it to step 2"), "{f:?}");
        assert!(f.fix.ends_with("(step 1 is done in world 91001)"), "{f:?}");
    }

    #[test]
    fn the_way_toward_another_world() {
        let t = texts();
        let parsed: BTreeMap<u32, Edits> = t.iter().map(|(w, x)| (*w, Edits::parse(x).0)).collect();
        let links = |w: u32| parsed.get(&w).map(|e| ways_out(e).into_iter().map(|x| x.1).collect());
        let out = |w: u32| ways_out(&parsed[&w]);
        assert_eq!(out(91000), vec![(3, 91001), (4, 91002)]);
        // From the village: its own doors. From the farm to the wood: its door to the village, on the way.
        assert_eq!(way_toward(91000, 91001, &out(91000), &links, 8), Some((3, 91001)));
        assert_eq!(way_toward(91000, 91002, &out(91000), &links, 8), Some((4, 91002)));
        assert_eq!(way_toward(91001, 91002, &out(91001), &links, 8), Some((3, 91000)));
        assert_eq!(way_toward(91001, 91005, &out(91001), &links, 8), None);
        assert_eq!(way_toward(91001, 91001, &out(91001), &links, 8), None);
    }

    #[test]
    fn a_step_moved_to_another_world_leaves_the_old_one() {
        let t = texts();
        let c = compile(&scope(&t), &outline(), &none).unwrap();
        let now = written(&c);
        // The hay is now picked up in the wood (a reach there instead): the farm's event goes.
        let mut o = outline();
        o.steps[0].world = Some(91002);
        o.steps[0].marker = None;
        o.steps[0].needs = Needs { way: Way::Reach(Spot::At([0.0, 0.0, 10.0])), ..Needs::default() };
        let c2 = compile(&scope(&now), &o, &none).unwrap();
        let farm = &c2.worlds.iter().find(|(w, _)| *w == 91001).unwrap().1;
        assert_eq!((farm.changed, farm.removed.clone()), (true, vec![4]));
        assert_eq!(farm.text, FARM);
        let home = &c2.worlds.iter().find(|(w, _)| *w == 91000).unwrap().1.text;
        assert!(home.contains("step 5 1 \"Fetch the hay at the farm\" in 91002\n"), "{home}");
    }
}
