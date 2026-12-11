//! Fair fights and prices (docs/EDITOR-ROADMAP.md part 77; this build's own check, not the original game's): the
//! enemies a world, or a campaign's worlds in their order, puts in front of the hero against what he is likely to have
//! by then; the NeoPoints there are to find, in the order he can get them, against the prices he must pay; and the
//! time trials, against the player bot's own time through them (part 75; the app runs the bot and hands its times
//! over in `Numbers::trial_times`).
//!
//! It goes by the game's own numbers: the monster rows (SPEC-0038 Layout 2, SPEC-0029 section 4), the item stats and
//! carry limits (SPEC-0021), the hero's growth words and the damage rules (SPEC-0036), read from the disc by the app
//! and handed here as plain `Numbers`, so the tests use their own. The model, in docs/LEVEL-AI.md (Fair fights and
//! prices) for the user:
//!
//! - **The hero's things by a fight**: the start's (a new game's kit, or the campaign's start setup: its kit, start
//!   point, act and `item` and `money` lines), then each world in the campaign's order (its start world first), and in
//!   a world first what isn't behind a fight (the items lying about, the chests, breakables and digs, what the events
//!   and talks give that no fight sets off) and what its shops sell that he can pay for then (a better weapon or
//!   armour, a health stat-up, healing items up to their carry limit), then its fights one at a time (those `off` or
//!   hidden last, else by id), each giving its sure drops, its NeoPoints and what its defeat or clearing sets off. A
//!   quest's prizes come at the end of its world.
//! - **A fight**: Tor's melee (SPEC-0036 Damage, no Mote) over the combo of the spec's own example (`COMBO_STEPS` in
//!   `COMBO_TICKS`) against the enemies' strikes (each attack slot's damage through his body armour, at most once per
//!   its cooldown, the recovery after an attack and the chance roll's wait: SPEC-0038 Behavior 7), with as many striking
//!   at once as the attack manager lets (Behavior 45: the weight budget 3 x (w + a) of his weapon and armour), the
//!   enemies fought one at a time and no more standing than a spawner's `alive`. The damage he would take while he
//!   defeats them all, against his health (the start and a step per health stat-up, SPEC-0036 Hero growth) and his
//!   healing items (SPEC-0021 Consumable healing), gives the verdict. Dodging, blocking, Mote powers, the first blow's
//!   double damage and the enemies' own wind-up and strike clips are not counted (R-0361), so it errs on the enemies'
//!   side; `FAR` leaves room for that.

use std::collections::{BTreeMap, BTreeSet};

use crate::attackmgr;
use crate::campaign::Campaign;
use crate::inventory;
use crate::items;
use crate::level_edit::{self as le, Action, Edits, GameKind, Piece, Prize, Reward, Thing, Trigger};
use crate::level_solve::{self as ls, Atlas, Finding, Note, Start};
use crate::mote;
use crate::quick;
use crate::save::Growth;

/// Tor's combo as SPEC-0036's own example plays it (Combo windows: the release on tick 10, the presses on ticks 35 and
/// 61, done on tick 110): the step factors D of its three swings (sub-states 2, 3 and the finisher 4,
/// `hero::tor_step_factor`), in 100 ticks.
pub const COMBO_STEPS: [f32; 3] = [1.0, 1.0, 2.0];
pub const COMBO_TICKS: f64 = 100.0;
/// Ticks a second (SPEC-0007).
pub const TICKS: f64 = 60.0;
/// Far too strong: the damage he would take is more than this many times his health with his healing items (this
/// build's own margin, for what the model leaves out).
pub const FAR: f64 = 3.0;
/// Trivially weak: every enemy falls to his first swing and he would lose at most this share of his health.
pub const WEAK: f64 = 0.05;
/// Placed enemies this near each other (across the ground) are fought together, as are those of one alarm group (this
/// build's own reading; SPEC-0038 Behavior 3 wakes a group together).
pub const GROUP_NEAR: f32 = 20.0;
/// The most healing items of one kind he buys when the item has no carry limit (this build's own).
pub const HEALS_MOST: u32 = 9;
/// A time trial is trivially easy when its clock gives more than this many times the bot's time.
pub const TRIAL_EASY: f32 = 3.0;
/// A time trial is hard (not a warning) when its clock gives less than this many times the bot's time: the bot walks
/// the shortest way at full speed, so a player has little to spare. A too-short clock's fix asks for at least this.
pub const TRIAL_ROOM: f32 = 1.25;
/// Why a time trial isn't judged when the player bot wasn't run.
pub const NO_BOT: &str = "not judged: the player bot wasn't run through it (`--level-balance` runs it; `--level-check` and the editor's `balance` don't)";
/// The common enemies' behaviour class (SPEC-0038): the ones whose rows this check reads.
pub const COMMON: i16 = 17;
/// The approach routine that keeps its distance: never held back by the attack manager (SPEC-0038 Behavior 45).
pub const KEEP_AWAY: u16 = 3;
/// A new game's kit (SPEC-0021 New game: the Farmer's Clothes and three of each Juppie; the Golden Negg is used up).
pub const NEW_GAME_KIT: [(u32, u32); 3] = [(119, 1), (150, 3), (149, 3)];
/// The Act 2 start's kit and NeoPoints (R-0042; SPEC-0053 3.7), for Roberta, the party's things put away.
pub const ACT2_KIT: [(u32, u32); 3] = [(150, 3), (149, 3), (127, 1)];
pub const ACT2_MONEY: i64 = 1150;

/// The verdicts.
pub const FAIR: &str = "fair";
pub const HARD: &str = "hard";
pub const TOO_STRONG: &str = "too strong";
pub const TOO_WEAK: &str = "weak";
pub const NOT_JUDGED: &str = "not judged";

/// One of an enemy's attack slots (SPEC-0038 Layout 2, slot k): a missile or a melee strike, the distances it is
/// chosen between (trigger min, max), its chance in percent, its cooldown range in ticks (delay min, max), its damage,
/// and whether its chance is the anger counter's (flag 0x40).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strike {
    pub missile: bool,
    pub trigger: (f32, f32),
    pub chance: f32,
    pub delay: (f32, f32),
    pub damage: f32,
    pub anger: bool,
}

/// An enemy's numbers: its name, behaviour class, health, defence (Damage Reduction) and target type (SPEC-0029
/// section 4), its approach routine, difficulty weight and recovery range in ticks (attack timer min, max), and its
/// used attack slots.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Foe {
    pub name: String,
    pub class: Option<i16>,
    pub hp: u32,
    pub defence: f32,
    pub target_type: i32,
    pub approach: u16,
    pub weight: u16,
    pub recovery: (f32, f32),
    pub strikes: Vec<Strike>,
}

impl Foe {
    fn townsfolk(&self) -> bool {
        matches!(self.class, None | Some(6))
    }
}

/// An item's config type, stats A to H and carry limit (0: none) (SPEC-0021 Layout).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemNumbers {
    pub kind: i16,
    pub stats: [i16; 8],
    pub carry: u32,
}

/// What the game gives the hero for one of its boss fights (the developer menu's boss start: its start index's stage
/// items and its own gear), and whether it fights it as Roberta.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BossKit {
    pub roberta: bool,
    pub items: Vec<u32>,
}

/// The game's numbers the check needs, read from the disc by the app (or made up by a test).
#[derive(Clone, Debug, Default)]
pub struct Numbers {
    pub items: BTreeMap<u32, ItemNumbers>,
    /// The items' names, to say them by.
    pub names: BTreeMap<u32, String>,
    /// The characters the level places, by (region, record).
    pub foes: BTreeMap<(u32, u32), Foe>,
    pub growth: Option<Growth>,
    /// The health healing table T (SPEC-0021 Consumable healing).
    pub heal: Option<i32>,
    /// Each start index's item grants (SPEC-0049; coins as items 135 to 139).
    pub start_grants: BTreeMap<u32, Vec<(u32, u32)>>,
    /// The game's own things for each boss fight, by its number in `level_edit::BOSS_FIGHTS`.
    pub boss_kits: BTreeMap<u32, BossKit>,
    /// The player bot's time in seconds through each time trial (part 75: from its gate to its finish), by (world,
    /// piece). A trial with none isn't judged, for the reason in `trial_why` (or `NO_BOT`).
    pub trial_times: BTreeMap<(u32, u32), f32>,
    /// Why the bot gave no time for a trial (it couldn't run it, or didn't get through), by (world, piece).
    pub trial_why: BTreeMap<(u32, u32), String>,
    /// Why the disc's numbers couldn't be read, when they couldn't: the fights aren't judged then.
    pub missing: Option<String>,
}

/// The NeoPoints a coin item gives (SPEC-0021, the stage grants of table 12: item 135 n NeoPoints, 136 to 139 5, 10, 25
/// and 100 each), None for any other item.
pub fn coin(item: u32, n: u32) -> Option<i64> {
    let each = match item {
        135 => return Some(n as i64),
        136 => 5,
        137 => 10,
        138 => 25,
        139 => 100,
        _ => return None,
    };
    Some(each * n as i64)
}

