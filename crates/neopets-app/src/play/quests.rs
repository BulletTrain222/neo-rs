//! The level editor's events, quests and worlds in play (docs/LEVEL-EDITOR.md, parts 4 to 6; this build's own
//! feature, from no spec). An event is set off by walking into its area, talking to a character the user added,
//! picking up an item the user added, defeating an added character, entering the world, or its tests coming true;
//! its actions then run in order (`events_step`). Quest values, quests and the `once ever` events are kept with the
//! saved game in a file beside the save (`progress_file`), matched to a save by a hash of the saved slot. The
//! user's own worlds are flat worlds with pack numbers from `USER_WORLDS` (`enter_user_world`).
use super::*;
use neopets_sim::level_edit::{self as le, Action as Do, Event, Happening, Once, Test, Trigger};

/// The first pack number of the user's own worlds, and how many there may be.
pub const USER_WORLDS: u32 = 91_000;
pub const USER_WORLD_COUNT: u32 = 1000;

/// Whether `pack` is one of the user's own worlds, or the Whinny races mod's racetrack (play/race.rs: a flat world
/// built from the editor's pieces, entered and drawn as the user's are).
pub fn is_user_world(pack: u32) -> bool {
    (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).contains(&pack) || pack == super::race::RACE_WORLD
}

/// How near an added character the hero must stand to talk to it, and how far above or below.
const TALK_REACH: f32 = 4.0;
const TALK_REACH_UP: f32 = 3.0;
/// How long a quest's "New quest" or "Quest complete" note stays up, in ticks.
const BANNER_TICKS: u64 = 4 * 60;
/// The events' progress kept for at most this many saves (the newest).
const PROGRESS_KEPT: usize = 200;

/// The text box's font has the plain letters only; anything else shows as a question mark.
pub(crate) fn box_bytes(t: &str) -> Vec<u8> {
    t.chars().map(|c| if c == '\n' || (' '..='~').contains(&c) { c as u8 } else { b'?' }).collect()
}

/// A conversation node's box text: its line, and with three or four choices the list under it, a line each, the first
/// marked with the pointer (a dash: the game's font has no ">"; this build's own); with the byte where each choice's
/// line starts. Two choices aren't listed (the game's own question shows them on its prompt row).
pub(crate) fn talk_box_text(mut text: Vec<u8>, asks: &[(String, u32)]) -> (Vec<u8>, Vec<usize>) {
    let mut marks = Vec::new();
    if asks.len() == 2 {
        return (text, marks);
    }
    for (k, (label, _)) in asks.iter().enumerate() {
        if !text.is_empty() {
            text.push(b'\n');
        }
        marks.push(text.len());
        text.extend_from_slice(if k == 0 { b"- " } else { b"  " });
        text.extend(box_bytes(label));
    }
    (text, marks)
}

/// A counter's line on the screen (the `counter` action): its label, what it shows and the most it is out of.
pub(crate) fn counter_line(label: &str, shown: &str, of: Option<i32>) -> String {
    format!("{label}: {shown}{}", of.map_or(String::new(), |n| format!(" / {n}")))
}

/// A user's quest's words in the journal (part 49): once done "Done" and the quest's rewards; under way the line about
/// it, "Step K of N: " and the step's words (`words`, already filled in), the step's rewards and the quest's; a quest
/// with no `quest` piece only its words (or "Done"). `fill` puts the values in, `item` names an item.
pub(crate) fn journal_lines(def: Option<&le::UserQuest>, done: bool, step: u32, words: String, fill: &dyn Fn(&str) -> String, item: &dyn Fn(u32) -> String) -> Vec<String> {
    let list = |p: &[le::Prize]| p.iter().filter_map(|x| prize_words(x, item)).collect::<Vec<_>>().join(", ");
    let mut lines = Vec::new();
    match def {
        Some(d) if done => {
            lines.push("Done".to_string());
            let r = list(&d.rewards);
            if !r.is_empty() {
                lines.push(format!("Reward: {r}"));
            }
        }
        Some(d) => {
            if !d.about.is_empty() {
                lines.push(fill(&d.about));
            }
            let at = d.steps.keys().position(|k| *k == step).map_or(0, |k| k + 1);
            lines.push(format!("Step {at} of {}: {words}", d.steps.len()));
            if let Some(s) = d.steps.get(&step) {
                let r = list(&s.rewards);
                if !r.is_empty() {
                    lines.push(format!("Reward: {r}"));
                }
            }
            let r = list(&d.rewards);
            if !r.is_empty() {
                lines.push(format!("Quest reward: {r}"));
            }
        }
        None if done => lines.push("Done".to_string()),
        None => lines.push(words),
    }
    lines
}

/// A user's quest made of steps as play keeps it (docs/EDITOR-ROADMAP.md part 49): the world whose level holds it,
/// the quest, and where each step's marker stands, by step: the world it is in (part 124: a step done in another
/// world, `in WORLD` on its line, has its marker there) and its piece's place in that world. `names`: the names of the
/// worlds its steps are done in other than `pack`, by world (part 124, for the journal).
#[derive(Clone, Debug, PartialEq)]
pub struct QuestDef {
    pub pack: u32,
    pub quest: le::UserQuest,
    pub markers: std::collections::BTreeMap<u32, (u32, [f32; 3])>,
    pub names: std::collections::BTreeMap<u32, String>,
}

/// A world's name as the journal gives it (part 124): its level's name, else "world N".
fn world_name(w: u32) -> String {
    std::fs::read_to_string(crate::level_editor::path(w)).ok().and_then(|t| le::Edits::parse(&t).0.level.map(|l| l.name.trim().to_string())).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("world {w}"))
}

/// A level's quests made of steps (`quest` pieces), for world `pack`. A step done in another world (part 124) has its
/// marker read from that world's level file.
pub fn quest_defs(edits: &le::Edits, pack: u32) -> Vec<QuestDef> {
    let mut far: std::collections::BTreeMap<u32, Option<le::Edits>> = std::collections::BTreeMap::new();
    let mut out = Vec::new();
    for q in edits.pieces.values().filter_map(|p| if let le::Piece::Quest(q) = p { Some(q) } else { None }) {
        let mut markers = std::collections::BTreeMap::new();
        let mut names = std::collections::BTreeMap::new();
        for (&n, s) in &q.steps {
            let w = s.world.unwrap_or(pack);
            let level = if w == pack {
                Some(edits)
            } else {
                let e = far.entry(w).or_insert_with(|| std::fs::read_to_string(crate::level_editor::path(w)).ok().map(|t| le::Edits::parse(&t).0)).as_ref();
                let name = e.and_then(|e| e.level.as_ref()).map(|l| l.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("world {w}"));
                names.insert(w, name);
                e
            };
            if let Some(at) = s.marker.and_then(|m| Some(level?.pieces.get(&m)?.place().at)) {
                markers.insert(n, (w, at));
            }
        }
        out.push(QuestDef { pack, quest: q.clone(), markers, names });
    }
    out
}

/// The quests made of steps of every level file but world `skip`'s, as `quest_defs` gives them (part 49): a quest is
/// kept by name in the saved game, so another world's events may move it on and the journal shows its steps
/// wherever the hero is. Only files with a `quest` line are read.
pub fn quest_book(skip: u32) -> Vec<QuestDef> {
    if !crate::level_editor::edits_on() {
        return Vec::new();
    }
    let Ok(dir) = std::fs::read_dir(crate::level_editor::folder()) else { return Vec::new() };
    let mut files: Vec<(u32, std::path::PathBuf)> = dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .filter_map(|p| Some((p.file_stem()?.to_str()?.parse::<u32>().ok()?, p)))
        .filter(|(pack, _)| *pack != skip)
        .collect();
    files.sort();
    let mut out = Vec::new();
    for (pack, path) in files {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        if text.lines().any(|l| l.trim_start().starts_with("quest ")) {
            out.extend(quest_defs(&le::Edits::parse(&text).0, pack));
        }
    }
    out
}

/// An item's name from the design tables, or "item N".
pub(crate) fn item_name(design: &neopets_data::design::DesignTables, id: u32) -> String {
    u16::try_from(id).ok().and_then(|i| design.item_name(i)).map_or_else(|| format!("item {id}"), |n| n.iter().map(|&b| char::from(b)).collect())
}

/// A prize as the journal names it: NeoPoints, or an item's name (from the design tables) and how many; a story flag
/// isn't named (it is the story's own state, not something the hero is given).
fn prize_words(p: &le::Prize, item: &dyn Fn(u32) -> String) -> Option<String> {
    match *p {
        le::Prize::Money(n) => Some(format!("{n} NP")),
        le::Prize::Item { id, n: 1 } => Some(item(id)),
        le::Prize::Item { id, n } => Some(format!("{} x{n}", item(id))),
        le::Prize::Flag(_) => None,
    }
}

/// A minigame's end screen (docs/EDITOR-ROADMAP.md part 91; this build's own, as the minigames are): how mode `mode`
/// ended (`won`), its score with its label, the best kept before this round and whether this one is a new best, the
/// prizes it gave (as the screen names them), the tick it came up, where the hero stood when the mode came on, and the
/// event whose actions turn the mode on (a retry runs them again).
#[derive(Clone, Debug, PartialEq)]
pub struct EndScreen {
    pub mode: u32,
    pub won: bool,
    pub score: Option<(String, i32)>,
    pub best: Option<i32>,
    pub new_best: bool,
    pub prizes: Vec<String>,
    pub tick: u64,
    pub feet: ([f32; 3], [f32; 3]),
    pub start: Option<u32>,
}

/// The end screen takes no button for its first second (one held as the round ended doesn't retry at once).
pub const END_READY: u64 = 60;
/// The end screen's sounds: the game's stingers (SPEC-0009 Stinger and emote-clip playback), 7 for a win (the item
/// showcase's fanfare, SPEC-0021 Item showcase) and 3 for a loss ("Character Dies", SPEC-0055 Death cue test); and the
/// betting screen's menu cues for its buttons (play/race.rs: 0x97 a choice, 0xA2 back).
pub const END_WIN_STINGER: i32 = 7;
pub const END_LOSE_STINGER: i32 = 3;
const END_RETRY_CUE: i32 = 0x97;
const END_DONE_CUE: i32 = 0xA2;

/// The file beside a save file that keeps its games' quest progress.
pub fn progress_file(save_file: &str) -> String {
    format!("{save_file}.quests.txt")
}

