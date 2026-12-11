//! What a disc world's level script does, found by running it (docs/EDITOR-ROADMAP.md part 102; this build's own tool,
//! not the game's). A world of the user's on a disc world's land can keep that land's script (`base PACK script`); the
//! editor and `--level-script-info` list the script's triggers, characters, placed objects and story flags so the
//! user's events can add to them or take them over, and `--level-check` warns where the user's changes clash with it.
//!
//! The script is this build's own code in `level` (written from the specs); nothing here reads the game's program.
//! Each hook of `level` (Init, the activate and enter routines, Update, the entity set-up, each registered trigger's
//! routine, each character's talk routine, each door and each yes-or-no question's answer) is called with many sets
//! of story flags (`flag_sets`), and what it does is read off its answers: the flags whose change changes what it does
//! (it reads them), the flags it sets and clears, the characters (entity ids) and placed objects it acts on and how,
//! the lines it shows, the regions it loads, where it puts the hero, the items it gives or takes, and whether it
//! stages a scene. A flag read only in a state the samples never make (a module word an earlier run sets first, a
//! character's hit points) is not found: the listing says what the samples found, not all the script could do.

use crate::entityctl::Command;
use crate::level::{self, Action, GameState, TriggerCall};
use std::collections::{BTreeMap, BTreeSet};

/// The sets of story flags tried by default.
pub const SAMPLES: usize = 16;

/// Flags toggled together in one try when looking for the flags a hook reads (a block that changes nothing has no
/// flag the hook reads, unless two changes cancel, which the other samples catch).
const BLOCK: u16 = 32;

/// One hook of a world's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Hook {
    /// The world's Init, as it loads.
    Init,
    /// The activate-world and enter routines, as it becomes the current world.
    Activate,
    Enter,
    /// One tick of its Update.
    Update,
    /// The shared entity-control set-up of its Init (SPEC-0043).
    EntitySetup,
    /// A trigger volume's routine, as the hero walks in, stands in it and presses Square, and walks out.
    Trigger { index: u16, routine: u8 },
    /// A character's talk routine (its proximity routine, SPEC-0022), shared by the entities `Probe::talkers` lists.
    Talk { routine: u8 },
    /// A door's script (its teleport callback).
    Door { door: usize },
    /// The answer to one of its yes-or-no questions (`Action::Prompt`), yes and no.
    Answer { routine: u8 },
}

impl Hook {
    /// The hook in words, as the listings name it: "init", "trigger 17", "talk 100", "door 3", "answer 73".
    pub fn words(&self) -> String {
        match self {
            Hook::Init => "init".into(),
            Hook::Activate => "activate".into(),
            Hook::Enter => "enter".into(),
            Hook::Update => "update".into(),
            Hook::EntitySetup => "entity setup".into(),
            Hook::Trigger { index, .. } => format!("trigger {index}"),
            Hook::Talk { routine } => format!("talk {routine}"),
            Hook::Door { door } => format!("door {door}"),
            Hook::Answer { routine } => format!("answer {routine}"),
        }
    }
}

/// What one hook did across the samples.
#[derive(Clone, Debug, PartialEq)]
pub struct HookUse {
    pub hook: Hook,
    /// The samples in which it did anything (actions, commands, a prompt, or a flag or item changed).
    pub runs: usize,
    /// The flags whose change changed what it did; those it set and those it cleared.
    pub reads: BTreeSet<u16>,
    pub sets: BTreeSet<u16>,
    pub clears: BTreeSet<u16>,
    /// The characters it acts on, by entity id, each with how ("talks", "walks", "moves", "plays", "switches off",
    /// "switches on", "holds", "sets its ways", "uses").
    pub entities: BTreeMap<usize, BTreeSet<&'static str>>,
    /// The placed objects it acts on, by index, each with how ("shows", "hides", "plays", "moves", "colours", "uses").
    pub objects: BTreeMap<usize, BTreeSet<&'static str>>,
    /// The lines of the world's text it shows (messages, talk and questions).
    pub lines: BTreeSet<u16>,
    /// The regions it loads into the world's slots.
    pub regions: BTreeSet<u32>,
    /// The entry records (locators) it puts or walks the hero to.
    pub hero_to: BTreeSet<usize>,
    /// The items it gives or takes.
    pub items: BTreeSet<u16>,
    /// The movies it plays.
    pub movies: BTreeSet<u16>,
    /// The Square prompts it posts (a trigger's context).
    pub prompts: BTreeSet<u16>,
    /// It stages a scene (a camera play, the hero held, a fade or a letterbox).
    pub scene: bool,
    /// It panicked in a sample (a hook that needs what the host gives it in play); what it did then is not counted.
    pub failed: bool,
}