/// The health percent a healing item gives (SPEC-0021 Consumable healing: stat E, none for equipment types 1 to 6 and
/// type 17; item 58 heals T + 1, read here as 100).
fn heal_percent(id: u32, it: &ItemNumbers) -> Option<i32> {
    if (1..=6).contains(&it.kind) || it.kind == 17 {
        return None;
    }
    if id == 58 {
        return Some(100);
    }
    (it.stats[4] > 0).then_some(it.stats[4] as i32)
}

/// What the hero has: his things, NeoPoints and health stat-ups (once per world and item, as the game's once-per-area
/// lists, SPEC-0021 Stat-up items).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kit {
    pub roberta: bool,
    pub items: BTreeMap<u32, u32>,
    pub money: i64,
    /// Where it comes from ("a new game", "the campaign's start (...)").
    pub what: String,
    ups: BTreeSet<(u32, u32)>,
    stash: Option<(BTreeMap<u32, u32>, i64)>,
}

impl Kit {
    /// A new game's kit.
    pub fn new_game(n: &Numbers) -> Kit {
        let mut k = Kit { what: "a new game".into(), ..Kit::default() };
        for (id, c) in NEW_GAME_KIT {
            k.give(n, 0, id, c);
        }
        k
    }

    /// A campaign's start, as `Play::start_campaign` sets it up: the new game's kit unless `kit off`, the start index's
    /// grants, the act's setup (Act 2: the party's things put away, Roberta with her kit and 1150 NeoPoints; Act 3:
    /// Tor, the things put away given back), then the campaign's items and NeoPoints. Also what it couldn't count.
    pub fn of_campaign(c: &Campaign, n: &Numbers) -> (Kit, Vec<String>) {
        let mut k = if c.kit { Kit::new_game(n) } else { Kit::default() };
        let mut said = vec![if c.kit { "a new game's kit".to_string() } else { "no kit (`kit off`)".to_string() }];
        let mut notes = Vec::new();
        if let Some(s) = c.start_point {
            match n.start_grants.get(&s) {
                Some(g) => {
                    for &(id, m) in g {
                        k.give(n, 0, id, m);
                    }
                }
                None => notes.push(format!("start point {s}'s things aren't known here, so they aren't counted")),
            }
            said.push(format!("start point {s}"));
        }
        if let Some(a) = c.act {
            match a {
                1 => k.roberta = false,
                2 => {
                    k.stash = Some((std::mem::take(&mut k.items), std::mem::replace(&mut k.money, 0)));
                    for (id, m) in ACT2_KIT {
                        k.give(n, 0, id, m);
                    }
                    k.money += ACT2_MONEY;
                    k.roberta = true;
                }
                3 => {
                    if let Some((items, money)) = k.stash.take() {
                        for (id, m) in items {
                            let equipment = n.items.get(&id).is_some_and(|i| (1..=7).contains(&i.kind));
                            if !(equipment && k.items.get(&id).is_some_and(|&h| h > 0)) {
                                k.give(n, 0, id, m);
                            }
                        }
                        k.money += money;
                    }
                    k.roberta = false;
                }
                _ => {}
            }
            said.push(format!("act {a}"));
        }
        for &(id, m) in &c.items {
            k.give(n, 0, id, m);
        }
        k.money += c.money as i64;
        k.what = format!("the campaign's start ({})", said.join(", "));
        (k, notes)
    }

    fn hero(&self) -> usize {
        self.roberta as usize
    }

    /// `count` of item `item` given in world `world`: a coin's NeoPoints, a stat-up's effect (a health step once per
    /// world and item), else the item up to its carry limit.
    pub fn give(&mut self, n: &Numbers, world: u32, item: u32, count: u32) {
        if count == 0 {
            return;
        }
        if let Some(v) = coin(item, count) {
            self.money += v;
            return;
        }
        match n.items.get(&item) {
            Some(it) => {
                if items::stat_up(it.kind, it.stats, count as i32).any() {
                    self.ups.insert((world, item));
                    return;
                }
                let held = self.items.entry(item).or_default();
                *held = held.saturating_add(count);
                if it.carry > 0 {
                    *held = (*held).min(it.carry);
                }
            }
            None => *self.items.entry(item).or_default() += count,
        }
    }

    fn best(&self, n: &Numbers, family: usize) -> Option<u32> {
        let h = self.hero();
        self.items.iter().filter(|e| *e.1 > 0 && n.items.get(e.0).and_then(|i| inventory::family(i.kind)) == Some((family, h))).map(|e| *e.0).max()
    }

    /// His weapon and body item: the best of their family he holds (SPEC-0021: a greater id replaces a lesser).
    pub fn weapon(&self, n: &Numbers) -> Option<u32> {
        self.best(n, 0)
    }

    pub fn body(&self, n: &Numbers) -> Option<u32> {
        self.best(n, 2)
    }

    /// His health: the start and a step for each health stat-up taken, up to the cap.
    pub fn health(&self, n: &Numbers) -> Option<i32> {
        let g = n.growth?;
        let h = self.hero();
        let steps = self.ups.iter().filter(|u| n.items.get(&u.1).is_some_and(|i| items::stat_up(i.kind, i.stats, 1).health)).count() as i32;
        Some((g.start[h] + g.gain[h] * steps).min(g.cap[h].max(g.start[h])))
    }

    /// The healing items he holds: (item, the health one gives, how many).
    pub fn heals(&self, n: &Numbers) -> Vec<(u32, i32, u32)> {
        let Some(t) = n.heal else { return Vec::new() };
        self.items
            .iter()
            .filter(|e| *e.1 > 0)
            .filter_map(|(&id, &c)| {
                let p = heal_percent(id, n.items.get(&id)?)?;
                Some((id, quick::heal(t, p, 0, i32::MAX, false)?, c))
            })
            .collect()
    }

    /// The health his healing items give in all, each at most his health.
    fn heal_total(&self, n: &Numbers, health: i32) -> i64 {
        self.heals(n).iter().map(|h| h.1.min(health) as i64 * h.2 as i64).sum()
    }

    /// Uses healing items to cover `need` health, the biggest first.
    fn use_heals(&mut self, n: &Numbers, health: i32, mut need: f64) {
        let mut heals = self.heals(n);
        heals.sort_by_key(|h| std::cmp::Reverse(h.1));
        for (id, h, c) in heals {
            for _ in 0..c {
                if need <= 0.0 {
                    return;
                }
                need -= h.min(health) as f64;
                if let Some(x) = self.items.get_mut(&id) {
                    *x -= 1;
                }
            }
        }
    }

    /// What he has, in words.
    pub fn text(&self, n: &Numbers) -> String {
        let mut parts = Vec::new();
        parts.push(if self.roberta { "Roberta".to_string() } else { "Tor".to_string() });
        parts.push(match self.weapon(n) {
            Some(w) => item_text(n, w),
            None => "no weapon".into(),
        });
        if let Some(b) = self.body(n) {
            parts.push(item_text(n, b));
        }
        if let Some(h) = self.health(n) {
            parts.push(format!("{h} health"));
        }
        for (id, _, c) in self.heals(n) {
            parts.push(format!("{c} {}", item_text(n, id)));
        }
        parts.push(format!("{} NP", self.money));
        parts.join(", ")
    }
}

/// An item by its name and number ("Wooden Sword (98)"), or "item 98".
pub fn item_text(n: &Numbers, id: u32) -> String {
    match n.names.get(&id) {
        Some(name) if !name.trim().is_empty() => format!("{} ({id})", name.trim()),
        _ => format!("item {id}"),
    }
}

fn mean(r: (f32, f32)) -> f64 {
    (r.0 as f64 + r.1 as f64) * 0.5
}

/// The damage an enemy deals the hero a tick, at most, through body armour of stat A `a_body`: each usable slot's
/// strike (its damage through the armour, SPEC-0036 Armour, truncated) at most once per its cooldown or the recovery,
/// whichever is longer, plus the chance roll's wait (a roll of 1 to 100 below int(chance) each tick: SPEC-0038
/// Behavior 7); one attack at a time, so no more than the best slot every recovery. A slot that can never be chosen
/// (its trigger minimum not below its maximum, a chance of 1 or less) or whose chance is the anger counter's isn't
/// counted.
pub fn strike_rate(f: &Foe, a_body: f32) -> f64 {
    let r = mean(f.recovery).max(0.0);
    let (mut each, mut best) = (0.0f64, 0.0f64);
    for s in &f.strikes {
        if s.anger || s.trigger.0 >= s.trigger.1 {
            continue;
        }
        let p = ((s.chance as i32 - 1) as f64 / 100.0).clamp(0.0, 1.0);
        if p <= 0.0 {
            continue;
        }
        let wait = 1.0 / p - 1.0;
        let hit = mote::taken(mote::armour_body(s.damage, a_body), 1.0) as f64;
        each += hit / (mean(s.delay).max(r) + wait).max(1.0);
        best = best.max(hit / (r + wait).max(1.0));
    }
    each.min(best)
}

/// A wave: the enemies, in the order he fights them, and how many stand at once.
#[derive(Clone, Debug)]
pub struct Wave<'a> {
    pub foes: Vec<&'a Foe>,
    pub alive: usize,
}