/// The key a saved slot's progress is kept under: a hash (FNV-1a) of the slot's bytes, which hold its date and time.
pub fn slot_key(slot: &neopets_sim::save::Slot) -> u64 {
    slot.0.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The progress kept for a saved slot (none when there is none).
pub fn progress_for(save_file: &str, slot: &neopets_sim::save::Slot) -> le::Progress {
    let key = slot_key(slot);
    let text = std::fs::read_to_string(progress_file(save_file)).unwrap_or_default();
    let (all, _) = le::Progress::parse_slots(&text);
    all.into_iter().find(|(k, _)| *k == key).map(|(_, p)| p).unwrap_or_default()
}

/// A game's progress kept for the slot just saved (the newest last; the oldest dropped past `PROGRESS_KEPT`).
pub fn keep_progress(save_file: &str, slot: &neopets_sim::save::Slot, progress: &le::Progress) -> Result<(), String> {
    let key = slot_key(slot);
    let path = progress_file(save_file);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let (mut all, _) = le::Progress::parse_slots(&text);
    all.retain(|(k, _)| *k != key);
    if progress.is_empty() && all.is_empty() {
        return Ok(());
    }
    all.push((key, progress.clone()));
    let drop = all.len().saturating_sub(PROGRESS_KEPT);
    all.drain(..drop);
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, le::Progress::write_slots(&all)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

impl Play {
    /// Whether one of an event's tests holds now.
    pub(super) fn test_holds(&self, t: &Test) -> bool {
        // Part 88: a list named means its pick.
        if !self.world.user_lists.is_empty() {
            let mut picked = t.clone();
            let mut changed = false;
            neopets_sim::prefab::test_ids(&mut picked, &mut |x| {
                let k = self.picked(*x);
                changed |= k != *x;
                *x = k;
            });
            if changed {
                return self.test_holds(&picked);
            }
        }
        match t {
            Test::Flag { flag, on } => u16::try_from(*flag).is_ok_and(|f| self.state.flag(f)) == *on,
            Test::Value { name, op, n } => op.holds(self.progress.value(name), *n),
            Test::Item { id, op, n } => {
                let held = u16::try_from(*id).ok().and_then(|i| self.state.items.get(&i)).copied().unwrap_or(0);
                op.holds(held.min(i32::MAX as u32) as i32, *n)
            }
            Test::Money { op, n } => op.holds(self.state.neopoints, *n),
            Test::Quest { name, is } => self.progress.quest(name) == *is,
            Test::Step { name, op, n } => op.holds(self.progress.step(name).min(i32::MAX as u32) as i32, *n),
            Test::Alive { id, op, n } => op.holds(self.alive_count(*id), *n),
            Test::Hp { id, op, n } => op.holds(self.added_hp(*id), *n),
            // Part 35.
            Test::HeroHp { op, n } => op.holds(self.player.hero_hp, *n),
            // Any standing player's feet (co-op and online, as the event areas; found by the multiplayer sweep,
            // 2026-12-15: only player 1's counted). NEOPETS_COOP_LEVEL=0 (diagnostic): the hero's alone, as before.
            Test::Near { id, r } => {
                let coop_level = crate::envs::var("NEOPETS_COOP_LEVEL").map_or(true, |v| v.trim() != "0");
                let feet: Vec<[f32; 3]> = std::iter::once(self.player.loco.position()).chain(self.others.iter().filter(|o| coop_level && o.down.is_none()).map(|o| o.loco.position())).collect();
                self.user_place(*id).is_some_and(|p| feet.iter().any(|f| (0..3).map(|k| (p[k] - f[k]).powi(2)).sum::<f32>().sqrt() <= *r))
            }
            Test::Hero(h) => self.hero_index as u32 == *h,
            Test::Chance(n) => self.chance(*n),
            Test::Time { op, s } => op.holds((self.world.visit_tick / 60).min(i32::MAX as u64) as i32, *s),
            Test::Movie { n, seen } => u16::try_from(*n).is_ok_and(|m| self.state.movies.contains(&m)) == *seen,
            Test::Clock { op, s } => op.holds(self.clock_seconds(), *s),
            Test::Score { id, op, n } => op.holds(self.game_score(*id), *n),
            // Part 47: the element of the Mote in the played hero's word (0 for an empty word).
            Test::Mote { word, element } => neopets_sim::mote::element(self.equipment.motes[self.hero_index.min(1)][(*word as usize).min(2)]) == *element as i32,
            // Part 48.
            Test::Dig { id, is } => self.dig_is(*id) == *is,
            // Part 53: the puzzle pieces (play/puzzles.rs).
            Test::Switch { id, on } => self.world.puzzles.switch_on(*id) == *on,
            Test::Gate { id, open } => self.gate_end(*id) == Some(*open),
            Test::Facing { id, degrees } => self.world.puzzles.statues.get(id).is_some_and(|s| s.faces(*degrees as f32)),
            // Part 54: the live petpet's kind as GetPlayerPetPetType reads it (none below T 1; SPEC-0047 Script query).
            Test::Petpet(k) => match (k, self.pet_kind()) {
                (None, None) => true,
                (Some(neopets_sim::level_edit::PET_ANY), Some(_)) => true,
                (Some(a), Some(b)) => *a == b,
                _ => false,
            },
            // Part 57: player 1 and the others in this world (on this computer and online).
            Test::Players { op, n } => op.holds(self.players_here(), *n),
            // Part 88: this world's best kept for the value (0 while none is), against a number or the value now.
            Test::Best { name, than } => {
                let best = self.progress.best_of(self.edit_pack(), name).unwrap_or(0);
                match than {
                    Some((op, n)) => op.holds(best, *n),
                    None => self.progress.value(name) > best,
                }
            }
            // Part 89: the copies standing.
            Test::Spawned { id, op, n } => op.holds(self.spawned_count(*id), *n),
            // Part 90: the hits on a piece and its copies.
            Test::Hits { id, op, n } => op.holds(self.hits_on(*id), *n),
        }
    }

    /// Part 78: a test as a script's `holds` looks at it (the tests kept with a world): whether it holds now, and what
    /// the game has for it now (a flag on or off; a value's, an item's, the NeoPoints' or the hero's health's number;
    /// where a quest stands), empty for the other tests.
    pub(crate) fn test_now(&self, t: &Test) -> (bool, String) {
        let now = match t {
            Test::Flag { flag, .. } => format!("flag {flag} is {}", if u16::try_from(*flag).is_ok_and(|f| self.state.flag(f)) { "on" } else { "off" }),
            Test::Value { name, .. } => format!("{name} is {}", self.progress.value(name)),
            Test::Item { id, .. } => format!("the hero holds {} of item {id}", u16::try_from(*id).ok().and_then(|i| self.state.items.get(&i)).copied().unwrap_or(0)),
            Test::Money { .. } => format!("the hero has {} NP", self.state.neopoints),
            Test::Quest { name, .. } => format!("quest \"{name}\" is {}", self.progress.quest(name).word()),
            Test::Step { name, .. } => format!("quest \"{name}\" is on step {}", self.progress.step(name)),
            Test::HeroHp { .. } => format!("the hero's health is {}", self.player.hero_hp),
            Test::Alive { id, .. } => format!("{} of {id} stand", self.alive_count(*id)),
            _ => String::new(),
        };
        (self.test_holds(t), now)
    }

    /// How many play in this world (part 57): player 1 and the other players (co-op on this computer, and the joiners
    /// in the host's world online; a joiner off on its own isn't counted).
    pub(crate) fn players_here(&self) -> i32 {
        1 + self.others.len().min(3) as i32
    }

    /// Joiner (part 57): a level action the host's events ran (`Event::Level`), done here to the world everyone sees;
    /// one for another world than this side's is let go.
    pub fn net_level_in(&mut self, pack: u32, line: &str) {
        let trace = crate::envs::var_os("NEOPETS_TRACE_LEVELNET").is_some();
        if pack != self.edit_pack() {
            if trace {
                println!("NETLEVELS joiner tick {}: let go of `{line}` for world {pack} (here {})", self.ticks, self.edit_pack());
            }
            return;
        }
        match le::action_from_text(line) {
            Ok(a) if le::joiner_applies(&a) => {
                if trace {
                    println!("NETLEVELS joiner tick {}: applied `{line}` in {pack}", self.ticks);
                }
                if let Some(key) = le::joiner_key(&a) {
                    self.world.net_shown.retain(|(k, _)| *k != key);
                    self.world.net_shown.push((key, line.to_string()));
                }
                self.event_action(le::joiner_form(&a));
            }
            _ => bevy::log::warn!("net: a level action from the host this game doesn't take: {line}"),
        }
    }

    /// Joiner (part 57): a level's chest the host opened (`Event::Chest`).
    pub fn net_chest_in(&mut self, pack: u32, id: u32) {
        self.progress.ran.insert((pack, id));
        self.chest_open.entry((pack, id)).or_insert(self.ticks);
    }

    /// The level actions the joiners have been sent on this visit, the last of each piece's (part 57; a welcome takes
    /// them to one joining now).
    pub fn net_shown(&self) -> Vec<String> {
        self.world.net_shown.iter().map(|(_, l)| l.clone()).collect()
    }

    /// NEOPETS_TRACE_LEVELNET (part 57, diagnostic): the level's world as this side has it: its world, the players, the
    /// added pieces hidden, where the added models stand, the quest values and quests.
    fn level_net_trace(&self) {
        let hidden: Vec<u32> = self.world.added.iter().filter(|(_, a)| a.hidden).map(|(&id, _)| id).collect();
        let models: Vec<String> = self
            .world
            .added
            .iter()
            .filter(|(_, a)| matches!(a.thing, le::Thing::Model { .. }))
            .map(|(&id, a)| format!("{id}@{:.1},{:.1},{:.1}", a.place.at[0], a.place.at[1], a.place.at[2]))
            .collect();
        let quests: Vec<&str> = self.progress.quests.iter().map(|q| q.name.as_str()).collect();
        println!(
            "LEVELNET {} tick {} world {} players {} hidden {hidden:?} models [{}] values {:?} quests {quests:?}",
            if self.net_follow { "joiner" } else { "host" },
            self.ticks,
            self.edit_pack(),
            self.players_here(),
            models.join(" "),
            self.progress.values
        );
    }

    /// A roll of `n` in 100 (the `chance` test): the world, the tick and the rolls made here before it pick it, so a
    /// replay rolls the same.
    fn chance(&self, n: u32) -> bool {
        self.roll(100) < n as u64
    }

    /// A roll from 0 to `n` - 1 (`n` at least 1), each as likely, as the `chance` test rolls: the world, the tick and
    /// the rolls made here before it pick it, so a replay rolls the same (part 88's `random`, `choose` and `pick` too).
    pub(super) fn roll(&self, n: u64) -> u64 {
        let k = self.world.chance_rolls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut x = (self.world.pack as u64) ^ self.ticks.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ k.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        x % n.max(1)
    }

    /// Part 88: list `id` picks one of its pieces again (each as likely); none when it isn't a list here.
    pub(crate) fn list_pick(&mut self, id: u32) -> Option<u32> {
        let members = self.world.user_lists.get(&id)?;
        let k = members[self.roll(members.len() as u64) as usize];
        self.world.list_picks.insert(id, k);
        Some(k)
    }

    /// Part 88: each list that has no pick yet picks one (the hero has come into the world, or the list is new).
    fn lists_step(&mut self) {
        let missing: Vec<u32> = self.world.user_lists.keys().filter(|id| !self.world.list_picks.contains_key(id)).copied().collect();
        for id in missing {
            if let Some(k) = self.list_pick(id) {
                self.test_note(format!("list {id} picked {k}"));
            }
        }
    }

    /// Part 88: an id that names a list here, as the piece it has picked (else itself).
    fn picked(&self, id: u32) -> u32 {
        if self.world.user_lists.contains_key(&id) { self.world.list_picks.get(&id).copied().unwrap_or(id) } else { id }
    }

    /// Part 88: the action with each list it names put as the piece the list has picked (a `pick` keeps its list).
    fn with_picks(&self, mut a: Do) -> Do {
        if !self.world.user_lists.is_empty() && !matches!(a, Do::Pick(_)) {
            // (Part 89: the list a spawn's copy joins is the list itself.)
            let list = if let Do::SpawnCopy(x) = &a { x.list } else { None };
            neopets_sim::prefab::action_ids(&mut a, &mut |x| *x = self.picked(*x));
            if let Do::SpawnCopy(x) = &mut a {
                x.list = list;
            }
        }
        a
    }

    /// Part 88: value `name` set to `n`; one that goes from above 0 to 0 or below has run out (its `out` events run on
    /// the next tick).
    pub(crate) fn value_set(&mut self, name: String, n: i32) {
        let was = self.progress.value(&name);
        if was > 0 && n <= 0 {
            self.test_note(format!("value {name} ran out"));
            self.happened.push(le::Happening::Out(name.clone()));
        }
        self.progress.values.insert(name, n);
    }

    /// Part 88: a life of the mode on's taken, as `lives NAME` takes them: by a death (`death`) or, with `hit`, by a hit
    /// that hurts him. Whether the hit or death is taken so (the mode on has lives above 0, or one was taken in the
    /// last second): then a death spares him, his health and magic filled, put back where he stood when the mode came
    /// on. A life that brings them to 0 runs the `out` events.
    pub(super) fn mode_life_lost(&mut self, death: bool) -> bool {
        let Some(m) = self.mode_now() else { return false };
        let Some(name) = m.lives.clone() else { return false };
        if !death && !m.lives_hit {
            return false;
        }
        let left = self.progress.value(&name);
        if self.world.lives_grace == 0 {
            if left <= 0 {
                return false;
            }
            self.value_set(name.clone(), left - 1);
            self.world.lives_grace = LIVES_GRACE;
            self.player.hero_flash = HIT_FLASH;
            self.test_note(format!("a life lost ({name} {})", left - 1));
        }
        if death {
            self.player.hero_hp = self.player.hero_max;
            self.player.hero_mp = self.player.hero_mp_max;
            let (at, facing) = self.world.mode_feet;
            self.arrive((at, facing));
            self.stand_up();
            self.player.attack = None;
            self.player.r_attack = None;
        }
        true
    }

    /// Where a point or an added thing of the level is: an added character where it stands now, an added model or
    /// item at its place, a point at its own; None when there's no such thing here.
    pub(super) fn user_place(&self, id: u32) -> Option<[f32; 3]> {
        self.added_position(id)
            .map(|p| p.0)
            .or_else(|| self.world.added.get(&id).map(|a| a.place.at))
            .or_else(|| self.world.user_points.get(&id).map(|p| p.at))
            .or_else(|| self.world.puzzles.block_index(id).and_then(|i| self.world.blocks.get(i)).map(|b| b.position))
    }

    /// A number a text can show by name (part 35): `{money}`, `{hp}`, `{maxhp}` and `{time}` are the hero's
    /// Neopoints, health, most health and the seconds since he came into the world; any other name is a quest value.
    pub(super) fn text_value(&self, name: &str) -> i32 {
        match name {
            "money" => self.state.neopoints,
            "hp" => self.player.hero_hp,
            "maxhp" => self.player.hero_max,
            "time" => (self.world.visit_tick / 60).min(i32::MAX as u64) as i32,
            "clock" => self.clock_seconds(),
            "players" => self.players_here(),
            n => self.progress.value(n),
        }
    }

    /// The hero's blow (his melee strike's edges, a shot's path this tick or a Mote power's reach), as segments: the
    /// level's `hit` events whose areas one meets (looked at along it) are kept for this tick's events step. A melee
    /// attack (`melee`) meets each area once, however its swing goes in and out.
    pub(super) fn user_hit_segments(&mut self, segments: &[([f32; 3], [f32; 3])], melee: bool) {
        // Part 39: the targets games' targets.
        if !self.world.user_games.is_empty() {
            self.target_segments(segments, melee);
        }
        // Part 53: the hit switches and reactions.
        self.puzzle_hits(segments, melee);
        // Part 90: the added things they meet, counted for the `hit PIECE` events and the `hits` test (a talk's too).
        self.piece_hit_segments(segments, melee);
        if self.world.user_events.is_empty() {
            return;
        }
        let met: Vec<u32> = self
            .world
            .user_events
            .iter()
            .filter(|(_, e)| e.trigger == le::Trigger::Hit)
            .filter(|(_, e)| neopets_sim::touch::blow_meets(segments, |p| e.contains(p)))
            .map(|(&id, _)| id)
            .collect();
        let who = self.stepping();
        let met: Vec<u32> = met.into_iter().filter(|id| !melee || self.world.blow_hits.insert((who, *id))).collect();
        for id in met {
            self.world.user_hits.insert(id);
            self.world.event_setter.insert(id, who);
        }
    }

    /// Who is playing this step (part 57): 0 player 1, else 1 and the seat of the other player whose step runs (co-op).
    pub(super) fn stepping(&self) -> usize {
        if self.coop_running { self.coop_seat + 1 } else { 0 }
    }

    /// The player using an item (0 player 1, as `stepping`): the one stepping, or the one whose item screen is swapped in
    /// (`Play::as_menu_player`).
    pub(super) fn item_user(&self) -> usize {
        if self.coop_running { self.coop_seat + 1 } else { self.menu_running }
    }

    /// The `used` events item `id`'s use sets off are the player `who`'s (the multiplayer sweep round 11, 2026-12-16:
    /// another player's use hurt or healed player 1). NEOPETS_COOP_LEVEL=0 (diagnostic): player 1's, as before.
    pub(super) fn used_by(&mut self, id: u16, who: usize) {
        if who == 0 || crate::envs::var("NEOPETS_COOP_LEVEL").is_ok_and(|v| v.trim() == "0") {
            return;
        }
        let ids: Vec<u32> = self.world.user_events.iter().filter(|(_, e)| matches!(e.trigger, Trigger::Used { item, .. } if item.is_none_or(|i| i == id as u32))).map(|(&e, _)| e).collect();
        for e in ids {
            self.world.event_setter.insert(e, who);
        }
    }

    /// Each player's melee blow over (part 57: their own): the areas and targets it met may be met again by its next.
    pub(super) fn blows_over(&mut self) {
        let attacking: Vec<bool> = std::iter::once(&self.player).chain(&self.others).map(|p| p.attack.is_some() || p.r_attack.is_some()).collect();
        self.world.blow_hits.retain(|(who, _)| attacking.get(*who).copied().unwrap_or(false));
        // Part 90: the things the attack hit, the same way.
        self.world.piece_blows.retain(|(who, _)| attacking.get(*who).copied().unwrap_or(false));
    }

    /// Whether an event may run now: its tests hold, and a `once ever` event hasn't run in this game.
    pub(super) fn event_ok(&self, id: u32, e: &Event) -> bool {
        !(e.once == Once::Ever && self.progress.ran.contains(&(self.edit_pack(), id))) && e.tests.iter().all(|t| self.test_holds(t))
    }

    /// The events of the current world: those set off since the last tick queue their actions, which run in order
    /// here (a text waits for its box to close, a wait for its time, and a warp ends the list: main.rs makes the
    /// trip). Nothing runs while a world loads or the hero is down.
    pub(super) fn events_step(&mut self) {
        let mut happened = std::mem::take(&mut self.happened);
        // Part 89: a copy's pickup or defeat is told as its piece's, the copy kept for the event's actions.
        if !self.world.spawned.things.is_empty() || !self.world.spawn_by.is_empty() {
            self.spawn_happenings(&mut happened);
        }
        // Part 87: the buttons pressed since the last tick and held now (bindings::TRIGGER_INPUTS), and the mode on.
        let (pressed, held_now) = (std::mem::take(&mut self.button_latch), self.buttons_held);
        self.mode_step();
        // Part 88: the second after a life is lost, and the lists' first picks.
        self.world.lives_grace = self.world.lives_grace.saturating_sub(1);
        self.lists_step();
        // The quest note's time runs only while no text box covers it.
        if !self.dialogue_open {
            if let Some((_, left)) = &mut self.quest_banner {
                *left = left.saturating_sub(1);
            }
        }
        self.door_trip_step();
        self.load_trip_step();
        // Part 104: a trip into or out of one of the user's interiors, and a walk across a joined edge.
        self.house_step();
        // A user's held bars go once the hero is in another world (part 31).
        if self.user_bars.is_some_and(|p| p != self.world.pack) {
            self.bars = Default::default();
            self.user_bars = None;
        }
        if self.job.is_some() || self.load_trip.is_some() {
            return;
        }
        // Part 91: a minigame's end screen holds the level: its time, events, timers, hazards and actions wait under it.
        if self.world.end_screen.is_some() {
            return;
        }
        self.world.visit_tick += 1;
        // Part 50: the level's HUD (its prompts, message and monster bar).
        self.story_step();
        if crate::envs::var_os("NEOPETS_TRACE_LEVELNET").is_some() && self.ticks % 60 == 0 && !self.world.user_events.is_empty() {
            self.level_net_trace();
        }
        // Online (part 57), a joiner in the host's world runs no events of the level: the host runs them once and sends
        // what everyone sees (`net_level_in`).
        let follow = self.net_follow && !self.net_apart;
        // The level's hazards (part 34) run while the hero is down too: a kill's move comes a second after it.
        self.hazards_step();
        // While he is down only a died event's actions run (SPEC-0055 section 5: the area's death callback).
        let down = self.player.loco.state == hero_states::DEAD;
        if down && self.world.dying.is_empty() {
            return;
        }
        // (A joiner's chests stand as solids, unopened by it: `user_chest_step`.)
        if !down && follow {
            self.user_chest_step();
        }
        if !down && !follow {
            self.user_chest_step();
            self.user_dig_step();
            self.user_break_step();
            self.user_timers_step(&mut happened);
            self.spawner_step(&mut happened);
            self.games_step(&mut happened);
            self.level_talk_step();
            if !self.world.user_events.is_empty() {
                let feet = self.player.loco.position();
                // Part 57: every player's feet (player 1's first, then the other players' in this world); one put
                // somewhere far from where it stood (brought beside player 1) arrived there, as player 1 at a warp.
                let mut all_feet = vec![feet];
                let mut arrived = Vec::new();
                for (k, o) in self.others.iter().enumerate() {
                    let f = o.loco.position();
                    if self.world.event_feet.get(k).is_some_and(|b| (0..3).map(|i| (b[i] - f[i]).powi(2)).sum::<f32>() > 64.0) {
                        arrived.push((k + 1, f));
                    }
                    all_feet.push(f);
                }
                self.world.event_feet = all_feet[1..].to_vec();
                // Part 35: the characters `enters` events name that stand in their areas, and the hit areas.
                for (&id, e) in &self.world.user_events {
                    if let le::Trigger::Enters(c) = e.trigger {
                        if self.added_position(c).is_some_and(|(p, _)| e.contains(p)) {
                            happened.push(le::Happening::Inside(id));
                        }
                    }
                }
                self.blows_over();
                // A text box holds the hero's blow until it closes: the areas it met are held with it, so the rest of
                // the blow doesn't count again.
                let hits = if self.dialogue_open {
                    self.world.held_hits.clone()
                } else {
                    let hits = std::mem::take(&mut self.world.user_hits);
                    if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() && !hits.is_empty() {
                        println!("      HIT areas {hits:?} on tick {}", self.ticks);
                    }
                    self.world.held_hits = hits.clone();
                    hits
                };
                happened.extend(hits.into_iter().map(le::Happening::Hit));
                // Part 87: the `button` triggers' presses and holds, not while a text box or a script holds the hero
                // (its buttons are the box's, or nobody's); the mode on, for a mode's buttons.
                if !self.dialogue_open && !self.held {
                    for k in 0..le::BUTTONS.len() as u8 {
                        if pressed & (1 << k) != 0 {
                            happened.push(le::Happening::Button(k));
                        }
                        if held_now & (1 << k) != 0 {
                            happened.push(le::Happening::Held(k));
                        }
                    }
                }
                if let Some((m, _)) = self.world.mode_on {
                    happened.push(le::Happening::ModeOn(m));
                }
                // Part 90: the pieces' hits counted to their `hit` events' times, and the `touch` events' meetings.
                self.struck_step(&mut happened);
                self.touches_step(&all_feet, &mut happened);
                let events = std::mem::take(&mut self.world.user_events);
                let mut run = std::mem::take(&mut self.world.event_run);
                for (k, f) in arrived {
                    run.arrived_player(k, events.iter().map(|(&id, e)| (id, e)), f);
                }
                let ids = run.step_players(events.iter().map(|(&id, e)| (id, e)), &all_feet, &happened, |id, e| self.event_ok(id, e));
                self.world.event_run = run;
                self.world.user_events = events;
                for (id, by) in ids {
                    let Some(e) = self.world.user_events.get(&id) else { continue };
                    // A hit, press, locked, used or defeat event: the player whose blow, Square or use set it off (none walks).
                    let by = if by == 0 && matches!(e.trigger, Trigger::Hit | Trigger::Press(_) | Trigger::Locked(_) | Trigger::Used { .. } | Trigger::Defeat(_)) { self.world.event_setter.get(&id).copied().unwrap_or(0) } else { by };
                    if e.once == Once::Ever {
                        self.progress.ran.insert((self.edit_pack(), id));
                    }
                    // Part 89: a gone, pickup or defeat of a copy: the piece's id in its actions means the copy (part 90:
                    // a touch's or hit's piece means the thing that touched or was hit).
                    let actions = self.named_as(id, &e.trigger, le::closed(&e.actions));
                    // Another player walked in or out: the hero actions are its hero's (the multiplayer sweep,
                    // 2026-12-16: a trap's hurt or a spring's heal fell on player 1). NEOPETS_COOP_LEVEL=0 (diagnostic):
                    // player 1's, as before.
                    let mark = by > 0 && crate::envs::var("NEOPETS_COOP_LEVEL").map_or(true, |v| v.trim() != "0");
                    if mark {
                        self.event_queue.push_back(Do::Player(by.min(u8::MAX as usize) as u8));
                    }
                    self.event_queue.extend(actions);
                    if mark {
                        self.event_queue.push_back(Do::Player(0));
                    }
                    if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                        // (Who walked in or out, for the walk's triggers: part 57.)
                        let who = if matches!(e.trigger, Trigger::Area | Trigger::Leave) { format!(" by player {}", by + 1) } else { String::new() };
                        println!("      EVENT {id} of {} ran on tick {} at {:?}{who}: {:?}", self.edit_pack(), self.ticks, all_feet.get(by), e.actions);
                    }
                    let line = if by > 0 { format!("event {id} ran ({}, player {})", le::trigger_text(&e.trigger), by + 1) } else { format!("event {id} ran ({})", le::trigger_text(&e.trigger)) };
                    self.test_note(line);
                }
                // Part 89: the copies this tick's events were by are let go (part 90: and the things touched or hit).
                self.world.spawn_by.clear();
                self.world.event_by.clear();
                // (A text box holds the hits for later, with who struck them.)
                if !self.dialogue_open {
                    self.world.event_setter.clear();
                }
            }
        }
        self.lanes_step();
        if !self.world.dying.is_empty() && self.event_queue.is_empty() && self.event_lanes.is_empty() && !self.dialogue_open && self.event_wait == 0 && self.event_walk.is_none() && self.event_anim.is_none() {
            self.world.dying.clear();
        }
        // A shot of the editor's cameras ends with the actions: none left, no box up, no wait running. One the level's
        // own script has replaced is the script's.
        if self.user_shot {
            if !self.cut.is_some_and(|c| Some(c.track) == self.world.user_track) {
                self.user_shot = false;
            } else if self.event_queue.is_empty() && self.event_lanes.is_empty() && !self.dialogue_open && self.event_wait == 0 {
                self.end_user_shot();
            }
        }
    }

    /// The queued actions, then each `meanwhile` lane's in turn (part 35), each with its own queue, wait, walk and
    /// animation; the lanes started meanwhile run from the next tick. A warp, trip or fight in any ends them all.
    fn lanes_step(&mut self) {
        self.lane_run();
        if self.event_lanes.is_empty() {
            return;
        }
        let lanes = std::mem::take(&mut self.event_lanes);
        let cuts = self.lane_cuts;
        let main = self.lane_swap(EventLane::default());
        let mut kept = Vec::new();
        for lane in lanes {
            if self.lane_cuts != cuts {
                break;
            }
            self.lane_swap(lane);
            self.lane_run();
            let lane = self.lane_swap(EventLane::default());
            if !lane.done() {
                kept.push(lane);
            }
        }
        self.lane_swap(main);
        if self.lane_cuts != cuts {
            self.event_queue.clear();
            self.event_lanes.clear();
            self.event_hero = 0;
        } else {
            kept.append(&mut self.event_lanes);
            self.event_lanes = kept;
        }
    }

    /// Puts `lane` in as the running actions, giving back those that were running.
    fn lane_swap(&mut self, lane: EventLane) -> EventLane {
        EventLane {
            queue: std::mem::replace(&mut self.event_queue, lane.queue),
            hero: std::mem::replace(&mut self.event_hero, lane.hero),
            wait: std::mem::replace(&mut self.event_wait, lane.wait),
            walk: std::mem::replace(&mut self.event_walk, lane.walk),
            anim: std::mem::replace(&mut self.event_anim, lane.anim),
        }
    }

    /// The warp, trip or fight that ends the actions: the lanes go too.
    fn cut_lanes(&mut self) {
        self.event_queue.clear();
        self.event_lanes.clear();
        self.event_hero = 0;
        self.lane_cuts = self.lane_cuts.wrapping_add(1);
    }

    /// The running actions, as far as they go this tick. They wait while a hero switch runs, as the game's level
    /// scripts do (SPEC-0053 3.4: their threads don't run during a swap): the events don't step then, and this holds
    /// a lane run from elsewhere too (a `fire`; part 47).
    fn lane_run(&mut self) {
        while !self.dialogue_open && self.edit_warp.is_none() && self.edit_go.is_none() && self.swap.is_none() && self.world.end_screen.is_none() {
            if self.event_wait > 0 {
                self.event_wait -= 1;
                break;
            }
            // A `walk ... wait`: until the walker arrives (its walk is over), or 20 s.
            if let Some((who, left)) = self.event_walk {
                let walking = if who == u64::MAX { self.hero_walk.is_some() } else { self.characters.iter().any(|c| c.id == who && c.script_walk.is_some()) };
                if walking && left > 0 {
                    self.event_walk = Some((who, left - 1));
                    break;
                }
                self.event_walk = None;
            }
            // An `anim ... wait`: until the animation has played through, or 20 s.
            if let Some((who, anim, left)) = self.event_anim {
                let playing = if who == u64::MAX {
                    self.player.loco.state == neopets_sim::hero::ONE_SHOT
                } else {
                    self.characters.iter().any(|c| c.id == who && {
                        let k = c.anim.clip_state();
                        k.action == anim && k.progress < 0.99
                    })
                };
                if playing && left > 0 {
                    self.event_anim = Some((who, anim, left - 1));
                    break;
                }
                self.event_anim = None;
            }
            // While the hero holds an item up, the box is its card's (it opens a second in, SPEC-0021 Item showcase): a
            // line of the level's waits for its end, or the card would take its place unread (a `bought` event's thanks).
            if self.showcase.is_some() && matches!(self.event_queue.front(), Some(Do::Text(_) | Do::Say { .. } | Do::Line { .. })) {
                break;
            }
            let Some(a) = self.event_queue.pop_front() else { break };
            let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
            // Part 35's blocks: an if keeps the branch that runs, a repeat copies its block out, a meanwhile starts a
            // lane of its own.
            match &a {
                Do::If(tests) => {
                    let holds = tests.iter().all(|t| self.test_holds(t));
                    le::branch(&mut self.event_queue, holds);
                    let line = format!("  if {}: {}", tests.iter().map(le::test_text).collect::<Vec<_>>().join(" and "), if holds { "yes" } else { "no" });
                    self.test_note(line);
                    if trace {
                        println!("      EVENT IF {} on tick {}: {holds}", tests.iter().map(le::test_text).collect::<Vec<_>>().join(" and "), self.ticks);
                    }
                    continue;
                }
                Do::Repeat(n) => {
                    le::repeat(&mut self.event_queue, *n);
                    continue;
                }
                // Part 88: one of a choose's parts, at random (an `or` left is a part's end).
                Do::Choose => {
                    let mut queue = std::mem::take(&mut self.event_queue);
                    let mut picked = 0;
                    let parts = le::choose(&mut queue, |n| {
                        picked = self.roll(n as u64) as usize;
                        picked
                    });
                    self.event_queue = queue;
                    self.test_note(format!("  choose: part {} of {parts}", picked.min(parts - 1) + 1));
                    continue;
                }
                Do::Or => continue,
                // Whose hero the hero actions after it act on (the runner's own mark).
                Do::Player(k) => {
                    self.event_hero = *k as usize;
                    continue;
                }
                Do::Meanwhile => {
                    let queue = le::take_block(&mut self.event_queue);
                    if trace {
                        println!("      EVENT LANE on tick {}: {queue:?}", self.ticks);
                    }
                    // A lane acts on the same player's hero as the actions it came from.
                    self.event_lanes.push(EventLane { queue, hero: self.event_hero, ..Default::default() });
                    continue;
                }
                Do::Else | Do::End => continue,
                _ => {}
            }
            let shown = trace.then(|| format!("{a:?}"));
            self.test_note(format!("  {}", le::action_text(&a)));
            self.event_action(a);
            if let Some(a) = shown {
                println!("      EVENT ACTION {a} on tick {}: {} NP, items {:?}, values {:?}", self.ticks, self.state.neopoints, self.state.items, self.progress.values);
            }
        }
    }

    /// A shot of the editor's cameras: its track put after the world's own and played as the game plays a scripted
    /// camera (SPEC-0027 Scripted cameras: end mode 1, so its last pose holds; the hero held meanwhile).
    fn user_shot_play(&mut self, track: neopets_sim::scene::Track) {
        let k = self.user_track_put(0, track);
        if !self.user_shot {
            self.cut_hold = self.held;
            self.hud_reset();
        }
        self.cut = Some(neopets_sim::scene::CameraPlay::new(k, 1, 1.0));
        self.cut_target = None;
        self.cut_look = None;
        self.held = true;
        self.user_shot = true;
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      SHOT on tick {}: track {k} {:?}", self.ticks, self.world.tracks[k]);
        }
    }

    /// Track `n` of the slots after the world's own tracks (0 the editor's shots, 1 and 2 a user's chest's cameras)
    /// holding `track`: its index in the world's tracks.
    pub(super) fn user_track_put(&mut self, n: usize, track: neopets_sim::scene::Track) -> usize {
        let k = *self.world.user_track.get_or_insert(self.world.tracks.len()) + n;
        while self.world.tracks.len() <= k {
            self.world.tracks.push(track.clone());
        }
        self.world.tracks[k] = track;
        k
    }

    /// A user's shot turned to the hero (`look`) or to added model or character `at` (part 31).
    fn shot_look(&mut self, look: bool, at: Option<u32>) {
        match (look, at) {
            (false, _) => {}
            (true, Some(t)) => self.cut_look = Some(t),
            (true, None) => self.cut_target = Some((self.world.pack, neopets_sim::level::CameraTarget::Hero)),
        }
    }

    /// Where a shot looking at an added thing looks: a character's middle (its feet and half the hero's height), or a
    /// model's place 1 up; None when it isn't in this world.
    pub(super) fn added_anchor(&self, id: u32) -> Option<[f32; 3]> {
        if let Some(AddedState::Here(_, h, _)) = self.added_here.get(&(self.world.pack, id)) {
            if let Some(c) = self.characters.iter().find(|c| c.id == *h) {
                return Some([c.position[0], c.position[1] + 0.5 * HERO_HEIGHT, c.position[2]]);
            }
        }
        let a = self.world.added.get(&id)?;
        matches!(a.thing, le::Thing::Model { .. }).then(|| [a.place.at[0], a.place.at[1] + 1.0, a.place.at[2]])
    }

    /// The mode on (part 87), while its piece is in the world.
    pub(crate) fn mode_now(&self) -> Option<le::Mode> {
        let (id, _) = self.world.mode_on?;
        self.world.user_modes.get(&id).cloned()
    }

    /// The view a mode on shows (part 87; `le::Mode::camera_view`), when it takes the camera: from the hero's feet as
    /// this tick left them.
    pub fn mode_view(&self) -> Option<le::ModeView> {
        let (id, yaw) = self.world.mode_on?;
        self.world.user_modes.get(&id)?.camera_view(self.player.loco.position(), yaw)
    }

    /// The mode on as a script's `mode` says it (part 87): its id and settings, a follow camera's way and the hero's
    /// own camera's eye (kept behind it, for when it ends), or none.
    pub fn mode_report(&self) -> String {
        match (self.world.mode_on, self.mode_now()) {
            (Some((id, yaw)), Some(m)) => {
                let e = self.player.camera.eye;
                format!("mode {id} on | {} | follow way {yaw:.1} | own eye {:.2} {:.2} {:.2}", m.settings(), e[0], e[1], e[2])
            }
            _ => "mode none".to_string(),
        }
    }

    /// Whether a mode on hides the hero (part 87; main.rs `mode_hides_hero` draws him so).
    pub fn mode_hides_hero(&self) -> bool {
        self.mode_now().is_some_and(|m| m.hide)
    }

    /// Mode `id` on (part 87): another one on is given back first. It only takes over: the hero's own camera, his
    /// controls and his look are left as they are, so giving them back is only its end (`mode_end`).
    pub(crate) fn mode_start(&mut self, id: u32) {
        if self.world.mode_on.is_some_and(|(m, _)| m == id) || !self.world.user_modes.contains_key(&id) {
            return;
        }
        if self.world.mode_on.is_some() {
            self.mode_end("another mode came on");
        }
        let f = self.player.loco.facing;
        self.world.mode_on = Some((id, f[0].atan2(f[2]).to_degrees()));
        // Part 88: where a lost life puts him back.
        self.world.mode_feet = (self.player.loco.position(), [f[0], 0.0, f[2]]);
        self.world.lives_grace = 0;
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      MODE {id} on on tick {}: {:?}", self.ticks, self.world.user_modes.get(&id));
        }
        self.test_note(format!("mode {id} on"));
    }

    /// The mode on ends (part 87): the hero's own camera (kept from the stick meanwhile), his controls and his look are
    /// his again, as they were.
    pub(crate) fn mode_end(&mut self, why: &str) {
        let Some((id, _)) = self.world.mode_on.take() else { return };
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      MODE {id} off on tick {} ({why})", self.ticks);
        }
        self.test_note(format!("mode {id} off ({why})"));
    }

    /// Part 91: mode `id`, while on, ends won or lost (`mode ID win|lose`): its score read (its `score` value, else
    /// the HUD's score counter's), the score's best kept, the prizes the score reaches given (as `money`, `give` and
    /// `flag` give them), the win or lose stinger asked for, the mode ended, and its end screen put up; the actions
    /// after this one wait until the screen closes.
    pub(crate) fn mode_finish(&mut self, id: u32, won: bool) {
        let word = if won { "win" } else { "lose" };
        let Some(m) = self.world.mode_on.filter(|(on, _)| *on == id).and_then(|_| self.world.user_modes.get(&id).cloned()) else {
            self.test_note(format!("mode {id} {word}: it isn't on, so nothing"));
            return;
        };
        let pack = self.edit_pack();
        let name = m.score.clone().or_else(|| self.world.user_counters.iter().rev().find(|c| c.3 == le::Shown::Score).map(|c| c.0.clone()));
        let score = name.as_ref().map(|n| {
            let label = self.world.user_counters.iter().rev().find(|c| &c.0 == n && !c.1.is_empty()).map_or_else(|| n.clone(), |c| c.1.clone());
            (label, self.progress.value(n))
        });
        let best = name.as_ref().and_then(|n| self.progress.best_of(pack, n));
        let new_best = match (&name, &score) {
            (Some(n), Some((_, v))) => self.progress.keep_best(pack, n, *v),
            _ => false,
        };
        let prizes = score.as_ref().map_or_else(Vec::new, |(_, v)| m.prizes_for(*v));
        let words: Vec<String> = prizes.iter().filter_map(|p| prize_words(p, &|i| self.item_words(i))).collect();
        for p in &prizes {
            match *p {
                le::Prize::Money(n) => self.event_action(Do::Money(i32::try_from(n).unwrap_or(i32::MAX))),
                le::Prize::Item { id, n } => self.event_action(Do::Give { item: id, n }),
                le::Prize::Flag(f) => self.event_action(Do::Flag { flag: f, on: true }),
            }
        }
        let (sting, before) = (if won { END_WIN_STINGER } else { END_LOSE_STINGER }, self.stinger_requests.len());
        self.stinger(sting);
        let asked = self.stinger_requests.len() > before;
        let feet = self.world.mode_feet;
        self.mode_end(if won { "won" } else { "lost" });
        let start = self.world.user_events.iter().find(|(_, e)| e.actions.contains(&Do::Mode { id, on: true })).map(|(&k, _)| k);
        let line = format!(
            "mode {id} {}: score {}, best before {}{}, prizes {}",
            if won { "won" } else { "lost" },
            score.as_ref().map_or("none".to_string(), |(l, v)| format!("{l} {v}")),
            best.map_or("none".to_string(), |b| b.to_string()),
            if new_best { " (a new best)" } else { "" },
            if words.is_empty() { "none".to_string() } else { words.join(", ") }
        );
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      END {line} on tick {}; stinger {sting} {}", self.ticks, if asked { "asked for" } else { "refused (one playing, or no Jingles volume)" });
        }
        self.test_note(line);
        self.world.end_screen = Some(EndScreen { mode: id, won, score, best, new_best, prizes: words, tick: self.ticks, feet, start });
    }

    /// Part 91: the end screen takes the pad while it is up: after its first second, Circle or Cross (the attack or the
    /// jump) retries and Triangle closes it; nothing else reaches the hero.
    pub(super) fn end_input(&mut self, input: &mut HeroInput) {
        let Some(s) = &self.world.end_screen else { return };
        let ready = self.ticks >= s.tick + END_READY;
        let panel = std::mem::take(&mut self.panel_latch);
        let retry = input.attack || input.jump || panel.circle || panel.cross;
        *input = HeroInput::default();
        if ready && retry {
            self.end_retry();
        } else if ready && panel.triangle {
            self.end_done();
        }
    }

    /// Part 91: a retry: the end screen closes, the actions waiting after the win or loss are dropped, the hero is put
    /// back where he stood when the mode came on, and the actions of the event that turned it on run again (or, with no
    /// such event, the mode comes on).
    pub(crate) fn end_retry(&mut self) {
        let Some(s) = self.world.end_screen.take() else { return };
        self.cue(END_RETRY_CUE);
        self.cut_lanes();
        self.event_wait = 0;
        self.arrive(s.feet);
        self.stand_up();
        // Part 89: what was spawned goes (no gone event runs); part 90: the hits and touches are forgotten.
        self.spawns_reset();
        self.hits_reset();
        self.test_note(format!("mode {} retried", s.mode));
        match s.start.and_then(|k| self.world.user_events.get(&k)).map(|e| le::closed(&e.actions)) {
            Some(actions) => self.event_queue.extend(actions),
            None => self.mode_start(s.mode),
        }
    }

    /// Part 91: the end screen closed (Triangle): the actions waiting after the win or loss go on.
    pub(crate) fn end_done(&mut self) {
        let Some(s) = self.world.end_screen.take() else { return };
        self.cue(END_DONE_CUE);
        self.test_note(format!("mode {} end screen closed", s.mode));
    }

    /// Part 91: a script's `end`: the end screen up, as `end mode ID won|lost | score LABEL N | best N|none [new] |
    /// prizes ... | ready|waiting`, or `end none`.
    pub fn end_report(&self) -> String {
        let Some(s) = &self.world.end_screen else { return "end none".to_string() };
        format!(
            "end mode {} {} | score {} | best {}{} | prizes {} | {}",
            s.mode,
            if s.won { "won" } else { "lost" },
            s.score.as_ref().map_or("none".to_string(), |(l, v)| format!("{l} {v}")),
            s.best.map_or("none".to_string(), |b| b.to_string()),
            if s.new_best { " new" } else { "" },
            if s.prizes.is_empty() { "none".to_string() } else { s.prizes.join(", ") },
            if self.ticks >= s.tick + END_READY { "ready" } else { "waiting" }
        )
    }

    /// Each tick (part 87): the mode on ends when its piece has gone or the hero has died; a follow camera's way eases
    /// after the hero's facing (a tenth of the way a tick).
    fn mode_step(&mut self) {
        let Some((id, yaw)) = self.world.mode_on else { return };
        if !self.world.user_modes.contains_key(&id) {
            self.mode_end("its piece is gone");
            return;
        }
        if self.player.loco.state == hero_states::DEAD {
            self.mode_end("the hero died");
            return;
        }
        let f = self.player.loco.facing;
        if f[0] != 0.0 || f[2] != 0.0 {
            let d = (f[0].atan2(f[2]).to_degrees() - yaw + 540.0).rem_euclid(360.0) - 180.0;
            self.world.mode_on = Some((id, (yaw + 0.1 * d + 540.0).rem_euclid(360.0) - 180.0));
        }
    }

    /// The editor's shot over: the view back to the hero's camera (as the game's ReturnToNormalCamera puts it), and
    /// the hero as he was before it.
    fn end_user_shot(&mut self) {
        if self.cut.is_some_and(|c| Some(c.track) == self.world.user_track) {
            self.cut = None;
            self.cut_target = None;
            self.cut_look = None;
            self.held = self.cut_hold;
        }
        self.user_shot = false;
    }

    /// Runs `f` with the hero the running actions' hero actions act on (`event_hero`) as `player`: another player is
    /// swapped in for it, as a strike on it is (its hero, weapon and shield), with its co-op step's rules (at 0 HP it
    /// goes down). Player 1 runs as it is; for a player down or gone they do nothing.
    fn as_event_hero(&mut self, f: impl FnOnce(&mut Self)) {
        let Some(k) = self.event_hero.checked_sub(1).filter(|&k| k < self.others.len() && !self.coop_running && self.others[k].down.is_none()) else {
            if self.event_hero == 0 || self.coop_running {
                f(self);
            }
            return;
        };
        self.swap_player(k);
        let saved = (self.hero_index, self.weapon, self.shield, self.coop_seat);
        let who = self.player.who.min(1);
        (self.hero_index, self.weapon, self.shield) = (who, self.equipment.entries[0][who], self.equipment.entries[1][who]);
        self.coop_running = true;
        self.coop_seat = k;
        f(self);
        (self.hero_index, self.weapon, self.shield, self.coop_seat) = saved;
        self.coop_running = false;
        self.swap_player(k);
    }

    /// One event action.
    fn event_action(&mut self, a: Do) {
        // Part 88: a list named means its pick.
        let a = self.with_picks(a);
        // Hosting online (part 57): what the level's actions do to the world everyone sees goes to the joiners too, and
        // is kept for one joining later in this visit (the last of each piece's).
        if self.coop_remote && le::joiner_applies(&a) {
            let line = le::action_text(&le::joiner_form(&a));
            if let Some(key) = le::joiner_key(&a) {
                self.world.net_shown.retain(|(k, _)| *k != key);
                self.world.net_shown.push((key, line.clone()));
            }
            if self.net_level_out.len() < 4000 && line.len() < 800 {
                self.net_level_out.push(crate::net::Event::Level(self.edit_pack(), line));
            }
        }
        let fill = |p: &Play, t: &str| le::fill(t, |n| p.text_value(n));
        match a {
            Do::Text(t) => {
                let t = fill(self, &t);
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      TEXT on tick {}: {t}", self.ticks);
                }
                self.open_text(b"", &box_bytes(&t));
            }
            Do::Say { who, text } => {
                let t = fill(self, &text);
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      TEXT on tick {}: {who}: {t}", self.ticks);
                }
                self.open_text(&box_bytes(&who), &box_bytes(&t));
            }
            Do::Show(id) | Do::Hide(id) => {
                if let Some(x) = self.world.added.get_mut(&id) {
                    x.hidden = matches!(a, Do::Hide(_));
                }
                // A boss with no standing record (the Cloud Beast, part 55) keeps it on its piece.
                if let Some(b) = self.world.user_bosses.get_mut(&id) {
                    b.hidden = matches!(a, Do::Hide(_));
                }
                // A lamp turns on or off.
                for (_, l) in self.world.user_looks.lamps.iter_mut().filter(|(k, _)| *k == id) {
                    l.off = matches!(a, Do::Hide(_));
                }
            }
            Do::Flag { flag, on } => {
                if let Ok(f) = u16::try_from(flag) {
                    self.state.set(f, on);
                }
            }
            Do::Warp { pack, entry } => {
                if self.trip_loads(pack) {
                    self.start_load_trip(Do::Warp { pack, entry });
                } else {
                    self.edit_warp = Some((pack, entry));
                }
                self.cut_lanes();
            }
            Do::Fight(id) => {
                self.cut_lanes();
                self.fight_action(id);
            }
            Do::Go { pack, point } => {
                if pack == self.edit_pack() {
                    // Point 0 is this world's start, as it is for a trip from another world.
                    if point == 0 {
                        self.arrive_start();
                    } else {
                        self.arrive_point(point);
                    }
                } else {
                    if self.trip_loads(pack) {
                        self.start_load_trip(Do::Go { pack, point });
                    } else {
                        self.edit_go = Some((pack, point));
                    }
                    self.cut_lanes();
                }
            }
            // An area exit (docs/EDITOR-ROADMAP.md part 51): the trip with a door's fades (`door_go`); to another world
            // it ends the actions, as go does.
            Do::Exit { pack, point } => {
                if self.door_trip.is_none() && self.load_trip.is_none() && !self.house_trip_running() {
                    self.door_go(Do::Go { pack, point }, None);
                }
                if pack != self.edit_pack() {
                    self.cut_lanes();
                }
            }
            // The land's own door (part 59): taken as the game's door of that number takes the hero; a trip ends the
            // actions, as go does.
            Do::LandDoor { door } => {
                if self.land_door(door as usize) {
                    self.cut_lanes();
                }
            }
            // The credits roll (part 51): the host opens them as the game's finale gate does (SPEC-0026 Credits), with
            // the campaign's lines when the game is a campaign's.
            Do::Credits => {
                self.credits_wanted = true;
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() || crate::envs::var_os("NEOPETS_TRACE_CREDITS").is_some() {
                    println!("      CREDITS rolled by an event on tick {} (a campaign's game: {})", self.ticks, self.progress.campaign);
                }
            }
            // A spawner started (it carries on from where it was stopped) or stopped (docs/EDITOR-ROADMAP.md part 28).
            Do::Spawn { id, on } => {
                if self.world.user_spawners.contains_key(&id) {
                    let run = self.world.spawn_runs.entry(id).or_default();
                    run.on = on && !run.done;
                } else if on {
                    // Part 89: an added thing or effect copied where it stands, for good.
                    self.spawn_copy(le::SpawnCopy { id, at: None, seconds: None, list: None, moves: None });
                }
            }
            // Part 89: things that come and go (play/spawns.rs).
            Do::SpawnCopy(x) => self.spawn_copy(x),
            Do::Despawn(t) => self.despawn(t),
            // A shop opened or shut (docs/EDITOR-ROADMAP.md part 30).
            Do::Shop { id, on } => {
                if on {
                    self.world.shops_shut.remove(&id);
                } else if self.world.user_shops.contains_key(&id) {
                    self.world.shops_shut.insert(id);
                }
            }
            // As a level script's Break (SPEC-0048 Level-script breakables): a breakable whole and hittable (state
            // 1) breaks with its pieces, drop and cue, and no push.
            Do::Break(id) => {
                let w = &self.world;
                let own = w.breakables.len().saturating_sub(w.user_break_built.len());
                let at = w.user_break_built.iter().position(|(b, _)| *b == id && !w.user_chests.contains_key(b)).map(|k| own + k);
                if let Some(i) = at.filter(|&i| w.breakables.get(i).is_some_and(|b| b.state == 1)) {
                    let from = self.break_from.take();
                    self.break_one(i);
                    self.break_from = from;
                }
            }
            // Part 88: through `value_set`, which sees a value run out.
            Do::Set { name, n } => self.value_set(name, n),
            Do::Add { name, n } => {
                let v = self.progress.value(&name).saturating_add(n);
                self.value_set(name, v);
            }
            Do::Random { name, lo, hi } => {
                let n = (lo as i64 + self.roll((hi as i64 - lo as i64 + 1) as u64) as i64) as i32;
                self.value_set(name, n);
            }
            Do::Pick(id) => {
                if let Some(k) = self.list_pick(id) {
                    self.test_note(format!("  list {id} picked {k}"));
                }
            }
            Do::Best(name) => {
                let n = self.progress.value(&name);
                if self.progress.keep_best(self.edit_pack(), &name, n) {
                    self.test_note(format!("  a new best {name}: {n}"));
                }
            }
            Do::Give { item, n } => {
                if let (Ok(id), Ok(n)) = (u16::try_from(item), i32::try_from(n)) {
                    self.party_add(id, n);
                }
            }
            Do::Take { item, n } => {
                if let Ok(id) = u16::try_from(item) {
                    if let Some(held) = self.state.items.get_mut(&id) {
                        *held = held.saturating_sub(n);
                        if *held == 0 {
                            self.state.items.remove(&id);
                        }
                    }
                }
            }
            Do::Money(n) => {
                self.state.neopoints = self.state.neopoints.saturating_add(n).max(0);
            }
            Do::Line { pack, n } => {
                let line = if pack == self.world.pack {
                    self.world.lines.line(n as usize)
                } else {
                    match self.line_sources.get(&pack) {
                        Some(t) => t.as_ref().and_then(|t| t.line(n as usize)),
                        // Its world not read yet (the app reads those the events name): tried again next tick, for
                        // up to 5 seconds.
                        None if self.line_wait < 300 => {
                            self.line_wait += 1;
                            self.event_queue.push_front(Do::Line { pack, n });
                            self.event_wait = 1;
                            return;
                        }
                        None => None,
                    }
                };
                self.line_wait = 0;
                if let Some(l) = line {
                    self.message = None;
                    self.open_line_record(&l);
                }
            }
            Do::Camera { id, look, at } => {
                let Some(k) = self.world.user_cameras.get(&id).copied() else { return };
                self.user_shot_play(neopets_sim::scene::Track { head: camera_key(&k), dt: 1.0, per_key_focal: false, keys: Vec::new() });
                self.shot_look(look, at);
            }
            // A hand-keyed track (part 31): through the cameras' poses, held to its end as a glide is.
            Do::Track { keys, look, at } => {
                let cams: Vec<(f32, le::Camera)> = keys.iter().filter_map(|&(s, c)| self.world.user_cameras.get(&c).map(|k| (s, *k))).collect();
                if cams.len() < 2 {
                    return;
                }
                let (keys, dt) = track_keys(&cams);
                let seconds: f32 = cams.iter().skip(1).map(|c| c.0).sum();
                self.user_shot_play(neopets_sim::scene::Track { head: keys[0], dt, per_key_focal: true, keys });
                self.shot_look(look, at);
                self.event_wait = (seconds * 60.0).ceil() as u32;
            }
            // The screen effect's fade and bars, as the game's script calls make them (SPEC-0052): `wait` holds the
            // rest for the frames they take.
            Do::Fade { out, seconds, colour, wait } => {
                let n = neopets_sim::scene::frames(seconds);
                if out {
                    self.fade.out(colour, n);
                } else {
                    self.fade.fade_in(colour, n);
                }
                if wait {
                    self.event_wait = n + 1;
                }
            }
            Do::Letterbox { on, seconds, wait } => {
                self.apply(&[neopets_sim::level::Action::LetterBox { on, seconds, wait: false }]);
                self.user_bars = on.then_some(self.world.pack);
                if wait {
                    self.event_wait = neopets_sim::scene::frames(seconds) + 1;
                }
            }
            // StartCameraShakeMode type 0 (SPEC-0027 Camera shake).
            Do::Shake { seconds, strength } => self.shake.start_mode(0, seconds, strength),
            Do::Glide { id, seconds } => {
                let Some(k) = self.world.user_cameras.get(&id).copied() else { return };
                let (eye, f, u, focal) = self.camera();
                let keys = glide_keys(view_place(eye, f, u), focal, &k, seconds);
                let dt = seconds.max(1.0 / 60.0) / (keys.len() - 2) as f32;
                self.user_shot_play(neopets_sim::scene::Track { head: keys[0], dt, per_key_focal: true, keys });
                // The next action waits for it (the game's play calls wait on a keyed track).
                self.event_wait = (seconds * 60.0).ceil() as u32;
            }
            Do::CameraOff => self.end_user_shot(),
            Do::Movie(n) => {
                if let Ok(m) = u16::try_from(n).map_err(drop).and_then(|m| if n < le::MOVIES { Ok(m) } else { Err(()) }) {
                    self.state.movie_queue.push(m);
                    self.state.movies.insert(m);
                }
                // The rest after it (the movie plays at the end of the pass).
                self.event_wait = 1;
            }
            // The save screen (main.rs opens it as a save point's press does); the rest wait until it closes.
            Do::Save => {
                self.save_open = true;
            }
            // The hero actions act on `event_hero`'s hero (`as_event_hero`).
            Do::Heal => self.as_event_hero(|p| {
                p.player.hero_hp = p.player.hero_max;
                p.player.hero_mp = p.player.hero_mp_max;
            }),
            // Part 34: the hero's health and statuses, his death, control, start pose and falls, and the hazards.
            Do::HealBy(n) => self.as_event_hero(|p| {
                if p.player.loco.state != hero_states::DEAD {
                    p.player.hero_hp = (p.player.hero_hp + n as i32).min(p.player.hero_max);
                }
            }),
            Do::Hurt { n, knock, from } => self.as_event_hero(|p| {
                let at = from.and_then(|id| p.user_place(id));
                let away = match at {
                    Some(x) => p.away_from(x),
                    None => {
                        let f = p.player.loco.facing;
                        [-f[0], 0.0, -f[2]]
                    }
                };
                p.hero_hit(n as f32, knock, false, away, "a hurt action".into());
            }),
            Do::Status { code, seconds } => self.as_event_hero(|p| {
                p.hero_status(code as i32, seconds);
            }),
            // Part 47: the hero, the party and Motes.
            // Another player's event switches its own hero (as it switches on its own), not player 1's.
            Do::Switch { hero, effects, fade } => match self.event_hero.checked_sub(1).filter(|&k| k < self.others.len()) {
                Some(k) => {
                    if self.others[k].down.is_none() {
                        self.set_player_hero(k, hero as usize);
                    }
                }
                None => self.user_switch(hero, effects, fade),
            },
            Do::Swap(mode) => {
                self.swap_mode = mode;
                self.last_swap = format!("level: swap mode {mode} on tick {}", self.ticks);
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      PARTY swap mode {mode} on tick {}", self.ticks);
                }
            }
            Do::Equip { mote, word, hero } => self.user_equip(mote, word, hero),
            Do::Charge { mote, word, n } => self.user_charge(mote, word, n),
            // Another player's kill is its fall (it goes down, as at 0 HP), not the game's death.
            Do::Kill => self.as_event_hero(|p| {
                if p.coop_running {
                    p.player_falls();
                } else if p.player.loco.state != hero_states::DEAD {
                    p.default_death();
                }
            }),
            Do::Control(on) => self.world.user_lock = !on,
            Do::Checkpoint(p) => {
                if let Some(pose) = self.point_pose(p) {
                    self.world.user_start = Some(pose);
                }
            }
            Do::Drop(point) => self.as_event_hero(|p| {
                p.drop_hero(point);
            }),
            // Part 35's block words are taken by the runner (`lane_run`) before they get here.
            Do::If(_) | Do::Else | Do::End | Do::Repeat(_) | Do::Meanwhile | Do::Choose | Do::Or => {}
            // (Taken by the runner too; here when one comes another way.)
            Do::Player(k) => self.event_hero = k as usize,
            // Part 39: the HUD clock, a minigame started or stopped.
            Do::Clock(d) => self.clock_do(d),
            Do::Game { id, on } => self.game_do(id, on),
            // Part 87: a mode on or off.
            Do::Mode { id, on: true } => self.mode_start(id),
            // Part 91: the mode on ends won or lost, with its end screen.
            Do::Finish { id, won } => self.mode_finish(id, won),
            Do::Mode { id, on: false } => {
                if self.world.mode_on.is_some_and(|(m, _)| m == id) {
                    self.mode_end("its event's mode off");
                }
            }
            // Part 50: the monster bar, a message, a button prompt.
            b @ (Do::Bar { .. } | Do::Message { .. } | Do::Prompt { .. }) => self.story_do(b),
            // Part 45: a disc world's own placed object's clip, by the game's own object actions (SPEC-0028 section 7.1).
            Do::Animate { id, object: true, how, wait } => {
                let (pack, obj) = (self.world.pack, id as usize);
                let a = match how {
                    le::AnimDo::Play(speed) => Action::PlayAnim { obj, speed, wait: false },
                    le::AnimDo::Loop(speed) => Action::LoopAnim { obj, speed },
                    le::AnimDo::Time(seconds) => Action::SetObjTime { obj, seconds },
                    le::AnimDo::Stop => Action::StopAnim { obj },
                    le::AnimDo::First => Action::InitObjOn { obj, end: false },
                    le::AnimDo::Last => Action::InitObjOn { obj, end: true },
                };
                let _ = self.execute(a, pack);
                if let (true, le::AnimDo::Play(speed), Some(m)) = (wait, how, self.world.motions.get(obj)) {
                    self.event_wait = clip_ticks(m, speed);
                }
            }
            // Part 45: an added model's own clip, through the game's object states (SPEC-0028 section 7.1). A model
            // whose disc object isn't read yet (the world just came in) holds the actions a tick, for up to 10 s.
            Do::Animate { id, object: false, how, wait } => {
                let Some(le::Thing::Model { pack, object }) = self.world.added.get(&id).map(|a| a.thing.clone()) else { return };
                let s = match self.model_solids.get(&(pack, object)) {
                    Some(Some(s)) => s.clone(),
                    Some(None) => return,
                    None => {
                        if self.world.visit_tick < 600 {
                            self.event_queue.push_front(Do::Animate { id, object: false, how, wait });
                            self.event_wait = 1;
                        }
                        return;
                    }
                };
                let Some(m) = s.motion.as_ref() else { return };
                let a = self.world.added_anims.entry(id).or_default();
                match how {
                    le::AnimDo::Play(speed) => {
                        a.play(m, speed);
                        if wait {
                            self.event_wait = clip_ticks(m, speed);
                        }
                    }
                    le::AnimDo::Loop(speed) => a.looped(speed),
                    le::AnimDo::Time(t) => a.set_time(m, t),
                    le::AnimDo::Stop => a.stop(),
                    le::AnimDo::First => a.init_on(m, false),
                    le::AnimDo::Last => a.init_on(m, true),
                }
            }
            // Part 53: the puzzle pieces (play/puzzles.rs).
            Do::Block { id, go } => self.block_action(id, go),
            Do::Gate { id, go, wait } => {
                if let Some(n) = self.gate_go(id, go).filter(|_| wait) {
                    self.event_wait = n;
                }
            }
            Do::Flip { id, on } => self.flip(id, on),
            Do::Turn { id, to, degrees, wait } => {
                if self.turn_statue(id, to, degrees) && wait {
                    self.event_wait = neopets_sim::puzzle::TURN_TICKS + neopets_sim::puzzle::TURN_REST;
                }
            }
            Do::React { id, wait } => {
                if let Some(n) = self.react(id).filter(|_| wait) {
                    self.event_wait = n;
                }
            }
            // Part 45: a mover started, stopped or sent back.
            Do::Mover { id, go, wait } => {
                let w = &mut self.world;
                let Some(m) = w.user_movers.get(&id) else { return };
                let r = w.mover_runs.entry(id).or_insert_with(|| m.run());
                m.act(r, go);
                if let Some(n) = m.left(r).filter(|_| wait) {
                    self.event_wait = n;
                }
            }
            // Part 48: a dig site's map given.
            Do::Map { world, dig } => self.give_dig_map(world, dig),
            // Part 38: a running effect on or off; a `once` one played through again.
            Do::Effect { id, on } => {
                let Some(e) = self.world.user_effects.get(&id) else { return };
                match (e.once, on) {
                    (true, true) => self.world.effect_fires.push(id),
                    (true, false) => {}
                    (false, true) => {
                        self.world.effects_on.insert(id);
                    }
                    (false, false) => {
                        self.world.effects_on.remove(&id);
                    }
                }
            }
            Do::Hazard { id, on } => {
                if on {
                    self.world.hazards_off.remove(&id);
                } else {
                    self.world.hazards_off.insert(id);
                }
            }
            Do::Quest { name, text } => {
                if self.progress.set_quest(&name, &text) {
                    self.quest_banner = Some((format!("New quest: {name}"), BANNER_TICKS));
                }
                // A quest made of steps (part 49) starts on its first step, its words shown in place of the step's.
                let first = self.quest_def(&name).map(|d| (d.quest.step_after(0).unwrap_or(1), d.quest.done_step()));
                if let (Some((first, end)), Some(q)) = (first, self.progress.quests.iter_mut().find(|q| q.name == name)) {
                    if q.step == 0 || q.step >= end {
                        q.step = first;
                    }
                }
            }
            Do::Done(name) => {
                let (from, was) = (self.progress.step(&name), self.progress.quest(&name));
                let def = self.quest_def(&name).map(|d| d.quest.clone());
                let newly = match &def {
                    Some(q) => {
                        self.progress.set_step(&name, q.done_step(), true);
                        was != le::QuestIs::Done
                    }
                    None => self.progress.finish(&name),
                };
                if newly {
                    self.quest_banner = Some((format!("Quest complete: {name}"), BANNER_TICKS));
                    if let Some(q) = def {
                        let mut prizes = q.passed(from, q.done_step());
                        prizes.extend(q.rewards.iter().copied());
                        self.quest_prizes(&name, from, q.done_step(), &prizes);
                    }
                }
            }
            Do::Step { name, to } => self.quest_step(&name, to),
            Do::Wait(s) => {
                self.event_wait = (s * 60.0).round().max(0.0) as u32;
            }
            Do::Timer { name, seconds, repeat } => {
                self.world.user_timers.retain(|t| t.name != name);
                if let Some(s) = seconds {
                    let ticks = ((s * 60.0).round() as u32).max(1);
                    self.world.user_timers.push(UserTimer { name, left: ticks, every: repeat.then_some(ticks) });
                }
            }
            Do::Counter { name, label, of, shown } => {
                self.world.user_counters.retain(|c| c.0 != name);
                if let Some(l) = label {
                    self.world.user_counters.push((name, l, of, shown));
                }
            }
            // The hero by the game's own script calls (PlayHeroAnim, LoopHeroAnim with control back after it); an
            // added character as a script's PlayEntityAnim or LoopEntityAnim holds it (a once-through frees it at its
            // end), and `stop` as ReleaseEntityControl with its idle.
            Do::Anim { who, anim: le::Clip::Named(name), looped, wait } => {
                // A name the level gives one of its animations (an `animname` line).
                let Some(n) = self.world.anim_names.get(&(who, name)).copied() else { return };
                self.event_action(Do::Anim { who, anim: le::Clip::Number(n), looped, wait });
            }
            Do::Anim { who: None, anim, looped, wait } => match anim.number(&Default::default(), None) {
                Some(a) if looped => self.apply(&[neopets_sim::level::Action::HeroLoop { anim: a, seconds: 600.0, control: true }]),
                Some(a) => {
                    self.apply(&[neopets_sim::level::Action::HeroAnim { anim: a, wait: false }]);
                    if wait {
                        self.event_anim = Some((u64::MAX, a, 20 * 60));
                    }
                }
                None => {
                    let a = self.player.hero.action();
                    self.apply(&[neopets_sim::level::Action::HeroLoop { anim: a, seconds: -1.0, control: true }]);
                }
            },
            Do::Anim { who: Some(id), anim, looped, wait } => {
                let handle = match self.added_here.get(&(self.world.pack, id)) {
                    Some(AddedState::Here(_, h, _)) => *h,
                    _ => return,
                };
                let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { return };
                c.script_walk = None;
                match anim.number(&Default::default(), None) {
                    Some(a) => {
                        c.held = true;
                        c.ctl_free = !looped;
                        c.script_loop = looped;
                        c.anim.play(a);
                        if wait && !looped {
                            self.event_anim = Some((handle, a, 20 * 60));
                        }
                    }
                    None => {
                        c.held = false;
                        c.script_loop = false;
                        let idle = c.idle;
                        c.anim.play(idle);
                    }
                }
            }
            Do::Ride { path, seconds, up, look, at } => {
                let Some(p) = self.world.user_paths.get(&path) else { return };
                let line = p.curve(0.5);
                if line.len() < 2 {
                    return;
                }
                let focal = self.camera().3;
                let keys = ride_keys(&line, up, focal, seconds);
                let dt = seconds.max(1.0 / 60.0) / (keys.len() - 2) as f32;
                self.user_shot_play(neopets_sim::scene::Track { head: keys[0], dt, per_key_focal: true, keys });
                self.shot_look(look, at);
                // The next action waits for it, as for a glide.
                self.event_wait = (seconds * 60.0).ceil() as u32;
            }
            Do::Sound { cue, at, bank } => {
                let emitter = at.and_then(|p| self.world.user_points.get(&p)).map(|p| p.at);
                // Part 41: from another bank's slot (held while the level's world is up), else the main one.
                let slot = self.bank_slot(bank, neopets_sim::sound::MAIN);
                let started = slot.is_some_and(|s| self.sound.play(s, cue as i32, neopets_sim::sound::Play { emitter, ..Default::default() }));
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() || crate::envs::var_os("NEOPETS_TRACE_MUSIC").is_some() {
                    let why = if slot.is_none() { "not started (its bank isn't in a sound slot)" } else { "not started (its bank not loaded yet, its emitter out of hearing, or a hidden window, which has no sound)" };
                    println!("      SOUND {cue}{} from {emitter:?} on tick {}: {}", bank.map_or(String::new(), |b| format!(" of bank {b}")), self.ticks, if started { "started" } else { why });
                }
            }
            // Part 41: a looping sound kept sounding until a stop; a stop also silences a point's own looping sound of
            // that cue (whatever its bank) until a loop brings it back.
            Do::Loop { cue, at, bank, on } => {
                let own = at.and_then(|p| {
                    let first = self.world.own_ambients.unwrap_or(self.world.ambients.len());
                    let k = self.world.user_ambient_sounds.iter().zip(self.world.ambients.iter().skip(first)).position(|(s, a)| s.1 == Some(p) && a.cue == cue as i32)?;
                    Some((p, self.world.user_ambient_sounds[k].0, self.world.ambients[first + k].centre))
                });
                let emitter = at.and_then(|p| self.world.user_points.get(&p)).map(|p| p.at);
                let what = match (own, on) {
                    (Some((p, _, _)), true) => {
                        self.world.sounds_stopped.remove(&p);
                        format!("point {p}'s own sound {cue} on again")
                    }
                    (Some((p, own_bank, centre)), false) => {
                        self.world.sounds_stopped.insert(p);
                        if let Some(slot) = self.bank_slot(own_bank, neopets_sim::sound::AREA) {
                            self.sound.stop(slot, cue as i32, Some(centre));
                        }
                        format!("point {p}'s own sound {cue} stopped")
                    }
                    (None, true) => {
                        if !self.world.user_loops.contains(&(bank, cue, at)) {
                            self.world.user_loops.push((bank, cue, at));
                        }
                        format!("loop {cue}{} from {emitter:?} on", bank.map_or(String::new(), |b| format!(" of bank {b}")))
                    }
                    (None, false) => {
                        self.world.user_loops.retain(|l| *l != (bank, cue, at));
                        if let Some(slot) = self.bank_slot(bank, neopets_sim::sound::MAIN) {
                            self.sound.stop(slot, cue as i32, emitter);
                        }
                        format!("loop {cue}{} from {emitter:?} stopped", bank.map_or(String::new(), |b| format!(" of bank {b}")))
                    }
                };
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() || crate::envs::var_os("NEOPETS_TRACE_MUSIC").is_some() {
                    println!("      SOUND tick {}: {what} ({} voices)", self.ticks, self.sound.voices());
                }
            }
            // Part 41: the music for the rest of the visit (None: back to the level's own), and a stinger by the
            // game's rules (`stinger`).
            Do::Music(t) => {
                self.world.event_music = t;
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() || crate::envs::var_os("NEOPETS_TRACE_MUSIC").is_some() {
                    println!("      MUSIC tick {}: an event chose {}", self.ticks, t.map_or("the level's own".to_string(), |t| format!("music {}", le::tune_text(t))));
                }
            }
            Do::Sting(n) => {
                let before = self.stinger_requests.len();
                self.stinger(n as i32);
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() || crate::envs::var_os("NEOPETS_TRACE_MUSIC").is_some() {
                    let asked = self.stinger_requests.len() > before;
                    println!("      STING {n} on tick {}: {}", self.ticks, if asked { "asked for" } else { "refused (one playing, its 40 s rule, or no Jingles volume)" });
                }
            }
            Do::Haze(h) => self.world.event_haze = Some(h),
            Do::Move { id, point, seconds, wait } => {
                let Some(p) = self.world.user_points.get(&point).copied() else { return };
                // An added model, or one of the level's effects (part 38).
                let from = match (self.world.added.get(&id), self.world.user_effects.get(&id)) {
                    (Some(a), _) if matches!(a.thing, le::Thing::Model { .. }) => a.place,
                    (_, Some(e)) => e.place,
                    _ => return,
                };
                let to = le::Place { at: p.at, turn: p.turn, ..from };
                let ticks = (seconds * 60.0).round() as u32;
                self.world.added_moves.retain(|m| m.id != id);
                if ticks == 0 {
                    if let Some(a) = self.world.added.get_mut(&id) {
                        a.place = to;
                    } else if let Some(e) = self.world.user_effects.get_mut(&id) {
                        e.place = le::Place { size: e.place.size, ..to };
                    }
                } else {
                    self.world.added_moves.push(AddedMove { id, from, to, tick: 0, ticks });
                    if wait {
                        self.event_wait = ticks;
                    }
                }
            }
            Do::Walk { who, point, wait } => {
                let Some(place) = self.world.user_points.get(&point).copied() else { return };
                let f = place.axes()[2];
                let len = f[0].hypot(f[2]).max(1e-6);
                let face = [f[0] / len, 0.0, f[2] / len];
                let pack = self.world.pack;
                let at = place.at;
                let y = self.ground_in(pack, at[0], at[2], at[1] + 6.0).unwrap_or(at[1]);
                match who {
                    // The hero: as WalkHero (SPEC-0030), held while he walks; the hold ends with the walk.
                    None => {
                        self.hero_walk = Some(([at[0], y, at[2]], Some(face), f32::MAX));
                        self.held = true;
                        if wait {
                            self.event_walk = Some((u64::MAX, 20 * 60));
                        }
                    }
                    // A character: as WalkEntity (stop distance 1.0, turned to the point's facing at the end, held).
                    Some(id) => {
                        let Some(handle) = self.added_handle(id) else { return };
                        let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { return };
                        c.script_walk = Some(([at[0], y, at[2]], Some(face), 1.0));
                        c.held = true;
                        self.cut_walkers.insert(handle);
                        if wait {
                            self.event_walk = Some((handle, 20 * 60));
                        }
                    }
                }
            }
            // Part 62: back to its own place and its own ways (a path it walks, its wander, or standing): walked there as
            // WalkEntity, facing its way, not held, so the path or the routine takes it on from there.
            Do::Home { who, wait } => {
                let Some(place) = self.world.added.get(&who).map(|a| a.place) else { return };
                let f = place.axes()[2];
                let len = f[0].hypot(f[2]).max(1e-6);
                let pack = self.world.pack;
                let at = place.at;
                let y = self.ground_in(pack, at[0], at[2], at[1] + 6.0).unwrap_or(at[1]);
                let Some(handle) = self.added_handle(who) else { return };
                let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { return };
                c.script_walk = Some(([at[0], y, at[2]], Some([f[0] / len, 0.0, f[2] / len]), 1.0));
                c.held = false;
                c.script_loop = false;
                self.cut_walkers.remove(&handle);
                if wait {
                    self.event_walk = Some((handle, 20 * 60));
                }
            }
            Do::Place { id, point } => {
                let Some(place) = self.world.user_points.get(&point).copied() else { return };
                let f = place.axes()[2];
                let len = f[0].hypot(f[2]).max(1e-6);
                let pack = self.world.pack;
                let at = place.at;
                let y = self.ground_in(pack, at[0], at[2], at[1] + 4.0).unwrap_or(at[1]);
                let Some(handle) = self.added_handle(id) else { return };
                let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { return };
                // As MoveEntity (SPEC-0030 row 112): put down there, facing the point's way, held.
                c.position = [at[0], y, at[2]];
                c.facing = [f[0] / len, 0.0, f[2] / len];
                c.script_walk = None;
                c.held = true;
                if let Some(wk) = c.walker.as_mut() {
                    wk.body.position = c.position;
                    wk.facing = c.facing;
                }
                self.cut_walkers.insert(handle);
            }
            Do::Face { who, at } => {
                let spot = |play: &Self, w: Option<u32>| match w {
                    None => Some(play.player.loco.position()),
                    Some(id) => {
                        let h = play.added_handle(id)?;
                        Some(play.characters.iter().find(|c| c.id == h)?.position)
                    }
                };
                let (Some(from), Some(to)) = (spot(self, who), spot(self, at)) else { return };
                let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
                let d = dx.hypot(dz);
                if d < 1e-3 {
                    return;
                }
                let g = [dx / d, 0.0, dz / d];
                match who {
                    None => self.player.loco.facing = g,
                    Some(id) => {
                        let Some(handle) = self.added_handle(id) else { return };
                        if let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) {
                            c.facing = g;
                            if let Some(wk) = c.walker.as_mut() {
                                wk.facing = g;
                            }
                        }
                    }
                }
            }
        }
    }

    /// The hero put on entry record `entry` of the current world, on the ground there (a warp event); nothing when
    /// there is no such record.
    pub fn arrive_entry(&mut self, entry: usize) {
        let Some(&(l, g)) = self.world.entries.get(entry) else { return };
        self.arrive_at(l, g);
    }

    /// The hero put at the current user world's start (a `go` to point 0 of the world he is in): its entry 0, where
    /// its start line is put, or, on a land that keeps its script (part 102, whose entries are the land's), its start
    /// line itself.
    pub(super) fn arrive_start(&mut self) {
        if self.world.land_script {
            if let Some(start) = crate::level_editor::stored(self.edit_pack()).start {
                let f = start.axes()[2];
                self.arrive_at(start.at, [f[0], 0.0, f[2]]);
                return;
            }
        }
        self.arrive_entry(0);
    }

    /// The hero put on an entry point the user placed in the current world (a `go` action). Returns whether there is
    /// one.
    pub fn arrive_point(&mut self, point: u32) -> bool {
        let Some(place) = self.world.user_points.get(&point).copied() else { return false };
        let f = place.axes()[2];
        self.arrive_at(place.at, [f[0], 0.0, f[2]]);
        true
    }

    pub(super) fn arrive_at(&mut self, l: [f32; 3], g: [f32; 3]) {
        let y = self.ground_in(self.world.pack, l[0], l[2], l[1] + 4.0).unwrap_or(l[1]);
        self.arrive(([l[0], y, l[2]], g));
        // Landing in an event area isn't walking into it.
        let feet = self.player.loco.position();
        let w = &mut self.world;
        w.event_run.arrived(w.user_events.iter().map(|(&id, e)| (id, e)), feet);
    }

    /// The interaction chooser's talk to a character that a talk event names: one the user added (`talk ID`), or one
    /// of the world's own townsfolk by its name (`talk town NAME`), offered only while such an event can run so that
    /// the character's own talk is left alone otherwise. Within `TALK_REACH` and not behind the hero, the nearest
    /// offers "Talk", and Square sets its talk events off (the character turns to the hero). Returns whether one was
    /// offered (it claims the press).
    pub(super) fn edit_talk_step(&mut self) -> bool {
        // Not again while a conversation runs (between its lines, as their actions run), nor on a joiner in the host's
        // world (part 57: its player talks through the host's game).
        if self.talk_run.is_some() || (self.net_follow && !self.net_apart) {
            return false;
        }
        let pack = self.world.pack;
        let mut talk: std::collections::BTreeSet<u32> = self.world.user_events.values().filter_map(|e| if let Trigger::Talk(t) = e.trigger { Some(t) } else { None }).collect();
        // The characters the minigames want talked to (part 39).
        talk.extend(self.game_talkers());
        let mut town: Vec<(String, String)> = self
            .world
            .user_events
            .iter()
            .filter_map(|(&id, e)| match &e.trigger {
                Trigger::Town(n) if !n.trim().is_empty() && !self.world.event_run.spent(id, e) && self.event_ok(id, e) => Some((n.trim().to_lowercase(), n.clone())),
                _ => None,
            })
            .collect();
        // The conversations that can start now.
        for (_, t) in self.world.user_talks.iter().filter(|&(&id, t)| self.talk_ok(id, t)) {
            match &t.who {
                le::TalkWho::Added(c) => {
                    talk.insert(*c);
                }
                le::TalkWho::Town(n) if !n.trim().is_empty() => town.push((n.trim().to_lowercase(), n.clone())),
                le::TalkWho::Town(_) => {}
            }
        }
        if talk.is_empty() && town.is_empty() {
            return false;
        }
        let (hero, f) = (self.player.loco.position(), self.player.loco.facing);
        let reach = |p: [f32; 3]| {
            let (dx, dz) = (p[0] - hero[0], p[2] - hero[2]);
            let d = dx.hypot(dz);
            (d <= TALK_REACH && (p[1] - hero[1]).abs() <= TALK_REACH_UP && !(d > 0.75 && (dx * f[0] + dz * f[2]) / d < -0.2)).then_some(d)
        };
        let mut best: Option<(f32, Happening, u64)> = None;
        let mut added = std::collections::HashSet::new();
        for (&(p, id), st) in &self.added_here {
            let AddedState::Here(_, handle, _) = st else { continue };
            added.insert(*handle);
            if p != pack || !talk.contains(&id) {
                continue;
            }
            let Some(c) = self.characters.iter().find(|c| c.id == *handle && c.dying.is_none() && !c.inactive) else { continue };
            let Some(d) = reach(c.position) else { continue };
            if best.as_ref().is_none_or(|b| d < b.0) {
                best = Some((d, Happening::Talk(id), *handle));
            }
        }
        for c in &self.characters {
            if town.is_empty() || c.pack != pack || added.contains(&c.id) || c.dying.is_some() || c.inactive {
                continue;
            }
            let Some((_, name)) = town.iter().find(|t| t.0 == c.name.trim().to_lowercase()) else { continue };
            let Some(d) = reach(c.position) else { continue };
            if best.as_ref().is_none_or(|b| d < b.0) {
                best = Some((d, Happening::Town(name.clone()), c.id));
            }
        }
        let Some((_, happening, handle)) = best else { return false };
        self.talk_prompt = true;
        if self.square_now {
            self.square_now = false;
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      TALK {happening:?} on tick {} by player {}", self.ticks, self.stepping() + 1);
            }
            // The conversation the character has now, if any (the lowest id), and its talk events.
            let tree = self
                .world
                .user_talks
                .iter()
                .find(|&(&id, t)| {
                    self.talk_ok(id, t)
                        && match (&t.who, &happening) {
                            (le::TalkWho::Added(c), Happening::Talk(h)) => c == h,
                            (le::TalkWho::Town(n), Happening::Town(h)) => n.trim().eq_ignore_ascii_case(h.trim()),
                            _ => false,
                        }
                })
                .map(|(&id, _)| id);
            if let Some(id) = tree {
                self.start_talk(id, handle);
            }
            self.happened.push(happening);
            // The two turn to face each other.
            if let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) {
                let (dx, dz) = (hero[0] - c.position[0], hero[2] - c.position[2]);
                let d = dx.hypot(dz);
                if d > 1e-3 {
                    c.facing = [dx / d, 0.0, dz / d];
                    self.player.loco.facing = [-dx / d, 0.0, -dz / d];
                }
            }
        }
        true
    }

    /// Whether conversation `id` can start now: had no more than its `once` allows, its tests holding.
    fn talk_ok(&self, id: u32, t: &le::Talk) -> bool {
        let had = match t.once {
            Once::Always => false,
            Once::Visit => self.world.talks_had.contains(&id),
            Once::Ever => self.progress.ran.contains(&(self.edit_pack(), id)),
        };
        !had && !t.nodes.is_empty() && t.tests.iter().all(|x| self.test_holds(x))
    }

    /// Conversation `id` starts with character `partner`, at its first node.
    fn start_talk(&mut self, id: u32, partner: u64) {
        let Some(t) = self.world.user_talks.get(&id) else { return };
        let Some(&first) = t.nodes.keys().next() else { return };
        match t.once {
            Once::Always => {}
            Once::Visit => {
                self.world.talks_had.insert(id);
            }
            Once::Ever => {
                self.progress.ran.insert((self.edit_pack(), id));
            }
        }
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      TALK {id} starts on tick {}", self.ticks);
        }
        self.talk_run = Some(TalkRun { talk: id, node: first, partner: Some(partner), shown: false, pick: None, marks: Vec::new(), stick: 0, answer: None, by: self.coop_running.then_some(self.coop_seat) });
    }

    /// Each tick (`events_step`, before the actions): the conversation shows its node (its line, with the choices it
    /// asks, its gestures, and its actions queued to run once the line is read), reads the answer as the box closes,
    /// and goes on once the actions are done: to the next node, the one chosen, or the end.
    pub(super) fn level_talk_step(&mut self) {
        let Some(mut run) = self.talk_run.take() else { return };
        let Some(node) = self.world.user_talks.get(&run.talk).and_then(|t| t.nodes.get(&run.node)).cloned() else {
            self.choice_labels = None;
            return;
        };
        if !run.shown {
            run.shown = true;
            run.answer = None;
            run.pick = None;
            run.marks.clear();
            let partner = run.partner.and_then(|h| self.characters.iter().find(|c| c.id == h));
            let (name, colour) = match &node.speaker {
                le::Speaker::None => (Vec::new(), self.hero_colour),
                le::Speaker::Hero => (self.hero_name().to_vec(), self.hero_colour),
                le::Speaker::Named(n) => (box_bytes(n), partner.map_or(self.hero_colour, |c| c.colour)),
            };
            let text = box_bytes(&le::fill(&node.text, |n| self.text_value(n)));
            let asks = match &node.next {
                le::NodeNext::Ask(c) => c.clone(),
                _ => Vec::new(),
            };
            let (text, marks) = talk_box_text(text, &asks);
            if text.is_empty() && asks.is_empty() {
                // No line: its actions only.
            } else {
                self.message = None;
                self.speaker = (name, colour);
                if asks.len() == 2 {
                    // The game's own question (SPEC-0022 G7): the first choice on Circle, the second on Triangle.
                    self.textbox.open_choice(&text);
                    self.choice_labels = Some((box_bytes(&asks[0].0), box_bytes(&asks[1].0)));
                } else {
                    // Three or four: a list under the line, the pointer on the first (`talk_box_text`).
                    run.marks = marks;
                    if !asks.is_empty() {
                        run.pick = Some(0);
                    }
                    self.textbox.open(&text);
                }
                self.dialogue_open = true;
                self.talk_with = run.partner;
                if let Some(e) = node.emote {
                    self.textbox.emotes.push((neopets_sim::emote::PARTNER_BODY, e as i32));
                }
                if let Some(e) = node.hero_emote {
                    self.textbox.emotes.push((neopets_sim::emote::HERO_BODY, e as i32));
                }
            }
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      TALK {} node {} on tick {}: {:?}", run.talk, run.node, self.ticks, node.text);
            }
            self.event_queue.extend(le::closed(&node.actions));
            self.talk_run = Some(run);
            return;
        }
        if self.dialogue_open {
            self.talk_run = Some(run);
            return;
        }
        // The box closed: the answer (the list's pointer, or the question's: Circle the first).
        if run.answer.is_none() {
            run.answer = Some(match run.pick {
                Some(i) => i,
                None => usize::from(self.textbox.result != 1),
            });
            self.choice_labels = None;
            if matches!(node.next, le::NodeNext::Ask(_)) && crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      TALK {} node {} answered {:?} on tick {}", run.talk, run.node, run.answer, self.ticks);
            }
        }
        // On once its actions are done.
        if !self.event_queue.is_empty() || self.event_wait > 0 || self.event_walk.is_some() || self.event_anim.is_some() || self.edit_warp.is_some() || self.edit_go.is_some() {
            self.talk_run = Some(run);
            return;
        }
        let next = match &node.next {
            le::NodeNext::End => None,
            le::NodeNext::Then(m) => Some(*m),
            le::NodeNext::Ask(c) => run.answer.and_then(|i| c.get(i)).map(|x| x.1),
        };
        match next.filter(|&m| m != 0) {
            Some(m) => {
                run.node = m;
                run.shown = false;
                self.talk_run = Some(run);
            }
            None => {
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      TALK {} ends on tick {}", run.talk, self.ticks);
                }
            }
        }
    }

    /// While a conversation's list of choices is up: a new push of the stick up or down moves the pointer.
    pub(super) fn talk_pick_input(&mut self, forward: f32) {
        let Some(run) = self.talk_run.as_mut() else { return };
        let Some(i) = run.pick else { return };
        let push: i8 = if forward > 0.5 {
            1
        } else if forward < -0.5 {
            -1
        } else {
            0
        };
        let was = run.stick;
        run.stick = push;
        if push == 0 || push == was || run.marks.is_empty() {
            return;
        }
        let n = run.marks.len();
        let to = if push > 0 { (i + n - 1) % n } else { (i + 1) % n };
        if let (Some(&a), Some(&b)) = (run.marks.get(i), run.marks.get(to)) {
            if let Some(x) = self.textbox.text.get_mut(a) {
                *x = b' ';
            }
            if let Some(x) = self.textbox.text.get_mut(b) {
                *x = b'-';
            }
        }
        run.pick = Some(to);
    }

    /// The quest list for the screen: each quest's name, its step's text with the values put in, and whether done;
    /// in the order they were started. A quest made of steps shows its step's own words unless a `quest` action
    /// gave it some.
    pub fn quest_lines(&self) -> Vec<(String, String, bool)> {
        self.progress.quests.iter().map(|q| (q.name.clone(), self.quest_words(q), q.done)).collect()
    }

    /// An item's name as the journal gives it (`item_name`).
    fn item_words(&self, id: u32) -> String {
        item_name(&self.design, id)
    }

    /// A saved quest's words: the `quest` action's, else its step's (part 49), with the values put in.
    fn quest_words(&self, q: &le::Quest) -> String {
        let step = || self.quest_def(&q.name).and_then(|d| d.quest.steps.get(&q.step)).map(|s| s.text.clone());
        let text = if q.text.is_empty() { step().unwrap_or_default() } else { q.text.clone() };
        le::fill(&text, |n| self.text_value(n))
    }

    /// A user's quest made of steps by its name (part 49): this world's own first, else one of another world's level.
    pub(crate) fn quest_def(&self, name: &str) -> Option<&QuestDef> {
        self.world.user_quests.iter().find(|d| d.quest.name == name).or_else(|| self.quest_book.iter().find(|d| d.quest.name == name))
    }

    /// The quests made of steps of the other worlds' levels read again (part 49), and the map area of the world the
    /// hero is in kept for their markers; when a world is made current.
    pub(super) fn quest_book_read(&mut self) {
        let pack = self.edit_pack();
        // Part 124: the other worlds' ways out and names read again when they are next asked for.
        if let Ok(mut l) = self.world_links.lock() {
            l.clear();
        }
        if let Ok(mut n) = self.world_names.lock() {
            n.clear();
        }
        if let Some(m) = self.world.map_area {
            self.areas_seen.insert(pack, m);
        }
        self.quest_book = quest_book(pack);
    }

    /// The map area of the world the hero is in: its own (a disc world's, or the land's a user's world is built on),
    /// else the user's world's map page when it has a picture (part 51).
    fn area_here(&self) -> Option<i32> {
        self.world.map_area.or_else(|| self.world.user_map_rect.map(|_| crate::menus::USER_AREA))
    }

    /// Where step `step` of quest `d` shows on the map (area, x, z; parts 49 and 124): its marker's place on this
    /// world's map when it is a piece of this world; when it is another world's, the way there from here (the door,
    /// or the event or talk that goes, exits or warps, toward that world: `quest_span::way_toward`) on this world's map,
    /// and the world it leads to; else its place on that world's map, when the hero has been there this run (a disc
    /// world's land, whose map is the game's). None when it has no marker, or nothing of it is on a map.
    pub(crate) fn quest_marker(&self, d: &QuestDef, step: u32) -> Option<((i32, f32, f32), Option<u32>)> {
        let &(w, at) = d.markers.get(&step)?;
        let pack = self.edit_pack();
        if w == pack {
            return Some(((self.area_here()?, at[0], at[2]), None));
        }
        if let Some((id, next)) = self.way_toward(w) {
            let way = self.way_place(id);
            if let (Some(a), Some(p)) = (self.area_here(), way) {
                return Some(((a, p[0], p[2]), Some(next)));
            }
        }
        Some(((self.areas_seen.get(&w).copied()?, at[0], at[2]), None))
    }

    /// The piece of this world that leads toward world `to` (part 124), and the world it leads to: this world's doors,
    /// events and talks as play has them now; the other worlds' ways out read from their level files once each, until
    /// a world is entered again (`quest_book_read`; the journal asks each tick).
    pub(crate) fn way_toward(&self, to: u32) -> Option<(u32, u32)> {
        let mut first: Vec<(u32, u32)> = Vec::new();
        let mut take = |id: u32, a: &le::Action| match a {
            le::Action::Go { pack, .. } | le::Action::Exit { pack, .. } | le::Action::Warp { pack, .. } => first.push((id, *pack)),
            _ => {}
        };
        for (id, d) in &self.world.user_doors {
            take(*id, &d.to);
        }
        for (id, e) in &self.world.user_events {
            e.actions.iter().for_each(|a| take(*id, a));
        }
        for (id, t) in &self.world.user_talks {
            t.nodes.values().flat_map(|n| &n.actions).for_each(|a| take(*id, a));
        }
        first.sort_by_key(|x| x.0);
        let links = |w: u32| -> Option<Vec<u32>> {
            let mut known = self.world_links.lock().ok()?;
            known
                .entry(w)
                .or_insert_with(|| std::fs::read_to_string(crate::level_editor::path(w)).ok().map(|t| neopets_sim::quest_span::ways_out(&le::Edits::parse(&t).0).into_iter().map(|x| x.1).collect()))
                .clone()
        };
        neopets_sim::quest_span::way_toward(self.edit_pack(), to, &first, &links, 16)
    }

    /// A world's name as the journal gives it (part 124): its level's name, else "world N"; read once, until a world
    /// is entered again.
    fn world_name(&self, w: u32) -> String {
        match self.world_names.lock() {
            Ok(mut known) => known.entry(w).or_insert_with(|| world_name(w)).clone(),
            Err(_) => world_name(w),
        }
    }

    /// Where a piece of this world that leads away stands: a door's, an event's or a talk's place.
    fn way_place(&self, id: u32) -> Option<[f32; 3]> {
        let w = &self.world;
        w.user_doors.get(&id).map(|d| d.place.at).or_else(|| w.user_events.get(&id).map(|e| e.place.at)).or_else(|| w.user_talks.get(&id).map(|t| t.place.at))
    }

    /// A user's quest moved to step `to`, or on to its next (part 49): a quest not started starts, past its last step
    /// it is done, a done one is left alone by `next` (a number puts it back on that step). The steps it passes give
    /// their rewards, and finishing it the quest's. A quest no level gives steps goes on by one, and never ends so.
    fn quest_step(&mut self, name: &str, to: Option<u32>) {
        let def = self.quest_def(name).map(|d| d.quest.clone());
        let (now, was) = (self.progress.step(name), self.progress.quest(name));
        if was == le::QuestIs::Done && to.is_none() {
            return;
        }
        let target = match (to, &def) {
            (Some(n), _) => n,
            (None, Some(q)) => q.step_after(now).unwrap_or_else(|| q.done_step()),
            (None, None) => now + 1,
        };
        let end = def.as_ref().map(|q| q.done_step());
        let finish = end.is_some_and(|e| target >= e);
        let step = if finish { end.unwrap_or(target) } else { target };
        let from = if was == le::QuestIs::Done { step } else { now };
        let mut prizes = def.as_ref().map_or_else(Vec::new, |q| q.passed(from, step));
        if finish && was != le::QuestIs::Done {
            prizes.extend(def.as_ref().map_or(&[][..], |q| &q.rewards[..]).iter().copied());
        }
        let new = self.progress.set_step(name, step, finish);
        self.quest_banner = if finish && was != le::QuestIs::Done {
            Some((format!("Quest complete: {name}"), BANNER_TICKS))
        } else if new || was == le::QuestIs::Done {
            Some((format!("New quest: {name}"), BANNER_TICKS))
        } else if step != now {
            Some((format!("Quest updated: {name}"), BANNER_TICKS))
        } else {
            self.quest_banner.take()
        };
        self.quest_prizes(name, from, step, &prizes);
    }

    /// A quest's step change written to the test log (and NEOPETS_TRACE_EVENTS), and its prizes given as the `money`,
    /// `give` and `flag` actions give them.
    fn quest_prizes(&mut self, name: &str, from: u32, to: u32, prizes: &[le::Prize]) {
        let done = self.progress.quest(name) == le::QuestIs::Done;
        let words: Vec<String> = prizes.iter().map(|p| le::prizes_text(std::slice::from_ref(p)).trim_start().trim_start_matches("reward ").to_string()).collect();
        let line = format!("quest \"{name}\" step {from} to {to}{}{}", if done { " (done)" } else { "" }, if words.is_empty() { String::new() } else { format!(", given {}", words.join(", ")) });
        self.test_note(format!("  {line}"));
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      QUEST {line} on tick {}", self.ticks);
        }
        for p in prizes {
            match *p {
                le::Prize::Money(n) => self.event_action(Do::Money(i32::try_from(n).unwrap_or(i32::MAX))),
                le::Prize::Item { id, n } => self.event_action(Do::Give { item: id, n }),
                le::Prize::Flag(f) => self.event_action(Do::Flag { flag: f, on: true }),
            }
        }
    }

    /// The user's quests as the journal lists them (part 49; SPEC-0035 section 14.3's rows, this build's own
    /// quests): in the order they were started, each with its name, its words (the quest's line about it, the step
    /// and how far along it is, the rewards to come; "Done" and the quest's rewards once done), whether it is a side
    /// quest, and its step's marker on the map (area, x, z) while it is under way.
    pub fn journal_quests(&self) -> Vec<crate::menus::UserQuestRow> {
        let item = |id: u32| self.item_words(id);
        let fill = |t: &str| le::fill(t, |n| self.text_value(n));
        self.progress
            .quests
            .iter()
            .map(|q| {
                let def = self.quest_def(&q.name);
                let mut lines = journal_lines(def.map(|d| &d.quest), q.done, q.step, self.quest_words(q), &fill, &item);
                let found = def.filter(|_| !q.done).and_then(|d| self.quest_marker(d, q.step));
                // Part 124: a step done in another world says where, and the way there when the map shows it.
                if let Some(d) = def.filter(|_| !q.done) {
                    let w = d.quest.steps.get(&q.step).map_or(d.pack, |s| s.world.unwrap_or(d.pack));
                    if w != self.edit_pack() {
                        let name = |w: u32| d.names.get(&w).cloned().unwrap_or_else(|| self.world_name(w));
                        let at = lines.iter().position(|l| l.starts_with("Step ")).map_or(lines.len(), |i| i + 1);
                        lines.insert(at, match found.and_then(|f| f.1) {
                            Some(next) if next != w => format!("In {} (on the way: {})", name(w), self.world_name(next)),
                            _ => format!("In {}", name(w)),
                        });
                    }
                }
                let marker = found.map(|f| f.0);
                crate::menus::UserQuestRow { name: q.name.clone(), objective: lines.join("\n"), done: q.done, side: def.is_some_and(|d| d.quest.side), marker }
            })
            .collect()
    }

    /// Each tick: the added characters given a walking path (`Added::walks`), other than enemies (which patrol it by
    /// their own state, `added_loaded`), walk along it as a script walk does, from the sample nearest them, on to its
    /// end and back (a loop: round). The next sample is taken before the walk arrives, so the walk clip runs on. They
    /// stand while a text box is open, and a townsfolk stops for the hero in front of it as on a script walk.
    pub(super) fn path_walk_step(&mut self) {
        let pack = self.world.pack;
        // The added enemies: a changed path makes the patrol again; given a path or losing it, the enemy is brought
        // in again (its patrol state is chosen when it is bound), by `sync_added` next tick.
        self.enemy_paths.retain(|h, _| self.characters.iter().any(|c| c.id == *h));
        let enemies: Vec<((u32, u32), u64, Option<le::Path>)> = self
            .added_here
            .iter()
            .filter_map(|(&(p, id), st)| match st {
                AddedState::Here(_, handle, _) if p == pack && self.enemy_paths.contains_key(handle) => {
                    let now = self.world.added.get(&id).and_then(|a| self.world.user_paths.get(&a.walks?)).cloned();
                    Some(((p, id), *handle, now))
                }
                _ => None,
            })
            .collect();
        for (key, handle, now) in enemies {
            let was = &self.enemy_paths[&handle];
            if *was == now {
                continue;
            }
            let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { continue };
            if c.dying.is_some() {
                continue;
            }
            match (was.is_some(), now.as_ref().and_then(|p| patrol_on(p, c.position))) {
                (true, Some(patrol)) => {
                    if let Some(e) = c.enemy.as_mut() {
                        e.patrol = Some(patrol);
                    }
                    self.enemy_paths.insert(handle, now);
                }
                (false, None) => {
                    self.enemy_paths.insert(handle, now);
                }
                _ => {
                    self.characters.retain(|c| c.id != handle);
                    self.enemy_paths.remove(&handle);
                    self.added_here.remove(&key);
                }
            }
        }
        let walking: Vec<(u64, u32)> = self
            .added_here
            .iter()
            .filter_map(|(&(p, id), st)| match st {
                AddedState::Here(_, handle, _) if p == pack => Some((*handle, self.world.added.get(&id)?.walks?)),
                _ => None,
            })
            .collect();
        self.path_walkers.retain(|h, _| walking.iter().any(|w| w.0 == *h));
        let stand = self.dialogue_open || self.job.is_some();
        for (handle, pid) in walking {
            let Some(path) = self.world.user_paths.get(&pid) else {
                self.path_walkers.remove(&handle);
                continue;
            };
            // One an event walked or placed stands where it was sent for the rest of the visit.
            if self.cut_walkers.contains(&handle) {
                continue;
            }
            let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { continue };
            if c.enemy.is_some() || c.dying.is_some() || c.inactive {
                continue;
            }
            // A new walk when the path was changed (the editor) or there was none.
            if self.path_walkers.get(&handle).is_none_or(|(was, _)| was != path) {
                match le::PathWalker::new(path, c.position) {
                    Some(w) => {
                        self.path_walkers.insert(handle, (path.clone(), w));
                    }
                    None => continue,
                }
            }
            let Some((_, walk)) = self.path_walkers.get_mut(&handle) else { continue };
            if stand {
                if c.script_walk.take().is_some() {
                    c.anim.play(c.idle);
                }
                continue;
            }
            let near = |t: [f32; 3]| (t[0] - c.position[0]).hypot(t[2] - c.position[2]) < 1.2;
            // A few samples at most a tick (a walker placed far off the route catches up a sample at a time).
            for _ in 0..4 {
                if !near(walk.target()) {
                    break;
                }
                walk.advance();
            }
            c.held = true;
            c.script_walk = Some((walk.target(), None, 0.3));
        }
    }

    /// The "New quest" or "Quest complete" note while it lasts.
    pub fn quest_banner_text(&self) -> Option<&str> {
        self.quest_banner.as_ref().filter(|(_, left)| *left > 0).map(|(t, _)| t.as_str())
    }

    /// Go to one of the user's own worlds (a flat world of its own, `enter_flat`), keeping the game (story flags,
    /// items, Neopoints, quests): at entry point `point` when there is one, else at its start.
    pub fn enter_user_world(&mut self, pack: u32, point: Option<u32>) {
        // Part 104: out of an interior at the door he came in by.
        let next = self.arrive_next_take();
        // One built on a disc world's land (`base PACK`): main.rs loads that land (`LandTrip`), then `enter_land`.
        if let Some(base) = crate::level_editor::stored(pack).level.as_ref().and_then(|l| l.base) {
            let at = next.map(|(p, f)| (p, neopets_sim::level_house::yaw_of(f)));
            self.land_trip = Some(LandTrip { user: pack, base, point, at });
            return;
        }
        // Part 104: a walk across a joined edge keeps his movement and camera.
        let crossing = self.crossing_take();
        // A door's fade-in, started as the trip went (`door_trip_step`), goes on in the new world (part 51: the game's
        // fades for the ways between the user's worlds); a house trip's dark stays until its fade-in (part 104).
        let fade = self.fade;
        self.enter_flat(pack);
        if fade.step < 0.0 || self.house_trip_running() {
            self.fade = fade;
        }
        if let Some((edge, loco, camera)) = crossing {
            self.cross_arrive(edge, loco, camera);
        } else if let Some((at, f)) = next {
            self.arrive_at(at, f);
        } else if let Some(p) = point {
            self.arrive_point(p);
        }
    }

    /// The current disc world's characters and placed items as pieces of one of the user's worlds built on its land
    /// (`base PACK`, docs/EDITOR-ROADMAP.md part 26): each character the game has put here and shown (its region
    /// record, where it stands and its facing, acting as the game placed it: `own`) and each item lying here for good
    /// (not a shop's). Its save points, breakables and chests, and the land itself, come with the land. Part 59: each
    /// of its upright doors as a door piece that is the land's own door (`land N`: its rectangle, its prompt, and where
    /// it goes by the game's rule), and each of its entry records as a point named "Entry N" (where the game puts the
    /// hero arriving at that entry). Part 60: its shops (SPEC-0050 section 8: a shop's stock is the items for sale
    /// placed in the world): each item the game has put out for sale, at the price it asks now, and a shop piece
    /// round each group of them (items within 10 of each other), its keeper the nearest character brought in within
    /// 10 of the group's box. With the names the pieces get.
    pub fn import_pieces(&self) -> Vec<(le::Piece, Option<String>)> {
        let pack = self.world.pack;
        let mut out = Vec::new();
        let yaw = |f: [f32; 3]| wrap_yaw(f[0].atan2(f[2]).to_degrees());
        for c in self.characters.iter().filter(|c| c.pack == pack && c.dying.is_none() && !c.inactive && !c.deactivated) {
            let region = match c.slot {
                super::EMBEDDED_SLOT | super::REBIND_SLOT => Some(pack),
                s if s < super::GLADE_SLOT => self.slot_regions.get(&(pack, s)).copied(),
                _ => None,
            };
            let (Some(region), Ok(ordinal)) = (region, u32::try_from(c.ordinal)) else { continue };
            let place = le::Place { at: c.position, turn: [yaw(c.facing), 0.0, 0.0], size: [1.0; 3] };
            out.push((le::Piece::Added(le::Added { thing: le::Thing::Character { region, ordinal }, place, hidden: false, walks: None, emerge: None, solid: le::Collide::Own, own: true, stay: None, fight: Default::default(), sale: None }), None));
        }
        if let Some(pool) = self.pools.get(&pack) {
            for it in pool.slots.iter().flatten().filter(|i| i.lifetime.is_infinite() && i.price == 0 && !i.reserved) {
                let place = le::Place { at: it.position, turn: [yaw(it.direction), 0.0, 0.0], size: [1.0; 3] };
                out.push((le::Piece::Added(le::Added { thing: le::Thing::Item { id: u32::from(it.id) }, place, hidden: false, walks: None, emerge: None, solid: le::Collide::Own, own: false, stay: None, fight: Default::default(), sale: None }), None));
            }
            // Part 60: the items for sale (flag byte 1, SPEC-0050 section 8), as the game has put them out now.
            let sale: Vec<_> = pool.slots.iter().flatten().filter(|i| i.flag == 1 && !i.reserved).collect();
            let characters: Vec<(u32, [f32; 3])> = out.iter().enumerate().filter_map(|(k, (p, _))| match p {
                le::Piece::Added(a) if matches!(a.thing, le::Thing::Character { .. }) => Some((k as u32 + 1, a.place.at)),
                _ => None,
            }).collect();
            for group in shop_groups(&sale.iter().map(|i| i.position).collect::<Vec<_>>()) {
                let at: Vec<[f32; 3]> = group.iter().map(|&k| sale[k].position).collect();
                for &k in &group {
                    let it = sale[k];
                    let place = le::Place { at: it.position, turn: [yaw(it.direction), 0.0, 0.0], size: [1.0; 3] };
                    let price = if it.price == neopets_sim::shop::EXORBITANT { le::SALE_NEVER } else { it.price.clamp(le::SALE_PRICES.0, le::SALE_PRICES.1) };
                    let sale = Some(le::Sale { price, stock: None });
                    out.push((le::Piece::Added(le::Added { thing: le::Thing::Item { id: u32::from(it.id) }, place, hidden: false, walks: None, emerge: None, solid: le::Collide::Own, own: false, stay: None, fight: Default::default(), sale }), None));
                }
                let (place, middle) = shop_box(&at);
                // Across the ground from the box's edge.
                let off = |p: [f32; 3]| ((p[0] - middle[0]).abs() - place.size[0] * 0.5).max(0.0).hypot(((p[2] - middle[2]).abs() - place.size[2] * 0.5).max(0.0));
                let keeper = characters.iter().map(|&(id, p)| (id, off(p))).filter(|&(_, d)| d < 10.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id);
                let shop = le::Shop { place, times: 1.0, keeper, off: false };
                out.push((le::Piece::Shop(shop), Some(format!("Shop {}", out.iter().filter(|(p, _)| matches!(p, le::Piece::Shop(_))).count() + 1))));
            }
        }
        let mut doors = Vec::new();
        for (n, pl) in self.world.planes.iter().enumerate() {
            if let Some(place) = plane_place(pl) {
                doors.push((place.at, place.turn[0]));
                let context = if self.world.scripted_doors { neopets_sim::level::teleport_context(pack, n) } else { None };
                let door = le::Door { place, to: Do::LandDoor { door: n as u32 }, exit: context == Some(26), touch: context == Some(0) };
                out.push((le::Piece::Door(door), None));
            }
        }
        // Entry 0 (where the game starts the hero here) and the entries standing just outside a door facing out of it
        // (where it puts him arriving there); a world's other entry records are its script's spots (the catalogue lists
        // them all).
        let at_door = |at: [f32; 3], f: [f32; 3]| {
            doors.iter().any(|&(d, turn): &([f32; 3], f32)| {
                let (s, c) = turn.to_radians().sin_cos();
                let (dx, dz) = (at[0] - d[0], at[2] - d[2]);
                let off = ((yaw(f) - turn + 540.0) % 360.0 - 180.0).abs();
                dx.hypot(dz) < 7.0 && dx * s + dz * c > 0.0 && off < 10.0
            })
        };
        for (k, &(at, f)) in self.world.entries.iter().enumerate().filter(|&(k, &(at, f))| k == 0 || at_door(at, f)) {
            let place = le::Place { at, turn: [yaw(f), 0.0, 0.0], size: [1.0; 3] };
            out.push((le::Piece::Point(le::Point { place, sound: None }), Some(format!("Entry {k}"))));
        }
        out
    }

    /// Part 102: what an editable copy of the current disc world brings in as pieces (`--level-copy --import`): of
    /// `import_pieces`, the characters standing here that the world's script knows (its entity table has them), each
    /// with `own`, so that it stands in for the land's own of its record (which then isn't brought in) and the land's
    /// script drives it and talks through it by its entity, and the entry points. The items, the shops and the doors
    /// aren't: the land's script and the land bring them as the game does (a piece of them would be there twice).
    pub fn copy_pieces(&self) -> Vec<(le::Piece, Option<String>)> {
        let mut pieces: Vec<(le::Piece, Option<String>)> = self
            .import_pieces()
            .into_iter()
            .filter(|(p, _)| match p {
                le::Piece::Added(a) => matches!(a.thing, le::Thing::Character { region, ordinal } if self.world.script_knows(region, ordinal)),
                le::Piece::Point(_) => true,
                _ => false,
            })
            .collect();
        // One piece for each of the land's characters (a record bound twice, a rebind, comes once).
        let mut seen = std::collections::BTreeSet::new();
        pieces.retain(|(p, _)| match p {
            le::Piece::Added(le::Added { thing: le::Thing::Character { region, ordinal }, .. }) => seen.insert((*region, *ordinal)),
            _ => true,
        });
        pieces
    }

    /// The added pieces of the current world by state (the script's `characters`): wanted, waiting for their region,
    /// here, gone.
    pub fn added_states(&self) -> String {
        let pack = self.world.pack;
        let (mut waiting, mut here, mut gone) = (0, 0, 0);
        for (_, s) in self.added_here.iter().filter(|(k, _)| k.0 == pack) {
            match s {
                AddedState::Waiting(..) => waiting += 1,
                AddedState::Here(..) => here += 1,
                _ => gone += 1,
            }
        }
        format!("{} added, {waiting} waiting, {here} here, {gone} gone, tick {}", self.world.added.len(), self.ticks)
    }

    /// Every character of the current world that stands shown (the script's `characters`): its name, where it stands,
    /// and whether the user added it.
    pub fn characters_here(&self) -> Vec<(String, [f32; 3], bool)> {
        let pack = self.world.pack;
        let added: std::collections::BTreeSet<u64> = self.added_here.iter().filter(|(k, _)| k.0 == pack).filter_map(|(_, s)| if let AddedState::Here(_, h, _) = s { Some(*h) } else { None }).collect();
        self.characters.iter().filter(|c| c.pack == pack && c.dying.is_none() && !c.inactive).map(|c| (c.name.clone(), c.position, added.contains(&c.id))).collect()
    }

    /// The user's world `user` put on the land this world was loaded as (`Play::load_land`): its file's pieces and
    /// events, its start (else the land's own entry record 0) and music, then the hero at a point of it, at a saved
    /// place, or at its start. Nothing of the land's own is left running: no characters, threads or queued events.
    pub fn enter_land(&mut self, user: u32, point: Option<u32>, at: Option<([f32; 3], f32)>) {
        let edits = crate::level_editor::stored(user);
        self.world.land_of = Some(user);
        self.world.apply_edits(&edits);
        self.quest_book_read();
        // Part 102: a world that keeps the land's script keeps the land's entry records, which the script names (it
        // moves the hero and its characters to them); its start is where the hero arrives.
        let scripted = self.world.land_script;
        if let Some(start) = edits.start.filter(|_| !scripted) {
            let f = start.axes()[2];
            self.world.entries.insert(0, (start.at, [f[0], 0.0, f[2]]));
            self.world.entries.truncate(1);
        }
        if let Some(key) = edits.level.as_ref().and_then(|l| l.music) {
            self.world.music = Some((key, 0));
        }
        // The land's own threads and characters, which its Init started and brought, stay when it keeps its script.
        if !scripted {
            self.threads.clear();
            self.characters.clear();
        }
        self.added_here.clear();
        self.pet_away.clear();
        self.pet_back.clear();
        self.event_queue.clear();
        self.event_lanes.clear();
        self.event_wait = 0;
        self.event_hero = 0;
        match (point, at) {
            (_, Some((p, yaw))) => {
                let r = yaw.to_radians();
                self.arrive_at(p, [r.sin(), 0.0, r.cos()]);
            }
            (Some(p), None) if self.arrive_point(p) => {}
            _ => match edits.start.filter(|_| scripted) {
                Some(start) => {
                    let f = start.axes()[2];
                    self.arrive_at(start.at, [f[0], 0.0, f[2]]);
                }
                None => self.arrive_entry(0),
            },
        }
    }

    /// Where the hero is, when it's one of the user's worlds (kept with a save, which names only the disc's worlds).
    pub fn user_world_place(&self) -> Option<(u32, [f32; 3], f32)> {
        let pack = self.edit_pack();
        if !is_user_world(pack) {
            return None;
        }
        let (p, f) = (self.player.loco.position(), self.player.loco.facing);
        Some((pack, p, f[0].atan2(f[2]).to_degrees()))
    }

    /// A loaded game that was saved in one of the user's worlds goes back there, to the saved place. `welcome`: the
    /// game is an online joiner's welcome (the host's game as it is now), which stays inside one of the user's
    /// interiors where the host is (the multiplayer sweep, 2026-12-16: put back outside, the joiner's world differed
    /// from the host's and it asked for a welcome again every few seconds, never coming in; NEOPETS_NET_HOUSES=0 is
    /// the old rule).
    pub fn return_to_user_world(&mut self, welcome: bool) {
        let Some((pack, at, yaw)) = self.progress.world else { return };
        if !is_user_world(pack) || (pack != super::race::RACE_WORLD && !crate::level_editor::has_level(pack)) {
            return;
        }
        let stay = welcome && !crate::envs::var("NEOPETS_NET_HOUSES").is_ok_and(|v| v.trim() == "0");
        // Part 104: saved in one of the user's interiors, back outside the door he came in by.
        if !stay && self.return_outside(pack) {
            return;
        }
        if let Some(base) = crate::level_editor::stored(pack).level.as_ref().and_then(|l| l.base) {
            self.land_trip = Some(LandTrip { user: pack, base, point: None, at: Some((at, yaw)) });
            return;
        }
        self.enter_flat(pack);
        let r = yaw.to_radians();
        self.arrive_at(at, [r.sin(), 0.0, r.cos()]);
    }
}