impl HookUse {
    fn new(hook: Hook) -> HookUse {
        HookUse {
            hook,
            runs: 0,
            reads: BTreeSet::new(),
            sets: BTreeSet::new(),
            clears: BTreeSet::new(),
            entities: BTreeMap::new(),
            objects: BTreeMap::new(),
            lines: BTreeSet::new(),
            regions: BTreeSet::new(),
            hero_to: BTreeSet::new(),
            items: BTreeSet::new(),
            movies: BTreeSet::new(),
            prompts: BTreeSet::new(),
            scene: false,
            failed: false,
        }
    }

    /// It does something in some sample.
    pub fn active(&self) -> bool {
        self.runs > 0
    }

    /// It moves character `e` (walks, moves or holds it): the moves a user's own place for that character loses to.
    pub fn moves(&self, e: usize) -> bool {
        self.entities.get(&e).is_some_and(|how| how.iter().any(|h| matches!(*h, "walks" | "moves" | "holds")))
    }

    /// It shows, hides, plays or moves placed object `o`.
    pub fn touches_object(&self, o: usize) -> bool {
        self.objects.contains_key(&o)
    }
}

/// Everything found of one world's script.
#[derive(Clone, Debug, PartialEq)]
pub struct Probe {
    pub pack: u32,
    /// The sets of flags tried.
    pub samples: usize,
    /// Each hook that exists for the world (those that never did anything included, with `runs` 0), in `Hook` order.
    pub hooks: Vec<HookUse>,
    /// The triggers the script registers (its index to its routine), from the hooks' RegisterTrigger calls and the
    /// world's own registrations given.
    pub triggers: BTreeMap<u16, u8>,
    /// The entities that share each talk routine.
    pub talkers: BTreeMap<u8, Vec<usize>>,
}

impl Probe {
    /// The hooks that read flag `f`, set it, and clear it.
    pub fn flag_uses(&self, f: u16) -> (Vec<Hook>, Vec<Hook>, Vec<Hook>) {
        let by = |pick: fn(&HookUse) -> &BTreeSet<u16>| self.hooks.iter().filter(|h| pick(h).contains(&f)).map(|h| h.hook).collect();
        (by(|h| &h.reads), by(|h| &h.sets), by(|h| &h.clears))
    }

    /// Every flag a hook reads, sets or clears.
    pub fn flags(&self) -> BTreeSet<u16> {
        self.hooks.iter().flat_map(|h| h.reads.iter().chain(&h.sets).chain(&h.clears).copied()).collect()
    }

    /// The hooks that act on character `e` (its talk routine included).
    pub fn entity_hooks(&self, e: usize) -> Vec<&HookUse> {
        self.hooks
            .iter()
            .filter(|h| h.entities.contains_key(&e) || matches!(h.hook, Hook::Talk { routine } if self.talkers.get(&routine).is_some_and(|es| es.contains(&e))))
            .collect()
    }

    /// The hooks that act on placed object `o`.
    pub fn object_hooks(&self, o: usize) -> Vec<&HookUse> {
        self.hooks.iter().filter(|h| h.touches_object(o)).collect()
    }

    /// The hook of trigger `index`, if the script registers one.
    pub fn trigger(&self, index: u16) -> Option<&HookUse> {
        self.hooks.iter().find(|h| matches!(h.hook, Hook::Trigger { index: i, .. } if i == index))
    }

    /// The talk routine of entity `e`, if it has one.
    pub fn talk_routine(&self, e: usize) -> Option<u8> {
        self.talkers.iter().find(|(_, es)| es.contains(&e)).map(|(r, _)| *r)
    }
}

