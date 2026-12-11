//! Changes to look at first (docs/EDITOR-ROADMAP.md part 85; this build's own, for AIs and people, not the game's): a
//! batch of operations (part 67, `level_ops`) kept as a proposal beside a level instead of being written into it, each
//! operation one change that a person accepts or rejects in the editor.
//!
//! What is engine-independent about it is here: what each change does to the level (the pieces it adds, changes and
//! takes away: `effect`), the level before and after each change (`steps`, the changes' operations run in turn as a
//! batch runs them), which changes need which (a talk on a character another change adds needs that change: `needs`),
//! and what accepting or rejecting some changes takes along with them (`with_needs`, `with_needers`). The proposal's
//! file, its commands and the editor's panel are the app's (proposal.rs, proposal_view.rs).

use std::collections::BTreeSet;

use crate::level_edit::{Edits, Group, Mark, Piece, Problem};
use crate::level_ops::{self as ops, Failed, Op};
use crate::prefab::{refs, Ref};

/// What one change does to a level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effect {
    /// The pieces (and the editor's groups, whose ids are the pieces') it adds, changes (their lines, nodes, steps,
    /// names, editor marks or animation names) and takes away, by id.
    pub added: Vec<u32>,
    pub changed: Vec<u32>,
    pub removed: Vec<u32>,
    /// It changes the world's settings (its name, ground, sky, start, land, ...) or the disc world's own things.
    pub world: bool,
}

impl Effect {
    /// It does nothing to the level.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.changed.is_empty() && self.removed.is_empty() && !self.world
    }
}

/// Everything a level holds of a piece (or group): its piece, group, name, editor mark and animation names.
type State<'a> = (Option<&'a Piece>, Option<&'a Group>, Option<&'a String>, Option<&'a Mark>, Vec<(&'a (Option<u32>, String), &'a u32)>);

/// Everything a level holds of piece (or group) `id`.
fn state(e: &Edits, id: u32) -> State<'_> {
    (
        e.pieces.get(&id),
        e.groups.get(&id),
        e.names.get(&id),
        e.marks.get(&id),
        e.anim_names.iter().filter(move |((w, _), _)| *w == Some(id)).collect::<Vec<_>>(),
    )
}

/// What changed from `before` to `after`.
pub fn effect(before: &Edits, after: &Edits) -> Effect {
    let ids: BTreeSet<u32> = [before, after]
        .iter()
        .flat_map(|e| e.pieces.keys().chain(e.groups.keys()).chain(e.names.keys()).chain(e.marks.keys()).copied().chain(e.anim_names.keys().filter_map(|(w, _)| *w)))
        .collect();
    let mut out = Effect::default();
    for id in ids {
        let has = |e: &Edits| e.pieces.contains_key(&id) || e.groups.contains_key(&id);
        match (has(before), has(after)) {
            (false, true) => out.added.push(id),
            (true, false) => out.removed.push(id),
            (true, true) if state(before, id) != state(after, id) => out.changed.push(id),
            _ => {}
        }
    }
    out.world = before.level != after.level || before.start != after.start || before.terrain != after.terrain || before.objects != after.objects || before.scenery != after.scenery;
    out
}

/// The ids piece `id` of `e` names: its fields', tests' and actions' pieces (`prefab::refs`), and a `go` to one of world
/// `pack`'s points.
fn named(e: &Edits, id: u32, pack: u32) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    if let Some(p) = e.pieces.get(&id) {
        let mut q = p.clone();
        refs(&mut q, &mut |r| match r {
            Ref::Id(x) => {
                out.insert(*x);
            }
            Ref::Go(w, x) if *w == pack => {
                out.insert(*x);
            }
            _ => {}
        });
    }
    out.remove(&id);
    out
}

/// Why a change needs another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It names a piece the other adds (a talk on a new character, a pickup of a new item, a step's marker).
    Names(u32),
    /// It changes or takes away a piece the other adds.
    Changes(u32),
    /// It adds a piece with an id the other frees (by taking that piece away).
    Reuses(u32),
}

impl Why {
    /// The reason in words, `other` being the other change's number.
    pub fn words(self, other: u32) -> String {
        match self {
            Why::Names(p) => format!("it names piece {p}, which change {other} adds"),
            Why::Changes(p) => format!("it changes piece {p}, which change {other} adds"),
            Why::Reuses(p) => format!("it adds piece {p}, whose id change {other} frees"),
        }
    }
}

/// A change another needs: its index, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    pub on: usize,
    pub why: Why,
}