/// An enemy's patrol along a walking path (its own state 6), from where it is: round a loop from the sample nearest
/// it, else to the end and back from the end nearer it; no pause at the points and no random stops.
pub(super) fn patrol_on(path: &le::Path, from: [f32; 3]) -> Option<neopets_sim::npc::Patrol> {
    let walk = le::PathWalker::new(path, from)?;
    let mut points = walk.route.clone();
    if path.closed {
        points.rotate_left(walk.index);
    } else if walk.index > points.len() / 2 {
        points.reverse();
    }
    Some(neopets_sim::npc::Patrol::new(points, [0, u32::from(!path.closed), 0, 0, 0, 0, 0, 0]))
}

/// How long a placed door's screen stays dark before the trip (the game's door replacement: a 6-frame fade-out, then
/// about 7 passes of its 0.1 s wait) and how long it takes to fade in after (5 frames).
const DOOR_FADE_OUT: u32 = 6;
const DOOR_DARK_TICKS: u32 = 7;
const DOOR_FADE_IN: u32 = 5;

/// A trip to another world of the disc (SPEC-0026 exterior replacement load): the fade-out's frames, and the passes
/// from the request to the load (its 0.1 s timer, about the 7th accumulation).
const LOAD_FADE_OUT: u32 = 6;
const LOAD_GATE: u32 = 7;