/// What a hook did in one call (a trigger's is several calls: walked in, stood in with and without Square, walked
/// out; an answer's, yes then no).
#[derive(Clone, Debug, Default, PartialEq)]
struct Call {
    actions: Vec<Action>,
    commands: Vec<Command>,
    prompt: Option<u16>,
    flags: BTreeSet<u16>,
    items: Vec<(u16, u32)>,
    money: i32,
}

/// A hook's calls in one sample, or None when it panicked.
type Outcome = Option<Vec<Call>>;

/// The trigger calls tried: (record state, Square).
const TRIGGER_CALLS: [(u8, bool); 5] = [(1, false), (1, true), (2, false), (2, true), (3, false)];

/// The sets of story flags tried: a new game's (none), then sets drawn at several densities (a seeded draw, the same
/// for a world each time), so that flags read only beside others are found too.
pub fn flag_sets(pack: u32, n: usize) -> Vec<BTreeSet<u16>> {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64 ^ (u64::from(pack) << 17);
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    const DENSITIES: [f64; 8] = [0.5, 0.2, 0.8, 0.35, 0.65, 0.1, 0.9, 0.5];
    let mut out = vec![BTreeSet::new()];
    for k in 1..n {
        let p = DENSITIES[(k - 1) % DENSITIES.len()];
        out.push((0..crate::save::FLAGS).filter(|_| (next() >> 11) as f64 / (1u64 << 53) as f64 <= p).collect());
    }
    out
}

/// The state a hook is called with: these flags, a full wallet, and the host's draws at their first values.
fn state_with(pack: u32, flags: &BTreeSet<u16>) -> GameState {
    GameState { flags: flags.clone(), neopoints: 99_999, talk_roll: 1, talk_d: 1, talk_five: 1, level_pack: pack, ..GameState::default() }
}

/// One hook called on a copy of `base`.
fn run(pack: u32, hook: Hook, base: &GameState) -> Outcome {
    let one = |f: &mut dyn FnMut(&mut GameState) -> (Vec<Action>, Vec<Command>, Option<u16>)| {
        let mut s = base.clone();
        let (actions, commands, prompt) = f(&mut s);
        let mut items: Vec<(u16, u32)> = s.items.iter().map(|(&k, &v)| (k, v)).collect();
        items.sort_unstable();
        Call { actions, commands, prompt, flags: s.flags, items, money: s.neopoints }
    };
    let calls = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match hook {
        Hook::Init => vec![one(&mut |s| (level::on_init(pack, s), Vec::new(), None))],
        Hook::Activate => vec![one(&mut |s| (level::on_activate(pack, s), Vec::new(), None))],
        Hook::Enter => vec![one(&mut |s| (level::on_enter(pack, s), Vec::new(), None))],
        Hook::Update => vec![one(&mut |s| (level::on_update(pack, s, false), Vec::new(), None))],
        Hook::EntitySetup => vec![one(&mut |s| (Vec::new(), level::entity_setup(pack, s), None))],
        Hook::Trigger { index, routine } => TRIGGER_CALLS
            .iter()
            .map(|&(state, square)| {
                one(&mut |s| {
                    let out = level::on_trigger(pack, routine, TriggerCall { index, state, object: true, square, block: -1 }, s);
                    (out.actions, Vec::new(), out.prompt)
                })
            })
            .collect(),
        Hook::Talk { routine } => vec![one(&mut |s| (level::on_talk(pack, routine, s), Vec::new(), None))],
        Hook::Door { door } => vec![one(&mut |s| (level::on_teleport(pack, door, s), Vec::new(), level::teleport_context(pack, door)))],
        Hook::Answer { routine } => [true, false].iter().map(|&yes| one(&mut |s| (level::on_answer(pack, routine, yes, s), Vec::new(), None))).collect(),
    }));
    calls.ok()
}

/// The same outcome but for flag `f` (and the flags in `toggled`): what a hook does with them, the flags it leaves
/// aside.
fn same_but(a: &[Call], b: &[Call], toggled: &BTreeSet<u16>) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.actions == y.actions
                && x.commands == y.commands
                && x.prompt == y.prompt
                && x.items == y.items
                && x.money == y.money
                && x.flags.symmetric_difference(&y.flags).all(|f| toggled.contains(f))
        })
}