/// What a fight comes to for a kit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub verdict: &'static str,
    pub health: i32,
    /// The health his healing items give.
    pub heals: i64,
    /// Seconds to defeat them all, and the damage he would take meanwhile (None: a boss, judged by its kit).
    pub seconds: Option<f64>,
    pub damage: Option<f64>,
    pub why: String,
    /// He has no weapon, or his blows can't hurt one of them.
    pub harmless: bool,
}

/// Judges waves of enemies against a kit (the model at the top of this file). Err: why it can't be judged.
pub fn judge(n: &Numbers, kit: &Kit, waves: &[Wave]) -> Result<Outcome, String> {
    if kit.roberta {
        return Err("the hero is Roberta then, whose wand's shots (SPEC-0036) the check doesn't count yet".into());
    }
    let Some(health) = kit.health(n) else { return Err("the hero's health isn't known (the disc's growth words weren't read)".into()) };
    let heals = kit.heal_total(n, health);
    let weapon = kit.weapon(n);
    let body = kit.body(n);
    let a = weapon.and_then(|w| n.items.get(&w)).map_or(0.0, |i| i.stats[0] as f32);
    let a_body = body.and_then(|b| n.items.get(&b)).map_or(0.0, |i| i.stats[0] as f32);
    let cap = attackmgr::capacity(0, weapon.map(|w| w as u16), body.map(|b| b as u16));
    let (mut taken, mut ticks, mut weak) = (0.0f64, 0.0f64, true);
    for wave in waves {
        let mut left: Vec<&Foe> = wave.foes.clone();
        while !left.is_empty() {
            let foe = left[0];
            let swings: Vec<f64> = COMBO_STEPS.iter().map(|&d| mote::melee(1.0, a, None, foe.target_type, d, 1.0, foe.defence, 1.0).0 as f64).collect();
            let combo: f64 = swings.iter().sum();
            if combo <= 0.0 {
                let why = match weapon {
                    None => format!("he has no weapon by then, so he can't hurt {}", foe.name),
                    Some(w) => format!("his {} can't hurt {} (its defence {} takes all of his blows)", item_text(n, w), foe.name, foe.defence),
                };
                return Ok(Outcome { verdict: TOO_STRONG, health, heals, seconds: None, damage: None, why, harmless: true });
            }
            weak &= swings[0] >= foe.hp as f64;
            let t = foe.hp as f64 * COMBO_TICKS / combo;
            let standing = &left[..left.len().min(wave.alive.max(1))];
            let (mut used, mut rate) = (0.0f32, 0.0f64);
            for (k, f) in standing.iter().enumerate() {
                if k == 0 || used <= cap || f.approach == KEEP_AWAY {
                    rate += strike_rate(f, a_body);
                }
                used += f.weight as f32;
            }
            taken += rate * t;
            ticks += t;
            left.remove(0);
        }
    }
    let have = health as f64 + heals as f64;
    let secs = ticks / TICKS;
    let (verdict, why) = if taken > FAR * have {
        (TOO_STRONG, format!("he would need about {secs:.0} s to defeat them and take about {taken:.0} damage meanwhile, {:.1} times the {have:.0} health he has with his healing items", taken / have.max(1.0)))
    } else if weak && taken <= WEAK * health as f64 {
        (TOO_WEAK, format!("each falls to his first swing, and he would take about {taken:.0} of his {health} health"))
    } else if taken > have {
        (HARD, format!("he would take about {taken:.0} damage in the {secs:.0} s he needs, more than the {have:.0} health he has with his healing items, unless he dodges and blocks"))
    } else {
        (FAIR, format!("about {secs:.0} s to defeat them, taking about {taken:.0} of the {have:.0} health he has with his healing items"))
    };
    Ok(Outcome { verdict, health, heals, seconds: Some(secs), damage: Some(taken), why, harmless: false })
}

/// A time trial against the bot's time through it (part 75): too short a clock, little to spare, trivially long, or
/// fair.
pub fn judge_trial(limit: u32, bot: f32) -> (&'static str, String) {
    if bot > limit as f32 {
        (TOO_STRONG, format!("the player bot needs {bot:.0} s, more than the {limit} s on its clock"))
    } else if bot * TRIAL_ROOM > limit as f32 {
        (HARD, format!("the player bot needs {bot:.0} s of its {limit} s, the shortest way at full speed: a player has little to spare"))
    } else if limit as f32 > TRIAL_EASY * bot.max(1.0) {
        (TOO_WEAK, format!("its {limit} s clock is more than {TRIAL_EASY} times the player bot's {bot:.0} s"))
    } else {
        (FAIR, format!("the player bot needs {bot:.0} s of its {limit} s"))
    }
}

/// A fight as judged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Judged {
    /// "spawner", "enemy", "group" or "boss".
    pub kind: &'static str,
    pub world: u32,
    pub id: u32,
    pub ids: Vec<u32>,
    pub what: String,
    /// What the hero has then, in words.
    pub kit: String,
    pub health: Option<i32>,
    pub heals: Option<i64>,
    pub seconds: Option<f64>,
    pub damage: Option<f64>,
    pub verdict: &'static str,
    pub why: String,
    /// The enemies' numbers it went by, each kind once.
    pub foes: Vec<Foe>,
}

/// An item for sale and when the hero can first have its price: the point in his way by which there are that many
/// NeoPoints to find (None: never, with the most there are).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Price {
    pub world: u32,
    pub id: u32,
    pub item: u32,
    /// The item in words ("Red Juppie (150)").
    pub name: String,
    pub price: i64,
    pub when: Option<String>,
    pub money: i64,
}

/// A time trial and its verdict.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trial {
    pub world: u32,
    pub id: u32,
    pub limit: u32,
    pub bot: Option<f32>,
    pub verdict: &'static str,
    pub why: String,
}

/// The check's answers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Balance {
    pub worlds: Vec<u32>,
    /// What the hero starts with, in words.
    pub start: String,
    pub fights: Vec<Judged>,
    pub prices: Vec<Price>,
    pub trials: Vec<Trial>,
    /// Warnings: "fight" (far too strong), "weak" (trivially weak where it ends a quest or the game), "price" (what a
    /// fight needs costs more than he has by then), "shop" (part 73's: more than all the NeoPoints there are), "trial"
    /// (a clock shorter than the bot's time).
    pub findings: Vec<Finding>,
    pub notes: Vec<Note>,
}

impl Balance {
    /// The answers as text, a line each.
    pub fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        let worlds = self.worlds.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
        let warn = self.findings.len();
        out.push(format!(
            "world{} {worlds}: {} fight{} judged, {warn} warning{}; the hero starts with {}",
            if self.worlds.len() > 1 { "s" } else { "" },
            self.fights.len(),
            if self.fights.len() == 1 { "" } else { "s" },
            if warn == 1 { "" } else { "s" },
            self.start
        ));
        for f in &self.fights {
            out.push(format!("fight: {} (world {}): {}: {}", f.what, f.world, f.verdict, f.why));
            out.push(format!("    with {}", f.kit));
        }
        for p in &self.prices {
            out.push(match &p.when {
                Some(w) => format!("price: item piece {} ({}) in world {} costs {} NP: there are that many to find {w}", p.id, p.name, p.world, p.price),
                None => format!("price: item piece {} ({}) in world {} costs {} NP: there are never that many to find (at most {})", p.id, p.name, p.world, p.price, p.money),
            });
        }
        for t in &self.trials {
            out.push(format!("trial: game {} (world {}, {} s): {}: {}", t.id, t.world, t.limit, t.verdict, t.why));
        }
        for f in &self.findings {
            out.push(format!("{}: {}", f.kind, f.message));
            out.push(format!("    fix: {}", f.fix));
        }
        for n in &self.notes {
            out.push(format!("note: {}", n.message));
        }
        out
    }
}

/// A fight as found in a world, before it is judged.
struct Bout<'a> {
    kind: &'static str,
    id: u32,
    ids: Vec<u32>,
    what: String,
    waves: Vec<Wave<'a>>,
    /// Why it isn't judged, when it isn't.
    not: Option<String>,
    /// `off` or hidden: fought after the others.
    later: bool,
    money: i64,
    drops: Vec<(u32, u32)>,
    /// A boss: its fight number and whether the game's own things are given for it (`kit`).
    boss: Option<(u32, bool)>,
}

impl Bout<'_> {
    /// Its enemies' numbers, each kind once.
    fn foes(&self) -> Vec<Foe> {
        let mut out: Vec<Foe> = Vec::new();
        for f in self.waves.iter().flat_map(|w| w.foes.iter()) {
            if !out.iter().any(|x| x == *f) {
                out.push((*f).clone());
            }
        }
        out
    }
}

/// A point of the hero's way and the NeoPoints there are to find by then.
struct Mark {
    world: u32,
    found: i64,
    label: String,
}