/// A conversation of the level's under way (`le::Talk`, docs/EDITOR-ROADMAP.md part 27; this build's own).
#[derive(Clone, Debug, PartialEq)]
pub struct TalkRun {
    pub talk: u32,
    pub node: u32,
    /// The character talked to (its emotes, its colour for a named speaker).
    pub partner: Option<u64>,
    /// The node's box is up, or was (its answer is read as it closes, before its actions run).
    pub shown: bool,
    /// A list of three or four choices: the one pointed at, where each one's pointer sits in the box's text, and the
    /// stick's last push (-1, 0 or 1; the pointer moves on a new push).
    pub pick: Option<usize>,
    pub marks: Vec<usize>,
    pub stick: i8,
    /// The choice made, by its place in the node's list.
    pub answer: Option<usize>,
    /// The player who started it (None player 1, Some(i) `others[i]`), for the Talk boxes option (`Play::own_talk`).
    pub by: Option<usize>,
}

/// An angle in degrees put in -180 to 180, rounded to a tenth.
/// Whether feet at `feet` are at a user's chest (`user_chest_step`): in its disc chest's trigger sphere moved with it,
/// or, with none, within 4 across of its first object.
fn user_chest_reach(src: &ChestSource, c: &le::Chest, feet: [f32; 3]) -> bool {
    let frame = src.frame(&c.place);
    let at = |p: [f32; 3]| frame.transform_point3(p.into()).to_array();
    let scale = c.place.size.iter().copied().fold(0.0f32, f32::max).max(0.01);
    match src.sphere {
        Some((centre, radius)) => neopets_sim::trigger::Volume { kind: 1, flags: 8, mask: 0xFFFF, index: 0, surface: 0, shape: neopets_sim::trigger::Shape::Sphere { centre: at(centre), radius: radius * scale } }.touches(feet),
        None => {
            let o = at(src.objects.first().map_or([0.0; 3], |(_, m)| [m[12], m[13], m[14]]));
            (o[0] - feet[0]).hypot(o[2] - feet[2]) < 4.0
        }
    }
}

fn wrap_yaw(d: f32) -> f32 {
    let d = (d + 180.0).rem_euclid(360.0) - 180.0;
    (d * 10.0).round() / 10.0
}

/// A trip into one of the user's worlds built on a disc world's land (`base PACK`): main.rs loads the land with
/// `Play::load_land` and calls `enter_land` (an entry point, or a saved place and facing).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandTrip {
    pub user: u32,
    pub base: u32,
    pub point: Option<u32>,
    pub at: Option<([f32; 3], f32)>,
}

/// A trip to another world of the disc under way (`Play::start_load_trip`): the world, the action that goes there
/// (a `warp` or a `go`), the passes since the request and whether its load has started.
#[derive(Clone, Debug)]
pub struct LoadTrip {
    pub pack: u32,
    pub to: le::Action,
    pub passes: u32,
    pub loading: bool,
}

/// The level editor's lamps, haze zones, light zones and falls in a world (docs/LEVEL-EDITOR.md; this build's own
/// pieces), each with its id, in id order; a lamp's `off` is whether it is off now (events turn it).
#[derive(Clone, Debug, Default)]
pub struct UserLooks {
    pub lamps: Vec<(u32, le::Lamp)>,
    pub zones: Vec<(u32, le::HazeZone)>,
    pub falls: Vec<(u32, le::Fall)>,
    pub light_zones: Vec<(u32, le::LightZone)>,
    /// The light zone the hero takes his lights from now (`Play::light_step`; the script's `lights`).
    pub hero_zone: Option<u32>,
}

impl UserLooks {
    pub fn of(edits: &le::Edits) -> Self {
        let mut out = UserLooks::default();
        for (&id, p) in &edits.pieces {
            match p {
                le::Piece::Lamp(l) => out.lamps.push((id, *l)),
                le::Piece::HazeZone(z) => out.zones.push((id, *z)),
                le::Piece::LightZone(z) => out.light_zones.push((id, *z)),
                le::Piece::Fall(f) => out.falls.push((id, *f)),
                _ => {}
            }
        }
        out
    }

    /// The lamps that are on as one light-set record with no gate, walked for each character as the world's own
    /// ungated records are (SPEC-0046 Character lights, step 4: their type-3 entries); None with none on.
    pub fn lamp_record(&self) -> Option<neopets_sim::charlight::Record> {
        let b: Vec<neopets_sim::charlight::Entry> = self.lamps.iter().filter(|(_, l)| !l.off).map(|(_, l)| l.entry()).collect();
        (!b.is_empty()).then(|| neopets_sim::charlight::Record { gate: false, a: Vec::new(), b, c: Vec::new() })
    }

    /// The light zones without their ids, in id order.
    pub fn light_zone_list(&self) -> Vec<le::LightZone> {
        self.light_zones.iter().map(|(_, z)| *z).collect()
    }
}

/// A disc world's looks a user's world or an event can take, read by `added_view::sync_chests`: its character light
/// sets and its whole-world haze (its first zone with no outline and no gate).
pub struct WorldLook {
    pub lights: Vec<neopets_sim::charlight::Record>,
    pub haze: Option<neopets_sim::atmosphere::Zone>,
}

/// A disc zone's haze as a file writes one (the colours' bytes, the strengths out of 128, the depth).
pub(crate) fn zone_haze(a: [f32; 4], b: [f32; 4], depth: f32) -> le::Haze {
    let byte = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    let strength = |v: f32| (v.round() / 128.0).clamp(0.0, 1.0);
    le::Haze::Own { colour: [byte(a[0]), byte(a[1]), byte(a[2])], strength: strength(a[3]), depth: depth.max(0.0), tint: [byte(b[0]), byte(b[1]), byte(b[2])], tint_strength: strength(b[3]) }
}

/// A file's own haze as the game's whole-world zone: vector A the depth haze's colour and weight (out of 128), vector
/// B the tint's, no outline and no gate.
fn haze_zone(colour: [u8; 3], strength: f32, depth: f32, tint: [u8; 3], tint_strength: f32) -> neopets_sim::atmosphere::Zone {
    let v = |c: [u8; 3], s: f32| [f32::from(c[0]), f32::from(c[1]), f32::from(c[2]), (s * 128.0).round()];
    neopets_sim::atmosphere::Zone { a: v(colour, strength), b: v(tint, tint_strength), depth, key: 0, centre: [0.0; 3], radius: 0.0, points: Vec::new(), closed: false }
}

/// A disc world's water look for the user's water: its water surface's picture, tint (the PS2's colour with 128 as
/// 1), scroll (UV mode 2 speeds), picture repeats per unit, and whether it adds (an additive blend) or blends.
#[derive(Clone, Debug)]
pub struct WaterLook {
    pub texture: neopets_data::model::ModelTexture,
    pub colour: [f32; 4],
    pub scroll: Option<[f32; 2]>,
    pub per_unit: f32,
    pub additive: bool,
}

/// A timer a `timer` action started: its name, the ticks left, and the ticks it starts again from (`repeat`).
#[derive(Clone, Debug)]
pub struct UserTimer {
    pub name: String,
    pub left: u32,
    pub every: Option<u32>,
}

/// A model an event moves (`move`): from where it was to where it goes, `tick` of `ticks` along.
#[derive(Clone, Copy, Debug)]
pub struct AddedMove {
    pub id: u32,
    pub from: le::Place,
    pub to: le::Place,
    pub tick: u32,
    pub ticks: u32,
}

/// The respawn index a level's deadly hazard gives the game's deadly-ground death (part 34): no disc ground entry
/// carries it, and the respawn reads the World's `user_respawn` for it.
pub(super) const USER_RESPAWN: u8 = 0xFE;

/// A `meanwhile` block running on its own (part 35): its actions and what it waits for, as the main actions'.
#[derive(Default)]
pub(super) struct EventLane {
    queue: std::collections::VecDeque<le::Action>,
    /// Whose hero its hero actions act on (`Play::event_hero`).
    hero: usize,
    wait: u32,
    walk: Option<(u64, u32)>,
    anim: Option<(u64, u32, u32)>,
}

impl EventLane {
    fn done(&self) -> bool {
        self.queue.is_empty() && self.wait == 0 && self.walk.is_none() && self.anim.is_none()
    }
}

impl Play {
    /// The level's hazards (docs/EDITOR-ROADMAP.md part 34), a tick of the visit: each one's run on the hero's feet
    /// (SPEC-0057 Behavior 1A), its model carried by its swing and shown while it works. Runs while the hero is down
    /// too (a kill's move comes a second after it). The first tick also takes the start pose (where he arrived).
    pub(super) fn hazards_step(&mut self) {
        if self.world.user_start.is_none() {
            self.world.user_start = Some((self.player.loco.position(), self.player.loco.facing));
        }
        if self.world.user_hazards.is_empty() {
            return;
        }
        let tick = self.world.hazard_tick;
        self.world.hazard_tick += 1;
        let feet = self.player.loco.position();
        let hazards: Vec<(u32, le::Hazard)> = self.world.user_hazards.iter().map(|(&id, h)| (id, *h)).collect();
        for (id, h) in hazards {
            let on = !self.world.hazards_off.contains(&id) && h.working(tick);
            if let Some(m) = h.model {
                if let Some(rest) = self.world.hazard_models.get(&m).copied() {
                    if let Some(a) = self.world.added.get_mut(&m) {
                        a.place = h.swung(&rest, tick);
                        a.hidden = !on;
                    }
                }
            }
            let inside = h.contains(tick, feet);
            let mut run = self.world.hazard_runs.remove(&id).unwrap_or_default();
            let hit = run.step(&h, tick, inside, on);
            self.world.hazard_runs.insert(id, run);
            // Online (part 57), a joiner's view of the host's hero isn't hurt here: the host's game hurts it.
            if let Some(hit) = hit.filter(|_| !(self.net_follow && !self.net_apart)) {
                self.hazard_hit(id, &h, tick, hit);
            }
        }
    }