/// The flags in `range` whose change changes what `hook` does from `flags` (`base` its outcome there), by halving
/// the blocks that change it.
fn reads_in(pack: u32, hook: Hook, flags: &BTreeSet<u16>, base: &[Call], range: std::ops::Range<u16>, out: &mut BTreeSet<u16>) {
    let toggled: BTreeSet<u16> = range.clone().collect();
    let other: BTreeSet<u16> = flags.symmetric_difference(&toggled).copied().collect();
    let changed = match run(pack, hook, &state_with(pack, &other)) {
        Some(calls) => !same_but(base, &calls, &toggled),
        None => true,
    };
    if !changed {
        return;
    }
    if range.len() == 1 {
        out.insert(range.start);
        return;
    }
    let mid = range.start + (range.len() / 2) as u16;
    reads_in(pack, hook, flags, base, range.start..mid, out);
    reads_in(pack, hook, flags, base, mid..range.end, out);
}

/// A Debug-printed action or command split into its kind and its numbered fields (`entity: 3`, `obj: Some(4)`).
fn fields(text: &str) -> (&str, Vec<(&str, i64)>) {
    let kind = text.split([' ', '{', '(']).next().unwrap_or("");
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(k) = rest.find(": ") {
        let name_start = rest[..k].rfind([' ', '{', ',']).map_or(0, |i| i + 1);
        let name = rest[name_start..k].trim();
        let mut value = &rest[k + 2..];
        if let Some(v) = value.strip_prefix("Some(") {
            value = v;
        }
        let digits: String = value.chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
        if let Ok(n) = digits.parse::<i64>() {
            out.push((name, n));
        }
        rest = &rest[k + 2..];
    }
    (kind, out)
}

/// How an action of this kind acts on its entity.
fn entity_how(kind: &str) -> &'static str {
    match kind {
        "WalkEntity" | "WalkPath" | "SlotPathWalks" | "Walk" => "walks",
        k if k.starts_with("MoveEntity") => "moves",
        "EntityAnim" | "RandomLoop" | "RandomLoop7" | "Play" | "Loop" => "plays",
        "Line" | "TalkTarget" | "ConversationTarget" | "Converse" => "talks",
        "DeactivateEntity" => "switches off",
        "ActivateEntity" => "switches on",
        "GrabEntity" | "ReleaseEntity" => "holds",
        "Agro" | "AgroWhileActive" | "AiBehavior" | "AiBehaviorBlock" | "TargetActive" | "MoveType" | "NavmeshAssign" => "sets its ways",
        _ => "uses",
    }
}

/// How an action of this kind acts on its placed object.
fn object_how(kind: &str) -> &'static str {
    match kind {
        "InitObjOn" | "ObjFadeIn" => "shows",
        "DeactivateObj" => "hides",
        "PlayAnim" | "LoopAnim" | "LoopAnimLap" | "StopAnim" | "SetObjTime" | "SetObjTimeRandom" | "SetObjTimeShare" | "RewindObj" | "SpeedFactor" => "plays",
        "MoveObjLocator" | "ObjOffset" | "ObjRise" | "ObjYaw" | "AlignObj" | "AttachObj" => "moves",
        "ObjColour" => "colours",
        _ => "uses",
    }
}