/// The changes each change needs, and why, from each one's level before and after it (`steps`), in world `pack`. A
/// change needs another when it names a piece the other adds (whichever comes first: a name of a piece not there yet
/// is only a warning), when it changes or takes away a piece an earlier one adds, and when it adds a piece with an id
/// an earlier one frees. Changes to the same piece that was there before need nothing of each other: each is its own
/// operations, done on the piece as it is.
pub fn needs(steps: &[(Edits, Edits)], pack: u32) -> Vec<Vec<Need>> {
    let effects: Vec<Effect> = steps.iter().map(|(b, a)| effect(b, a)).collect();
    let mut out = vec![Vec::new(); steps.len()];
    for (i, (_, after)) in steps.iter().enumerate() {
        let e = &effects[i];
        let names: BTreeSet<u32> = e.added.iter().chain(&e.changed).flat_map(|&id| named(after, id, pack)).collect();
        for (j, f) in effects.iter().enumerate().filter(|(j, _)| *j != i) {
            let why = f
                .added
                .iter()
                .find_map(|&p| {
                    if j < i && (e.changed.contains(&p) || e.removed.contains(&p)) {
                        Some(Why::Changes(p))
                    } else {
                        names.contains(&p).then_some(Why::Names(p))
                    }
                })
                .or_else(|| (j < i).then(|| f.removed.iter().find(|p| e.added.contains(p)).map(|&p| Why::Reuses(p))).flatten());
            if let Some(why) = why {
                out[i].push(Need { on: j, why });
            }
        }
    }
    out
}

/// The changes each change needs, by index alone (`needs` without the reasons).
pub fn indices(needs: &[Vec<Need>]) -> Vec<Vec<usize>> {
    needs.iter().map(|v| v.iter().map(|n| n.on).collect()).collect()
}

/// What accepting `chosen` takes along: them and, among `open` (the changes still waiting), every change they need
/// (`needs`: by index, as `indices` gives them), and every change those need.
pub fn with_needs(needs: &[Vec<usize>], open: &BTreeSet<usize>, chosen: &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut out: BTreeSet<usize> = chosen.intersection(open).copied().collect();
    let mut todo: Vec<usize> = out.iter().copied().collect();
    while let Some(i) = todo.pop() {
        for &n in needs.get(i).into_iter().flatten() {
            if open.contains(&n) && out.insert(n) {
                todo.push(n);
            }
        }
    }
    out
}

/// What rejecting `chosen` takes along: them and, among `open`, every change that needs one of them, and every change
/// that needs those.
pub fn with_needers(needs: &[Vec<usize>], open: &BTreeSet<usize>, chosen: &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut out: BTreeSet<usize> = chosen.intersection(open).copied().collect();
    loop {
        let more: Vec<usize> = open.iter().copied().filter(|i| !out.contains(i) && needs.get(*i).is_some_and(|ns| ns.iter().any(|n| out.contains(n)))).collect();
        if more.is_empty() {
            return out;
        }
        out.extend(more);
    }
}

/// Each change's level before and after it: the changes (each a list of operations) run in turn on `text` as batches
/// run them (`level_ops::run`: each operation read back as the file writes it and checked, `more` being the caller's
/// checks of the disc's things), each change on the level the ones before it left. The first change that is refused,
/// and why.
pub fn steps(text: &str, pack: u32, user_world: bool, changes: &[Vec<Op>], more: &dyn Fn(&str, &Edits) -> Vec<Problem>) -> Result<Vec<(Edits, Edits)>, (usize, Failed)> {
    let mut out = Vec::new();
    let mut cur = text.to_string();
    for (i, list) in changes.iter().enumerate() {
        let before = Edits::parse(&cur).0;
        let o = ops::run(&cur, pack, user_world, list, more);
        if !o.ok {
            let why = o.answers.into_iter().find_map(Result::err).unwrap_or(Failed { error: "it was refused".into(), fix: "look at its operations".into() });
            return Err((i, why));
        }
        out.push((before, Edits::parse(&o.text).0));
        cur = o.text;
    }
    Ok(out)
}