    /// The level's hazards (part 34) for another player (co-op and online; docs/MULTIPLAYER.md), swapped in as `player`
    /// for its co-op step: each hazard's visit runs on that player's own records (`Player::hazard_runs`), a hit hurts
    /// it (at 0 it goes down, as a player but player 1 does) and gives its status, and a kill or a move (`kill POINT`,
    /// `drop`) returns true: it is put beside player 1 with the respawn penalty, as on deadly ground (one player's fall
    /// is not the game's death). Before, only player 1 was hurt (found by the multiplayer sweep, 2026-12-15).
    pub(super) fn other_hazards_step(&mut self) -> bool {
        if self.world.user_hazards.is_empty() || (self.net_follow && !self.net_apart) {
            return false;
        }
        // The visit tick of this tick's `hazards_step`.
        let tick = self.world.hazard_tick.saturating_sub(1);
        let feet = self.player.loco.position();
        let hazards: Vec<(u32, le::Hazard)> = self.world.user_hazards.iter().map(|(&id, h)| (id, *h)).collect();
        self.player.hazard_runs.retain(|id, _| hazards.iter().any(|(h, _)| h == id));
        let mut back = false;
        for (id, h) in hazards {
            let on = !self.world.hazards_off.contains(&id) && h.working(tick);
            let inside = h.contains(tick, feet);
            let mut run = self.player.hazard_runs.remove(&id).unwrap_or_default();
            let hit = run.step(&h, tick, inside, on);
            self.player.hazard_runs.insert(id, run);
            let Some(hit) = hit else { continue };
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      HAZARD {id} on tick {} (visit tick {tick}) for another player: {hit:?}, hp {}", self.ticks, self.player.hero_hp);
            }
            if hit.hurt > 0 {
                let mid = h.swung(&h.place, tick).point([0.0, h.place.size[1] * 0.5, 0.0]);
                let away = self.away_from(mid);
                self.hero_hit(hit.hurt as f32, hit.knock, false, away, format!("hazard {id}"));
            }
            if let Some((code, seconds)) = hit.status {
                self.hero_status(code as i32, seconds);
            }
            back |= hit.kill || hit.moved.is_some() || hit.drop.is_some();
        }
        back && self.player.down.is_none()
    }

    /// What a hazard's run does to the hero.
    fn hazard_hit(&mut self, id: u32, h: &le::Hazard, tick: u64, hit: le::HazardHit) {
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      HAZARD {id} on tick {} (visit tick {tick}): {hit:?}, hp {}", self.ticks, self.player.hero_hp);
        }
        // `kill POINT`'s move (module 1091's kill branch): standing at the point, control back, his health as it was.
        if let Some(p) = hit.moved {
            if self.arrive_point(p) {
                self.stand_up();
            }
            return;
        }
        if hit.hurt > 0 {
            // Pushed away from its middle (on the level), or back from the way he faces when he stands on it.
            let mid = h.swung(&h.place, tick).point([0.0, h.place.size[1] * 0.5, 0.0]);
            let away = self.away_from(mid);
            self.hero_hit(hit.hurt as f32, hit.knock, false, away, format!("hazard {id}"));
        }
        if let Some((code, seconds)) = hit.status {
            self.hero_status(code as i32, seconds);
        }
        if hit.kill && self.player.loco.state != hero_states::DEAD {
            self.default_death();
        }
        if let Some(p) = hit.drop {
            self.drop_hero(p);
        }
    }

    /// A hero who is down stood up where he is now, his death undone (its game-over and respawn timers stopped), unless
    /// the game over has already come: `kill POINT`'s move and a `drop` while he is down.
    fn stand_up(&mut self) {
        if self.player.loco.state != hero_states::DEAD || self.death.flag_e || self.death.page.is_some() {
            return;
        }
        self.player.loco.state = hero_states::STANCE;
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      STOOD UP at {:?} on tick {}, hp {}", self.player.loco.position(), self.ticks, self.player.hero_hp);
        }
        self.death.mode = 0;
        self.death.timer_e.stop();
        self.death.timer_f.stop();
        self.death.f_index = 0xFF;
    }

    /// The flat way from a point to the hero (the way a hit there pushes him), or back from the way he faces.
    fn away_from(&self, from: [f32; 3]) -> [f32; 3] {
        let at = self.player.loco.position();
        let (dx, dz) = (at[0] - from[0], at[2] - from[2]);
        let d = dx.hypot(dz);
        if d > 1e-3 {
            [dx / d, 0.0, dz / d]
        } else {
            let f = self.player.loco.facing;
            [-f[0], 0.0, -f[2]]
        }
    }

    /// A `drop` (part 34): the hero put on a point of this world, at its height, and the long fall begun (MoveHero,
    /// then StartHeroLongFall, as an area's arrival from above; no fall hurts). Returns whether there is the point.
    fn drop_hero(&mut self, point: u32) -> bool {
        let Some(place) = self.world.user_points.get(&point).copied() else { return false };
        let f = place.axes()[2];
        self.arrive((place.at, [f[0], 0.0, f[2]]));
        self.stand_up();
        self.player.attack = None;
        self.player.loco.long_fall_start();
        let feet = self.player.loco.position();
        let w = &mut self.world;
        w.event_run.arrived(w.user_events.iter().map(|(&id, e)| (id, e)), feet);
        true
    }

    /// A point's pose on the ground (as a `go` lands): a checkpoint's or a deadly hazard's respawn.
    fn point_pose(&self, point: u32) -> Option<([f32; 3], [f32; 3])> {
        let place = self.world.user_points.get(&point)?;
        let (l, f) = (place.at, place.axes()[2]);
        let y = self.ground_in(self.world.pack, l[0], l[2], l[1] + 4.0).unwrap_or(l[1]);
        Some(([l[0], y, l[2]], [f[0], 0.0, f[2]]))
    }

    /// The level's deadly hazard the hero's feet are in, as the game's deadly ground (part 34; SPEC-0055 8A): its
    /// surface, and its respawn (its point, or the start pose) kept for the game's timer F.
    pub(super) fn user_deadly(&mut self) -> Option<neopets_sim::death::Deadly> {
        let feet = self.player.loco.position();
        let tick = self.world.hazard_tick.saturating_sub(1);
        let (surface, to) = self.world.user_hazards.iter().find_map(|(id, h)| match h.end {
            Some(le::HazardEnd::Deadly { surface, to }) if !self.world.hazards_off.contains(id) && h.working(tick) && h.contains(tick, feet) => Some((surface, to)),
            _ => None,
        })?;
        let here = (feet, self.player.loco.facing);
        self.world.user_respawn = Some(to.and_then(|p| self.point_pose(p)).or(self.world.user_start).unwrap_or(here));
        Some(neopets_sim::death::Deadly { respawn: USER_RESPAWN, surface })
    }

    /// The hero died (part 34; SPEC-0055 section 5): the level's died events start as the area's death callback does,
    /// their actions queued (they run while he is down). Returns whether one spares him. `by` is the player who died (0
    /// player 1, as `stepping`): another player's events act on its own hero (the multiplayer sweep round 11).
    pub(super) fn user_died(&mut self, by: usize) -> bool {
        let events = std::mem::take(&mut self.world.user_events);
        let mut run = std::mem::take(&mut self.world.event_run);
        let (ids, spare) = run.died(events.iter().map(|(&id, e)| (id, e)), &self.world.dying, |id, e| self.event_ok(id, e));
        self.world.event_run = run;
        for id in &ids {
            let Some(e) = events.get(id) else { continue };
            if e.once == Once::Ever {
                self.progress.ran.insert((self.edit_pack(), *id));
            }
            if by > 0 {
                self.event_queue.push_back(Do::Player(by.min(u8::MAX as usize) as u8));
            }
            self.event_queue.extend(le::closed(&e.actions));
            if by > 0 {
                self.event_queue.push_back(Do::Player(0));
            }
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                let who = if by == 0 { "the hero".to_string() } else { format!("player {}", by + 1) };
                println!("      EVENT {id} of {} ran on tick {} ({who} died; spare {spare}): {:?}", self.edit_pack(), self.ticks, e.actions);
            }
        }
        if !ids.is_empty() {
            self.world.dying = ids;
        }
        self.world.user_events = events;
        spare
    }
}

/// A move's place `t` (0 to 1) of the way: along the line, each turn angle the short way round.
fn move_place(m: &AddedMove, t: f32) -> le::Place {
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    let angle = |a: f32, b: f32| a + ((b - a + 540.0).rem_euclid(360.0) - 180.0) * t;
    le::Place { at: std::array::from_fn(|k| lerp(m.from.at[k], m.to.at[k])), turn: std::array::from_fn(|k| angle(m.from.turn[k], m.to.turn[k])), ..m.to }
}

/// What makes an added disc model solid, read from its world by `added_view::sync_chests`: the disc object's rest
/// matrix with unit axes and its size, its header (pushing boxes, spheres and cylinders) and its own floors.
pub struct ModelSolid {
    pub rest: [f32; 16],
    pub size: [f32; 3],
    /// Whether it has walls or floors at all (the catalogue's `solid`, `level_add::object_solid`).
    pub any: bool,
    pub header: Option<neopets_data::trigger::ObjectHeader>,
    pub floor: Option<neopets_data::ground::ObjectFloor>,
    /// Its disc object's own clip (part 45: an `animate` plays it), when it has one whose pose changes.
    pub motion: Option<neopets_sim::object::Motion>,
}

impl ModelSolid {
    /// Its disc object's placement (the rest with its size).
    pub fn placement(&self) -> [f32; 16] {
        let mut m = self.rest;
        for k in 0..3 {
            for j in 0..3 {
                m[4 * k + j] *= self.size[k];
            }
        }
        m
    }
}

/// The ticks an `animate ... play SPEED wait` waits (part 45): a forward play takes floor(4 (F - 1) / speed) + 1
/// advances (SPEC-0028 section 7.1), backward the same.
pub(super) fn clip_ticks(m: &neopets_sim::object::Motion, speed: f32) -> u32 {
    (4.0 * m.keys.saturating_sub(1) as f32 / speed.abs().max(0.01)).floor() as u32 + 1
}

/// A transform with its axes made unit (its translation kept).
fn unit_axes(m: &[f32; 16]) -> [f32; 16] {
    let mut out = *m;
    for k in 0..3 {
        let l = (m[4 * k] * m[4 * k] + m[4 * k + 1] * m[4 * k + 1] + m[4 * k + 2] * m[4 * k + 2]).sqrt();
        if l > 1e-6 {
            for j in 0..3 {
                out[4 * k + j] /= l;
            }
        }
    }
    out
}

/// A chest of the disc as the user's chests use it, read from its own world by `added_view::sync_chests`: its placed
/// objects (index and rest matrix; object 0 is the one its open clip moves), object 0's motion, the body cylinder that
/// stops characters (breakable 0's volume: base, length, radius), the hero's place for the open (locator 0) and the
/// press sphere (trigger 0's volume), all in that world's frame. Nothing of it is stored.
#[derive(Clone, Debug, Default)]
pub struct ChestSource {
    pub objects: Vec<(u32, [f32; 16])>,
    pub motion: neopets_sim::object::Motion,
    pub cylinder: Option<([f32; 3], f32, f32)>,
    pub locator: Option<([f32; 3], [f32; 3])>,
    pub sphere: Option<([f32; 3], f32)>,
    /// An element-sealed chest's seal (its script group's breakable 1, SPEC-0048 Element gate): the disc breakable's
    /// number, its element class and its matrix in the disc chest's world.
    pub seal: Option<(u32, u8, [f32; 16])>,
    /// Its script group's cameras 0 and 1 (SPEC-0048 Lock chests, steps 5 and 7), as camera tracks of its world.
    pub cameras: Vec<Option<neopets_sim::scene::Track>>,
    /// The height in its world that goes to the place's height, when not object 0's origin's: a dig site's locator's
    /// (part 48: its object 0's origin lies below the ground the hero digs from).
    pub ground: Option<f32>,
}

impl ChestSource {
    /// From the disc chest's world to the user's chest: object 0's origin goes to the chest's place, turned so that the
    /// hero opening it faces along the place's turn (its front faces back along it).
    pub fn frame(&self, place: &le::Place) -> bevy::math::Mat4 {
        let t0 = self.objects.first().map_or(bevy::math::Vec3::ZERO, |(_, m)| bevy::math::Vec3::new(m[12], self.ground.unwrap_or(m[13]), m[14]));
        let yaw = self.locator.map_or(0.0, |(_, d)| d[0].atan2(d[2]));
        bevy::math::Mat4::from_cols_array(&place.matrix()) * bevy::math::Mat4::from_rotation_y(-yaw) * bevy::math::Mat4::from_translation(-t0)
    }

    /// Camera `k` of the disc chest moved with the chest (this build's own: the game's chests stay where they are):
    /// each key's eye by `frame`, its rows (right, up, forward) turned by the frame's turn.
    pub fn camera(&self, k: usize, place: &le::Place) -> Option<neopets_sim::scene::Track> {
        let t = self.cameras.get(k)?.as_ref()?;
        let frame = self.frame(place);
        let (_, turn, _) = frame.to_scale_rotation_translation();
        let moved = |key: &neopets_sim::scene::Key| {
            let q = bevy::math::Quat::from_array(key.q).normalize().inverse();
            let [x, y, z] = [bevy::math::Vec3::X, bevy::math::Vec3::Y, bevy::math::Vec3::Z].map(|a| turn * (q * a));
            rows_key(x, y, z, frame.transform_point3(key.p.into()).to_array(), key.focal)
        };
        Some(neopets_sim::scene::Track { head: moved(&t.head), dt: t.dt, per_key_focal: t.per_key_focal, keys: t.keys.iter().map(moved).collect() })
    }

    /// Object k's matrix in the disc chest's world at clip time `t`: object 0 as its motion poses it (SPEC-0028
    /// section 7.1, as `Play::object_pose`), the others at rest.
    pub fn object_matrix(&self, k: usize, t: f32) -> Option<[f32; 16]> {
        let (_, rest) = self.objects.get(k)?;
        if k != 0 || self.motion.keys == 0 {
            return Some(*rest);
        }
        let (q, root, scale) = self.motion.sample(t);
        let r = neopets_sim::object::rotation(q);
        let c = |k: usize| r[k].map(|v| v * scale[k]);
        let (c0, c1, c2) = (c(0), c(1), c(2));
        Some([c0[0], c0[1], c0[2], 0.0, c1[0], c1[1], c1[2], 0.0, c2[0], c2[1], c2[2], 0.0, rest[12] + root[0], rest[13] + root[1], rest[14] + root[2], 1.0])
    }
}

impl Play {
    /// The game's door rule for the user's doors (SPEC-0006 Door prompt and confirm, SPEC-0018 door use), after the
    /// level's own doors: standing in one shows "Enter" (or "Exit") until Square confirms, then the screen fades out
    /// and the trip starts (`door_trip_step`).
    pub(super) fn user_door_step(&mut self) {
        if let Some((id, door)) = self.user_door_fires() {
            self.door_go(door.to, Some(id));
        }
    }

    /// Another player's user's door with Doors take Only you online (co-op step, that player swapped in as `player`,
    /// with its own walk-in latch): a door within this world moves it alone, here; a door elsewhere is handed to the
    /// joiner's own game (the apart door number returned, `USER_DOOR_APART` and up; `take_door`). Before, the user's
    /// doors did nothing for it in this mode (found by the multiplayer sweep, 2026-12-15).
    pub(super) fn other_user_door_apart(&mut self) -> Option<usize> {
        let armed = std::mem::replace(&mut self.world.touch_armed, self.player.touch_armed);
        let mut out = None;
        if let Some((id, door)) = self.user_door_fires() {
            match door.to {
                Do::Go { pack, point } | Do::Exit { pack, point } if pack == self.edit_pack() => {
                    if point == 0 {
                        self.arrive_start();
                    } else {
                        self.arrive_point(point);
                    }
                    self.world.touch_armed = false;
                    self.last_door = format!("player 2's door {id}: within this world, alone, to point {point}");
                }
                _ if (id as usize) < WALKED_APART_USER_SPAN => out = Some(USER_DOOR_APART + id as usize),
                _ => {}
            }
        }
        self.player.touch_armed = std::mem::replace(&mut self.world.touch_armed, armed);
        out
    }

    /// The user's door `id` taken now (a joiner going apart through it, `take_door`). Whether there is one.
    pub(super) fn take_user_door(&mut self, id: u32) -> bool {
        let Some(door) = self.world.user_doors.get(&id).cloned() else { return false };
        self.world.touch_armed = false;
        self.door_go(door.to, Some(id));
        true
    }

    /// The user's door the hero takes now (`user_door_step`): a walk-in one as he walks in (once armed), else the one
    /// he stands at once its prompt was confirmed; its prompt is put up meanwhile.
    fn user_door_fires(&mut self) -> Option<(u32, le::Door)> {
        if self.job.is_some() || self.door_trip.is_some() || self.load_trip.is_some() || self.house_trip_running() || self.door_prompt.is_some() || self.world.user_doors.is_empty() {
            return None;
        }
        let p = self.player.loco.position();
        let found = self.world.user_doors.iter().find(|(_, d)| door_slab(&door_plane(&d.place), p, 1.5, 3.0 * contact::HERO_RADIUS)).map(|(&id, d)| (id, d.clone()));
        // An area exit (part 51) starts as the hero walks into it, with no prompt and no press (SPEC-0006 Doors, step
        // 5: a door whose callback has context 0); not while he still stands in one he arrived in.
        // Part 59: the land's own door keeps its own prompt (SPEC-0006 Doors: the context its callback registered; 0
        // starts it on contact).
        let context = |d: &le::Door| match d.to {
            Do::LandDoor { door } if self.world.scripted_doors => neopets_sim::level::teleport_context(self.world.pack, door as usize),
            _ => None,
        };
        let touch = |d: &le::Door| d.touch || context(d) == Some(0);
        let armed = std::mem::replace(&mut self.world.touch_armed, !found.as_ref().is_some_and(|(_, d)| touch(d)));
        let (id, door) = found?;
        if touch(&door) {
            return armed.then_some((id, door));
        }
        if self.confirm {
            self.confirm = false;
            Some((id, door))
        } else {
            self.door_prompt = Some(context(&door).unwrap_or(if door.exit { 26 } else { 13 }));
            None
        }
    }

    /// The land's own door `n` taken (docs/EDITOR-ROADMAP.md part 59), in a world built on a disc world's land: as the
    /// game's door of that number takes the hero (SPEC-0006 Doors): the land's door script, with the story's flags,
    /// when its doors have one (the land's script runs for nothing else in the user's world), else the default rule.
    /// Whether a trip started.
    pub(super) fn land_door(&mut self, n: usize) -> bool {
        let pack = self.world.pack;
        let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
        if self.world.land_of.is_none() || n >= self.world.planes.len() {
            self.last_door = format!("land door {n}: world {pack} isn't one of the user's worlds on a land with that door");
            if trace {
                println!("      LANDDOOR {n} of {pack}: no such door of a land on tick {}", self.ticks);
            }
            return false;
        }
        let trip = if self.world.scripted_doors {
            let actions = neopets_sim::level::on_teleport(pack, n, &mut self.state);
            let trip = actions.iter().any(|a| {
                matches!(a, Action::EnterInterior { .. } | Action::LeaveInterior { .. } | Action::ReplaceExterior { .. } | Action::ReplaceExteriorNoFade { .. } | Action::ReturnTransition { .. })
            });
            if trace {
                println!("      LANDDOOR {n} of {pack} on tick {}: {actions:?}", self.ticks);
            }
            self.apply_for(&actions, Some((pack, DOOR_THREAD + n as u16)));
            trip
        } else {
            self.default_door(n);
            if trace {
                println!("      LANDDOOR {n} of {pack} on tick {}: {}", self.ticks, self.last_door);
            }
            self.job.is_some()
        };
        if trip {
            self.land_went_in = Some(n);
        }
        trip
    }

    /// A user's door trip (or an area exit's): to a world of the disc as its doors load one (`start_load_trip`), into
    /// or out of one of the user's interiors as the game's interior jobs go (part 104, `house_go`; `door` the door
    /// piece taken), else the fade-out, a moment dark and the trip (`door_trip_step`).
    fn door_go(&mut self, to: Do, door: Option<u32>) {
        // The land's own door (part 59) goes as the game's door goes, with its own fades and loads.
        if let Do::LandDoor { door } = to {
            self.land_door(door as usize);
            return;
        }
        if self.house_go(&to, door) {
            return;
        }
        if matches!(to, Do::Warp { pack, .. } | Do::Go { pack, .. } if self.trip_loads(pack)) {
            self.start_load_trip(to);
        } else {
            self.fade.out([0; 3], DOOR_FADE_OUT);
            self.door_trip = Some((to, 0));
        }
    }

    /// A user's door trip: dark for a moment after the fade-out, then the trip (as a `go` or `warp` action takes it)
    /// and the fade-in.
    fn door_trip_step(&mut self) {
        let Some((to, n)) = self.door_trip.as_mut() else { return };
        if self.fade.alpha < 128.0 {
            return;
        }
        *n += 1;
        if *n < DOOR_DARK_TICKS {
            return;
        }
        let to = to.clone();
        self.door_trip = None;
        self.fade.fade_in([0; 3], DOOR_FADE_IN);
        // A boss fight's dark (`fight_action`) leaves the running actions alone.
        match to {
            Do::Fight(id) => self.fight_action(id),
            to => self.event_action(to),
        }
        // Arrived in an area exit: it doesn't send him back until he has left it (part 51).
        self.world.touch_armed = false;
        // Every player comes through (docs/MULTIPLAYER.md: either player's door moves both), unless online doors take
        // only the one who goes.
        if !(self.coop_remote && self.coop_doors_alone && self.net_apart_ok) {
            self.coop_regroup = true;
            for o in self.others.iter_mut() {
                o.touch_armed = false;
            }
        }
    }

    /// Whether a trip to world `pack` loads it as the game's doors load another world: one of the disc's worlds other
    /// than this one (this one is a move in place; the user's worlds are entered in place, `enter_user_world`).
    fn trip_loads(&self, pack: u32) -> bool {
        pack != self.world.pack && !is_user_world(pack) && crate::dev_menu::worlds(self).contains(&pack)
    }