/// What a call's actions and commands say, added to `u`.
fn note(u: &mut HookUse, call: &Call, before: &GameState) {
    for a in &call.actions {
        let text = format!("{a:?}");
        let (kind, fs) = fields(&text);
        for &(name, n) in &fs {
            let Ok(n) = usize::try_from(n) else { continue };
            match name {
                "entity" => {
                    u.entities.entry(n).or_default().insert(entity_how(kind));
                }
                "obj" => {
                    u.objects.entry(n).or_default().insert(object_how(kind));
                }
                "line" if matches!(kind, "Message" | "Line" | "MessageNoWait" | "Talk" | "Prompt") => {
                    u.lines.insert(n as u16);
                }
                "locator" if matches!(kind, "MoveHero" | "MoveHeroProbed" | "WalkHero") => {
                    u.hero_to.insert(n);
                }
                _ => {}
            }
        }
        match *a {
            Action::SetFlag { flag, on: true } => {
                u.sets.insert(flag);
            }
            Action::SetFlag { flag, on: false } => {
                u.clears.insert(flag);
            }
            Action::LoadRegion { region: Some(r), .. } | Action::LoadRegionQuiet { region: r, .. } | Action::RequestRegion { region: Some(r), .. } | Action::BorrowSlot { region: r, .. } => {
                u.regions.insert(r);
            }
            Action::GiveItem { item, .. } => {
                u.items.insert(item);
            }
            Action::PlayFmv { movie } => {
                u.movies.insert(movie);
            }
            Action::PlayCamera { .. } | Action::HoldHero | Action::FadeOut { .. } | Action::LetterBox { .. } => u.scene = true,
            _ => {}
        }
    }
    for c in &call.commands {
        let text = format!("{c:?}");
        let (kind, fs) = fields(&text);
        if let Some(&(_, e)) = fs.iter().find(|(n, _)| *n == "entity") {
            if let Ok(e) = usize::try_from(e) {
                u.entities.entry(e).or_default().insert(entity_how(kind));
            }
        }
    }
    if let Some(p) = call.prompt {
        u.prompts.insert(p);
    }
    u.sets.extend(call.flags.difference(&before.flags));
    u.clears.extend(before.flags.difference(&call.flags));
    let had: BTreeSet<u16> = before.items.iter().filter(|(_, n)| **n > 0).map(|(k, _)| *k).collect();
    let has: BTreeSet<u16> = call.items.iter().filter(|(_, n)| *n > 0).map(|(k, _)| *k).collect();
    u.items.extend(had.symmetric_difference(&has));
}

/// Whether a call did anything.
fn did(call: &Call, before: &GameState) -> bool {
    !call.actions.is_empty() || !call.commands.is_empty() || call.prompt.is_some() || call.flags != before.flags || call.money != before.neopoints || call.items.iter().any(|(k, n)| before.items.get(k) != Some(n))
}