/// A piece in words as a proposal's list says it: its kind, id and name (`character 7 "Lucy"`); a group's as a group.
pub fn piece_said(e: &Edits, id: u32) -> String {
    let name = e.names.get(&id).map_or(String::new(), |n| format!(" \"{n}\""));
    match (e.pieces.get(&id), e.groups.get(&id)) {
        (Some(p), _) => format!("{} {id}{name}", crate::level_edit::piece_word(p)),
        (None, Some(g)) => format!("group {id} \"{}\"", g.name),
        _ => format!("piece {id}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_ops::Target;

    const LEVEL: &str = "neo-rs level 1
name \"Meadow\"
start at 0 0 0
solid 2 box at 10 0 0 size 2 2 2
point 5 at 0 0 -20
";

    fn none(_: &str, _: &Edits) -> Vec<Problem> {
        Vec::new()
    }

    fn line(text: &str) -> Op {
        Op::AddLine { text: text.into(), id: None }
    }

    /// The proposal of the tests: a character added (1), a talk on it (2), the box moved (3), the point taken away
    /// (4), a lamp by the freed id (5), the box's size set (6).
    fn changes() -> Vec<Vec<Op>> {
        vec![
            vec![line("add 7 character 910 3 at 4 0 4\nname 7 \"Lucy\"")],
            vec![line("event 8 talk 7 once do say \"Lucy\" \"Hello.\"")],
            vec![Op::Move { id: 2, to: Some([12.0, 0.0, 0.0]), by: None }],
            vec![Op::Delete { id: 5, strict: false }],
            vec![line("lamp 5 at 0 3 -20")],
            vec![Op::Set { target: Target::Piece(2), field: "size".into(), value: ops::Value::Words("3 3 3".into()) }],
        ]
    }

    fn set(v: &[usize]) -> BTreeSet<usize> {
        v.iter().copied().collect()
    }

    #[test]
    fn each_change_is_run_on_what_the_ones_before_it_left() {
        let s = steps(LEVEL, 91000, true, &changes(), &none).unwrap();
        assert_eq!(s.len(), 6);
        let e: Vec<Effect> = s.iter().map(|(b, a)| effect(b, a)).collect();
        assert_eq!((e[0].added.clone(), e[0].changed.is_empty(), e[0].removed.is_empty()), (vec![7], true, true));
        assert_eq!(e[1].added, vec![8]);
        assert_eq!((e[2].changed.clone(), e[2].added.is_empty()), (vec![2], true));
        assert_eq!(e[3].removed, vec![5]);
        assert_eq!(e[4].added, vec![5]);
        assert_eq!(e[5].changed, vec![2]);
        assert!(e.iter().all(|x| !x.world && !x.is_empty()));
        // The last one's level has all of them.
        let last = &s[5].1;
        assert_eq!(last.names.get(&7).map(String::as_str), Some("Lucy"));
        assert_eq!(last.pieces[&2].place().at, [12.0, 0.0, 0.0]);
        assert_eq!(piece_said(last, 7), "character 7 \"Lucy\"");
        assert_eq!(piece_said(last, 5), "lamp 5");
        // A world setting is the world's.
        let w = steps(LEVEL, 91000, true, &[vec![Op::Set { target: Target::World, field: "sky".into(), value: ops::Value::Words("3".into()) }]], &none);
        assert!(w.as_ref().is_ok_and(|s| effect(&s[0].0, &s[0].1).world), "{w:?}");
        // A change refused says which.
        let mut bad = changes();
        bad.insert(1, vec![Op::Move { id: 99, to: Some([0.0; 3]), by: None }]);
        let (i, why) = steps(LEVEL, 91000, true, &bad, &none).unwrap_err();
        assert_eq!(i, 1);
        assert!(why.error.contains("99"), "{why:?}");
    }

    #[test]
    fn changes_that_go_together() {
        let s = steps(LEVEL, 91000, true, &changes(), &none).unwrap();
        let n = needs(&s, 91000);
        // The talk names the new character; the lamp takes the id the deletion frees; the rest stand alone (the box's
        // move and its size are each done on the box as it is).
        assert_eq!(n[1], vec![Need { on: 0, why: Why::Names(7) }]);
        assert_eq!(n[4], vec![Need { on: 3, why: Why::Reuses(5) }]);
        for k in [0, 2, 3, 5] {
            assert!(n[k].is_empty(), "{k}: {:?}", n[k]);
        }
        assert_eq!(Why::Names(7).words(1), "it names piece 7, which change 1 adds");
        let n = indices(&n);
        let all = set(&[0, 1, 2, 3, 4, 5]);
        // Accepting the talk takes the character along; accepting the character alone takes nothing.
        assert_eq!(with_needs(&n, &all, &set(&[1])), set(&[0, 1]));
        assert_eq!(with_needs(&n, &all, &set(&[0])), set(&[0]));
        // Rejecting the character takes the talk along; rejecting the talk alone takes nothing.
        assert_eq!(with_needers(&n, &all, &set(&[0])), set(&[0, 1]));
        assert_eq!(with_needers(&n, &all, &set(&[1])), set(&[1]));
        assert_eq!(with_needers(&n, &all, &set(&[3])), set(&[3, 4]));
        // What is no longer waiting isn't taken: the character already accepted, the talk goes alone.
        assert_eq!(with_needs(&n, &set(&[1, 2, 3, 4, 5]), &set(&[1])), set(&[1]));
        // Changing a piece another change adds needs it, and so does a chain of them.
        let more = vec![vec![line("point 9 at 1 0 1")], vec![Op::Move { id: 9, to: Some([2.0, 0.0, 2.0]), by: None }], vec![line("event 10 enter at 2 0 2 size 2 2 2 do go 91000 9")]];
        let s = steps(LEVEL, 91000, true, &more, &none).unwrap();
        let n = needs(&s, 91000);
        assert_eq!(n[1], vec![Need { on: 0, why: Why::Changes(9) }]);
        assert!(n[2].iter().any(|x| x.on == 0), "{:?}", n[2]);
        let n = indices(&n);
        assert_eq!(with_needers(&n, &set(&[0, 1, 2]), &set(&[0])), set(&[0, 1, 2]));
    }

    #[test]
    fn a_change_to_a_name_or_a_group_is_a_change_of_its_piece() {
        let mut b = Edits::parse(LEVEL).0;
        let a = b.clone();
        b.names.insert(2, "Well".into());
        assert_eq!(effect(&a, &b), Effect { changed: vec![2], ..Effect::default() });
        assert_eq!(effect(&b, &a).changed, vec![2]);
        assert!(effect(&a, &a).is_empty());
    }
}