/// The run through the worlds.
struct Run<'a> {
    n: &'a Numbers,
    atlas: &'a dyn Atlas,
    kit: Kit,
    /// All the NeoPoints found so far, spent or not.
    found: i64,
    marks: Vec<Mark>,
    /// Items for sale bought, by (world, piece), and how many.
    bought: BTreeMap<(u32, u32), u32>,
    sales: Vec<(u32, u32, u32, i64)>,
    only: Option<u32>,
    out: Balance,
}

impl<'a> Run<'a> {
    fn keep(&self, w: u32) -> bool {
        self.only.is_none_or(|o| o == w)
    }

    fn mark(&mut self, w: u32, label: String) {
        self.marks.push(Mark { world: w, found: self.found, label });
    }

    fn gain(&mut self, w: u32, item: u32, count: u32) {
        let before = self.kit.money;
        self.kit.give(self.n, w, item, count);
        self.found += (self.kit.money - before).max(0);
    }

    fn cash(&mut self, m: i64) {
        if m > 0 {
            self.kit.money += m;
            self.found += m;
        }
    }

    fn reward(&mut self, w: u32, r: &Reward) {
        match *r {
            Reward::Item { id, count } => self.gain(w, id, count),
            Reward::Money(m) => self.cash(m as i64),
            Reward::Nothing => {}
        }
    }

    fn act(&mut self, w: u32, actions: &[Action]) {
        for a in actions {
            match a {
                Action::Give { item, n } => self.gain(w, *item, *n),
                Action::Money(m) => self.cash(*m as i64),
                _ => {}
            }
        }
    }

    /// Whether an event's trigger comes from a fight (or a purchase, or the hero's death): not counted before the fights.
    fn after_fight(e: &Edits, t: &Trigger) -> bool {
        match t {
            Trigger::Defeat(_) | Trigger::Cleared { .. } | Trigger::Died { .. } | Trigger::Bought(_) | Trigger::Lost(_) => true,
            Trigger::Won(g) => matches!(e.pieces.get(g), Some(Piece::Boss(_))),
            _ => false,
        }
    }

    /// What isn't behind a fight.
    fn free(&mut self, w: u32, e: &Edits) {
        for (&id, p) in &e.pieces {
            if !self.atlas.reaches(w, id) {
                continue;
            }
            match p {
                Piece::Added(a) => {
                    if let (Thing::Item { id: item }, None) = (&a.thing, a.sale) {
                        self.gain(w, *item, 1);
                    }
                }
                Piece::Chest(c) => self.reward(w, &c.reward),
                Piece::Breakable(b) => self.reward(w, &b.reward),
                Piece::Dig(d) => self.reward(w, &d.reward),
                Piece::Talk(t) => {
                    for node in t.nodes.values() {
                        self.act(w, &node.actions);
                    }
                }
                Piece::Event(ev) if !Self::after_fight(e, &ev.trigger) => self.act(w, &ev.actions),
                _ => {}
            }
        }
    }

    /// The price of an item for sale in a world (its shop's multiplier on it), if it can be bought.
    fn price_of(e: &Edits, a: &le::Added) -> Option<i64> {
        let sale = a.sale.filter(|s| s.price != le::SALE_NEVER)?;
        let shop = e.pieces.values().find_map(|p| match p {
            Piece::Shop(s) if s.contains(a.place.at) => Some(s),
            _ => None,
        });
        Some(shop.map_or(sale.price, |s| s.price(sale.price)) as i64)
    }