/// Run every hook of world `pack`'s script with `samples` sets of flags (`flag_sets`) and say what each does.
/// `registered`: triggers the world registers that the hooks may not (the host's own record of a load).
pub fn probe(pack: u32, registered: &[(u16, u8)], samples: usize) -> Probe {
    let sets = flag_sets(pack, samples.max(1));
    let states: Vec<GameState> = sets.iter().map(|f| state_with(pack, f)).collect();
    let mut talkers: BTreeMap<u8, Vec<usize>> = BTreeMap::new();
    for e in 0..256 {
        if let Some(r) = level::proximity_routine(pack, e) {
            talkers.entry(r).or_default().push(e);
        }
    }
    let mut hooks: BTreeSet<Hook> = [Hook::Init, Hook::Activate, Hook::Enter, Hook::Update, Hook::EntitySetup].into_iter().collect();
    hooks.extend(talkers.keys().map(|&routine| Hook::Talk { routine }));
    hooks.extend((0..64).filter(|&d| level::teleport_context(pack, d).is_some()).map(|door| Hook::Door { door }));
    let mut triggers: BTreeMap<u16, u8> = registered.iter().copied().collect();
    hooks.extend(triggers.iter().map(|(&index, &routine)| Hook::Trigger { index, routine }));
    // The base outcomes, and the hooks they name (triggers registered, questions asked), until no new one comes.
    let mut outcomes: BTreeMap<Hook, Vec<Outcome>> = BTreeMap::new();
    loop {
        let todo: Vec<Hook> = hooks.iter().filter(|h| !outcomes.contains_key(h)).copied().collect();
        if todo.is_empty() {
            break;
        }
        for h in todo {
            let outs: Vec<Outcome> = states.iter().map(|s| run(pack, h, s)).collect();
            for call in outs.iter().flatten().flatten() {
                for a in &call.actions {
                    match *a {
                        Action::RegisterTrigger { index, routine } => {
                            triggers.entry(index).or_insert(routine);
                            hooks.insert(Hook::Trigger { index, routine });
                        }
                        Action::Prompt { routine, .. } => {
                            hooks.insert(Hook::Answer { routine });
                        }
                        _ => {}
                    }
                }
            }
            outcomes.insert(h, outs);
        }
    }
    let mut uses = Vec::new();
    for (&hook, outs) in &outcomes {
        let mut u = HookUse::new(hook);
        for ((flags, state), out) in sets.iter().zip(&states).zip(outs) {
            let Some(calls) = out else {
                u.failed = true;
                continue;
            };
            if calls.iter().any(|c| did(c, state)) {
                u.runs += 1;
            }
            for c in calls {
                note(&mut u, c, state);
            }
            let mut start = 0;
            while start < crate::save::FLAGS {
                let end = (start + BLOCK).min(crate::save::FLAGS);
                reads_in(pack, hook, flags, calls, start..end, &mut u.reads);
                start = end;
            }
        }
        uses.push(u);
    }
    Probe { pack, samples: sets.len(), hooks: uses, triggers, talkers }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_fields_are_read() {
        let (kind, fs) = fields("WalkEntity { entity: 3, locator: 477, wait: true, orient: true, stop: 1.1, free: false }");
        assert_eq!(kind, "WalkEntity");
        assert!(fs.contains(&("entity", 3)) && fs.contains(&("locator", 477)));
        let (kind, fs) = fields("Line { line: 5, entity: Some(12) }");
        assert_eq!((kind, fs), ("Line", vec![("line", 5), ("entity", 12)]));
        let (kind, fs) = fields("HoldHero");
        assert_eq!((kind, fs.len()), ("HoldHero", 0));
        let (_, fs) = fields("SlotGroup { slot: 2, op: MoveTo { first: 3, living: true } }");
        assert!(fs.contains(&("slot", 2)) && fs.contains(&("first", 3)));
        assert_eq!(entity_how("MoveEntityRandom"), "moves");
        assert_eq!(object_how("InitObjOn"), "shows");
    }

    #[test]
    fn flag_sets_are_the_same_each_time_and_start_with_a_new_game() {
        let a = flag_sets(1023, 6);
        assert_eq!(a, flag_sets(1023, 6));
        assert!(a[0].is_empty() && a.len() == 6);
        assert!(a[1..].iter().all(|s| !s.is_empty() && s.iter().all(|&f| f < crate::save::FLAGS)));
        assert_ne!(a, flag_sets(909, 6));
    }

    #[test]
    fn a_world_with_no_script_does_nothing() {
        // A world of the user's has no module: every hook keeps its default.
        let p = probe(91000, &[], 3);
        assert!(p.hooks.iter().all(|h| !h.active() && h.reads.is_empty()), "{:?}", p.hooks.iter().filter(|h| h.active()).collect::<Vec<_>>());
        assert!(p.triggers.is_empty() && p.talkers.is_empty());
    }

    #[test]
    fn the_village_script_is_found_by_running_it() {
        // Meridell Village (1023): this build's own script for it, `level::village_init` and the rest (no disc).
        let p = probe(1023, &[], 6);
        // Its Init registers the signs, the square's routine, the chase start (17, routine 6) and the zone loaders.
        assert_eq!(p.triggers.get(&17), Some(&6), "{:?}", p.triggers);
        assert!((27..=34).all(|i| p.triggers.get(&i) == Some(&4)));
        // The chase start reads flag 127 (it runs only while 127 is clear) and stages a scene with the thief (entity
        // 0) and Heermedjet (entity 1), walking them and the hero.
        let chase = p.trigger(17).unwrap();
        assert!(chase.reads.contains(&127) && chase.scene, "{chase:?}");
        assert!(chase.moves(1) && chase.entities.contains_key(&0), "{:?}", chase.entities);
        assert!(chase.sets.contains(&7) && !chase.hero_to.is_empty() && chase.touches_object(4));
        // Init reads the story's flags it branches on, and shows object 0.
        let init = p.hooks.iter().find(|h| h.hook == Hook::Init).unwrap();
        assert!(init.reads.contains(&11) && init.reads.contains(&127), "{:?}", init.reads);
        assert!(init.objects.get(&0).is_some_and(|how| how.contains("shows")));
        // The villagers talk: entity 69's routine shows lines of the village's text.
        let r = p.talk_routine(69).unwrap();
        let talk = p.hooks.iter().find(|h| h.hook == Hook::Talk { routine: r }).unwrap();
        assert!(talk.active() && !talk.lines.is_empty(), "{talk:?}");
        // A flag the chase sets is listed with the hook that sets it.
        let (read, set, _) = p.flag_uses(127);
        assert!(read.contains(&Hook::Trigger { index: 17, routine: 6 }) && !set.is_empty(), "{read:?} {set:?}");
    }
}