    /// A trip to another world of the disc, as the game's door replacement makes one (SPEC-0026 Loading screen and
    /// transition fades, exterior replacement load; Flags, timers and six-pass rules, flag A): a 6-frame fade-out to
    /// black starts, and the load starts once the request's own 0.1 s has passed (`load_trip_step`). The loading
    /// spinner shows from the request (flag A; `Play::spinner_shown`).
    fn start_load_trip(&mut self, to: Do) {
        let pack = match to {
            Do::Warp { pack, .. } | Do::Go { pack, .. } => pack,
            _ => return,
        };
        self.fade.out([0; 3], LOAD_FADE_OUT);
        self.load_trip = Some(LoadTrip { pack, to, passes: 0, loading: false });
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      TRIP to {pack} asked on tick {}", self.ticks);
        }
    }

    /// A trip's request counts its passes; at the 0.1 s gate (7 passes) flag A ends and the world's load starts as the
    /// game's door replacement (every buffer released; the hero first on entry record 0, `finish_job`). Flag B's
    /// six-pass rule then fades the new world in over 5 frames.
    fn load_trip_step(&mut self) {
        let Some(trip) = self.load_trip.as_mut().filter(|t| !t.loading) else { return };
        trip.passes += 1;
        if trip.passes < LOAD_GATE || self.job.is_some() {
            return;
        }
        trip.loading = true;
        let pack = trip.pack;
        self.job = Some(Job::Replace(pack, -1, true));
        self.last_door = format!("the user's trip: replacing the exterior with {pack}");
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      TRIP to {pack}: loading from tick {}", self.ticks);
        }
    }

    /// Whether a trip's request is in its fade-out, before its load (SPEC-0026 flag A).
    pub fn load_trip_fading(&self) -> bool {
        self.load_trip.as_ref().is_some_and(|t| !t.loading)
    }

    /// A trip's world has loaded and been made current (`finish_job`, after the game's landing): the hero put where
    /// it goes, the entry record or the user's point of that world. A world that is an interior (this build's own
    /// choice: the game enters its interiors from their exteriors) gets the exterior its cells name loaded beside it
    /// as the other world, as the movie hand-off's reload does, so its doors lead out.
    pub(super) fn load_trip_arrived(&mut self) {
        let Some(trip) = self.load_trip.take().filter(|t| t.loading && t.pack == self.world.pack) else { return };
        match trip.to {
            Do::Warp { entry, .. } => self.arrive_entry(entry as usize),
            Do::Go { point, .. } => {
                self.arrive_point(point);
            }
            _ => {}
        }
        if self.world.kind == Kind::Interior {
            let p = self.player.loco.position();
            let v = self.world.ground.as_ref().map_or(-1, |g| g.cell_value(p[0], p[2]));
            let id = self.world.neighbours.get(v);
            let slot = self.boot.areas.world_ids.iter().position(|&w| id >= 0 && w == id as u32);
            if let Some(e) = slot.and_then(|s| self.boot.areas.packs.get(s).copied()) {
                self.job = Some(Job::ReloadTransition(e));
            }
        }
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      TRIP to {} arrived on tick {} at {:?} ({:?})", trip.pack, self.ticks, self.player.loco.position(), self.world.kind);
        }
    }

    /// The current world's own characters that are about (not the level editor's, not dying or put away): each one's
    /// name, as `talk town` names it, and where it stands.
    pub fn townsfolk(&self) -> Vec<(String, [f32; 3])> {
        let added: std::collections::HashSet<u64> = self.added_here.values().filter_map(|st| if let AddedState::Here(_, h, _) = st { Some(*h) } else { None }).collect();
        self.characters
            .iter()
            .filter(|c| c.pack == self.world.pack && !added.contains(&c.id) && c.dying.is_none() && !c.inactive && !c.name.trim().is_empty())
            .map(|c| (c.name.trim().to_string(), c.position))
            .collect()
    }

    /// The current world's added disc models that are shown at their own size and have solid parts: posed where
    /// they were put (a resized one is only drawn; its source's boxes and floors are for its own size), unless the file
    /// turns them off (`solid off`); and the boxes round the added models and scenery copies made solid by a box
    /// (`solid box`, at any size), joined to the user's solids.
    pub(crate) fn user_models_step(&mut self) {
        // The models events are moving, a tick further.
        let mut moves = std::mem::take(&mut self.world.added_moves);
        moves.retain_mut(|m| {
            m.tick = (m.tick + 1).min(m.ticks);
            let place = move_place(m, m.tick as f32 / m.ticks.max(1) as f32);
            if let Some(a) = self.world.added.get_mut(&m.id) {
                a.place = place;
            } else if let Some(e) = self.world.user_effects.get_mut(&m.id) {
                e.place = le::Place { size: e.place.size, ..place };
            }
            m.tick < m.ticks
        });
        self.world.added_moves = moves;
        // Part 45: the movers a tick further (after the moves: a mover wins), and the added models' own clips.
        self.movers_step();
        self.added_anims_step();
        // Part 89: the things spawned, their lives and their movers (play/spawns.rs).
        self.spawns_step();
        // The added models a mover or a move moves: this build's rigid carry rides them, even with a clip of their own.
        let moved: std::collections::BTreeSet<u32> = self.world.user_movers.values().flat_map(|m| m.things.iter().copied()).chain(self.world.added_moves.iter().map(|m| m.id)).collect();
        let mut models = Vec::new();
        let mut ids = Vec::new();
        let mut boxes = Vec::new();
        let mut box_ids = Vec::new();
        for (&id, a) in &self.world.added {
            if a.hidden {
                continue;
            }
            // A box round what it draws (`solid box`), once the box of its points is read.
            if a.solid == le::Collide::Box {
                if let Some(Some((lo, hi))) = crate::added_view::Look::of(&a.thing).and_then(|l| self.drawn_boxes.get(&l)) {
                    boxes.push(le::drawn_box(&a.place, *lo, *hi));
                    box_ids.push(id);
                }
                continue;
            }
            let le::Thing::Model { pack, object } = a.thing else { continue };
            if a.solid == le::Collide::Off {
                continue;
            }
            let Some(Some(s)) = self.model_solids.get(&(pack, object)) else { continue };
            if (0..3).any(|k| (a.place.size[k] - s.size[k]).abs() > 1e-3 * s.size[k].abs().max(1.0)) {
                continue;
            }
            // Posed by its clip: its walls and floors where its clip has it (its transform with unit axes).
            let posed = self.world.added_posed.get(&id);
            let current = match posed {
                Some(m) => unit_axes(m),
                None => {
                    let mut unit = a.place;
                    unit.size = [1.0; 3];
                    unit.matrix()
                }
            };
            models.push((ground::OwnerPose { current, rest: s.rest }, s.clone()));
            ids.push((id, posed.is_some() && !moved.contains(&id)));
        }
        self.world.user_models = models;
        self.world.user_model_ids = ids;
        let w = &mut self.world;
        if boxes != w.added_solids {
            // The last ones taken off the ends of both lists, the new ones put there.
            let old = w.added_solids.len();
            let old_boxes: usize = w.added_solids.iter().map(|s| s.boxes().len()).sum();
            w.user_solids.truncate(w.user_solids.len().saturating_sub(old));
            w.user_solid_ids.truncate(w.user_solid_ids.len().saturating_sub(old));
            w.user_boxes.truncate(w.user_boxes.len().saturating_sub(old_boxes));
            w.user_solids.extend(boxes.iter().copied());
            w.user_solid_ids.extend(box_ids);
            w.user_boxes.extend(boxes.iter().flat_map(|s| s.boxes()));
            w.added_solids = boxes;
        }
        // NEOPETS_TRACE_MOVERS (part 45): the hero, what he rides, the movers and the animated models, every 20 ticks.
        if crate::envs::var_os("NEOPETS_TRACE_MOVERS").is_some() && self.ticks % 20 == 0 {
            println!("      MOVERS tick {}: {}", self.ticks, self.mover_report().join("; "));
        }
    }

    /// Part 45: each mover a tick further, its things put where it carries them from where they rest (an added
    /// thing's place, a solid's, an effect's); the solids' push boxes built again when one moved (the level's own
    /// solids', then the rocks', then the added things' boxes, as `apply_edits` and `user_models_step` lay them).
    fn movers_step(&mut self) {
        let w = &mut self.world;
        if w.user_movers.is_empty() {
            return;
        }
        let mut solids_moved = false;
        for (id, m) in &w.user_movers {
            let r = w.mover_runs.entry(*id).or_insert_with(|| m.run());
            m.step(r);
            let r = *r;
            for t in &m.things {
                let Some(rest) = w.mover_rests.get(t) else { continue };
                let place = m.carry(&r, rest);
                if let Some(a) = w.added.get_mut(t) {
                    a.place = place;
                } else if let Some(e) = w.user_effects.get_mut(t) {
                    e.place = le::Place { size: e.place.size, ..place };
                } else if let Some(k) = w.user_solid_ids.iter().position(|s| s == t) {
                    if w.user_solids[k].place != place {
                        w.user_solids[k].place = place;
                        solids_moved = true;
                    }
                }
            }
        }
        if solids_moved {
            let own = w.user_solids.len().saturating_sub(w.added_solids.len());
            w.user_boxes = w.user_solids[..own].iter().flat_map(|s| s.boxes()).chain(w.user_rocks.iter().copied()).chain(w.added_solids.iter().flat_map(|s| s.boxes())).collect();
        }
    }

    /// Part 45: the added models' clips a tick further (SPEC-0028 section 7.1's per-tick update), and the transform
    /// each is drawn with: its place x inverse(its disc object's placement) x the clip's transform, so the clip moves
    /// the copy about its place as it moves the object about its own.
    fn added_anims_step(&mut self) {
        let mut posed = std::collections::BTreeMap::new();
        for (id, anim) in self.world.added_anims.iter_mut() {
            let Some(a) = self.world.added.get(id) else { continue };
            let le::Thing::Model { pack, object } = a.thing else { continue };
            let Some(Some(s)) = self.model_solids.get(&(pack, object)) else { continue };
            let Some(m) = s.motion.as_ref() else { continue };
            anim.tick(m);
            let rest = s.placement();
            let now = neopets_sim::object::posed(m, anim.time, [rest[12], rest[13], rest[14]]);
            if let Some(x) = neopets_sim::object::posed_copy(&a.place.matrix(), &rest, &now) {
                posed.insert(*id, x);
            }
        }
        self.world.added_posed = posed;
    }

    /// Part 45: where the hero is and what he rides, each mover (how far along, going back, stopped, held) with
    /// where its things are, and each animated added model (its state, time and where its clip has it): the script's
    /// `movers` and NEOPETS_TRACE_MOVERS.
    pub(crate) fn mover_report(&self) -> Vec<String> {
        let w = &self.world;
        let p = self.player.loco.position();
        let f = self.player.loco.facing;
        let mut out = vec![format!(
            "hero at {:.2} {:.2} {:.2} facing {:.2} {:.2} gap {:.2} riding {}",
            p[0],
            p[1],
            p[2],
            f[0],
            f[2],
            self.player.loco.body.gap,
            self.player.user_ride.map_or("nothing".to_string(), |r| r.1.to_string())
        )];
        let place_of = |t: u32| -> Option<le::Place> {
            w.added.get(&t).map(|a| a.place).or_else(|| w.user_effects.get(&t).map(|e| e.place)).or_else(|| w.user_solid_ids.iter().position(|s| *s == t).map(|k| w.user_solids[k].place))
        };
        for (id, m) in &w.user_movers {
            let r = w.mover_runs.get(id).copied().unwrap_or_default();
            let mut s = format!("mover {id} at {:.3}{}{}{}", m.along(&r), if r.back { " back" } else { "" }, if r.on { "" } else { " stopped" }, if r.hold > 0 { " held" } else { "" });
            for &t in &m.things {
                if let Some(q) = place_of(t) {
                    s.push_str(&format!(", {t} at {:.2} {:.2} {:.2} turn {:.1} {:.1} {:.1}", q.at[0], q.at[1], q.at[2], q.turn[0], q.turn[1], q.turn[2]));
                }
            }
            out.push(s);
        }
        for (id, a) in &w.added_anims {
            let at = w.added_posed.get(id).map_or(String::new(), |m| format!(" at {:.2} {:.2} {:.2}", m[12], m[13], m[14]));
            out.push(format!("animated {id} state {} time {:.2}{at}", a.state, a.time));
        }
        // The added models with walls and floors of their own in play.
        if !w.user_model_ids.is_empty() {
            out.push(format!("solid models {}", w.user_model_ids.iter().map(|(id, clip)| format!("{id}{}", if *clip { " (its clip)" } else { "" })).collect::<Vec<_>>().join(", ")));
        }
        out
    }

    /// The disc worlds whose lights, haze or sky this world's file or events name (read by `added_view::sync_chests`).
    pub(crate) fn wanted_looks(&self) -> Vec<u32> {
        let mut out = Vec::new();
        if let Some(l) = self.world.user_level.as_ref().filter(|_| is_user_world(self.world.pack)) {
            out.extend(l.light);
            if let Some(le::Haze::From(p)) = l.haze {
                out.push(p);
            }
        }
        // Part 52: the disc world whose sky a user's world (or the one built on this land) takes, and the light sets
        // its light zones name.
        out.extend(self.user_settings().and_then(|l| le::sky_world(l.sky)));
        out.extend(self.world.user_looks.light_zones.iter().filter_map(|(_, z)| z.sets));
        for e in self.world.user_events.values() {
            for a in &e.actions {
                if let Do::Haze(le::Haze::From(p)) = a {
                    out.push(*p);
                }
            }
        }
        out.extend(self.world.user_looks.zones.iter().filter_map(|(_, z)| if let le::Haze::From(p) = z.haze { Some(p) } else { None }));
        out
    }

    /// The level editor's haze zones laid over the haze the game chose this tick (`atmos_out`, SPEC-0028 section 11),
    /// in id order: each moves vectors A and B and the depth toward its own by its weight at the camera's eye `eye`
    /// (or the hero's middle), by the game's rule for its zones (`HazeZone::weight`). Where one side has no haze (or
    /// no tint), only that weight fades and the colour and depth are the other side's (this build's own: lerping them
    /// toward none would darken the haze and push it far off while it fades). The sky layer's blend term stays the
    /// game's. A zone whose disc world isn't read yet waits.
    pub(crate) fn haze_zones_step(&mut self, eye: [f32; 3]) {
        if self.world.user_looks.zones.is_empty() {
            return;
        }
        let feet = self.player.loco.position();
        let hero = [feet[0], feet[1] + 1.0, feet[2]];
        let depth = |d: f32| if d > 0.0 { d } else { crate::haze::DEFAULT_DEPTH as f32 };
        let mut out = self.atmos_out;
        for (_, z) in &self.world.user_looks.zones {
            let t = z.weight(if z.hero { hero } else { eye });
            if t <= 0.0 {
                continue;
            }
            let (mut a, mut b, mut d) = match z.haze {
                le::Haze::Own { colour, strength, depth, tint, tint_strength } => {
                    let r = haze_zone(colour, strength, depth, tint, tint_strength);
                    (r.a, r.b, r.depth)
                }
                le::Haze::From(p) => match self.world_looks.get(&p) {
                    Some(Some(l)) => match &l.haze {
                        Some(r) => (r.a, r.b, r.depth),
                        None => continue,
                    },
                    _ => continue,
                },
                // No haze: the weights go to 0 (the colours and the depth stay, below).
                le::Haze::Off => ([0.0; 4], [0.0; 4], 0.0),
            };
            if out.a[3] <= 0.0 {
                out.a[..3].copy_from_slice(&a[..3]);
                out.depth = d;
            } else if a[3] <= 0.0 {
                a[..3].copy_from_slice(&out.a[..3]);
                d = out.depth;
            }
            if out.b[3] <= 0.0 {
                out.b[..3].copy_from_slice(&b[..3]);
            } else if b[3] <= 0.0 {
                b[..3].copy_from_slice(&out.b[..3]);
            }
            for k in 0..4 {
                out.a[k] += (a[k] - out.a[k]) * t;
                out.b[k] += (b[k] - out.b[k]) * t;
            }
            let (from, to) = (depth(out.depth), depth(d));
            out.depth = from + (to - from) * t;
        }
        self.atmos_out = out;
    }

    /// A user's world's character lights and haze (its file's `light` and `haze`), and the haze an event set in any
    /// world, put on the world once the disc worlds they come from are read. A disc world keeps its own haze until
    /// an event changes it.
    /// The test script's `sounds` report: the area bank, the listener, and each point's looping sound with its
    /// retry counter and whether it plays.
    /// Each tick: the visit's timers count down (not while a text box is up); one that runs out sets off its
    /// `timer NAME` events, and starts again if it repeats.
    fn user_timers_step(&mut self, happened: &mut Vec<le::Happening>) {
        if self.dialogue_open {
            return;
        }
        let mut ended = Vec::new();
        self.world.user_timers.retain_mut(|t| {
            t.left = t.left.saturating_sub(1);
            if t.left > 0 {
                return true;
            }
            ended.push(t.name.clone());
            match t.every {
                Some(n) => {
                    t.left = n;
                    true
                }
                None => false,
            }
        });
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            for n in &ended {
                println!("      TIMER {n} ran out on tick {}", self.ticks);
            }
        }
        happened.extend(ended.into_iter().map(le::Happening::Timer));
    }

    /// The `counter` lines on the screen: a running timer's time left as m:ss, else the value, with ` / N`.
    pub(crate) fn counter_lines(&self) -> Vec<String> {
        self.world.user_counters.iter().filter(|c| c.3 == le::Shown::List).map(|(name, label, of, _)| counter_line(label, &self.counter_shown(name), *of)).collect()
    }

    /// What counter `name` shows: the time left on timer `name` while one runs, else value `name`.
    pub(crate) fn counter_shown(&self, name: &str) -> String {
        match self.world.user_timers.iter().find(|t| t.name == name) {
            Some(t) => {
                let s = t.left.div_ceil(60);
                format!("{}:{:02}", s / 60, s % 60)
            }
            None => self.progress.value(name).to_string(),
        }
    }

    /// Part 88: the HUD's score (the last `counter ... score` shown): its label, what it shows (`/ N` after it when
    /// it has an `of`), and the best this world keeps for its value, if one is kept.
    pub fn hud_score(&self) -> Option<(String, String, Option<i32>)> {
        let (name, label, of, _) = self.world.user_counters.iter().rev().find(|c| c.3 == le::Shown::Score)?;
        let shown = format!("{}{}", self.counter_shown(name), of.map_or(String::new(), |n| format!(" / {n}")));
        Some((label.clone(), shown, self.progress.best_of(self.edit_pack(), name)))
    }

    /// Part 88: the HUD's lives (the last `counter ... lives` shown): its label and the value (0 at least).
    pub fn hud_lives(&self) -> Option<(String, i32)> {
        let (name, label, _, _) = self.world.user_counters.iter().rev().find(|c| c.3 == le::Shown::Lives)?;
        Some((label.clone(), self.progress.value(name).max(0)))
    }

    /// Part 88: a script's `score`: the HUD's score (its label, what it shows and its best) and lives, the bests this
    /// world keeps, and each list's pick.
    pub fn score_report(&self) -> String {
        let score = match self.hud_score() {
            Some((label, shown, best)) => format!("score {label} {shown} best {}", best.map_or("none".to_string(), |b| b.to_string())),
            None => "score none".to_string(),
        };
        let lives = match self.hud_lives() {
            Some((label, n)) => format!("lives {label} {n}"),
            None => "lives none".to_string(),
        };
        let pack = self.edit_pack();
        let bests: Vec<String> = self.progress.best.iter().filter(|((w, _), _)| *w == pack).map(|((_, name), n)| format!("{name} {n}")).collect();
        let picks: Vec<String> = self.world.list_picks.iter().map(|(l, k)| format!("{l}={k}")).collect();
        format!("{score} | {lives} | bests {} | picks {}", if bests.is_empty() { "none".to_string() } else { bests.join(", ") }, if picks.is_empty() { "none".to_string() } else { picks.join(" ") })
    }

    /// Part 88: every counter, a line each, the HUD's marked (the watch and a script's `score`).
    pub(crate) fn all_counter_lines(&self) -> Vec<String> {
        self.world
            .user_counters
            .iter()
            .map(|(name, label, of, shown)| {
                let line = counter_line(label, &self.counter_shown(name), *of);
                if *shown == le::Shown::List { line } else { format!("{line} ({})", shown.word()) }
            })
            .collect()
    }

    /// The play-test panel's watch (docs/EDITOR-ROADMAP.md part 37): the world, the hero, and the level's values, quests,
    /// timers, counters, spawners and running actions, a line each, as they are now.
    pub(crate) fn test_watch(&self) -> Vec<String> {
        let at = self.player.loco.position();
        let list = |v: Vec<String>| if v.is_empty() { "none".to_string() } else { v.join(", ") };
        let timers = self.world.user_timers.iter().map(|t| format!("{} {:.1} s{}", t.name, t.left as f32 / 60.0, if t.every.is_some() { " (repeats)" } else { "" })).collect();
        let spawners = self
            .world
            .spawn_runs
            .iter()
            .map(|(id, r)| match (r.done, r.on) {
                (true, _) => format!("{id} cleared"),
                (false, true) => format!("{id} wave {}, {} standing", r.wave, r.live.len()),
                (false, false) => format!("{id} waiting"),
            })
            .collect();
        vec![
            format!("World {}, here {:.1} s", self.edit_pack(), self.world.visit_tick as f32 / 60.0),
            format!("Hero at {:.1} {:.1} {:.1}, HP {}/{}, {} NP", at[0], at[1], at[2], self.player.hero_hp, self.player.hero_max, self.state.neopoints),
            format!("Values: {}", list(self.progress.values.iter().map(|(k, v)| format!("{k} = {v}")).collect())),
            format!("Quests: {}", list(self.progress.quests.iter().map(|q| format!("{} ({}{})", q.name, if q.done { "done" } else { "started" }, if q.step > 0 { format!(", step {}", q.step) } else { String::new() })).collect())),
            format!("Timers: {}", list(timers)),
            format!("Counters: {}", list(self.all_counter_lines())),
            format!("Spawners: {}", list(spawners)),
            format!("Games: {}", list(self.game_report())),
            format!("Running: {} actions waiting, {} side lanes", self.event_queue.len(), self.event_lanes.len()),
        ]
    }

    /// The play-test panel's events: each of this world's events, its trigger, and whether a `once` has spent it.
    pub(crate) fn test_events(&self) -> Vec<(u32, String, bool)> {
        let pack = self.edit_pack();
        self.world
            .user_events
            .iter()
            .map(|(&id, e)| (id, le::trigger_text(&e.trigger), self.world.event_run.spent(id, e) || (e.once == Once::Ever && self.progress.ran.contains(&(pack, id)))))
            .collect()
    }

    /// A play-test begun at entry point `point` of the level (the editor's Play from this point): the hero on the
    /// ground under it, facing its way, the camera behind him. Returns whether the world has that point.
    pub fn test_from_point(&mut self, point: u32) -> bool {
        let Some(pose) = self.point_pose(point) else { return false };
        self.wheel_quit();
        self.arrive(pose);
        self.test_note(format!("play-test from point {point}"));
        true
    }

    /// A play-test begun at `at` facing heading `yaw` (degrees about +Y from +Z; the editor's Play here, where its
    /// camera looks): the hero on the ground there, the camera behind him.
    pub fn test_from(&mut self, at: [f32; 3], yaw: f32) {
        let y = self.ground_in(self.world.pack, at[0], at[2], at[1] + 4.0).unwrap_or(at[1]);
        let r = yaw.to_radians();
        self.wheel_quit();
        self.arrive(([at[0], y, at[2]], [r.sin(), 0.0, r.cos()]));
        self.test_note(format!("play-test from {:.1} {:.1} {:.1}", at[0], y, at[2]));
    }

    /// The test script's `anims` report: the animation numbers added character `who` (None: the hero) has.
    /// An added character here's animation state, or the hero's (`who` None).
    fn anim_of(&self, who: Option<u32>) -> Option<&crate::character::HeroAnim> {
        match who {
            None => Some(&self.player.hero),
            Some(id) => match self.added_here.get(&(self.world.pack, id)) {
                Some(AddedState::Here(_, h, _)) => self.characters.iter().find(|c| c.id == *h).map(|c| &c.anim),
                _ => None,
            },
        }
    }

    /// The animation numbers added character `who` (or the hero) has (part 31's names and previews).
    pub(crate) fn anim_numbers(&self, who: Option<u32>) -> Vec<u32> {
        self.anim_of(who).map_or(Vec::new(), |a| (0..1000).filter(|&n| a.has(n)).collect())
    }

    /// How long animation `anim` of added character `who` (or the hero) plays once through, in seconds.
    pub(crate) fn clip_seconds(&self, who: Option<u32>, anim: u32) -> Option<f32> {
        self.anim_of(who)?.clip_seconds(anim)
    }

    /// The level editor's preview (part 31): added character `id` shows animation `anim` (None, or one it hasn't:
    /// its own idle) one tick further on; the game is paused meanwhile, so only this moves it.
    pub(crate) fn preview_anim(&mut self, id: u32, anim: Option<u32>) {
        let h = match self.added_here.get(&(self.world.pack, id)) {
            Some(AddedState::Here(_, h, _)) => *h,
            _ => return,
        };
        let Some(c) = self.characters.iter_mut().find(|c| c.id == h) else { return };
        let a = anim.filter(|a| c.anim.has(*a)).unwrap_or(c.idle);
        c.anim.play(a);
        c.anim.tick();
        self.posed += 1;
    }

    /// The level editor's timeline preview (part 31): the view an event's camera actions have up `t` seconds in (eye,
    /// the way it looks, its up and focal length), from the same tracks the runner plays them with; None when no
    /// shot is up then (none yet, or `camera off`). The game's own camera is where a glide starts with no shot up.
    pub(crate) fn preview_shot(&self, actions: &[le::Action], keys: &[neopets_sim::cutscene::Key], t: f32) -> Option<([f32; 3], [f32; 3], [f32; 3], f32)> {
        use neopets_sim::scene::Track;
        let mut shot: Option<Shot> = None;
        for k in keys.iter().filter(|k| k.row == neopets_sim::cutscene::Row::Camera && k.start <= t) {
            match &actions[k.index] {
                le::Action::Camera { id, look, at } => {
                    let Some(c) = self.world.user_cameras.get(id) else { continue };
                    shot = Some((Track { head: camera_key(c), dt: 1.0, per_key_focal: false, keys: Vec::new() }, k.start, look.then_some(*at)));
                }
                le::Action::Glide { id, seconds } => {
                    let Some(c) = self.world.user_cameras.get(id) else { continue };
                    let (eye, f, u, focal) = shot.as_ref().and_then(|s| self.shot_pose(s, k.start)).unwrap_or_else(|| self.camera());
                    let keys = glide_keys(view_place(eye, f, u), focal, c, *seconds);
                    let dt = seconds.max(1.0 / 60.0) / (keys.len() - 2) as f32;
                    shot = Some((Track { head: keys[0], dt, per_key_focal: true, keys }, k.start, None));
                }
                le::Action::Ride { path, seconds, up, look, at } => {
                    let Some(p) = self.world.user_paths.get(path) else { continue };
                    let line = p.curve(0.5);
                    if line.len() < 2 {
                        continue;
                    }
                    let focal = shot.as_ref().and_then(|s| self.shot_pose(s, k.start)).unwrap_or_else(|| self.camera()).3;
                    let keys = ride_keys(&line, *up, focal, *seconds);
                    let dt = seconds.max(1.0 / 60.0) / (keys.len() - 2) as f32;
                    shot = Some((Track { head: keys[0], dt, per_key_focal: true, keys }, k.start, look.then_some(*at)));
                }
                le::Action::Track { keys: ks, look, at } => {
                    let cams: Vec<(f32, le::Camera)> = ks.iter().filter_map(|&(s, c)| self.world.user_cameras.get(&c).map(|k| (s, *k))).collect();
                    if cams.len() < 2 {
                        continue;
                    }
                    let (keys, dt) = track_keys(&cams);
                    shot = Some((Track { head: keys[0], dt, per_key_focal: true, keys }, k.start, look.then_some(*at)));
                }
                le::Action::CameraOff => shot = None,
                _ => {}
            }
        }
        shot.and_then(|s| self.shot_pose(&s, t))
    }

    /// A preview shot's pose `t` seconds into the timeline: its track held at its last pose once over (end mode 1),
    /// turned to what it looks at.
    fn shot_pose(&self, s: &Shot, t: f32) -> Option<([f32; 3], [f32; 3], [f32; 3], f32)> {
        let (track, start, look) = s;
        let n = track.keys.len();
        let lt = if n < 2 { 0.0 } else { (t - start).clamp(0.0, (n - 1) as f32 * track.dt - 1e-3) };
        let p = neopets_sim::scene::sample(track, lt).or_else(|| neopets_sim::scene::sample(track, 0.0))?;
        let at = match look {
            None => None,
            Some(None) => self.target_anchor(self.world.pack, neopets_sim::level::CameraTarget::Hero),
            Some(Some(id)) => self.added_anchor(*id),
        };
        Some(match at {
            Some(a) => {
                let (f, u) = neopets_sim::scene::look_at(p.eye, a);
                (p.eye, f, u, p.focal)
            }
            None => (p.eye, p.rows[2], p.rows[1], p.focal),
        })
    }

    /// The timeline preview's added characters `t` seconds in (part 31): each one an event puts down, walks, turns or
    /// animates is first put back where `saved` has it (its place before the preview, kept on first sight), then
    /// where the actions started by then have it: put at a point, part way along a straight walk to one (over its
    /// timeline seconds), turned to what it faces, and in the animation an `anim` has it in. `fresh` starts each
    /// animation again and runs it on to the time (a scrub); else it runs on one tick (playing).
    pub(crate) fn preview_actors(&mut self, actions: &[le::Action], keys: &[neopets_sim::cutscene::Key], t: f32, names: &std::collections::BTreeMap<(Option<u32>, String), u32>, saved: &mut Vec<(u32, [f32; 3], [f32; 3])>, fresh: bool) {
        use neopets_sim::cutscene::Row;
        let pack = self.world.pack;
        // (added id, place, facing, animation and when it started, a walk under way since)
        let mut now: Vec<(u32, [f32; 3], [f32; 3], Option<(u32, f32)>, Option<f32>)> = Vec::new();
        for k in keys {
            let Row::Thing(id) = k.row else { continue };
            let Some(h) = self.added_handle(id) else { continue };
            let Some(c) = self.characters.iter().find(|c| c.id == h) else { continue };
            if !saved.iter().any(|s| s.0 == id) {
                saved.push((id, c.position, c.facing));
            }
            if !now.iter().any(|n| n.0 == id) {
                let s = saved.iter().find(|s| s.0 == id).copied().unwrap_or((id, c.position, c.facing));
                now.push((id, s.1, s.2, None, None));
            }
        }
        let point = |p: &le::Place| {
            let f = p.axes()[2];
            let len = f[0].hypot(f[2]).max(1e-6);
            (p.at, [f[0] / len, 0.0, f[2] / len])
        };
        for k in keys.iter().filter(|k| k.start <= t) {
            let Row::Thing(id) = k.row else { continue };
            let Some(i) = now.iter().position(|n| n.0 == id) else { continue };
            let p = if k.len > 0.0 { ((t - k.start) / k.len).clamp(0.0, 1.0) } else { 1.0 };
            match &actions[k.index] {
                le::Action::Place { point: pt, .. } => {
                    let Some((at, face)) = self.world.user_points.get(pt).map(point) else { continue };
                    let y = self.ground_in(pack, at[0], at[2], at[1] + 4.0).unwrap_or(at[1]);
                    now[i].1 = [at[0], y, at[2]];
                    now[i].2 = face;
                }
                le::Action::Walk { point: pt, .. } => {
                    let Some((at, face)) = self.world.user_points.get(pt).map(point) else { continue };
                    let y = self.ground_in(pack, at[0], at[2], at[1] + 6.0).unwrap_or(at[1]);
                    let (from, to) = (now[i].1, [at[0], y, at[2]]);
                    let d = [to[0] - from[0], to[2] - from[2]];
                    let len = d[0].hypot(d[1]);
                    now[i].1 = [0, 1, 2].map(|j| from[j] + (to[j] - from[j]) * p);
                    now[i].2 = if p < 1.0 && len > 1e-3 { [d[0] / len, 0.0, d[1] / len] } else { face };
                    now[i].4 = (p < 1.0).then_some(k.start);
                }
                le::Action::Face { at, .. } => {
                    let to = match at {
                        None => Some(self.player.loco.position()),
                        Some(o) => self.added_anchor(*o),
                    };
                    if let Some(to) = to {
                        let d = [to[0] - now[i].1[0], to[2] - now[i].1[2]];
                        let len = d[0].hypot(d[1]);
                        if len > 1e-3 {
                            now[i].2 = [d[0] / len, 0.0, d[1] / len];
                        }
                    }
                }
                le::Action::Anim { who, anim, looped, .. } => {
                    now[i].3 = match anim.number(names, *who) {
                        Some(n) if *looped || t < k.start + k.len.max(1.0 / 60.0) => Some((n, k.start)),
                        _ => None,
                    };
                }
                _ => {}
            }
        }
        for (id, at, face, anim, walking) in now {
            let Some(h) = self.added_handle(id) else { continue };
            let Some(c) = self.characters.iter_mut().find(|c| c.id == h) else { continue };
            c.position = at;
            c.facing = face;
            // A walk plays the clip a script walk plays (townsfolk by their movement class, others id 2 in class 0).
            let walk = if c.townsfolk.is_some() { Some(super::townsfolk_gait(c.move_type).map_or(1, |g| g.1)) } else { (c.move_type == 0).then_some(2) };
            let (a, since) = match (anim, walking.zip(walk)) {
                (Some((n, s)), _) if c.anim.has(n) => (n, s),
                (_, Some((s, w))) if c.anim.has(w) => (w, s),
                _ => (c.idle, 0.0),
            };
            if fresh {
                c.anim.request(a, true);
                for _ in 0..(((t - since).max(0.0) * 60.0) as u32).min(1200) {
                    c.anim.tick();
                }
            } else {
                c.anim.play(a);
            }
            c.anim.tick();
        }
        self.posed += 1;
    }

    /// Where added character `id` stands here now and the animation it plays (the timeline's script report).
    pub(crate) fn added_position(&self, id: u32) -> Option<([f32; 3], u32)> {
        let h = self.added_handle(id)?;
        self.characters.iter().find(|c| c.id == h).map(|c| (c.position, c.anim.clip_state().action))
    }

    /// The timeline preview over: the characters it moved put back as `saved` has them, in their idle.
    pub(crate) fn preview_actors_back(&mut self, saved: &[(u32, [f32; 3], [f32; 3])]) {
        for &(id, at, face) in saved {
            let Some(h) = self.added_handle(id) else { continue };
            let Some(c) = self.characters.iter_mut().find(|c| c.id == h) else { continue };
            c.position = at;
            c.facing = face;
            let idle = c.idle;
            c.anim.request(idle, true);
            c.anim.tick();
        }
        self.posed += 1;
    }

    /// The level editor's preview of the hero's animation `anim`, one tick further on (the game is paused meanwhile).
    pub(crate) fn preview_hero_anim(&mut self, anim: u32) {
        self.player.hero.play(anim);
        self.player.hero.tick();
        self.posed += 1;
    }

    pub(crate) fn anims_report(&self, who: Option<u32>) -> String {
        let anim = match who {
            None => Some(&self.player.hero),
            Some(id) => match self.added_here.get(&(self.world.pack, id)) {
                Some(AddedState::Here(_, h, _)) => self.characters.iter().find(|c| c.id == *h).map(|c| &c.anim),
                _ => None,
            },
        };
        match anim {
            Some(a) => {
                let have: Vec<String> = (0..1000).filter(|&n| a.has(n)).map(|n| n.to_string()).collect();
                format!("{} has {} animations: {}", who.map_or("the hero".to_string(), |w| format!("character {w}")), have.len(), have.join(" "))
            }
            None => format!("there is no added character {} here", who.unwrap_or(0)),
        }
    }

    /// The disc worlds' water looks the user's water wants and that aren't read yet.
    pub(crate) fn wanted_water_looks(&self) -> Vec<u32> {
        let mut v: Vec<u32> = self.world.user_waters.iter().filter_map(|(_, w, _)| w.look).chain(self.world.user_looks.falls.iter().filter_map(|(_, f)| f.look)).filter(|p| !self.water_looks.contains_key(p)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    pub(crate) fn sounds_report(&self) -> Vec<String> {
        use neopets_sim::sound::AREA;
        let own = self.world.own_ambients.unwrap_or(self.world.ambients.len()).min(self.world.ambients.len());
        let bank = self.sound.slots[AREA];
        let l = self.sound.listener.point;
        let mut out = vec![format!(
            "area bank {bank:?} (loaded {}), default volume {}, listener at {:.1} {:.1} {:.1}, {} placed sounds of the world's own",
            bank.is_some_and(|b| self.sound.loaded.contains(&b)),
            self.sound.default_volume,
            l[0],
            l[1],
            l[2],
            own
        )];
        // Part 41: the music chosen and playing, and the level's looping sounds.
        let (music, off, from) = self.music_choice();
        out.push(format!(
            "music {} from {from}: bank {:?} at {}, streams {:?}",
            if off { "off".to_string() } else { music.map_or("none".to_string(), |(k, _)| k.to_string()) },
            self.bank_music.playing,
            self.bank_music.volume,
            self.music.channels.map(|c| (c.stream, c.volume))
        ));
        for &(bank, cue, at) in &self.world.user_loops {
            let slot = self.bank_slot(bank, neopets_sim::sound::MAIN);
            let emitter = at.and_then(|p| self.world.user_points.get(&p)).map(|p| p.at);
            let on = slot.is_some_and(|s| self.sound.has(s, cue as i32, emitter));
            out.push(format!("loop {cue} of bank {} from {}: {}", bank.unwrap_or(le::MAIN_BANK), at.map_or("everywhere".to_string(), |p| format!("point {p}")), if on { "playing" } else { "not playing" }));
        }
        for (i, a) in self.world.ambients.iter().enumerate().skip(own) {
            let d = ((a.centre[0] - l[0]).powi(2) + (a.centre[1] - l[1]).powi(2) + (a.centre[2] - l[2]).powi(2)).sqrt();
            let (bank, point) = self.world.user_ambient_sounds.get(i - own).copied().unwrap_or((None, None));
            let on = self.bank_slot(bank, AREA).is_some_and(|s| self.sound.has(s, a.cue, Some(a.centre)));
            let stopped = point.is_some_and(|p| self.world.sounds_stopped.contains(&p));
            out.push(format!(
                "sound {}{}{} at {:.1} {:.1} {:.1} radius {}, {d:.1} from the listener, tries {}: {}",
                a.cue,
                bank.map_or(String::new(), |b| format!(" of bank {b}")),
                if stopped { " (stopped by an event)" } else { "" },
                a.centre[0],
                a.centre[1],
                a.centre[2],
                a.radius,
                self.world.ambient_counters.get(i).copied().unwrap_or(99),
                if on { "playing" } else { "not playing" }
            ));
        }
        out
    }

    /// The settings of the user's world being played (docs/EDITOR-ROADMAP.md part 52): its own, or those of the user's
    /// world built on this land; None in a world of the disc (a disc world's file's settings do nothing).
    pub fn user_settings(&self) -> Option<&le::NewLevel> {
        self.world.user_level.as_ref().filter(|_| is_user_world(self.world.pack) || self.world.land_of.is_some())
    }

    /// The sky a user's world takes from a disc world (`sky PACK`, part 52): the dome of that world's area (SPEC-0046
    /// Sky domes) and the colour its whole-world haze lays over the sky (vector A and its weight, 0 with no haze; None
    /// until the world is read).
    pub fn user_sky(&self) -> Option<(u32, u32, Option<[f32; 4]>)> {
        let pack = le::sky_world(self.user_settings()?.sky)?;
        let dome = neopets_data::area::dome_for_slot(self.boot.areas.slot_of(pack));
        let haze = self.world_looks.get(&pack).map(|l| l.as_ref().and_then(|l| l.haze.as_ref()).map_or([0.0; 4], |z| z.a));
        Some((pack, dome, haze))
    }

    /// The light of the user's world's ground and models (part 52): its sun and ambient (None for the colours as made).
    pub fn user_lighting(&self) -> Option<le::Lighting> {
        self.user_settings().and_then(|l| le::Lighting::of(l.sun, l.ambient))
    }

    pub(crate) fn user_looks_step(&mut self) {
        let user = is_user_world(self.world.pack);
        let level = self.world.user_level.as_ref().filter(|_| user);
        let light = level.and_then(|l| l.light);
        let haze = self.world.event_haze.or_else(|| level.and_then(|l| l.haze));
        if (!user && self.world.event_haze.is_none()) || self.world.user_look == Some((light, haze)) {
            return;
        }
        let read = |p: u32| self.world_looks.get(&p).cloned();
        let lights = match light {
            Some(p) => match read(p) {
                None => return,
                Some(l) => l,
            },
            None => None,
        };
        let from = match haze {
            Some(le::Haze::From(p)) => match read(p) {
                None => return,
                Some(l) => l,
            },
            _ => None,
        };
        if user {
            self.world.lights = lights.map_or(Vec::new(), |l| l.lights.clone());
        }
        self.world.atmos = match haze {
            None | Some(le::Haze::Off) => vec![neopets_sim::atmosphere::Zone::clear()],
            Some(le::Haze::From(_)) => from.and_then(|l| l.haze.clone()).into_iter().collect(),
            Some(le::Haze::Own { colour, strength, depth, tint, tint_strength }) => vec![haze_zone(colour, strength, depth, tint, tint_strength)],
        };
        self.world.user_look = Some((light, haze));
        // No crossfade from the world before: the game's ends only when the eye moves 50 away, and a user's world
        // often starts where the last one's eye was, so the haze would stay faded.
        self.atmos_sel.reset();
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      LOOK world {}: {} light sets, haze {:?}", self.world.pack, self.world.lights.len(), self.world.atmos.first().map(|z| (z.a, z.b, z.depth)));
        }
    }

    /// The handle of added piece `id` of the current world while it is here (a character the user added).
    pub(super) fn added_handle(&self, id: u32) -> Option<u64> {
        match self.added_here.get(&(self.world.pack, id))? {
            AddedState::Here(_, handle, _) => Some(*handle),
            _ => None,
        }
    }

    /// Whether a user's chest has been opened (in this visit, or before in the saved game).
    pub fn chest_opened(&self, pack: u32, id: u32) -> bool {
        let pack = if pack == self.world.pack { self.edit_pack() } else { pack };
        self.chest_open.contains_key(&(pack, id)) || self.progress.ran.contains(&(pack, id))
    }

    /// The seals of the current world's chests that were copied from the disc's element-sealed chests, as breakables of
    /// the level editor's (each by its chest's id, which no breakable has): the disc seal where it sits on the chest,
    /// broken for good once the chest is open.
    pub fn user_seals(&self) -> Vec<(u32, le::Breakable)> {
        self.world
            .user_chests
            .iter()
            .filter_map(|(&id, c)| {
                let src = self.chest_sources.get(&(c.pack, c.group))?.as_ref()?;
                let (index, _, m) = src.seal?;
                let m = src.frame(&c.place) * bevy::math::Mat4::from_cols_array(&m);
                Some((id, le::Breakable { pack: c.pack, index, place: le::Place::from_matrix(&m.to_cols_array()), reward: le::Reward::Nothing, once: true, after: None, element: None }))
            })
            .collect()
    }

    /// A user's sealed chest whose seal has just broken under a matching Mote (SPEC-0048 Element gate, Open, from step 2,
    /// with the user's reward; the disc chest's objects and world display mask belong to its own world and aren't
    /// used): the hero holsters, camera 0 (waited for) and cue 182, effect 791 at X + 2.9 d, the hero's animations 192
    /// and 186 with camera 1, then the reward from X + 2.2 d flying back along -d, where X and d are the chest's
    /// locator; opened in the saved game. The cameras are the chest's shot (`user_chest_shots`).
    fn user_seal_open(&mut self, id: u32) {
        let pack = self.edit_pack();
        let Some(c) = self.world.user_chests.get(&id).copied() else { return };
        let Some(src) = self.chest_sources.get(&(c.pack, c.group)).cloned().flatten() else { return };
        self.progress.ran.insert((pack, id));
        self.chest_open.insert((pack, id), self.ticks);
        let frame = src.frame(&c.place);
        let (x, d) = match src.locator {
            Some((l, f)) => {
                let f = frame.transform_vector3(f.into());
                let f = bevy::math::Vec3::new(f.x, 0.0, f.z).normalize_or(bevy::math::Vec3::Z);
                (frame.transform_point3(l.into()).to_array(), f.to_array())
            }
            None => (self.player.loco.position(), self.player.loco.facing),
        };
        let fx = [x[0] + 2.9 * d[0], x[1] + 2.9 * d[1], x[2] + 2.9 * d[2]];
        self.chest_drop = Some(([x[0] + 2.2 * d[0], x[1] + 2.2 * d[1], x[2] + 2.2 * d[2]], d, c.reward));
        let secs = |s: f32| Action::Sleep { ticks: (s * 60.0).round() as u32 };
        let [shot0, shot1] = self.user_chest_shots(&c, &src);
        let mut v = vec![Action::HudReset, Action::Equip { on: false }, secs(0.3)];
        v.extend(shot0.map(|track| Action::PlayCamera { track, wait: true, end: 1, speed: 1.0 }));
        v.extend([Action::MainCue { cue: 182 }, secs(1.3), secs(2.0), secs(2.4), Action::EffectAt { id: 791, at: fx, dir: d }, Action::HeroAnim { anim: 192, wait: false }, secs(2.3), secs(1.0)]);
        v.extend(shot1.map(|track| Action::PlayCamera { track, wait: false, end: 1, speed: 1.0 }));
        v.extend([Action::HeroAnim { anim: 186, wait: false }, Action::UserChestReward, secs(2.0), Action::ReturnCamera { preset: -1, release: true }]);
        self.apply(&v);
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      CHEST {id} of {pack} unsealed on tick {}: reward {:?}", self.ticks, c.reward);
        }
    }

    /// The time on a user's chest's open clip: 0 while closed, running from the open, its end once opened.
    pub fn chest_lid_time(&self, pack: u32, id: u32, length: f32) -> f32 {
        let pack = if pack == self.world.pack { self.edit_pack() } else { pack };
        match self.chest_open.get(&(pack, id)) {
            Some(&start) => (self.ticks.saturating_sub(start) as f32 / 60.0).min(length),
            None if pack == self.edit_pack() && self.progress.ran.contains(&(pack, id)) => length,
            None => 0.0,
        }
    }

    /// The user's chests, as the game's lock chests without a lock (SPEC-0048 Lock chests, Press rule), after the
    /// hero's update: in the press sphere, with no Square caption set before in this pass and the hero not busy, the
    /// "Open" prompt; Square with the hero on the floor opens it once in the saved game: the hero to the chest's
    /// locator, the open clip, effect 790 and cue 142, the hero's animation 162, then the reward at the drop point,
    /// with the chest's shot: camera 0 at the open and camera 1 a second after the reward (steps 5 and 7;
    /// `user_chest_shots`).
    pub(super) fn user_chest_step(&mut self) {
        let pack = self.edit_pack();
        self.world.user_cylinders.clear();
        let chests: Vec<(u32, le::Chest)> = self.world.user_chests.iter().map(|(&id, c)| (id, *c)).collect();
        let feet = self.player.loco.position();
        for (id, c) in chests {
            let Some(src) = self.chest_sources.get(&(c.pack, c.group)).cloned().flatten() else { continue };
            let frame = src.frame(&c.place);
            let at = |p: [f32; 3]| frame.transform_point3(p.into()).to_array();
            let scale = c.place.size.iter().copied().fold(0.0f32, f32::max).max(0.01);
            if let Some((base, length, radius)) = src.cylinder {
                self.world.user_cylinders.push((at(base), length * c.place.size[1], radius * scale));
            }
            // Online (part 57), a joiner opens none itself: the host's opening comes as an event.
            if self.chest_open.contains_key(&(pack, id)) || self.progress.ran.contains(&(pack, id)) || (self.net_follow && !self.net_apart) {
                continue;
            }
            // A sealed chest opens by its seal, not by Square: near it, context prompt 29 while the hero's Mote doesn't
            // match the seal (E_t not 0 and not E_a) and 30 otherwise (SPEC-0048 Element gate, Prompt thread; the
            // prompt isn't put away after a Square press here).
            let sealed = src.seal.map(|s| s.1 as i32);
            let near = user_chest_reach(&src, &c, feet);
            if !near || self.door_prompt.is_some() || self.talk_prompt || self.save_prompt || self.dialogue_open || hero_states::busy_state(self.player.loco.state) {
                continue;
            }
            if let Some(e_t) = sealed {
                let e_a = neopets_sim::mote::element(self.equipment.motes[0][2]);
                self.door_prompt = Some(if e_t != 0 && e_a != e_t { 29 } else { 30 });
                continue;
            }
            self.door_prompt = Some(6);
            let on_floor = self.player.loco.body.floor || self.player.loco.body.gap < 0.1;
            if !(self.square_now && on_floor) {
                continue;
            }
            // A key (SPEC-0048 Press rule, step 4, as LockChest locks the game's chests): carried, all of it is taken and
            // the chest opens; not carried, it stays shut and its `locked` events run (with none, a note names the key).
            if c.key > 0 {
                let key = u16::try_from(c.key).unwrap_or(u16::MAX);
                if self.state.has_item(key) {
                    self.state.remove_all(key);
                } else {
                    self.square_now = false;
                    if self.world.user_events.values().any(|e| e.trigger == Trigger::Locked(id)) {
                        self.happened.push(Happening::Locked(id));
                    } else {
                        let name = self.item_label(key);
                        self.event_action(le::Action::Text(format!("It's locked. It opens with the {name}.")));
                    }
                    if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                        println!("      CHEST {id} of {pack} locked on tick {}: key {key} not carried", self.ticks);
                    }
                    continue;
                }
            }
            // Opened: kept with the saved game, as the game sets its chests' collected entries.
            self.progress.ran.insert((pack, id));
            self.chest_open.insert((pack, id), self.ticks);
            // Hosting online (part 57): the joiners see it open.
            if self.coop_remote {
                self.net_level_out.push(crate::net::Event::Chest(pack, id));
            }
            let (x, d) = match src.locator {
                Some((l, f)) => {
                    let f = frame.transform_vector3(f.into());
                    let f = bevy::math::Vec3::new(f.x, 0.0, f.z).normalize_or(bevy::math::Vec3::Z);
                    (at(l), f.to_array())
                }
                None => (feet, self.player.loco.facing),
            };
            if src.locator.is_some() {
                let y = self.ground_in(pack, x[0], x[2], x[1] + 4.0).unwrap_or(x[1]);
                self.place_hero(([x[0], y, x[2]], d));
            }
            let b = [x[0] + 2.9 * d[0], x[1] + 2.9 * d[1], x[2] + 2.9 * d[2]];
            let f = [d[0], 0.0, d[2]];
            let table = self.effect_table.clone();
            self.effects.one_shot(&table, 790, b, [[f[2], 0.0, -f[0]], [0.0, 1.0, 0.0], f], &mut self.rng);
            self.cue(142);
            self.chest_drop = Some(([x[0] + 2.4 * d[0], x[1] + 2.4 * d[1] + 0.4, x[2] + 2.4 * d[2]], d, c.reward));
            let [shot0, shot1] = self.user_chest_shots(&c, &src);
            let camera = |track: usize| Action::PlayCamera { track, wait: false, end: 1, speed: 1.0 };
            let mut v = vec![Action::HoldHero];
            v.extend(shot0.map(camera));
            v.extend([Action::HeroAnim { anim: 162, wait: true }, Action::UserChestReward, Action::Sleep { ticks: 60 }]);
            v.extend(shot1.map(camera));
            v.extend([Action::Sleep { ticks: 90 }, Action::WaitDialog, Action::ReturnCamera { preset: -1, release: true }]);
            self.apply(&v);
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      CHEST {id} of {pack} opened on tick {}: hero at {x:?} facing {d:?}, reward {:?}", self.ticks, c.reward);
            }
        }
    }

    /// Another player's Square at user's chest `id` locked with a key that isn't carried (the multiplayer sweep round 11,
    /// 2026-12-16): the chest stays shut and its `locked` events run, acting on that player (`who`, as `stepping`), as
    /// `user_chest_step` has them for player 1; player 1 isn't brought over (before, each Square put player 1 at the
    /// chest and pushed the player aside). False when the chest opens (its key is carried, or it has none).
    pub(super) fn user_chest_locked(&mut self, id: u32, who: usize) -> bool {
        let Some(c) = self.world.user_chests.get(&id).copied() else { return false };
        let key = u16::try_from(c.key).unwrap_or(u16::MAX);
        if c.key == 0 || self.state.has_item(key) || crate::envs::var("NEOPETS_COOP_LEVEL").is_ok_and(|v| v.trim() == "0") {
            return false;
        }
        let events: Vec<u32> = self.world.user_events.iter().filter(|(_, e)| e.trigger == Trigger::Locked(id)).map(|(&e, _)| e).collect();
        if events.is_empty() {
            let name = self.item_label(key);
            self.event_action(le::Action::Text(format!("It's locked. It opens with the {name}.")));
        } else {
            for e in events {
                self.world.event_setter.insert(e, who);
            }
            self.happened.push(Happening::Locked(id));
        }
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      CHEST {id} of {} locked on tick {} for player {}: key {key} not carried", self.edit_pack(), self.ticks, who + 1);
        }
        true
    }

    /// Another player's user's chest (co-op and online; docs/MULTIPLAYER.md), swapped in as `player` for its co-op step:
    /// the unopened chest it stands at as `user_chest_step` finds player 1's, and its prompt (6, or a seal's 29 or 30).
    pub(super) fn user_chest_near(&self) -> Option<(u32, u16)> {
        if self.world.user_chests.is_empty() || self.door_prompt.is_some() || self.talk_prompt || self.dialogue_open || hero_states::busy_state(self.player.loco.state) {
            return None;
        }
        let pack = self.edit_pack();
        let feet = self.player.loco.position();
        for (&id, c) in &self.world.user_chests {
            let Some(Some(src)) = self.chest_sources.get(&(c.pack, c.group)) else { continue };
            if self.chest_open.contains_key(&(pack, id)) || self.progress.ran.contains(&(pack, id)) || !user_chest_reach(src, c, feet) {
                continue;
            }
            let prompt = match src.seal {
                Some(s) => {
                    let (e_t, e_a) = (s.1 as i32, neopets_sim::mote::element(self.equipment.motes[0][2]));
                    if e_t != 0 && e_a != e_t { 29 } else { 30 }
                }
                None => 6,
            };
            return Some((id, prompt));
        }
        None
    }

    /// A user's chest's cameras 0 and 1 for its open, as tracks put after the world's own (slots 1 and 2 of
    /// `user_track_put`): the disc chest's own moved with it, none, or the user's cameras held still.
    fn user_chest_shots(&mut self, c: &le::Chest, src: &ChestSource) -> [Option<usize>; 2] {
        let still = |k: Option<u32>, w: &World| k.and_then(|k| w.user_cameras.get(&k)).map(|cam| neopets_sim::scene::Track { head: camera_key(cam), dt: 1.0, per_key_focal: false, keys: Vec::new() });
        let tracks = match c.shot {
            le::ChestShot::Own => [src.camera(0, &c.place), src.camera(1, &c.place)],
            le::ChestShot::Off => [None, None],
            le::ChestShot::Cameras(a, b) => [still(Some(a), &self.world), still(b, &self.world)],
        };
        let [a, b] = tracks;
        [a.map(|t| self.user_track_put(1, t)), b.map(|t| self.user_track_put(2, t))]
    }

    /// A user's chest's reward (SPEC-0048 Lock chests, step 6, with the user's reward for the placement's): dropped
    /// at the drop point flying back toward the hero, each 0.4 s after the one before, as the game drops a chest's.
    /// The level editor's breakables of this world joined to its own (after them), once their disc breakables are read:
    /// each a copy of its disc breakable (its look, volume, pieces, element, material and blast) at its place, turned with
    /// it, with no script, drop placement or spawn key of its own world, and its body touch firing no trigger. So the
    /// game's break routes (SPEC-0048) meet them as any other. Built again when they change, keeping the state of the
    /// unchanged; one broken `once` stays broken in the saved game.
    pub(super) fn user_break_step(&mut self) {
        let pack = self.edit_pack();
        let loaded = |b: &le::Breakable| matches!(self.break_sources.get(&(b.pack, b.index)), Some(Some(_)));
        let mut want: Vec<(u32, le::Breakable)> = self.world.user_breaks.iter().filter(|(_, b)| loaded(b)).map(|(&id, b)| (id, *b)).collect();
        // The seals of sealed chests join them, by their chests' ids.
        want.extend(self.user_seals().into_iter().filter(|(_, b)| loaded(b)));
        if want == self.world.user_break_built {
            return;
        }
        let own = self.world.breakables.len().saturating_sub(self.world.user_break_built.len());
        let was: HashMap<u32, (le::Breakable, i32)> = self.world.user_break_built.iter().zip(self.world.breakables.get(own..).unwrap_or(&[])).map(|((id, p), b)| (*id, (*p, b.state))).collect();
        self.world.breakables.truncate(own);
        for (id, p) in &want {
            let Some(Some(src)) = self.break_sources.get(&(p.pack, p.index)) else { continue };
            let m = break_matrix(src, &p.place);
            let t = m * bevy::math::Mat4::from_cols_array(&src.matrix).inverse();
            let mut b = (**src).clone();
            b.matrix = m.to_cols_array();
            if let Some(v) = b.volume.as_mut() {
                let dir = |a: [f32; 3]| t.transform_vector3(a.into()).normalize_or_zero().to_array();
                v.centre = t.transform_point3(v.centre.into()).to_array();
                v.axis = dir(v.axis);
                v.axes = v.axes.map(dir);
                v.number = u16::MAX;
            }
            b.script = -1;
            b.drop = -1;
            b.spawn_key = -1;
            // Part 47: an element gate's class, for the break routes' own gate (SPEC-0048 Break routes, step 2).
            if let Some(k) = p.element {
                b.element = k;
            }
            // Its mesh is a range of its own world's bytes: the editor's view draws it (`added_view`).
            b.mesh = None;
            // A chain's stage (`after`) starts disabled (state 0: not drawn, not hit; SPEC-0048 Switch groups,
            // set-up) unless the stage before it is broken: for good (`once`), or already in this visit.
            let fresh = match p.after.and_then(|a| self.world.user_breaks.get(&a).map(|q| (a, q))) {
                Some((a, q)) if !(q.once && self.progress.ran.contains(&(pack, a))) && was.get(&a).is_none_or(|w| w.1 != 2) => 0,
                _ => 1,
            };
            b.state = if p.once && self.progress.ran.contains(&(pack, *id)) { 2 } else { was.get(id).filter(|w| w.0 == *p).map_or(fresh, |w| w.1) };
            self.world.breakables.push(b);
        }
        self.world.user_break_built = want;
    }

    /// Breakable `i` of this world has just broken: when it is the level editor's, its reward drops where it stood as
    /// an enemy's carried NeoPoints drop (SPEC-0021 Part D: s 0.25 and 1.0, no spacing), one broken `once` is kept
    /// in the saved game, the stages that come after it are armed as a switch group arms its next member (SPEC-0048
    /// Switch groups: drawn at once in state 3, breakable 24 ticks later), and its `broken` events are set off.
    pub(super) fn user_break_broken(&mut self, i: usize) {
        let own = self.world.breakables.len().saturating_sub(self.world.user_break_built.len());
        let Some(&(id, p)) = i.checked_sub(own).and_then(|k| self.world.user_break_built.get(k)) else { return };
        if self.world.user_chests.contains_key(&id) {
            self.user_seal_open(id);
            return;
        }
        let pack = self.edit_pack();
        let at = self.world.breakables[i].position();
        if p.once {
            self.progress.ran.insert((pack, id));
        }
        let next: Vec<usize> = self.world.user_break_built.iter().enumerate().filter(|(_, (_, q))| q.after == Some(id)).map(|(k, _)| own + k).collect();
        for j in next {
            if let Some(b) = self.world.breakables.get_mut(j).filter(|b| b.state == 0) {
                b.state = 3;
                self.chain_arms.push((pack, j, self.ticks + 24));
            }
        }
        self.happened.push(Happening::Broken(id));
        let spawn = |id: u16, charm: bool| neopets_sim::items::Spawn { id, point: at, placed: false, charm, s0: 0.25, s1: 1.0, delay: 0.0, larg: -1.0, direction: None, flag: 0, map: 0, price: 0 };
        match p.reward {
            le::Reward::Nothing => {}
            le::Reward::Item { id, count } => {
                if let Ok(id) = u16::try_from(id) {
                    let charm = self.item_kind(id) == 17;
                    for _ in 0..count.min(20) {
                        self.spawn_item(pack, spawn(id, charm));
                    }
                }
            }
            le::Reward::Money(n) => {
                for id in neopets_sim::items::coin_split(n.min(i32::MAX as u32) as i32, &self.coins.0, &self.coins.1) {
                    self.spawn_item(pack, spawn(id, false));
                }
            }
        }
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      BREAKABLE {id} of {pack} broken on tick {} at {at:?}, reward {:?}", self.ticks, p.reward);
        }
    }

    /// The level editor's breakables that another comes after (`after`): a hit on one takes the chain hook's way
    /// (`user_chain_break`), not the contact route.
    pub(super) fn user_chain_hooked(&self) -> Vec<usize> {
        let w = &self.world;
        let own = w.breakables.len().saturating_sub(w.user_break_built.len());
        w.user_break_built
            .iter()
            .enumerate()
            .filter(|(_, (id, _))| !w.user_chests.contains_key(id) && w.user_break_built.iter().any(|(_, q)| q.after == Some(*id)))
            .map(|(k, _)| own + k)
            .collect()
    }

    /// The chain hook for the level editor's breakables hit (SPEC-0048 Switch groups, chain hook, steps 2 and 3): each
    /// in state 1 breaks with no cue and no push, and its next stages are armed (`user_break_broken`).
    pub(super) fn user_chain_break(&mut self, hit: Vec<usize>) {
        let from = self.break_from.take();
        for i in hit {
            if self.world.breakables.get(i).is_some_and(|b| b.state == 1) {
                self.break_one_with(i, false);
            }
        }
        self.break_from = from;
    }

    pub(super) fn user_chest_reward(&mut self) {
        let Some((a, d, reward)) = self.chest_drop.take() else { return };
        let pack = self.world.pack;
        let spawn = |id: u16, charm: bool, k: usize| neopets_sim::items::Spawn {
            id,
            point: a,
            placed: false,
            charm,
            s0: 0.25,
            s1: 1.0,
            delay: 0.4 * k as f32,
            larg: -1.0,
            direction: Some([-d[0], -d[1], -d[2]]),
            flag: 0,
            map: 0,
            price: 0,
        };
        match reward {
            le::Reward::Nothing => {}
            le::Reward::Item { id, count } => {
                let Ok(id) = u16::try_from(id) else { return };
                let charm = self.item_kind(id) == 17;
                for k in 0..count.min(20) as usize {
                    self.spawn_item(pack, spawn(id, charm, k));
                }
            }
            le::Reward::Money(n) => {
                for (k, id) in neopets_sim::items::coin_split(n.min(i32::MAX as u32) as i32, &self.coins.0, &self.coins.1).into_iter().enumerate() {
                    self.spawn_item(pack, spawn(id, false, k));
                }
            }
        }
    }
}