    /// The items for sale in world `w`: (piece, item, price, stock).
    fn wares(&self, w: u32, e: &Edits) -> Vec<(u32, u32, i64, Option<u32>)> {
        e.pieces
            .iter()
            .filter(|&(&id, _)| self.atlas.reaches(w, id))
            .filter_map(|(&id, p)| match p {
                Piece::Added(a) => match a.thing {
                    Thing::Item { id: item } => Self::price_of(e, a).map(|price| (id, item, price, a.sale.and_then(|s| s.stock))),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }

    /// Whether buying `item` would make him better for a fight: a better weapon or armour, or a health stat-up not
    /// taken in this world.
    fn upgrade(&self, w: u32, item: u32) -> bool {
        let Some(it) = self.n.items.get(&item) else { return false };
        match inventory::family(it.kind) {
            Some((0, h)) if h == self.kit.hero() => self.kit.weapon(self.n).is_none_or(|x| item > x),
            Some((2, h)) if h == self.kit.hero() => self.kit.body(self.n).is_none_or(|x| item > x),
            _ => items::stat_up(it.kind, it.stats, 1).health && !self.kit.ups.contains(&(w, item)),
        }
    }

    /// He buys what he can pay for that makes him better (the best first), then healing items up to their carry limit.
    fn shop(&mut self, w: u32, e: &Edits) {
        let mut wares = self.wares(w, e);
        wares.sort_by_key(|x| (std::cmp::Reverse(x.1), x.2));
        for &(id, item, price, stock) in &wares {
            let sold = self.bought.get(&(w, id)).copied().unwrap_or(0);
            if self.upgrade(w, item) && price <= self.kit.money && sold == 0 && stock.is_none_or(|s| s > 0) {
                self.kit.money -= price;
                self.bought.insert((w, id), 1);
                self.kit.give(self.n, w, item, 1);
            }
        }
        wares.sort_by_key(|x| x.2);
        for &(id, item, price, stock) in &wares {
            let Some(it) = self.n.items.get(&item) else { continue };
            if heal_percent(item, it).is_none() {
                continue;
            }
            let most = if it.carry > 0 { it.carry } else { HEALS_MOST };
            loop {
                let sold = self.bought.get(&(w, id)).copied().unwrap_or(0);
                let held = self.kit.items.get(&item).copied().unwrap_or(0);
                if held >= most || price > self.kit.money || stock.is_some_and(|s| sold >= s) {
                    break;
                }
                self.kit.money -= price;
                self.bought.insert((w, id), sold + 1);
                self.kit.give(self.n, w, item, 1);
                if self.kit.items.get(&item).copied().unwrap_or(0) <= held {
                    break;
                }
            }
        }
    }

    /// The fights of a world, in the order he takes them.
    fn bouts(&self, w: u32, e: &'a Edits) -> Vec<Bout<'a>> {
        let n = self.n;
        let mut out = Vec::new();
        let unknown = |region: u32, record: u32| format!("character {region} {record}'s numbers aren't known (it isn't a character of the disc)");
        // Spawners.
        for (&id, p) in &e.pieces {
            let Piece::Spawner(s) = p else { continue };
            if !self.atlas.reaches(w, id) {
                continue;
            }
            let foe = n.foes.get(&(s.region, s.ordinal));
            let name = foe.map_or_else(|| format!("character {} {}", s.region, s.ordinal), |f| f.name.clone());
            let what = format!("spawner {id} ({} wave{} of {} {name}{})", s.waves, if s.waves == 1 { "" } else { "s" }, s.count, foe.map_or(String::new(), |f| format!(", {} health each", f.hp)));
            let not = match foe {
                None => Some(unknown(s.region, s.ordinal)),
                Some(f) if f.class != Some(COMMON) => Some(format!("{} isn't one of the common enemies (class {:?}), whose numbers the check reads (SPEC-0038)", f.name, f.class)),
                Some(_) => None,
            };
            let waves = match foe {
                Some(f) if not.is_none() => (0..s.waves).map(|_| Wave { foes: vec![f; s.count as usize], alive: s.most() as usize }).collect(),
                _ => Vec::new(),
            };
            let times = s.count * s.waves;
            out.push(Bout {
                kind: "spawner",
                id,
                ids: vec![id],
                what,
                waves,
                not,
                later: s.off,
                money: s.fight.money as i64 * times as i64,
                drops: s.fight.drops.iter().filter(|d| d.1 >= 100).map(|d| (d.0, times)).collect(),
                boss: None,
            });
        }
        // Placed enemies: together by alarm group or nearness, each alone else.
        let mut placed: Vec<(u32, &le::Added, &Foe)> = Vec::new();
        for (&id, p) in &e.pieces {
            let Piece::Added(a) = p else { continue };
            let Thing::Character { region, ordinal } = a.thing else { continue };
            if a.sale.is_some() || !self.atlas.reaches(w, id) {
                continue;
            }
            let own = a.fight != le::Fight::default() || a.emerge.is_some();
            match n.foes.get(&(region, ordinal)) {
                Some(f) if f.class == Some(COMMON) => placed.push((id, a, f)),
                Some(f) if f.townsfolk() => {}
                Some(f) if own => out.push(Bout {
                    kind: "enemy",
                    id,
                    ids: vec![id],
                    what: format!("enemy {id} ({})", f.name),
                    waves: Vec::new(),
                    not: Some(format!("{} isn't one of the common enemies (class {:?}), whose numbers the check reads (SPEC-0038)", f.name, f.class)),
                    later: a.hidden,
                    money: a.fight.money as i64,
                    drops: a.fight.drops.iter().filter(|d| d.1 >= 100).map(|d| (d.0, 1)).collect(),
                    boss: None,
                }),
                None if own => out.push(Bout {
                    kind: "enemy",
                    id,
                    ids: vec![id],
                    what: format!("enemy {id} (character {region} {ordinal})"),
                    waves: Vec::new(),
                    not: Some(unknown(region, ordinal)),
                    later: a.hidden,
                    money: a.fight.money as i64,
                    drops: a.fight.drops.iter().filter(|d| d.1 >= 100).map(|d| (d.0, 1)).collect(),
                    boss: None,
                }),
                _ => {}
            }
        }
        let mut group: Vec<usize> = (0..placed.len()).collect();
        fn root(g: &mut [usize], i: usize) -> usize {
            let mut r = i;
            while g[r] != r {
                r = g[r];
            }
            g[i] = r;
            r
        }
        for i in 0..placed.len() {
            for j in i + 1..placed.len() {
                let (a, b) = (placed[i].1, placed[j].1);
                let alarm = a.fight.alarm.is_some() && a.fight.alarm == b.fight.alarm;
                let near = (a.place.at[0] - b.place.at[0]).hypot(a.place.at[2] - b.place.at[2]) <= GROUP_NEAR;
                if alarm || near {
                    let (ri, rj) = (root(&mut group, i), root(&mut group, j));
                    group[rj] = ri;
                }
            }
        }
        let mut sets: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..placed.len() {
            let r = root(&mut group, i);
            sets.entry(r).or_default().push(i);
        }
        for members in sets.into_values() {
            let ids: Vec<u32> = members.iter().map(|&i| placed[i].0).collect();
            let foes: Vec<&Foe> = members.iter().map(|&i| placed[i].2).collect();
            let mut names: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
            for f in &foes {
                let x = names.entry(f.name.as_str()).or_insert((0, f.hp));
                x.0 += 1;
            }
            let who = names.iter().map(|(name, (c, hp))| if *c == 1 { format!("{name}, {hp} health") } else { format!("{c} {name}, {hp} health each") }).collect::<Vec<_>>().join("; ");
            let what = if ids.len() == 1 {
                format!("enemy {} ({who})", ids[0])
            } else {
                format!("enemies {} ({who})", ids.iter().map(u32::to_string).collect::<Vec<_>>().join(", "))
            };
            let alive = foes.len();
            out.push(Bout {
                kind: if ids.len() == 1 { "enemy" } else { "group" },
                id: ids[0],
                ids: ids.clone(),
                what,
                waves: vec![Wave { foes, alive }],
                not: None,
                later: members.iter().all(|&i| placed[i].1.hidden),
                money: members.iter().map(|&i| placed[i].1.fight.money as i64).sum(),
                drops: members.iter().flat_map(|&i| placed[i].1.fight.drops.iter().filter(|d| d.1 >= 100).map(|d| (d.0, 1))).collect(),
                boss: None,
            });
        }
        // Bosses.
        for (&id, p) in &e.pieces {
            if let Piece::Boss(b) = p {
                if self.atlas.reaches(w, id) {
                    let word = le::BOSS_FIGHTS.get(b.fight as usize).copied().unwrap_or("?");
                    out.push(Bout { kind: "boss", id, ids: vec![id], what: format!("boss {id} ({word})"), waves: Vec::new(), not: None, later: b.hidden, money: 0, drops: Vec::new(), boss: Some((b.fight, b.kit)) });
                }
            }
        }
        out.sort_by_key(|b| (b.later, b.id));
        out
    }

    /// A boss fight against the game's own things for it: his weapon against the one the game gives him for it.
    fn boss(&self, fight: u32, kit: bool) -> Result<Outcome, String> {
        let n = self.n;
        let health = self.kit.health(n).unwrap_or(0);
        let base = Outcome { verdict: FAIR, health, heals: self.kit.heal_total(n, health), seconds: None, damage: None, why: String::new(), harmless: false };
        if kit {
            return Ok(Outcome { why: "it gives him the game's own things for the fight (`kit`), as the game's own fight does".into(), ..base });
        }
        let Some(game) = n.boss_kits.get(&fight) else { return Err("the game's own things for this fight aren't known".into()) };
        if game.roberta || self.kit.roberta {
            return Err("the game fights it as Roberta, or the hero is Roberta then, whose shots the check doesn't count yet".into());
        }
        let mut theirs = Kit::default();
        for &i in &game.items {
            theirs.give(n, 0, i, 1);
        }
        let a = |w: Option<u32>| w.and_then(|w| n.items.get(&w)).map_or(0, |i| i.stats[0] as i32);
        let (ours, game_w) = (self.kit.weapon(n), theirs.weapon(n));
        Ok(match (ours, game_w) {
            (None, _) => Outcome { verdict: TOO_STRONG, why: "he has no weapon by then, so he can't hurt it".into(), harmless: true, ..base },
            (Some(o), Some(t)) if 2 * a(Some(o)) < a(Some(t)) => Outcome {
                verdict: TOO_STRONG,
                why: format!("his {} hits for {}, less than half the {} of the {} the game gives him for this fight", item_text(n, o), a(Some(o)), a(Some(t)), item_text(n, t)),
                ..base
            },
            (Some(o), Some(t)) if o < t => Outcome { verdict: HARD, why: format!("his {} is weaker than the {} the game gives him for this fight", item_text(n, o), item_text(n, t)), ..base },
            _ => Outcome { why: "he has at least the weapon the game gives him for this fight".into(), ..base },
        })
    }

    /// Whether a fight's defeat or clearing ends a quest or the game.
    fn ends(e: &Edits, b: &Bout) -> bool {
        e.pieces.values().any(|p| match p {
            Piece::Event(ev) => {
                let ours = match ev.trigger {
                    Trigger::Defeat(i) => b.ids.contains(&i),
                    Trigger::Cleared { id, .. } => id == b.id && b.kind == "spawner",
                    Trigger::Won(g) => g == b.id && b.kind == "boss",
                    _ => false,
                };
                ours && ev.actions.iter().any(|a| matches!(a, Action::Done(_) | Action::Credits))
            }
            _ => false,
        })
    }

    /// One fight: judged, then what it gives.
    fn bout(&mut self, w: u32, e: &Edits, b: &Bout) {
        let n = self.n;
        let judged = match (&b.not, b.boss) {
            (Some(why), _) => Err(why.clone()),
            (None, Some((fight, kit))) => self.boss(fight, kit),
            (None, None) => judge(n, &self.kit, &b.waves),
        };
        let keep = self.keep(w);
        let kit_text = self.kit.text(n);
        match judged {
            Err(why) => {
                if keep {
                    self.out.fights.push(Judged { kind: b.kind, world: w, id: b.id, ids: b.ids.clone(), what: b.what.clone(), kit: kit_text, verdict: NOT_JUDGED, why, foes: b.foes(), ..Judged::default() });
                }
            }
            Ok(o) => {
                if keep {
                    if o.verdict == TOO_STRONG {
                        let fix = if o.harmless && self.kit.weapon(n).is_none() {
                            "give him a weapon before it (`add ID item 98 at X Y Z`, the game's first sword, or a better one), or start the campaign where he has one (`startpoint K`)".to_string()
                        } else if b.kind == "boss" {
                            "give him a better weapon before it, or the game's own things for the fight (`kit` on its line)".to_string()
                        } else if b.kind == "spawner" {
                            "make it weaker (a lower `count`, `alive` or `waves`, or a weaker enemy), or give him more before it: a better weapon or armour, a health stat-up or healing items (lying about, in a chest, or in a shop he can pay for)".to_string()
                        } else {
                            "make it weaker (fewer or weaker enemies), or give him more before it: a better weapon or armour, a health stat-up or healing items (lying about, in a chest, or in a shop he can pay for)".to_string()
                        };
                        self.out.findings.push(Finding { kind: "fight", world: w, id: Some(b.id), message: format!("{} is far too strong for the hero then ({kit_text}): {}", b.what, o.why), fix });
                        self.needs(w, e, b);
                    } else if o.verdict == TOO_WEAK && Self::ends(e, b) {
                        self.out.findings.push(Finding {
                            kind: "weak",
                            world: w,
                            id: Some(b.id),
                            message: format!("{} ends a quest or the game, but it is trivially weak for the hero then ({kit_text}): {}", b.what, o.why),
                            fix: "make it stronger (more enemies or waves, or a stronger enemy), or let a harder fight end it".into(),
                        });
                    }
                    self.out.fights.push(Judged {
                        kind: b.kind,
                        world: w,
                        id: b.id,
                        ids: b.ids.clone(),
                        what: b.what.clone(),
                        kit: kit_text,
                        health: Some(o.health),
                        heals: Some(o.heals),
                        seconds: o.seconds,
                        damage: o.damage,
                        verdict: o.verdict,
                        why: o.why.clone(),
                        foes: b.foes(),
                    });
                }
                if let Some(d) = o.damage {
                    let need = if o.verdict == TOO_STRONG { f64::MAX } else { d - o.health as f64 };
                    self.kit.use_heals(n, o.health, need);
                }
            }
        }
        // What it gives.
        for &(item, c) in &b.drops {
            self.gain(w, item, c);
        }
        self.cash(b.money);
        for p in e.pieces.values() {
            if let Piece::Event(ev) = p {
                let ours = match ev.trigger {
                    Trigger::Defeat(i) => b.ids.contains(&i),
                    Trigger::Cleared { id, .. } => id == b.id && b.kind == "spawner",
                    Trigger::Won(g) => g == b.id && b.kind == "boss",
                    _ => false,
                };
                if ours {
                    self.act(w, &ev.actions);
                }
            }
        }
        self.mark(w, format!("after {} in world {w}", b.what));
    }

    /// A fight far too strong: something in this world's shops that would make it winnable, but costs more than he has
    /// then.
    fn needs(&mut self, w: u32, e: &Edits, b: &Bout) {
        let n = self.n;
        for (id, item, price, _) in self.wares(w, e) {
            if price <= self.kit.money || !self.upgrade(w, item) || self.bought.contains_key(&(w, id)) {
                continue;
            }
            let mut more = self.kit.clone();
            more.give(n, w, item, 1);
            let better = match b.boss {
                Some((fight, kit)) => {
                    let before = std::mem::replace(&mut self.kit, more);
                    let o = self.boss(fight, kit);
                    self.kit = before;
                    o
                }
                None => judge(n, &more, &b.waves),
            };
            if better.is_ok_and(|o| o.verdict != TOO_STRONG) {
                let have = self.kit.money.max(0);
                self.out.findings.push(Finding {
                    kind: "price",
                    world: w,
                    id: Some(id),
                    message: format!("item piece {id} ({}) for sale here would make {} winnable, but it costs {price} NP and the hero has at most {have} NP by then", item_text(n, item), b.what),
                    fix: format!("lower its price (`price {have}` or less), or give more NeoPoints before {} (a chest's `money N`, an enemy's `money N`, a quest's `reward money N`)", b.what),
                });
                return;
            }
        }
    }

    /// One world, in the order the hero takes it.
    fn world(&mut self, w: u32, e: &'a Edits) {
        let n = self.n;
        self.mark(w, format!("on reaching world {w}"));
        self.free(w, e);
        self.mark(w, format!("in world {w} before its fights"));
        for (id, item, price, _) in self.wares(w, e) {
            self.sales.push((w, id, item, price));
        }
        self.shop(w, e);
        let bouts = self.bouts(w, e);
        if n.missing.is_some() {
            if !bouts.is_empty() && self.keep(w) {
                let why = n.missing.clone().unwrap_or_default();
                self.out.notes.push(Note { world: Some(w), id: None, message: format!("world {w}'s {} fight{} weren't judged: {why}", bouts.len(), if bouts.len() == 1 { "" } else { "s" }) });
            }
        } else {
            for b in &bouts {
                self.bout(w, e, b);
                self.shop(w, e);
            }
        }
        // A quest's prizes, at the end of its world.
        for p in e.pieces.values() {
            if let Piece::Quest(q) = p {
                for prize in q.rewards.iter().chain(q.steps.values().flat_map(|s| s.rewards.iter())) {
                    match *prize {
                        Prize::Money(m) => self.cash(m as i64),
                        Prize::Item { id, n: c } => self.gain(w, id, c),
                        Prize::Flag(_) => {}
                    }
                }
            }
        }
        self.mark(w, format!("by the end of world {w}"));
        // Its time trials.
        if self.keep(w) {
            for (&id, p) in &e.pieces {
                if let Piece::Game(g) = p {
                    if let GameKind::Trial { limit, .. } = g.kind {
                        let bot = n.trial_times.get(&(w, id)).copied();
                        let (verdict, why) = match bot {
                            Some(t) => judge_trial(limit, t),
                            None => (NOT_JUDGED, n.trial_why.get(&(w, id)).cloned().unwrap_or_else(|| NO_BOT.to_string())),
                        };
                        if verdict == TOO_STRONG {
                            let more = bot.map_or(limit, |t| (t * TRIAL_ROOM).ceil() as u32);
                            self.out.findings.push(Finding { kind: "trial", world: w, id: Some(id), message: format!("time trial game {id}'s clock is too short: {why}"), fix: format!("raise its `limit` to {more} or more, or bring its finish nearer") });
                        }
                        self.out.trials.push(Trial { world: w, id, limit, bot, verdict, why });
                    }
                }
            }
        }
    }

    /// When each price could first be paid.
    fn prices(&mut self) {
        let total = self.found;
        for &(w, id, item, price) in &self.sales {
            if !self.keep(w) {
                continue;
            }
            let from = self.marks.iter().position(|m| m.world == w).unwrap_or(0);
            let first = self.marks[from..].iter().find(|m| m.found >= price);
            let when = first.map(|m| m.label.clone());
            if let Some(m) = first {
                if m.world != w {
                    self.out.notes.push(Note {
                        world: Some(w),
                        id: Some(id),
                        message: format!("item piece {id} ({}) costs {price} NP, more than there is to find by the end of world {w}: the hero has that many only {}, and must come back for it", item_text(self.n, item), m.label),
                    });
                }
            }
            self.out.prices.push(Price { world: w, id, item, name: item_text(self.n, item), price, when, money: first.map_or(total, |m| m.found) });
        }
    }
}

/// The run's common part: the worlds in order (`order`, each with its level), from `kit`, the answers kept for world
/// `only` alone when given. `all` and `start` are for part 73's `shop` findings (`level_solve::dear`).
fn run(order: &[(u32, &Edits)], kit: Kit, all: &BTreeMap<u32, Edits>, start: &Start, n: &Numbers, atlas: &dyn Atlas, only: Option<u32>, notes: Vec<String>) -> Balance {
    let found = kit.money.max(0);
    let mut r = Run { n, atlas, kit, found, marks: Vec::new(), bought: BTreeMap::new(), sales: Vec::new(), only, out: Balance::default() };
    r.out.worlds = order.iter().map(|x| x.0).filter(|&w| only.is_none_or(|o| o == w)).collect();
    r.out.start = format!("{}: {}", r.kit.what, r.kit.text(n));
    for m in notes {
        r.out.notes.push(Note { world: None, id: None, message: m });
    }
    for &(w, e) in order {
        r.world(w, e);
    }
    r.prices();
    let (findings, notes) = ls::dear(all, start, atlas);
    let keep = |w: Option<u32>| only.is_none_or(|o| w.is_none_or(|w| w == o));
    r.out.findings.extend(findings.into_iter().filter(|f| keep(Some(f.world))));
    r.out.notes.extend(notes.into_iter().filter(|x| keep(x.world)));
    r.out
}

/// A world on its own, from a new game.
pub fn balance_world(pack: u32, edits: &Edits, n: &Numbers, atlas: &dyn Atlas) -> Balance {
    let mut all = BTreeMap::new();
    all.insert(pack, edits.clone());
    run(&[(pack, edits)], Kit::new_game(n), &all, &Start::world(pack), n, atlas, None, Vec::new())
}

/// The same from a level file's text.
pub fn balance_text(pack: u32, text: &str, n: &Numbers, atlas: &dyn Atlas) -> Balance {
    balance_world(pack, &Edits::parse(text).0, n, atlas)
}

/// A campaign's worlds in its order (its start world first, then the others as its file names them; their levels
/// through the atlas), from its start. With `only`, the worlds up to that one (its level as given, which may be the
/// editor's, not yet saved), the answers about it alone.
pub fn balance_campaign(c: &Campaign, n: &Numbers, atlas: &dyn Atlas, only: Option<(u32, &Edits)>) -> Result<Balance, String> {
    let Some(&first) = c.worlds.first() else { return Err("the campaign names no worlds".into()) };
    let (start_world, _) = c.start.unwrap_or((first, None));
    let mut names: Vec<u32> = vec![start_world];
    names.extend(c.worlds.iter().copied().filter(|&w| w != start_world));
    let mut all: BTreeMap<u32, Edits> = BTreeMap::new();
    let mut missing = Vec::new();
    for &w in &names {
        match only {
            Some((o, e)) if o == w => {
                all.insert(w, e.clone());
            }
            _ => match atlas.level(w) {
                Some(text) => {
                    all.insert(w, Edits::parse(&text).0);
                }
                None => missing.push(w),
            },
        }
    }
    if !all.contains_key(&start_world) {
        return Err(format!("the campaign starts in world {start_world}, which has no level file"));
    }
    let mut order: Vec<(u32, &Edits)> = Vec::new();
    for &w in &names {
        if let Some(e) = all.get(&w) {
            order.push((w, e));
        }
        if only.is_some_and(|o| o.0 == w) {
            break;
        }
    }
    let (kit, mut notes) = Kit::of_campaign(c, n);
    for w in missing {
        notes.push(format!("world {w} has no level file, so the check leaves it out"));
    }
    let start = Start { world: start_world, point: None, flags: c.flags.clone(), values: c.values.clone(), items: c.items.clone(), money: c.money, story: c.start_point.is_some() || c.act.is_some() };
    Ok(run(&order, kit, &all, &start, n, atlas, only.map(|o| o.0), notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(body: &str) -> Edits {
        let (e, errors) = Edits::parse(&format!("{}\n{body}", le::HEADER));
        assert!(errors.is_empty(), "{errors:?}");
        e
    }

    /// Synthetic numbers: two swords (A 4 and 20), armour (A 0 and 50), a Red Juppie (stat E 8, carry 5), a health
    /// Negg; a weak enemy (region 700 record 0: 8 health, a 5 damage strike), a brute (record 1: 400 health, a
    /// 40 damage strike, weight 8), an armoured one (record 2: defence 10), a townsfolk (record 3) and a boss-class
    /// character (record 4).
    fn numbers() -> Numbers {
        let mut n = Numbers::default();
        let item = |kind: i16, a: i16, e: i16, carry: u32| ItemNumbers { kind, stats: [a, 0, 0, 0, e, 0, 0, 0], carry };
        n.items.insert(98, item(6, 4, 0, 1));
        n.items.insert(102, item(6, 20, 0, 1));
        n.items.insert(119, item(4, 0, 0, 1));
        n.items.insert(123, item(4, 50, 0, 1));
        n.items.insert(150, item(12, 0, 8, 5));
        n.items.insert(149, item(12, 0, 0, 5));
        n.items.insert(19, item(0, 1, 0, 0));
        n.names.insert(98, "Wooden Sword".into());
        n.names.insert(150, "Red Juppie".into());
        n.growth = Some(Growth { start: [150, 120, 90, 150], gain: [25, 20, 10, 15], cap: [400, 380, 200, 300] });
        n.heal = Some(500);
        let strike = |damage: f32| Strike { missile: false, trigger: (0.0, 6.0), chance: 51.0, delay: (60.0, 60.0), damage, anger: false };
        let foe = |name: &str, class: Option<i16>, hp: u32, defence: f32, damage: f32, weight: u16| Foe {
            name: name.into(),
            class,
            hp,
            defence,
            target_type: 0,
            approach: 1,
            weight,
            recovery: (60.0, 60.0),
            strikes: vec![strike(damage)],
        };
        n.foes.insert((700, 0), foe("Grub", Some(COMMON), 8, 0.0, 5.0, 1));
        n.foes.insert((700, 1), foe("Brute", Some(COMMON), 400, 0.0, 40.0, 8));
        n.foes.insert((700, 2), foe("Shell", Some(COMMON), 30, 10.0, 5.0, 1));
        n.foes.insert((700, 3), foe("Lucy", None, 10, 0.0, 0.0, 0));
        n.foes.insert((700, 4), foe("Big boss", Some(20), 1000, 0.0, 50.0, 0));
        n.boss_kits.insert(3, BossKit { roberta: false, items: vec![102, 123] });
        n
    }

    fn world(body: &str) -> Balance {
        balance_world(91000, &level(body), &numbers(), &ls::NoAtlas)
    }

    #[test]
    fn the_strike_rate_takes_the_cooldown_the_recovery_and_the_roll() {
        let n = numbers();
        let brute = &n.foes[&(700, 1)];
        // Chance 51: a roll of 1 to 100 below 51, half the ticks, so a wait of 1 tick; the cooldown and recovery 60.
        assert!((strike_rate(brute, 0.0) - 40.0 / 61.0).abs() < 1e-9);
        // Armour of stat A 50 halves each strike (SPEC-0036 Armour).
        assert!((strike_rate(brute, 50.0) - 20.0 / 61.0).abs() < 1e-9);
        // A slot that can never be chosen deals nothing.
        let mut never = brute.clone();
        never.strikes[0].trigger = (20.0, 5.0);
        assert_eq!(strike_rate(&never, 0.0), 0.0);
        never.strikes[0] = Strike { chance: 1.0, ..brute.strikes[0].clone() };
        assert_eq!(strike_rate(&never, 0.0), 0.0);
    }

    #[test]
    fn the_new_games_kit_and_a_campaigns_start() {
        let n = numbers();
        let k = Kit::new_game(&n);
        assert_eq!((k.weapon(&n), k.body(&n), k.health(&n), k.money), (None, Some(119), Some(150), 0));
        // A Red Juppie heals 40 on T 500: trunc(500 x 0.08 + 1) in truncating single precision (as SPEC-0021's 32 on
        // T 400).
        assert_eq!(k.heals(&n), vec![(150, 40, 3)]);
        let mut c = Campaign { worlds: vec![91000], kit: true, items: vec![(98, 1), (139, 2), (19, 1)], money: 30, ..Campaign::default() };
        let (k, _) = Kit::of_campaign(&c, &n);
        // A sword, 2 x 100 NP coins and 30 NP, and a health Negg's step.
        assert_eq!((k.weapon(&n), k.money, k.health(&n)), (Some(98), 230, Some(175)));
        c.act = Some(2);
        let (k, _) = Kit::of_campaign(&c, &n);
        assert!(k.roberta && k.money == 1150 + 230 && k.items.get(&127) == Some(&1));
        c.act = Some(3);
        c.kit = false;
        c.items.clear();
        let (k, _) = Kit::of_campaign(&c, &n);
        assert!(!k.roberta && k.weapon(&n).is_none());
    }

    #[test]
    fn a_wave_far_too_strong_for_the_starts_things_warns() {
        let b = world("name \"Hard\"\nstart at 0 0 0\nadd 1 item 98 at 0 0 5\nspawner 2 character 700 1 count 5 waves 3 at 0 0 30");
        let f = &b.fights[0];
        assert_eq!((f.kind, f.verdict), ("spawner", TOO_STRONG), "{f:?}");
        assert!(f.kit.contains("Wooden Sword (98)") && f.kit.contains("150 health") && f.kit.contains("3 Red Juppie (150)"), "{}", f.kit);
        let w = b.findings.iter().find(|x| x.kind == "fight").expect("a fight warning");
        assert_eq!(w.id, Some(2));
        assert!(w.message.contains("spawner 2 (3 waves of 5 Brute, 400 health each) is far too strong"), "{}", w.message);
        assert!(w.fix.contains("`count`"), "{}", w.fix);
    }

    #[test]
    fn no_weapon_means_no_fight_and_its_fix_says_so() {
        let b = world("name \"Bare\"\nstart at 0 0 0\nadd 1 character 700 0 at 0 0 20");
        let w = b.findings.iter().find(|x| x.kind == "fight").expect("a fight warning");
        assert!(w.message.contains("he has no weapon by then, so he can't hurt Grub"), "{}", w.message);
        assert!(w.fix.contains("item 98"), "{}", w.fix);
        // A sword that can't get through the enemy's defence is as bad.
        let b = world("name \"Shell\"\nstart at 0 0 0\nadd 1 item 98 at 0 0 5\nadd 2 character 700 2 at 0 0 20");
        assert!(b.findings.iter().any(|x| x.kind == "fight" && x.message.contains("its defence 10 takes all of his blows")), "{:?}", b.findings);
    }

    #[test]
    fn a_balanced_world_has_no_warnings() {
        let b = world(
            "name \"Fair\"\nstart at 0 0 0\nadd 1 item 98 at 0 0 5\nadd 2 item 150 at 0 0 6 price 20\nspawner 3 character 700 0 count 3 waves 2 money 5 at 0 0 30\nadd 4 character 700 3 at 9 0 0",
        );
        assert!(b.findings.is_empty(), "{:?}", b.findings);
        assert_eq!(b.fights.len(), 1, "the townsfolk is no fight: {:?}", b.fights);
        assert!(matches!(b.fights[0].verdict, FAIR | TOO_WEAK), "{:?}", b.fights[0]);
        // The Juppie's 20 NP come with the spawner's 6 x 5.
        assert_eq!(b.prices.len(), 1);
        assert_eq!(b.prices[0].when.as_deref(), Some("after spawner 3 (2 waves of 3 Grub, 8 health each) in world 91000"));
    }

    #[test]
    fn a_shop_nobody_can_afford_warns_through_part_73s_finding() {
        let b = world("name \"Dear\"\nstart at 0 0 0\nchest 1 757 1 money 50 at 0 0 10\nadd 2 item 102 at 0 0 6 price 900");
        let w = b.findings.iter().find(|x| x.kind == "shop").expect("a shop warning");
        assert!(w.message.contains("costs 900 NP") && w.message.contains("only 50 NP"), "{}", w.message);
        assert_eq!(b.prices[0].when, None);
        assert_eq!(b.prices[0].money, 50);
    }

    #[test]
    fn a_sword_the_fight_needs_but_he_cant_pay_for_by_then_warns() {
        // The better sword would make the brute winnable; it costs 300, he has 40 before the fight (the rest after it).
        let b = world(
            "name \"Late\"\nstart at 0 0 0\nadd 1 item 98 at 0 0 5\nchest 2 757 1 money 40 at 0 0 10\nadd 3 item 102 at 0 0 6 price 300\nadd 4 character 700 1 at 0 0 30 money 400",
        );
        assert!(b.findings.iter().any(|x| x.kind == "fight" && x.id == Some(4)), "{:?}", b.findings);
        let p = b.findings.iter().find(|x| x.kind == "price").expect("a price warning");
        assert_eq!(p.id, Some(3));
        assert!(p.message.contains("would make enemy 4 (Brute, 400 health) winnable, but it costs 300 NP and the hero has at most 40 NP by then"), "{}", p.message);
        // Bought before the fight, the sword makes it fair (with the money there before it).
        let b = world(
            "name \"Early\"\nstart at 0 0 0\nadd 1 item 98 at 0 0 5\nchest 2 757 1 money 400 at 0 0 10\nadd 3 item 102 at 0 0 6 price 300\nadd 4 character 700 1 at 0 0 30",
        );
        assert!(!b.findings.iter().any(|x| x.kind == "fight" || x.kind == "price"), "{:?}", b.findings);
        assert!(b.fights[0].kit.contains("item 102"), "{}", b.fights[0].kit);
    }

    #[test]
    fn a_trivially_weak_fight_that_ends_a_quest_warns() {
        let b = world("name \"Weak\"\nstart at 0 0 0\nadd 1 item 102 at 0 0 5\nadd 2 character 700 0 at 0 0 30\nevent 3 defeat 2 do done \"Road\"");
        assert_eq!(b.fights[0].verdict, TOO_WEAK);
        assert!(b.findings.iter().any(|x| x.kind == "weak" && x.id == Some(2)), "{:?}", b.findings);
        // Weak and ending nothing: no warning.
        let b = world("name \"Weak\"\nstart at 0 0 0\nadd 1 item 102 at 0 0 5\nadd 2 character 700 0 at 0 0 30");
        assert!(b.findings.is_empty(), "{:?}", b.findings);
    }

    #[test]
    fn enemies_together_by_alarm_or_nearness() {
        let b = world("name \"Pack\"\nstart at 0 0 0\nadd 1 item 102 at 0 0 5\nadd 2 character 700 0 at 0 0 30\nadd 3 character 700 0 at 3 0 30\nadd 4 character 700 0 at 80 0 80 alarm 1\nadd 5 character 700 0 at -80 0 80 alarm 1\nadd 6 character 700 0 at 0 0 -90");
        let kinds: Vec<(&str, Vec<u32>)> = b.fights.iter().map(|f| (f.kind, f.ids.clone())).collect();
        assert_eq!(kinds, vec![("group", vec![2, 3]), ("group", vec![4, 5]), ("enemy", vec![6])]);
    }

    #[test]
    fn the_attack_managers_budget_holds_the_others_back() {
        let n = numbers();
        let brute = &n.foes[&(700, 1)];
        let mut kit = Kit::new_game(&n);
        kit.give(&n, 0, 98, 1);
        let one = judge(&n, &kit, &[Wave { foes: vec![brute], alive: 1 }]).expect("judged");
        // Two brutes at once with the starting gear (capacity 0, weight 8): the second waits while the first is
        // fought, so the damage is twice one's, not three times.
        let two = judge(&n, &kit, &[Wave { foes: vec![brute, brute], alive: 2 }]).expect("judged");
        assert!((two.damage.unwrap() - 2.0 * one.damage.unwrap()).abs() < 1e-6, "{one:?} {two:?}");
        // One that keeps its distance is never held back.
        let mut archer = brute.clone();
        archer.approach = KEEP_AWAY;
        let both = judge(&n, &kit, &[Wave { foes: vec![brute, &archer], alive: 2 }]).expect("judged");
        assert!((both.damage.unwrap() - 3.0 * one.damage.unwrap()).abs() < 1e-6, "{both:?}");
    }

    #[test]
    fn heals_count_and_are_used_up() {
        let n = numbers();
        let mut kit = Kit::new_game(&n);
        kit.give(&n, 0, 98, 1);
        assert_eq!(kit.heal_total(&n, 150), 120);
        kit.use_heals(&n, 150, 50.0);
        assert_eq!(kit.items.get(&150), Some(&1));
    }

    #[test]
    fn what_isnt_judged_says_why() {
        let b = world("name \"Odd\"\nstart at 0 0 0\nadd 1 character 700 4 at 0 0 30 money 5\nspawner 2 character 999 9 at 0 0 50\ntrial 3 limit 60 at 0 0 9");
        let v: Vec<(&str, &str)> = b.fights.iter().map(|f| (f.what.as_str(), f.verdict)).collect();
        assert_eq!(v[0].1, NOT_JUDGED);
        assert!(b.fights.iter().any(|f| f.why.contains("isn't one of the common enemies")), "{:?}", b.fights);
        assert!(b.fights.iter().any(|f| f.why.contains("character 999 9's numbers aren't known")), "{:?}", b.fights);
        assert_eq!(b.trials.len(), 1);
        assert_eq!((b.trials[0].verdict, b.trials[0].why.as_str()), (NOT_JUDGED, NO_BOT));
        // Roberta's fights wait for her shots.
        let mut c = Campaign { worlds: vec![91000], act: Some(2), ..Campaign::default() };
        c.items.push((98, 1));
        let e = level("name \"R\"\nstart at 0 0 0\nadd 1 character 700 0 at 0 0 30");
        let b = balance_campaign(&c, &numbers(), &ls::NoAtlas, Some((91000, &e))).expect("balanced");
        assert!(b.fights[0].verdict == NOT_JUDGED && b.fights[0].why.contains("Roberta"), "{:?}", b.fights);
        // Without the disc's numbers, nothing is judged, and a note says why.
        let n = Numbers { missing: Some("no disc".into()), ..numbers() };
        let b = balance_world(91000, &level("name \"X\"\nstart at 0 0 0\nadd 1 character 700 0 at 0 0 30"), &n, &ls::NoAtlas);
        assert!(b.fights.is_empty() && b.notes.iter().any(|x| x.message.contains("weren't judged: no disc")), "{:?}", b.notes);
    }

    #[test]
    fn the_time_trial_hook() {
        assert_eq!(judge_trial(60, 75.0).0, TOO_STRONG);
        assert_eq!(judge_trial(600, 75.0).0, TOO_WEAK);
        assert_eq!(judge_trial(120, 75.0).0, FAIR);
        assert_eq!(judge_trial(90, 75.0).0, HARD);
        let mut n = numbers();
        n.trial_times.insert((91000, 3), 90.0);
        n.trial_why.insert((91000, 4), "not judged: the player bot got stuck on its way (no route)".into());
        let b = balance_world(91000, &level("name \"T\"\nstart at 0 0 0\ntrial 3 limit 60 at 0 0 9\ntrial 4 limit 60 at 0 0 30"), &n, &ls::NoAtlas);
        let f = b.findings.iter().find(|x| x.kind == "trial").expect("a trial warning");
        assert!(f.fix.contains("`limit` to 113"), "{}", f.fix);
        assert_eq!(b.findings.iter().filter(|x| x.kind == "trial").count(), 1);
        let t4 = b.trials.iter().find(|t| t.id == 4).expect("trial 4");
        assert_eq!((t4.verdict, t4.bot, t4.why.as_str()), (NOT_JUDGED, None, "not judged: the player bot got stuck on its way (no route)"));
    }

    #[test]
    fn a_boss_against_the_games_own_things_for_it() {
        // Fight 3 (the Black Knight): the game gives him sword 102 (A 20).
        let b = world("name \"B\"\nstart at 0 0 0\nadd 1 item 98 at 0 0 5\nboss 2 knight at 0 0 30");
        assert_eq!(b.fights[0].verdict, TOO_STRONG, "{:?}", b.fights);
        assert!(b.findings[0].message.contains("less than half the 20 of the item 102"), "{}", b.findings[0].message);
        let b = world("name \"B\"\nstart at 0 0 0\nadd 1 item 98 at 0 0 5\nboss 2 knight kit at 0 0 30");
        assert_eq!(b.fights[0].verdict, FAIR);
        assert!(b.findings.is_empty());
    }

    #[test]
    fn a_campaign_in_order_carries_the_things_on() {
        struct Two;
        impl Atlas for Two {
            fn level(&self, pack: u32) -> Option<String> {
                match pack {
                    91000 => Some(format!("{}\nname \"One\"\nstart at 0 0 0\nadd 1 item 102 at 0 0 5\nchest 2 757 1 money 60 at 0 0 9", le::HEADER)),
                    91001 => Some(format!("{}\nname \"Two\"\nstart at 0 0 0\nadd 1 character 700 1 at 0 0 30\nadd 2 item 150 at 0 0 4 price 100\nchest 3 757 1 money 50 at 0 0 9", le::HEADER)),
                    _ => None,
                }
            }
        }
        let c = Campaign { worlds: vec![91000, 91001], kit: true, ..Campaign::default() };
        let b = balance_campaign(&c, &numbers(), &Two, None).expect("balanced");
        // The sword found in the first world is his in the second.
        assert!(b.fights[0].kit.contains("item 102"), "{:?}", b.fights);
        assert_ne!(b.fights[0].verdict, TOO_STRONG);
        // The Juppie's 100 NP: 60 from the first world and 50 from the second's chest.
        assert_eq!(b.prices[0].when.as_deref(), Some("in world 91001 before its fights"));
        // The second world alone, in the campaign: its answers only.
        let e = level("name \"Two\"\nstart at 0 0 0\nadd 1 character 700 1 at 0 0 30");
        let b = balance_campaign(&c, &numbers(), &Two, Some((91001, &e))).expect("balanced");
        assert_eq!(b.worlds, vec![91001]);
        assert!(b.fights[0].kit.contains("item 102"));
    }
}