/// A user's door as the game's teleport plane: its bottom left corner, facing along the place's turn, `size[0]` wide
/// and `size[1]` high.
/// The groups of a world's items for sale (part 60): those within 10 of another of the group (across the ground), each
/// group the indices of its items, in the order the items come.
pub fn shop_groups(at: &[[f32; 3]]) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..at.len()).collect();
    fn root(g: &mut [usize], mut k: usize) -> usize {
        while g[k] != k {
            g[k] = g[g[k]];
            k = g[k];
        }
        k
    }
    for a in 0..at.len() {
        for b in a + 1..at.len() {
            if (at[a][0] - at[b][0]).hypot(at[a][2] - at[b][2]) < 10.0 {
                let (ra, rb) = (root(&mut group, a), root(&mut group, b));
                group[ra.max(rb)] = ra.min(rb);
            }
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut first: std::collections::BTreeMap<usize, usize> = Default::default();
    for k in 0..at.len() {
        let r = root(&mut group, k);
        let n = *first.entry(r).or_insert_with(|| {
            out.push(Vec::new());
            out.len() - 1
        });
        out[n].push(k);
    }
    out
}

/// A shop piece's box round items for sale (part 60): their ground extent and 2 more each way (the game's buy reach
/// is 4 facing the item), from 1 under the lowest to 4 over the highest; and its middle.
pub fn shop_box(at: &[[f32; 3]]) -> (le::Place, [f32; 3]) {
    let lo = at.iter().fold([f32::MAX; 3], |m, p| [m[0].min(p[0]), m[1].min(p[1]), m[2].min(p[2])]);
    let hi = at.iter().fold([f32::MIN; 3], |m, p| [m[0].max(p[0]), m[1].max(p[1]), m[2].max(p[2])]);
    let r = |v: f32| (v * 100.0).round() / 100.0;
    let middle = [r((lo[0] + hi[0]) * 0.5), r(lo[1] - 1.0), r((lo[2] + hi[2]) * 0.5)];
    let size = [r(hi[0] - lo[0] + 4.0), r(hi[1] - lo[1] + 5.0), r(hi[2] - lo[2] + 4.0)];
    (le::Place { at: middle, turn: [0.0; 3], size }, middle)
}

/// A disc world's door as a door piece's place (part 59; the other way from `door_plane`): its foot's middle, turned to
/// face along the plane's normal, its width and height (1 deep). None for a door lying flat (SPEC-0006 Teleport
/// landing's flat planes), which a door piece can't be.
pub fn plane_place(pl: &TeleportPlane) -> Option<le::Place> {
    if pl.f[1].abs() > 0.85 || pl.w <= 0.0 || pl.h <= 0.0 {
        return None;
    }
    let at = [pl.p[0] + pl.d[0] * pl.w * 0.5, pl.p[1], pl.p[2] + pl.d[2] * pl.w * 0.5];
    let yaw = (pl.f[0].atan2(pl.f[2]).to_degrees() * 10.0).round() / 10.0;
    let r = |v: f32| (v * 1000.0).round() / 1000.0;
    Some(le::Place { at: at.map(r), turn: [yaw, 0.0, 0.0], size: [r(pl.w), r(pl.h), 1.0] })
}

pub fn door_plane(place: &le::Place) -> TeleportPlane {
    let [x, _, z] = place.axes();
    let f = bevy::math::Vec3::new(z[0], 0.0, z[2]).normalize_or(bevy::math::Vec3::Z);
    let d = bevy::math::Vec3::new(x[0], 0.0, x[2]).normalize_or(bevy::math::Vec3::X);
    let w = place.size[0].abs();
    let p = bevy::math::Vec3::from(place.at) - d * (w * 0.5);
    TeleportPlane { p: p.to_array(), f: f.to_array(), d: d.to_array(), q: [0.0, 1.0, 0.0], w, h: place.size[1].abs() }
}

/// The draw matrix of a level editor's breakable: its place (turn and position) with its disc breakable's own size.
pub fn break_matrix(src: &neopets_data::world::Breakable, place: &le::Place) -> bevy::math::Mat4 {
    let m = bevy::math::Mat4::from_cols_array(&src.matrix);
    let size = bevy::math::Vec3::new(m.x_axis.truncate().length(), m.y_axis.truncate().length(), m.z_axis.truncate().length());
    bevy::math::Mat4::from_cols_array(&le::Place { size: [1.0; 3], ..*place }.matrix()) * bevy::math::Mat4::from_scale(size)
}

/// A camera of the level editor's as a key of the game's camera tracks (SPEC-0027 Cutscene camera tracks: the key's
/// quaternion gives the rows right, up and forward).
pub fn camera_key(k: &le::Camera) -> neopets_sim::scene::Key {
    let [x, y, z] = k.place.axes().map(bevy::math::Vec3::from);
    rows_key(x, y, z, k.place.at, k.focal())
}

/// A timeline preview's shot: its track, when it starts and what it looks at (Some(None) the hero, Some(Some(id)) an
/// added thing).
type Shot = (neopets_sim::scene::Track, f32, Option<Option<u32>>);

/// The view (eye, the way it looks and its up, as `Play::camera` gives them) as a place: its turn, pitch and roll.
pub(crate) fn view_place(eye: [f32; 3], look: [f32; 3], up: [f32; 3]) -> le::Place {
    use bevy::math::Vec3;
    let f = Vec3::from(look).normalize_or(Vec3::Z);
    let turn = [f.x.atan2(f.z).to_degrees(), (-f.y).clamp(-1.0, 1.0).asin().to_degrees(), 0.0];
    let level = le::Place { at: eye, turn, size: [1.0; 3] };
    // Its roll: the angle from the level view's up to its own about the way it looks (the sign as the place reads it).
    let [_, up0, _] = level.axes().map(Vec3::from);
    let u = Vec3::from(up).normalize_or(Vec3::Y);
    let r = up0.cross(u).dot(f).atan2(up0.dot(u)).to_degrees();
    let rolled = |r: f32| le::Place { turn: [turn[0], turn[1], r], ..level };
    let close = |r: f32| Vec3::from(rolled(r).axes()[1]).dot(u);
    if r.abs() < 0.01 { level } else if close(r) >= close(-r) { rolled(r) } else { rolled(-r) }
}

/// A glide's keys from a view to a camera: its turn, pitch and roll blended apart (the shortest way round), so the
/// view doesn't lean as a blend of whole turns does over a wide swing, eased in and out, 15 a second; the last key
/// twice so the play ends on the camera's own pose.
pub(crate) fn glide_keys(from: le::Place, focal: f32, to: &le::Camera, seconds: f32) -> Vec<neopets_sim::scene::Key> {
    let n = ((seconds * 15.0).ceil() as usize).clamp(2, 9000);
    let wrap = |d: f32| (d + 180.0).rem_euclid(360.0) - 180.0;
    let d = [0, 1, 2].map(|k| wrap(to.place.turn[k] - from.turn[k]));
    let mut keys: Vec<neopets_sim::scene::Key> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let s = t * t * (3.0 - 2.0 * t);
            let place = le::Place {
                at: [0, 1, 2].map(|k| from.at[k] + (to.place.at[k] - from.at[k]) * s),
                turn: [0, 1, 2].map(|k| from.turn[k] + d[k] * s),
                size: [1.0; 3],
            };
            let [x, y, z] = place.axes().map(bevy::math::Vec3::from);
            rows_key(x, y, z, place.at, focal + (to.focal() - focal) * s)
        })
        .collect();
    keys.push(*keys.last().unwrap());
    keys
}

/// A hand-keyed track's keys (part 31): from the first camera through each next over its seconds, 15 a second,
/// through the cameras' places on a Catmull-Rom curve (so the ones between are passed without stopping) with their
/// turns, pitches, rolls and focal lengths blended the same way (each the shortest way round from the one before);
/// the last key twice, as a glide's. Also the step between keys.
pub(crate) fn track_keys(cams: &[(f32, le::Camera)]) -> (Vec<neopets_sim::scene::Key>, f32) {
    use bevy::math::Vec3;
    let wrap = |d: f32| (d + 180.0).rem_euclid(360.0) - 180.0;
    // The turns unwrapped along the track, so each blends the short way from the one before.
    let mut turns: Vec<[f32; 3]> = Vec::with_capacity(cams.len());
    for (k, (_, c)) in cams.iter().enumerate() {
        let t = match turns.last() {
            Some(prev) => std::array::from_fn(|i| prev[i] + wrap(c.place.turn[i] - prev[i])),
            None => c.place.turn,
        };
        turns.push(t);
        let _ = k;
    }
    let pos: Vec<Vec3> = cams.iter().map(|(_, c)| Vec3::from(c.place.at)).collect();
    let focal: Vec<f32> = cams.iter().map(|(_, c)| c.focal()).collect();
    let n = cams.len();
    let at = |i: isize| i.clamp(0, n as isize - 1) as usize;
    // Catmull-Rom between key i and i + 1 at u (0 to 1).
    let cr = |p0: f32, p1: f32, p2: f32, p3: f32, u: f32| 0.5 * (2.0 * p1 + (p2 - p0) * u + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u * u + (3.0 * p1 - p0 - 3.0 * p2 + p3) * u * u * u);
    let mut keys = Vec::new();
    let mut steps = 0usize;
    let mut seconds = 0.0f32;
    for i in 0..n - 1 {
        let leg = cams[i + 1].0.max(1.0 / 60.0);
        seconds += leg;
        let m = ((leg * 15.0).round() as usize).clamp(1, 9000);
        steps += m;
        let (a, b, c, d) = (at(i as isize - 1), i, i + 1, at(i as isize + 2));
        for s in 0..m {
            let u = s as f32 / m as f32;
            let p = Vec3::new(cr(pos[a].x, pos[b].x, pos[c].x, pos[d].x, u), cr(pos[a].y, pos[b].y, pos[c].y, pos[d].y, u), cr(pos[a].z, pos[b].z, pos[c].z, pos[d].z, u));
            let turn: [f32; 3] = std::array::from_fn(|k| cr(turns[a][k], turns[b][k], turns[c][k], turns[d][k], u));
            let place = le::Place { at: p.into(), turn, size: [1.0; 3] };
            let [x, y, z] = place.axes().map(Vec3::from);
            keys.push(rows_key(x, y, z, place.at, cr(focal[a], focal[b], focal[c], focal[d], u)));
        }
    }
    let last = &cams[n - 1].1;
    keys.push(camera_key(last));
    keys.push(*keys.last().unwrap());
    (keys, seconds / steps as f32)
}

/// A ride's keys: evenly along the path's line by distance over the seconds (15 a second, as a glide's), `up` above
/// it, each facing the way the line goes there (from 3 behind to 3 ahead, so corners turn smoothly); the last key
/// twice, as a glide's.
pub(crate) fn ride_keys(line: &[[f32; 3]], up: f32, focal: f32, seconds: f32) -> Vec<neopets_sim::scene::Key> {
    use bevy::math::Vec3;
    let p: Vec<Vec3> = line.iter().map(|&q| Vec3::from(q) + Vec3::Y * up).collect();
    let lens: Vec<f32> = p.windows(2).map(|w| w[0].distance(w[1])).collect();
    let total: f32 = lens.iter().sum::<f32>().max(1e-3);
    let at = |d: f32| {
        let mut d = d.clamp(0.0, total);
        for (k, l) in lens.iter().enumerate() {
            if d <= *l || k + 1 == lens.len() {
                return p[k].lerp(p[k + 1], (d / l.max(1e-6)).clamp(0.0, 1.0));
            }
            d -= l;
        }
        p[p.len() - 1]
    };
    let n = ((seconds * 15.0).ceil() as usize).clamp(2, 9000);
    let mut keys: Vec<neopets_sim::scene::Key> = (0..=n)
        .map(|i| {
            let d = total * i as f32 / n as f32;
            let pos = at(d);
            let f = (at(d + 3.0) - at(d - 3.0)).normalize_or(Vec3::Z);
            let place = view_place(pos.into(), f.into(), [0.0, 1.0, 0.0]);
            let [x, y, z] = place.axes().map(Vec3::from);
            rows_key(x, y, z, place.at, focal)
        })
        .collect();
    keys.push(*keys.last().unwrap());
    keys
}

/// A key whose rows are x, y and z: the track's matrix of q is q's turn, whose rows are wanted, so q is the turn that
/// takes the axes to x, y and z, reversed.
fn rows_key(x: bevy::math::Vec3, y: bevy::math::Vec3, z: bevy::math::Vec3, at: [f32; 3], focal: f32) -> neopets_sim::scene::Key {
    let q = bevy::math::Quat::from_mat3(&bevy::math::Mat3::from_cols(x, y, z)).inverse();
    neopets_sim::scene::Key { q: [q.x, q.y, q.z, q.w], p: at, focal }
}

/// How a boss piece's fight is won: this build's reading of each arena's own ending (when the fight is over after it is
/// R-0338's own rule, below).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Win {
    /// A boss of the arena is beaten, as the developer menu's boss box tells it, and none is still fighting.
    Beaten,
    /// The arena's script sets this story flag: the Darkest Faerie's finale sets game state 365 (SPEC-0054 Finale; her
    /// health never drops, so no boss is ever beaten); Queen Fyora's chamber sets 331 as the hero walks out of the
    /// solved hall (SPEC-0058 goal 513: "No hero kills or beats either boss; the fight ends by script").
    Flag(u16),
    /// The Meridell arena's own result for its round (SPEC-0041 1176 CB2): the type 1 blackboard value for world 90,
    /// 1 when the opponent died, -1 when the hero did.
    Arena,
    /// Fought where it stands, in the user's world (the Cloud Beast; `Play::user_cloud_step`).
    Here,
}

/// Where a boss piece's fight is fought: the developer menu's fight of that name (`BOSSES`), or this table's own start
/// for the fights the menu doesn't offer.
#[derive(Clone, Copy, Debug)]
enum Arena {
    Menu(&'static str),
    Own(BossStart),
    None,
}

/// A boss piece's fight: its word (`le::BOSS_FIGHTS`, in its order), its name, the character record that stands for it
/// in a user's world (region and record; listed: as `--level-catalog character` lists it, else the arena's own record,
/// which the catalogue lists under another world), where it is fought and how it is won. This build's own table.
struct PieceFight {
    word: &'static str,
    name: &'static str,
    look: Option<(u32, u32, bool)>,
    arena: Arena,
    win: Win,
}

/// The Meridell arena's round `r` (from 0; SPEC-0063 Round selection): a new game's load of pack 1176 with the rank flags
/// of the rounds before it (381 to 380 + r; the arena's Init picks the round by the highest), Act 1's checkpoint of
/// the raider leader's and Gnarfas's fights (start index 5) with the enlistment gear, the hero on the ring at entry
/// record 0 (SPEC-0041 1176 Arrival). The point of the story is this build's choice: the arena is open from Act 1.
const fn arena_round(name: &'static str, flags: &'static [u16]) -> Arena {
    Arena::Own(BossStart { name, pack: 1176, start: 5, flags, items: &[99, 120], roberta: false, place: Place::Entry(0), cloud: false })
}

const PIECE_FIGHTS: [PieceFight; 18] = [
    PieceFight { word: "juppie1", name: "Juppie (Act 1)", look: Some((1218, 0, true)), arena: Arena::Menu("Juppie (Act 1)"), win: Win::Beaten },
    PieceFight { word: "gnarfas", name: "Gnarfas", look: Some((985, 7, true)), arena: Arena::Menu("Gnarfas"), win: Win::Beaten },
    PieceFight { word: "serpent", name: "Plague Serpent", look: Some((740, 0, true)), arena: Arena::Menu("Plague Serpent"), win: Win::Beaten },
    PieceFight { word: "knight", name: "Black Knight", look: Some((989, 0, true)), arena: Arena::Menu("Black Knight"), win: Win::Beaten },
    PieceFight { word: "juppie3", name: "Juppie (Act 3)", look: Some((1219, 0, true)), arena: Arena::Menu("Juppie (Act 3)"), win: Win::Beaten },
    PieceFight { word: "ixi", name: "Ixi Chieftain (Act 3)", look: Some((806, 0, true)), arena: Arena::Menu("Ixi Chieftain (Act 3)"), win: Win::Beaten },
    PieceFight { word: "king", name: "Werelupe King", look: Some((985, 8, true)), arena: Arena::Menu("Werelupe King"), win: Win::Beaten },
    PieceFight { word: "gelert", name: "Gelert Assassin", look: Some((755, 0, true)), arena: Arena::Menu("Gelert Assassin"), win: Win::Beaten },
    PieceFight { word: "draik", name: "Undead Draik", look: Some((1096, 0, true)), arena: Arena::Menu("Undead Draik"), win: Win::Beaten },
    PieceFight { word: "sisters", name: "Faerie Sisters", look: Some((1123, 1, true)), arena: Arena::Menu("Faerie Sisters"), win: Win::Beaten },
    // Part 55. The Cloud Beast has no record on the disc (SPEC-0010): its stand-in body stands for it.
    PieceFight { word: "cloud", name: "Cloud Beast", look: None, arena: Arena::None, win: Win::Here },
    PieceFight { word: "darkest", name: "Darkest Faerie", look: Some((1432, 0, false)), arena: Arena::Menu("Darkest Faerie"), win: Win::Flag(365) },
    // Queen Fyora's chamber (SPEC-0058 step 44, goals 503 to 513): the Act 3 checkpoint of the Faerie Sisters' fight
    // (start index 7 and its flags), with their ending's flags (321, 93 and 322: goal 450; the pack runs only with 322)
    // and the 1299 stairs' 248 (goal 501), the hero at entry record 0 in the corridor (SPEC-0062). Queen Fyora stands
    // for it (her town record, the same skeleton as hers in the chamber).
    PieceFight {
        word: "fyora",
        name: "Queen Fyora's chamber",
        look: Some((1318, 6, true)),
        arena: Arena::Own(BossStart { name: "Queen Fyora's chamber", pack: 1428, start: 7, flags: &[305, 35, 319, 320, 321, 93, 322, 248], items: &[], roberta: false, place: Place::Entry(0), cloud: false }),
        win: Win::Flag(331),
    },
    PieceFight { word: "arena1", name: "Meridell arena: the Rogue", look: Some((1179, 0, false)), arena: arena_round("Meridell arena: the Rogue", &[]), win: Win::Arena },
    PieceFight { word: "arena2", name: "Meridell arena: the Ixi Henchman", look: Some((1180, 0, false)), arena: arena_round("Meridell arena: the Ixi Henchman", &[381]), win: Win::Arena },
    PieceFight { word: "arena3", name: "Meridell arena: Sludgy", look: Some((1181, 0, false)), arena: arena_round("Meridell arena: Sludgy", &[381, 382]), win: Win::Arena },
    PieceFight { word: "arena4", name: "Meridell arena: the Skeleton Fighter", look: Some((1182, 0, false)), arena: arena_round("Meridell arena: the Skeleton Fighter", &[381, 382, 383]), win: Win::Arena },
    PieceFight { word: "arena5", name: "Meridell arena: the Werelupe Elite", look: Some((1183, 0, true)), arena: arena_round("Meridell arena: the Werelupe Elite", &[381, 382, 383, 384]), win: Win::Arena },
];

/// A boss fight's name, by its number in `le::BOSS_FIGHTS`.
pub fn boss_name(fight: u32) -> &'static str {
    PIECE_FIGHTS.get(fight as usize).map_or("?", |t| t.name)
}

/// Where a boss fight is fought, by its number in `le::BOSS_FIGHTS`: the new game the developer menu's boss fights make
/// (`BOSSES`, or this table's own). None for the Cloud Beast's, fought where it stands.
pub fn boss_start(fight: u32) -> Option<BossStart> {
    match PIECE_FIGHTS.get(fight as usize)?.arena {
        Arena::Menu(name) => BOSSES.iter().find(|b| b.name == name).copied(),
        Arena::Own(b) => Some(b),
        Arena::None => None,
    }
}

/// The character that stands for a boss fight in the world it was put in (None: the Cloud Beast's stand-in body).
pub fn boss_look(fight: u32) -> Option<le::Thing> {
    let (region, ordinal, _) = PIECE_FIGHTS.get(fight as usize)?.look?;
    Some(le::Thing::Character { region, ordinal })
}

/// Whether a boss fight's standing character is one `--level-catalog character` lists (the others are their arenas'
/// own records, which the catalogue lists once, under another world).
pub fn boss_look_listed(fight: u32) -> bool {
    PIECE_FIGHTS.get(fight as usize).and_then(|t| t.look).is_some_and(|l| l.2)
}

/// The Cloud Beast's number in `le::BOSS_FIGHTS`.
const BOSS_CLOUD: u32 = 10;

fn boss_win(fight: u32) -> Win {
    PIECE_FIGHTS.get(fight as usize).map_or(Win::Beaten, |t| t.win)
}

/// How far above or below a boss the hero may be and still be near it (at least), in units.
const BOSS_REACH_UP: f32 = 4.0;
/// A won fight's ending: the game goes on in the arena until, since the win, nothing has held the hero, the screen,
/// the arena's script or a dying boss for `FIGHT_SETTLE` ticks running (a boss's death plays before its ending's
/// script starts), or the arena's script takes the hero to another world, or `FIGHT_LONGEST` ticks after the win at
/// most. Then the screen fades in on the hero back home over `FIGHT_FADE_IN` ticks. This build's own times (R-0338).
const FIGHT_SETTLE: u32 = 180;
const FIGHT_LONGEST: u32 = 60 * 60;
const FIGHT_FADE_IN: u32 = 20;

/// A boss fight asked for by a boss piece (main.rs makes the trip, `Play::begin_boss_trip`): the piece, its fight (its
/// number in `le::BOSS_FIGHTS`), where it is fought (`boss_start`) and whether with the game's own things.
#[derive(Clone, Copy, Debug)]
pub struct FightStart {
    pub piece: u32,
    pub fight: u32,
    pub start: BossStart,
    pub kit: bool,
}

/// A boss fight in the boss's own arena, taken from the game for a boss piece (`Play::boss_trip`): the game left
/// behind (taken up again as it was when the fight is over), the piece and its fight, the arena, and how the fight
/// stands (play ticks since it began, the tick it was won or its arena's own loss came, the ticks nothing has held
/// anything, whether it is over, and whether it was lost: the game over's page left, part 55).
pub struct BossTrip {
    home: Play,
    piece: u32,
    fight: u32,
    kit: bool,
    back: Option<u32>,
    arena: u32,
    ticks: u32,
    won: Option<u32>,
    ended: Option<u32>,
    settled: u32,
    over: bool,
    lost: bool,
}

/// The Cloud Beast of a boss piece, fought where it stands (part 55; `Play::user_cloud_step`): the piece, the world
/// its bodies are in, whether its fight runs, the ticks since it began, the tick it was won on, and the hero's place,
/// facing and health when it began (`Play::user_cloud_lost`); else it stands, still.
#[derive(Clone, Copy, Debug)]
pub struct UserCloud {
    piece: u32,
    pack: u32,
    fighting: bool,
    ticks: u32,
    won: Option<u32>,
    began: ([f32; 3], [f32; 3], i32),
}

impl UserCloud {
    /// The world its bodies are in.
    pub fn pack(&self) -> u32 {
        self.pack
    }
}

impl Play {
    /// A `fight` action, or the hero coming near a boss: the screen goes dark (as for a door), then main.rs takes the
    /// hero to the fight (`fight_start`). Not within a boss fight, and not for a boss beaten or hidden. The Cloud
    /// Beast's fight starts at once, where it stands (part 55).
    fn fight_action(&mut self, id: u32) {
        let Some(b) = self.world.user_bosses.get(&id).copied() else { return };
        if self.boss_trip.is_some() || self.fight_start.is_some() || self.load_trip.is_some() || self.progress.ran.contains(&(self.edit_pack(), id)) || self.world.added.get(&id).is_some_and(|a| a.hidden) || b.hidden {
            return;
        }
        if le::boss_fought_here(b.fight) {
            self.user_cloud_fight(id);
            return;
        }
        let Some(start) = boss_start(b.fight) else { return };
        if self.fade.alpha >= 128.0 {
            self.fight_start = Some(FightStart { piece: id, fight: b.fight, start, kit: b.kit });
        } else if self.door_trip.is_none() {
            self.fade.out([0; 3], DOOR_FADE_OUT);
            self.door_trip = Some((Do::Fight(id), 0));
        }
    }

    /// The current world's boss pieces, each tick: a beaten boss is gone, a standing one stays still, and the hero
    /// coming within a boss's reach starts its fight (not arriving within it, as with the event areas; coming in while
    /// something holds him counts once it lets go). Then the boss fight, if this game is one (`boss_trip_step`). In
    /// co-op, any standing player coming within reach starts it for everyone (the multiplayer sweep, 2026-12-16:
    /// player 2 walked up to a boss and nothing started); NEOPETS_COOP_LEVEL=0 is the old rule (player 1's only).
    pub(super) fn user_bosses_step(&mut self) {
        self.boss_trip_step();
        if self.world.user_bosses.is_empty() {
            return;
        }
        let pack = self.edit_pack();
        let coop_level = crate::envs::var("NEOPETS_COOP_LEVEL").map_or(true, |v| v.trim() != "0");
        let feet: Vec<[f32; 3]> = std::iter::once(self.player.loco.position())
            .chain(self.others.iter().filter(|o| coop_level && o.down.is_none()).map(|o| o.loco.position()))
            .collect();
        let mut inside = std::collections::BTreeSet::new();
        let bosses: Vec<(u32, le::Boss)> = self.world.user_bosses.iter().map(|(&id, b)| (id, *b)).collect();
        for (id, b) in bosses {
            if self.progress.ran.contains(&(pack, id)) {
                if let Some(a) = self.world.added.get_mut(&id) {
                    a.hidden = true;
                }
                continue;
            }
            if let Some(AddedState::Here(_, h, _)) = self.added_here.get(&(pack, id)) {
                let h = *h;
                if let Some(c) = self.characters.iter_mut().find(|c| c.id == h) {
                    c.held = true;
                }
            }
            let hidden = b.hidden || self.world.added.get(&id).is_some_and(|a| a.hidden);
            let near = |p: &[f32; 3]| (p[0] - b.place.at[0]).hypot(p[2] - b.place.at[2]) <= b.near && (p[1] - b.place.at[1]).abs() <= b.near.max(BOSS_REACH_UP);
            if !hidden && b.near > 0.0 && feet.iter().any(near) {
                inside.insert(id);
            }
        }
        let free = self.boss_trip.is_none()
            && self.fight_start.is_none()
            && self.job.is_none()
            && self.door_trip.is_none()
            && !self.held
            && !self.dialogue_open
            && self.cut.is_none()
            && self.player.loco.state != hero_states::DEAD;
        let was = self.world.boss_inside.take();
        let start = match &was {
            Some(was) if free => inside.difference(was).next().copied(),
            _ => None,
        };
        // While something holds the hero, coming in isn't marked, so it counts when he is let go.
        self.world.boss_inside = Some(match was {
            Some(was) if !free => inside.intersection(&was).copied().collect(),
            _ => inside,
        });
        if let Some(id) = start {
            self.fight_action(id);
        }
    }

    /// A standing boss just brought in (`added_loaded`): still, in its own idle (its controller left alone), and
    /// untouchable (`character_take_hit`).
    pub(super) fn pose_standing_boss(&mut self, handle: u64) {
        if let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) {
            c.held = true;
            c.ctl_free = false;
            c.script_loop = true;
            c.script_walk = None;
            let idle = c.idle;
            c.anim.play(idle);
        }
    }

    /// Whether character `i` is a boss piece's standing boss.
    pub(super) fn standing_boss(&self, i: usize) -> bool {
        let Some(c) = self.characters.get(i) else { return false };
        self.added_here.iter().any(|(k, s)| {
            matches!(s, AddedState::Here(_, h, _) if *h == c.id) && [&self.world].into_iter().chain(self.other.as_ref()).any(|w| w.pack == k.0 && w.user_bosses.contains_key(&k.1))
        })
    }

    /// A boss piece's Cloud Beast starts its fight where it stands (part 55): its controller runs from now (SPEC-0010),
    /// after the fight's opening stinger (4, as the developer menu's fight of it).
    fn user_cloud_fight(&mut self, id: u32) {
        // Not while the hero dies (a lost event's fight waits for the game's own death to play out).
        if self.player.loco.state == hero_states::DEAD || self.death.flag_e || self.death.page.is_some() {
            return;
        }
        let pack = self.world.pack;
        let began = (self.player.loco.position(), self.player.loco.facing, self.player.hero_hp);
        let u = self.user_cloud.get_or_insert(UserCloud { piece: id, pack, fighting: false, ticks: 0, won: None, began });
        if u.piece != id || u.pack != pack || u.fighting || u.won.is_some() {
            return;
        }
        u.fighting = true;
        u.ticks = 0;
        u.began = began;
        for c in self.characters.iter_mut().filter(|c| c.pack == pack && c.slot == CLOUD_SLOT) {
            c.held = false;
        }
        self.stinger(4);
        self.last_boss = format!("level editor: boss fight {id} ({}) here in {}", boss_name(BOSS_CLOUD), self.edit_pack());
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      {} on tick {}", self.last_boss, self.ticks);
        }
    }

    /// A boss piece's Cloud Beast (part 55), each tick at the class-9 controller's turn (`cloud_beast_step`): it
    /// stands, still and untouchable, at its piece until its fight starts (`fight_action`); then its controller runs
    /// (SPEC-0010) on six points: the point pieces 101 to 106 when the world has all six, else `le::cloud_ring` round
    /// the piece. Its health run out, it is beaten for good in this saved game: its `defeat` and `won` events run, and
    /// once its death has played (`FIGHT_SETTLE`) the hero goes to its `back` point. The hero's death loses the fight
    /// (`user_cloud_lost`); a death that doesn't come by `death_hook` (a `kill` action) ends it too, with the game's
    /// own death going on and no `lost` events. Hidden or beaten, its bodies go. Returns whether this world has one
    /// (the developer menu's test spawn then waits).
    pub(super) fn user_cloud_step(&mut self) -> bool {
        let pack = self.world.pack;
        let home = self.edit_pack();
        let piece = self.world.user_bosses.iter().find(|(_, b)| le::boss_fought_here(b.fight)).map(|(&id, b)| (id, *b));
        if let Some(u) = self.user_cloud {
            if u.pack != pack || piece.map(|p| p.0) != Some(u.piece) {
                self.user_cloud = None;
                self.characters.retain(|c| !(c.pack == u.pack && c.slot == CLOUD_SLOT));
            }
        }
        let Some((id, b)) = piece else { return false };
        let began = (self.player.loco.position(), self.player.loco.facing, self.player.hero_hp);
        let mut u = *self.user_cloud.get_or_insert(UserCloud { piece: id, pack, fighting: false, ticks: 0, won: None, began });
        let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
        let bodies = |s: &mut Self, held: bool| {
            for c in s.characters.iter_mut().filter(|c| c.pack == pack && c.slot == CLOUD_SLOT) {
                c.held = held;
                if held {
                    c.invulnerable = true;
                }
            }
        };
        // Won: its death plays out where it fell, then the hero goes to the back point.
        if let Some(w) = u.won {
            u.ticks += 1;
            if u.ticks - w == FIGHT_SETTLE {
                match b.back {
                    Some(0) => self.arrive_entry(0),
                    Some(n) => {
                        self.arrive_point(n);
                    }
                    None => {}
                }
            }
            self.user_cloud = Some(u);
            self.cloud_ride(pack);
            return true;
        }
        if self.progress.ran.contains(&(home, id)) || b.hidden {
            if u.fighting {
                // Hidden in its fight: over, not won.
                self.happened.push(Happening::Lost(id));
                self.last_boss = format!("level editor: boss fight {id} ({}) hidden after {} ticks, not won", boss_name(b.fight), u.ticks);
                if trace {
                    println!("      {}", self.last_boss);
                }
            }
            u.fighting = false;
            self.user_cloud = Some(u);
            self.characters.retain(|c| !(c.pack == pack && c.slot == CLOUD_SLOT && c.dying.is_none()));
            return true;
        }
        let find = |s: &Self, class: i16| s.characters.iter().position(|c| c.pack == pack && c.slot == CLOUD_SLOT && c.row.is_some_and(|r| r.class == Some(class)));
        if find(self, 9).is_none() {
            // Standing again: whole, on its points, facing as its piece does.
            let users: Vec<([f32; 3], [f32; 3])> = (101..=106u32)
                .filter_map(|k| self.world.user_points.get(&k))
                .map(|p| {
                    let f = p.axes()[2];
                    let l = f[0].hypot(f[2]).max(1e-6);
                    (p.at, [f[0] / l, 0.0, f[2] / l])
                })
                .collect();
            let ring = <[([f32; 3], [f32; 3]); 6]>::try_from(users).unwrap_or_else(|_| le::cloud_ring(&b.place));
            let f = b.place.axes()[2];
            let l = f[0].hypot(f[2]).max(1e-6);
            self.cloud_defeated.remove(&pack);
            self.user_cloud = Some(u);
            if !self.spawn_cloud_beast(pack, b.place.at, ring, [f[0] / l, 0.0, f[2] / l]) {
                return true;
            }
            // Its fight may have been asked for before it stood (an arrival's event).
            bodies(self, !u.fighting);
            return true;
        }
        if !u.fighting {
            bodies(self, true);
            self.cloud_ride(pack);
            return true;
        }
        u.ticks += 1;
        self.user_cloud = Some(u);
        // Over with the game's own death (a `kill`): the beast goes, to stand again, and the death goes on.
        if self.player.loco.state == hero_states::DEAD || self.death.flag_e || self.death.page.is_some() {
            u.fighting = false;
            self.user_cloud = Some(u);
            self.characters.retain(|c| !(c.pack == pack && c.slot == CLOUD_SLOT));
            self.last_boss = format!("level editor: boss fight {id} ({}) over after {} ticks (the game's own death)", boss_name(b.fight), u.ticks);
            if trace {
                println!("      {} on tick {}", self.last_boss, self.ticks);
            }
            return true;
        }
        self.cloud_fight(pack);
        self.cloud_ride(pack);
        if self.cloud_defeated.contains(&pack) {
            u.fighting = false;
            u.won = Some(u.ticks);
            self.user_cloud = Some(u);
            self.progress.ran.insert((home, id));
            self.happened.push(Happening::Defeat(id));
            self.happened.push(Happening::Won(id));
            self.last_boss = format!("level editor: boss fight {id} ({}) won on its tick {}", boss_name(b.fight), u.ticks);
            if trace {
                println!("      {} (game tick {})", self.last_boss, self.ticks);
            }
        }
        true
    }

    /// The hero's death in a boss piece's Cloud Beast fight (part 55; `death_hook`, after the world's own death
    /// callback, before the level's `died` events, which don't run for it): the fight is lost and he is spared, with
    /// no death and no game over, as a fight in an arena comes back from its game over: he is where and as he was when
    /// it began (his place, facing and health then), the beast goes, to stand again whole, and its `lost` events run.
    /// False when no such fight runs here.
    pub(super) fn user_cloud_lost(&mut self) -> bool {
        let pack = self.world.pack;
        let Some(mut u) = self.user_cloud.filter(|u| u.fighting && u.pack == pack) else { return false };
        u.fighting = false;
        self.user_cloud = Some(u);
        self.characters.retain(|c| !(c.pack == pack && c.slot == CLOUD_SLOT));
        let (at, facing, hp) = u.began;
        self.player.hero_hp = hp.clamp(1, self.player.hero_max.max(1));
        self.player.attack = None;
        self.player.r_attack = None;
        self.arrive((at, facing));
        self.happened.push(Happening::Lost(u.piece));
        self.last_boss = format!("level editor: boss fight {} ({}) lost after {} ticks (the hero died)", u.piece, boss_name(BOSS_CLOUD), u.ticks);
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      {} on tick {}; the hero back at {:?} with hp {}", self.last_boss, self.ticks, at, self.player.hero_hp);
        }
        true
    }

    /// The boss fight, each tick: won by its arena's own ending (`Win`): for most, when a boss of the arena is beaten
    /// (as the developer menu's boss box tells it) and none is still fighting; then over when its ending has played
    /// out (`FIGHT_SETTLE`), the arena's script takes the hero to another world, or `FIGHT_LONGEST` has gone by.
    /// Leaving the arena before the win is over too, with no win; so is an arena round's own loss once it has played
    /// out the same way. The game over's page left ends it lost (`boss_trip_lost`).
    fn boss_trip_step(&mut self) {
        let (arena, fight) = match self.boss_trip.as_ref() {
            Some(t) if !t.over => (t.arena, t.fight),
            _ => return,
        };
        let (mut beaten, mut fighting, mut dying) = (false, false, false);
        for c in self.characters.iter().filter(|c| c.pack == arena && !c.inactive) {
            dying |= Self::is_boss(c) && c.dying.is_some();
            match Self::boss_beaten(c) {
                Some(true) => beaten = true,
                Some(false) if !c.held => fighting = true,
                _ => {}
            }
        }
        // The arena's own ending (part 55): a story flag, or the Meridell arena's result (read without taking it).
        let mut lost = false;
        match boss_win(fight) {
            Win::Beaten | Win::Here => {}
            Win::Flag(f) => {
                (beaten, fighting) = (self.state.flag(f), false);
            }
            Win::Arena => {
                let r = self.state.blackboard.get(&(1, 90)).copied();
                (beaten, fighting, lost) = (r == Some(1), false, r == Some(-1));
            }
        }
        let left = self.world.pack != arena || self.job_pack().is_some_and(|p| p != arena);
        let quiet = self.fade.alpha <= 0.0
            && self.fade.target <= 0.0
            && !self.held
            && self.cut.is_none()
            && !self.dialogue_open
            && self.hero_walk.is_none()
            && self.state.movie_queue.is_empty()
            && self.threads.iter().all(|t| t.calls.is_empty())
            && !dying;
        let Some(t) = self.boss_trip.as_mut() else { return };
        t.ticks += 1;
        if fighting {
            t.won = None;
        } else if beaten && t.won.is_none() {
            t.won = Some(t.ticks);
            t.settled = 0;
        }
        if lost && t.ended.is_none() {
            t.ended = Some(t.ticks);
            t.settled = 0;
        }
        t.settled = if quiet { t.settled + 1 } else { 0 };
        t.over = match t.won.or(t.ended) {
            None => left,
            Some(w) => {
                let since = t.ticks - w;
                left || since >= FIGHT_LONGEST || t.settled >= FIGHT_SETTLE
            }
        };
    }

    /// The game over's page left within a boss fight (part 55): the fight is over, lost (main.rs takes up the game left
    /// behind as it was when the fight began, with no reload or teardown). False outside a boss fight.
    pub(super) fn boss_trip_lost(&mut self) -> bool {
        let Some(t) = self.boss_trip.as_mut() else { return false };
        t.lost = true;
        t.over = true;
        true
    }

    /// main.rs: this game, just made as the developer menu's fight for `start` (its arena with the story flags and
    /// the game's own things for it), takes over from `home`, which waits in it until the fight is over. Without `kit`
    /// the hero brings his own things.
    pub fn begin_boss_trip(&mut self, home: Play, start: FightStart) {
        self.progress = home.progress.clone();
        if !start.kit {
            self.take_session(&home);
        }
        let back = home.world.user_bosses.get(&start.piece).and_then(|b| b.back);
        self.last_boss = format!("level editor: boss fight {} ({}) in {}", start.piece, boss_name(start.fight), self.world.pack);
        self.boss_trip = Some(Box::new(BossTrip {
            home,
            piece: start.piece,
            fight: start.fight,
            kit: start.kit,
            back,
            arena: self.world.pack,
            ticks: 0,
            won: None,
            ended: None,
            settled: 0,
            over: false,
            lost: false,
        }));
    }

    /// Ticks into this game's boss fight, in its arena or (the Cloud Beast's) where it stands (None: none runs), for
    /// the trace's fight driver.
    pub fn fight_ticks(&self) -> Option<u32> {
        self.boss_trip.as_ref().map(|t| t.ticks).or_else(|| self.user_cloud.filter(|u| u.fighting).map(|u| u.ticks))
    }

    /// Whether this game is a boss fight that is over (main.rs then takes up the game left behind).
    pub fn boss_trip_over(&self) -> bool {
        self.boss_trip.as_ref().is_some_and(|t| t.over)
    }

    /// main.rs: the boss fight over, the game left behind goes on, with the fight's quests and options, and without
    /// `kit` the hero's things as they are now. Won, the boss is beaten for good in this saved game, the hero is put
    /// on its `back` point (if it has one) and its `defeat` and `won` events run. A movie the fight's ending queued
    /// still plays. Not won, its `lost` events run (part 55); lost by the game over, the hero comes back as the fight
    /// began (the page's Continue, which here takes up the game left behind). An arena round's ending (won or lost)
    /// brings him back with full health, as the arena's town does on his return (SPEC-0045 1023, the arena return).
    pub fn end_boss_trip(&mut self) -> Option<Play> {
        let t = *self.boss_trip.take()?;
        let mut home = t.home;
        home.generation = self.generation + 1;
        // The hero's model is drawn again (the fight's was in his place).
        home.spawned = false;
        home.options = self.options;
        home.cheats = self.cheats;
        home.progress = std::mem::take(&mut self.progress);
        if !t.kit && !t.lost {
            home.take_session(self);
        }
        if boss_win(t.fight) == Win::Arena && (t.won.is_some() || t.ended.is_some()) {
            home.player.hero_hp = home.player.hero_max;
        }
        if !t.lost {
            home.state.movie_queue.append(&mut self.state.movie_queue);
        }
        home.fade.fade_in([0; 3], FIGHT_FADE_IN);
        if let Some(won) = t.won {
            home.progress.ran.insert((home.edit_pack(), t.piece));
            if let Some(a) = home.world.added.get_mut(&t.piece) {
                a.hidden = true;
            }
            home.happened.push(Happening::Defeat(t.piece));
            home.happened.push(Happening::Won(t.piece));
            match t.back {
                Some(0) => home.arrive_entry(0),
                Some(n) => {
                    home.arrive_point(n);
                }
                None => {}
            }
            home.last_boss = format!("level editor: boss fight {} ({}) won on its tick {won}", t.piece, boss_name(t.fight));
        } else {
            home.happened.push(Happening::Lost(t.piece));
            let how = if t.lost {
                "lost (the game over)"
            } else if t.ended.is_some() {
                "lost (the arena's own loss)"
            } else {
                "not won"
            };
            home.last_boss = format!("level editor: boss fight {} ({}) left after {} ticks, {how}", t.piece, boss_name(t.fight), t.ticks);
        }
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      {}", home.last_boss);
        }
        Some(home)
    }

    /// The hero's things as another game has them: items, NeoPoints, maps and treasures found, books, the equipment,
    /// the hero and his health and magic (as the developer menu's warp keeps them).
    fn take_session(&mut self, from: &Play) {
        let s = &from.state;
        self.state.items = s.items.clone();
        self.state.neopoints = s.neopoints;
        self.state.maps = s.maps.clone();
        self.state.collected = s.collected.clone();
        self.state.transition_map = s.transition_map;
        self.equipment = from.equipment.clone();
        self.books = from.books;
        if from.hero_index != self.hero_index {
            self.trace_select_hero(from.hero_index);
        }
        self.player.hero_max = from.player.hero_max;
        self.player.hero_hp = from.player.hero_hp;
        self.player.hero_mp_max = from.player.hero_mp_max;
        self.player.hero_mp = from.player.hero_mp;
        self.equipment_step();
        self.weapon = self.equipment.entries[0][self.hero_index.min(1)];
    }

    /// A `switch` action (part 47): SwitchHero (SPEC-0053 3.2 and 3.3), with what became of the request.
    fn user_switch(&mut self, hero: u32, effects: bool, fade: bool) {
        let (was, running) = (self.hero_index, self.swap.is_some());
        self.switch_hero(hero as i32, effects, fade);
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            let outcome = if hero as usize == was {
                "no request (that hero is played)".to_string()
            } else if running {
                "refused (a switch runs)".to_string()
            } else if self.swap.is_some() {
                "accepted".to_string()
            } else {
                format!("refused (swap mode {})", self.swap_mode)
            };
            println!("      PARTY switch to {} on tick {}: {outcome}", le::SWAP_WORDS[(hero as usize).min(1)], self.ticks);
        }
    }

    /// An `equip` action (part 47): Mote `mote` into word `word` of hero `hero` (the played one when None) as the Mote
    /// picker equips it (SPEC-0021 Second quick panel, steps 12 to 16): held, the shield word only with a shield and
    /// the weapon word only with a weapon, and not in the word already; then cue 0xA3 and the word's HUD panel shown
    /// (the played hero's). None empties the word (cue 0xA4 when it held one). Otherwise nothing changes: the picker
    /// would empty the word, which a level's action doesn't (this build's choice).
    fn user_equip(&mut self, mote: Option<u32>, word: u8, hero: Option<u32>) {
        let h = hero.map_or(self.hero_index.min(1), |h| (h as usize).min(1));
        let k = (word as usize).min(2);
        let played = h == self.hero_index.min(1);
        let outcome = match mote.and_then(|m| u16::try_from(m).ok()) {
            None => {
                if self.equipment.clear_mote(h, k) {
                    self.cue(0xA4);
                    if played {
                        self.hud.rearm_word(k);
                    }
                    "emptied"
                } else {
                    "empty already"
                }
            }
            Some(id) => {
                let held = self.state.items.get(&id).is_some_and(|&n| n > 0);
                // The weapon family's entry is 0, the shield's 1 (SPEC-0021 Equipment slots).
                let fits = match k {
                    1 => self.equipment.entries[1][h].is_some(),
                    2 => self.equipment.entries[0][h].is_some(),
                    _ => true,
                };
                if !held {
                    "not held"
                } else if !fits {
                    if k == 1 { "no shield" } else { "no weapon" }
                } else if self.equipment.set_mote(h, k, id) {
                    self.cue(0xA3);
                    if played {
                        self.hud.rearm_word(k);
                    }
                    "equipped"
                } else {
                    "there already"
                }
            }
        };
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      PARTY equip {:?} in hero {h}'s {} word on tick {}: {outcome}; words {:?}", mote, le::MOTE_WORDS[k], self.ticks, self.equipment.motes);
        }
    }

    /// A `charge` action (part 47; SPEC-0021 Mote charge): `n` above 0 added to the Mote's count as a script's give
    /// adds it (the party add), below 0 used as an attack uses it (`spend_charge`: all that's left takes the Mote and
    /// empties the words holding it). The Mote is `mote`, or the one in the played hero's word `word` (none: nothing).
    fn user_charge(&mut self, mote: Option<u32>, word: u8, n: i32) {
        let h = self.hero_index.min(1);
        let k = (word as usize).min(2);
        let id = match mote {
            Some(m) => u16::try_from(m).ok(),
            None => self.equipment.motes[h][k],
        };
        let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
        let Some(id) = id else {
            if trace {
                println!("      PARTY charge {n} on tick {}: the {} word is empty", self.ticks, le::MOTE_WORDS[k]);
            }
            return;
        };
        if n > 0 {
            self.party_add(id, n);
        } else {
            // The word the use spends from: the one named, or the first of the played hero's that holds the Mote.
            let w = if mote.is_none() { k } else { self.equipment.motes[h].iter().position(|w| *w == Some(id)).unwrap_or(2) };
            self.spend_charge(w, id, -n);
        }
        if trace {
            println!("      PARTY charge {n} of Mote {id} on tick {}: {} left; words {:?}", self.ticks, self.state.items.get(&id).copied().unwrap_or(0), self.equipment.motes);
        }
    }

    /// Whether a `used ... instead` event of this world can take a use of item `id` now (part 47): one for any item or
    /// this one, not spent and with its tests holding.
    pub(super) fn user_use_hooked(&self, id: u16) -> bool {
        self.world
            .user_events
            .iter()
            .any(|(&eid, e)| matches!(e.trigger, Trigger::Used { item, instead: true } if item.is_none_or(|t| t == id as u32)) && !self.world.event_run.spent(eid, e) && self.event_ok(eid, e))
    }

    /// The party as it stands (the level script's `party`; part 47): the hero played, the swap mode, the partner's
    /// health, both heroes' Mote words and weapon and shield entries, the Motes' charges and the played hero's
    /// statuses.
    pub fn party_report(&self) -> String {
        let charges: Vec<(u16, u32)> = (160..=173u16).filter_map(|id| self.state.items.get(&id).filter(|&&n| n > 0).map(|&n| (id, n))).collect();
        let statuses: Vec<usize> = (0..14).filter(|&c| self.player.statuses.active(c)).collect();
        format!(
            "hero {} ({}), swap mode {}, switching {}, partner hp {:?}, Mote words {:?}, weapons {:?}, shields {:?}, Motes {charges:?}, statuses {statuses:?}, weapon drawn {}",
            self.hero_index,
            le::SWAP_WORDS[self.hero_index.min(1)],
            self.swap_mode,
            self.swap.is_some(),
            self.parked.as_ref().map(|p| p.hp),
            self.equipment.motes,
            self.equipment.entries[0],
            self.equipment.entries[1],
            self.player.weapon_drawn
        )
    }

    /// How a boss fight stands, for a test script's `fight`.
    pub fn fight_report(&self) -> String {
        match &self.boss_trip {
            Some(t) => format!(
                "boss fight {} ({}, {}) in world {}: tick {}, {}, quiet {} ticks{} | {}",
                t.piece,
                boss_name(t.fight),
                PIECE_FIGHTS.get(t.fight as usize).map_or("?", |f| f.word),
                t.arena,
                t.ticks,
                t.won.map_or_else(|| t.ended.map_or("not won".to_string(), |e| format!("lost on tick {e} (the arena's result)")), |w| format!("won on tick {w}")),
                t.settled,
                if t.over { ", over" } else { "" },
                self.diag_scene_report()
            ),
            None => {
                let pack = self.edit_pack();
                let beaten: Vec<u32> = self.world.user_bosses.keys().copied().filter(|&id| self.progress.ran.contains(&(pack, id))).collect();
                // The Cloud Beast's fight runs here (part 55).
                let cloud = match self.user_cloud {
                    Some(u) => {
                        let hp = self.characters.iter().find(|c| c.pack == u.pack && c.slot == CLOUD_SLOT && c.cloud.is_some()).map(|c| c.hp);
                        format!("; Cloud Beast {}: {}, tick {}, hp {hp:?}", u.piece, if u.fighting { "fighting" } else if u.won.is_some() { "beaten" } else { "standing" }, u.ticks)
                    }
                    None => String::new(),
                };
                format!("no boss fight; world {pack} has bosses {:?}, beaten {beaten:?}{cloud}; {}", self.world.user_bosses.keys().collect::<Vec<_>>(), self.last_boss)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Part 60: a world's items for sale fall into shops by nearness (within 10 across the ground, chained), each shop's
    /// box holding its items with 2 to spare each way, from 1 under the lowest to 4 over the highest.
    #[test]
    fn items_for_sale_fall_into_shops() {
        let at = [[0.0, 0.0, 0.0], [30.0, 1.0, 0.0], [4.0, 0.5, 0.0], [8.0, 0.0, 3.0], [39.0, 1.0, 2.0], [100.0, 0.0, 0.0]];
        assert_eq!(shop_groups(&at), vec![vec![0, 2, 3], vec![1, 4], vec![5]]);
        let (place, middle) = shop_box(&[at[0], at[2], at[3]]);
        assert_eq!(middle, [4.0, -1.0, 1.5]);
        assert_eq!(place.at, middle);
        assert_eq!(place.size, [12.0, 5.5, 7.0]);
        let shop = le::Shop { place, times: 1.0, keeper: None, off: false };
        for p in [at[0], at[2], at[3]] {
            assert!(shop.contains(p), "{p:?}");
        }
        assert!(!shop.contains(at[1]));
        assert!(shop_groups(&[]).is_empty());
    }

    /// Part 59: a disc world's upright door becomes a door piece that stands where the door does (its foot's middle,
    /// facing along its normal, its width and height), and the piece's own door is the same rectangle; a flat one
    /// can't be a piece.
    #[test]
    fn a_disc_door_becomes_a_door_piece_and_back() {
        let pl = TeleportPlane { p: [10.0, 2.0, 7.0], f: [1.0, 0.0, 0.0], d: [0.0, 0.0, -1.0], q: [0.0, 1.0, 0.0], w: 4.0, h: 6.0 };
        let place = plane_place(&pl).expect("an upright door");
        assert_eq!(place.at, [10.0, 2.0, 5.0]);
        assert_eq!(place.turn, [90.0, 0.0, 0.0]);
        assert_eq!(place.size, [4.0, 6.0, 1.0]);
        let back = door_plane(&place);
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
        assert!(near(back.p, pl.p) && near(back.f, pl.f) && near(back.d, pl.d), "{back:?}");
        assert_eq!((back.w, back.h), (4.0, 6.0));
        let flat = TeleportPlane { f: [0.0, 1.0, 0.0], ..pl };
        assert!(plane_place(&flat).is_none());
    }

    #[test]
    fn every_boss_fight_has_its_fight_and_its_look() {
        for (k, word) in le::BOSS_FIGHTS.iter().enumerate() {
            assert_eq!(PIECE_FIGHTS[k].word, *word);
            // Fought where it stands, or in an arena; with a look, or the Cloud Beast's stand-in body.
            assert_eq!(boss_start(k as u32).is_none(), le::boss_fought_here(k as u32), "{word}");
            assert_eq!(boss_look(k as u32).is_none(), le::boss_fought_here(k as u32), "{word}");
            assert_eq!(boss_win(k as u32) == Win::Here, le::boss_fought_here(k as u32), "{word}");
            if let Arena::Menu(name) = PIECE_FIGHTS[k].arena {
                assert_eq!(boss_start(k as u32).map(|b| b.name), Some(name), "{word} has no developer fight");
            }
        }
        assert_eq!(PIECE_FIGHTS.len(), le::BOSS_FIGHTS.len());
        assert!(le::boss_fought_here(BOSS_CLOUD));
        // The arena rounds: the ranks of the rounds before each, so its Init picks that round.
        for r in 0..5u32 {
            let k = le::BOSS_FIGHTS.iter().position(|w| *w == format!("arena{}", r + 1)).unwrap() as u32;
            let b = boss_start(k).unwrap();
            assert_eq!((b.pack, b.flags.len() as u32), (1176, r));
            assert!(b.flags.iter().zip(381..).all(|(f, want)| *f == want));
            assert_eq!(boss_look(k), Some(le::Thing::Character { region: 1179 + r, ordinal: 0 }));
        }
    }

    #[test]
    fn a_chest_s_own_camera_moves_with_it() {
        // The disc chest stands at (10, 0, 0) facing +z; its camera 0 looks along +z from 2 up and 5 behind it. Copied
        // to the origin facing +x (yaw 90), the camera is 2 up and 5 behind the copy, looking along +x.
        let head = neopets_sim::scene::Key { q: [0.0, 0.0, 0.0, 1.0], p: [10.0, 2.0, -5.0], focal: 1.0 };
        let src = ChestSource {
            objects: vec![(0, bevy::math::Mat4::from_translation(bevy::math::Vec3::new(10.0, 0.0, 0.0)).to_cols_array())],
            motion: Default::default(),
            cylinder: None,
            locator: Some(([10.0, 0.0, 0.0], [0.0, 0.0, 1.0])),
            sphere: None,
            seal: None,
            cameras: vec![Some(neopets_sim::scene::Track { head, dt: 1.0, per_key_focal: false, keys: vec![head, head] }), None],
            ground: None,
        };
        let place = le::Place { at: [0.0; 3], turn: [90.0, 0.0, 0.0], size: [1.0; 3] };
        let [_, up, front] = place.axes().map(bevy::math::Vec3::from);
        let track = src.camera(0, &place).unwrap();
        assert_eq!(track.keys.len(), 2);
        let pose = neopets_sim::scene::sample(&track, 0.0).unwrap();
        let want = up * 2.0 - front * 5.0;
        for (a, b) in pose.eye.iter().zip(want.to_array()) {
            assert!((a - b).abs() < 1e-4, "{:?} against {want:?}", pose.eye);
        }
        for (a, b) in pose.rows[2].iter().zip(front.to_array()) {
            assert!((a - b).abs() < 1e-4, "{:?} against {front:?}", pose.rows);
        }
        // Camera 1 isn't there; neither is a third.
        assert!(src.camera(1, &place).is_none() && src.camera(2, &place).is_none());
    }

    #[test]
    fn a_camera_key_poses_the_view_it_aims() {
        let k = le::Camera { place: le::Place { at: [1.0, 2.0, 3.0], turn: [30.0, 20.0, 10.0], size: [1.0; 3] }, fov: 50.0 };
        let track = neopets_sim::scene::Track { head: camera_key(&k), dt: 1.0, per_key_focal: false, keys: Vec::new() };
        let pose = neopets_sim::scene::sample(&track, 0.0).unwrap();
        let axes = k.place.axes();
        for (row, axis) in pose.rows.iter().zip(axes) {
            for (a, b) in row.iter().zip(axis) {
                assert!((a - b).abs() < 1e-5, "{:?} against {:?}", pose.rows, axes);
            }
        }
        assert_eq!(pose.eye, [1.0, 2.0, 3.0]);
        assert!((pose.focal - k.focal()).abs() < 1e-3);
        // A view read back as a place keeps the way it looks and its roll.
        for turn in [[30.0, 20.0, 0.0], [-120.0, -10.0, 15.0], [75.0, 40.0, -25.0]] {
            let p = le::Place { at: [0.0; 3], turn, size: [1.0; 3] };
            let [_, u, f] = p.axes();
            let back = view_place([0.0; 3], f, u);
            for (a, b) in back.turn.iter().zip(turn) {
                assert!((a - b).abs() < 1e-2, "{:?} against {turn:?}", back.turn);
            }
        }
        // A glide starts on the view, ends on the camera, eases (its first step is short) and never leans when
        // neither end does.
        let to = le::Camera { place: le::Place { at: [14.0, 3.0, 10.0], turn: [-90.0, 0.0, 0.0], size: [1.0; 3] }, fov: 30.0 };
        let from = le::Place { at: [0.0, 6.0, -12.0], turn: [0.0, 20.0, 0.0], size: [1.0; 3] };
        let keys = glide_keys(from, 512.0, &to, 2.0);
        assert_eq!(keys.len(), 32);
        let track = neopets_sim::scene::Track { head: keys[0], dt: 2.0 / 30.0, per_key_focal: true, keys };
        let at = |t: f32| neopets_sim::scene::sample(&track, t).unwrap();
        assert!((at(0.0).eye[1] - 6.0).abs() < 1e-4 && (at(0.0).focal - 512.0).abs() < 1e-3);
        let end = at(1.999);
        assert!((end.eye[0] - 14.0).abs() < 1e-2 && (end.focal - to.focal()).abs() < 0.5);
        assert!(at(0.1).eye[0] < 0.2);
        for k in 0..60 {
            let right = at(k as f32 / 30.0).rows[0];
            assert!(right[1].abs() < 1e-3, "it leans at {k}: {right:?}");
        }
    }
}
