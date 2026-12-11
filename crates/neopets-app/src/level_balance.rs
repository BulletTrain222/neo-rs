//! Fair fights and prices for the level tools (docs/EDITOR-ROADMAP.md part 77; the check is
//! `neopets_sim::level_balance`): the disc's numbers it needs (the item and monster tables, the hero's growth and
//! healing words, the design tables' carry limits, names and start grants, the regions' character records), read the
//! first time and kept for the process; `--level-balance`; the warnings `--level-check` and the MCP server's `check`
//! give; and the answers as JSON lines for `--json` and the MCP server's `balance`.

use crate::level_editor::path;
use crate::level_tools::{SolveAtlas, shown};
use neopets_data::monster::MonsterTable;
use neopets_sim::campaign::Campaign;
use neopets_sim::level_balance::{self as lb, Balance, BossKit, Foe, ItemNumbers, Numbers, Strike};
use neopets_sim::level_edit::{self as le, Edits, GameKind, Piece, Thing};
use neopets_sim::level_solve::Atlas as _;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// A line to standard output; a reader that stops early (`| head`) just ends the listing.
macro_rules! out {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($t)*);
    }};
}

/// The disc, open, with what was read from it once.
struct FromDisc {
    disc: neopets_data::Disc,
    index: neopets_data::archive::ArchiveIndex,
    table: MonsterTable,
    base: Numbers,
    /// Each region's character records read so far: record -> (monster type, variant, name).
    regions: BTreeMap<u32, BTreeMap<u32, (u16, u16, String)>>,
}

/// Read the first time the numbers are asked for (or why they couldn't be).
static DISC: Mutex<Option<Result<FromDisc, String>>> = Mutex::new(None);

impl FromDisc {
    fn open() -> Result<FromDisc, String> {
        use neopets_data::archive;
        let root = std::env::current_dir().map_err(|e| e.to_string())?;
        let iso = neopets_data::iso_path(&root, None)?;
        let mut disc = neopets_data::Disc::open(&iso)?;
        disc.verify_neopets()?;
        let index = archive::ArchiveIndex::from_disc(&mut disc)?;
        let boot = archive::verified_boot_program(&mut disc)?;
        let mut base = Numbers { growth: neopets_sim::save::Growth::from_words(&archive::boot_u32_table(&boot, neopets_data::item::HEALTH_TOR, 12)?), ..Numbers::default() };
        base.heal = archive::boot_u32_table(&boot, neopets_data::item::HEAL_A, 1)?.first().map(|&w| w as i32);
        let items = neopets_data::item::ItemTable::parse(&index.read(&mut disc, neopets_data::item::ITEM_CONFIG)?)?;
        let design = neopets_data::design::DesignTables::parse(&index.read(&mut disc, neopets_data::design::RESOURCE)?)?;
        // By the table's place, as the game looks items up (`ItemTable::get`).
        for (id, it) in items.items.iter().enumerate() {
            let id16 = id as u16;
            base.items.insert(id as u32, ItemNumbers { kind: it.kind, stats: it.stats, carry: design.carry_limit(id16).unwrap_or(0) });
            if let Some(name) = design.item_name(id16) {
                base.names.insert(id as u32, String::from_utf8_lossy(&name).trim().to_string());
            }
        }
        // The start indices' grants (SPEC-0049: the stages each sets, `play::START_STAGES`, and their items).
        use crate::play::START_STAGES;
        let grants = |k: usize| -> Vec<(u32, u32)> { START_STAGES[k.min(START_STAGES.len() - 1)].iter().flat_map(|&s| design.stage_items(s)).map(|(i, n)| (i as u32, n)).collect() };
        for k in 0..START_STAGES.len() {
            base.start_grants.insert(k as u32, grants(k));
        }
        // The game's own things for each boss fight: its start's grants (not the coins) and its own gear (as the
        // developer menu's boss start gives them, `Play::boss_setup`); the Cloud Beast's by its own entry.
        for f in 0..le::BOSS_FIGHTS.len() as u32 {
            let b = crate::play::quests::boss_start(f).or_else(|| le::boss_fought_here(f).then(|| crate::play::BOSSES.iter().find(|b| b.cloud).copied()).flatten());
            if let Some(b) = b {
                let mut kit: Vec<u32> = grants(b.start).into_iter().filter(|g| lb::coin(g.0, g.1).is_none()).map(|g| g.0).collect();
                kit.extend(b.items.iter().map(|&i| i as u32));
                base.boss_kits.insert(f, BossKit { roberta: b.roberta, items: kit });
            }
        }
        let table = MonsterTable::parse(&index.read(&mut disc, 530)?, &index.read(&mut disc, 531)?)?;
        Ok(FromDisc { disc, index, table, base, regions: BTreeMap::new() })
    }

    /// A region's character records (as the developer menu's spawner reads them, `dev_spawn`).
    fn records(&mut self, resource: u32) -> &BTreeMap<u32, (u16, u16, String)> {
        let (disc, index) = (&mut self.disc, &self.index);
        self.regions.entry(resource).or_insert_with(|| {
            let mut out = BTreeMap::new();
            let Ok(file) = index.read(disc, resource) else { return out };
            let Ok(chain) = neopets_data::resource::walk_chunks(&file, None) else { return out };
            let records = if chain.chunks.first().is_some_and(|f| f.kind == 31) {
                neopets_data::region::embedded_records(&file, &chain.chunks)
            } else if chain.chunks.iter().any(|c| c.kind == neopets_data::region::RECORDS) {
                Some(neopets_data::region::Region::of(&file, &chain.chunks).records)
            } else {
                None
            };
            for p in records.iter().flat_map(|r| &r.placements) {
                out.insert(p.ordinal as u32, (p.monster_type, p.variant, p.name.clone()));
            }
            out
        })
    }

    /// Character `ordinal` of region `region`, with its monster row and tuning (SPEC-0038 Layout 2).
    fn foe(&mut self, region: u32, ordinal: u32) -> Option<Foe> {
        let (ty, var, name) = self.records(region).get(&ordinal)?.clone();
        let row = self.table.row(ty, var)?;
        let t = self.table.tuning(ty, var);
        let name = if name.trim().is_empty() { format!("Unnamed, type {ty} variant {var}") } else { name.trim().to_string() };
        Some(Foe {
            name,
            class: row.class,
            hp: row.hit_points as u32,
            defence: row.defence,
            target_type: row.target_type as i32,
            approach: t.as_ref().map_or(0, |t| t.approach),
            weight: t.as_ref().map_or(0, |t| t.weight),
            recovery: t.as_ref().map_or((0.0, 0.0), |t| (t.attack_timer_min, t.attack_timer_max)),
            strikes: t
                .as_ref()
                .map(|t| {
                    t.slots
                        .iter()
                        .filter(|s| s.kind != 0xFFFF)
                        .map(|s| Strike { missile: s.kind == 1, trigger: (s.trigger_min, s.trigger_max), chance: s.chance, delay: (s.delay_min, s.delay_max), damage: s.damage, anger: s.flags & 0x40 != 0 })
                        .collect()
                })
                .unwrap_or_default(),
        })
    }
}

/// Whether a world has anything to judge: a character, a spawner, a boss, something for sale or a time trial.
pub(crate) fn judges(e: &Edits) -> bool {
    e.pieces.values().any(|p| match p {
        Piece::Added(a) => matches!(a.thing, Thing::Character { .. }) || a.sale.is_some(),
        Piece::Spawner(_) | Piece::Boss(_) => true,
        Piece::Game(g) => matches!(g.kind, GameKind::Trial { .. }),
        _ => false,
    })
}

/// The disc's numbers for these worlds (read the first time, then kept): `missing` says why when the disc can't be
/// read.
pub(crate) fn numbers(worlds: &[&Edits]) -> Numbers {
    let mut guard = DISC.lock().unwrap_or_else(|e| e.into_inner());
    let open = guard.get_or_insert_with(FromDisc::open);
    let d = match open {
        Ok(d) => d,
        Err(e) => return Numbers { missing: Some(format!("the disc couldn't be read ({e})")), ..Numbers::default() },
    };
    let mut n = d.base.clone();
    for e in worlds {
        for p in e.pieces.values() {
            let (region, ordinal) = match p {
                Piece::Added(a) => match a.thing {
                    Thing::Character { region, ordinal } => (region, ordinal),
                    _ => continue,
                },
                Piece::Spawner(s) => (s.region, s.ordinal),
                _ => continue,
            };
            if !n.foes.contains_key(&(region, ordinal)) {
                if let Some(f) = d.foe(region, ordinal) {
                    n.foes.insert((region, ordinal), f);
                }
            }
        }
    }
    n
}

/// The levels folder's campaign, when it holds world `pack`.
fn campaign_with(pack: u32) -> Option<Campaign> {
    let text = std::fs::read_to_string(crate::play::campaign::path()).ok()?;
    Some(Campaign::parse(&text).0).filter(|c| c.has_world(pack))
}

/// One world, as its level is given (the file's, or the editor's own not yet saved): in the campaign's order when the
/// levels folder's campaign holds it (the worlds before it counted), else on its own from a new game. Its time trials
/// aren't timed (`judge_world` with `bot` does that).
pub(crate) fn world(pack: u32, edits: &Edits, atlas: &SolveAtlas) -> Balance {
    judge_world(pack, edits, atlas, false)
}

/// `world`, and with `bot` the player bot (part 75) timed through each of its time trials first: a headless run of
/// the game for each (`bot_times`), so only for the world's own level file in the levels folder.
pub(crate) fn judge_world(pack: u32, edits: &Edits, atlas: &SolveAtlas, bot: bool) -> Balance {
    let times = if bot { bot_times(&[(pack, edits)]) } else { Times::default() };
    if let Some(c) = campaign_with(pack) {
        let others: Vec<Edits> = c.worlds.iter().chain(c.start.iter().map(|s| &s.0)).filter(|&&w| w != pack).filter_map(|&w| atlas.level(w)).map(|t| Edits::parse(&t).0).collect();
        let mut all: Vec<&Edits> = others.iter().collect();
        all.push(edits);
        let n = times.apply(numbers(&all));
        if let Ok(b) = lb::balance_campaign(&c, &n, atlas, Some((pack, edits))) {
            return b;
        }
    }
    lb::balance_world(pack, edits, &times.apply(numbers(&[edits])), atlas)
}

/// A campaign's worlds in its order, from its start; with `bot`, the player bot timed through their time trials.
pub(crate) fn campaign(c: &Campaign, atlas: &SolveAtlas, bot: bool) -> Result<Balance, String> {
    let worlds: Vec<(u32, Edits)> = c.worlds.iter().chain(c.start.iter().map(|s| &s.0)).filter_map(|&w| atlas.level(w).map(|t| (w, Edits::parse(&t).0))).collect();
    let n = numbers(&worlds.iter().map(|(_, e)| e).collect::<Vec<_>>());
    let n = if bot { bot_times(&worlds.iter().map(|(w, e)| (*w, e)).collect::<Vec<_>>()).apply(n) } else { n };
    lb::balance_campaign(c, &n, atlas, None)
}

/// The player bot's times through time trials and why it has none for the others, by (world, piece).
#[derive(Default)]
struct Times {
    times: BTreeMap<(u32, u32), f32>,
    why: BTreeMap<(u32, u32), String>,
}

impl Times {
    /// These times in the numbers handed to the check.
    fn apply(&self, mut n: Numbers) -> Numbers {
        n.trial_times.extend(self.times.iter().map(|(k, v)| (*k, *v)));
        n.trial_why.extend(self.why.iter().map(|(k, v)| (*k, v.clone())));
        n
    }
}

/// The player bot (part 75, `level_tools::playtest`) through each time trial of these worlds: for a trial with a
/// `finish` point, a run with the goals `reach X Y Z` at its gate, then at its finish (places, as the bot finds no
/// route to a game piece's own id), its time the game time between reaching the two (the bot walks the shortest way at
/// full speed). A trial without a finish (back to its own gate), or one the bot
/// didn't get through, gets why instead.
fn bot_times(worlds: &[(u32, &Edits)]) -> Times {
    let mut t = Times::default();
    for &(w, e) in worlds {
        for (&id, p) in &e.pieces {
            let Piece::Game(g) = p else { continue };
            let GameKind::Trial { finish, .. } = g.kind else { continue };
            let got = match finish.map(|f| (f, e.pieces.get(&f))) {
                None => Err("not judged: it ends back at its own gate, which the player bot can't time (give it a `finish POINT`)".to_string()),
                Some((f, None)) => Err(format!("not judged: its finish point {f} isn't in the world")),
                Some((f, Some(end))) => bot_time(w, g.place.at, f, end.place().at),
            };
            match got {
                Ok(s) => {
                    t.times.insert((w, id), s);
                }
                Err(why) => {
                    t.why.insert((w, id), why);
                }
            }
        }
    }
    t
}

/// The bot's seconds from a trial's gate (at `gate`) to its finish point `finish` (at `end`) in world `world`, or why
/// there are none.
fn bot_time(world: u32, gate: [f32; 3], finish: u32, end: [f32; 3]) -> Result<f32, String> {
    let mut goals: Vec<String> = Vec::new();
    for at in [gate, end] {
        goals.push("reach".into());
        goals.extend(at.iter().map(f32::to_string));
    }
    let lines = crate::level_tools::playtest(world, &goals, crate::level_tools::PLAYTEST_TICKS, &[], false);
    if let Some(e) = lines.iter().find_map(|l| l.get("error").and_then(Value::as_str)) {
        return Err(format!("not judged: the player bot couldn't run it ({e})"));
    }
    // Each goal's own line (`{"goal", "reached", "tick", "seconds"}`; the `did` and `stuck` lines name a goal too).
    let goal = |k: usize| lines.iter().filter(|l| l.get("goal").is_some() && l.get("reached").is_some()).nth(k).filter(|l| l.get("reached").and_then(Value::as_bool) == Some(true)).and_then(|l| l.get("seconds").and_then(Value::as_f64));
    let stuck = || lines.iter().find_map(|l| Some(format!("{}: {}", l.get("stuck")?.as_str()?, l.get("why").and_then(Value::as_str).unwrap_or("")))).unwrap_or_else(|| "it ran out of time".into());
    match (goal(0), goal(1)) {
        (Some(a), Some(b)) if b >= a => Ok((b - a) as f32),
        (Some(_), Some(_)) => Err(format!("not judged: the player bot reached finish point {finish} before the gate")),
        (None, _) => Err(format!("not judged: the player bot didn't get to its gate ({})", stuck())),
        (Some(_), None) => Err(format!("not judged: the player bot didn't get from its gate to finish point {finish} ({})", stuck())),
    }
}

/// The answers as JSON lines (for `--level-balance --json` and the MCP server's `balance`): first
/// `{"balance": [WORLDS], "start", "fights", "warnings"}`, then each fight `{"fight": KIND, "world", "id", "ids", "what",
/// "kit", "health", "heals", "seconds", "damage", "verdict", "why", "enemies": [...]}` (`foe_json`), each price `{"price": NP, "world", "id", "item",
/// "name", "when", "money"}`, each time trial `{"trial": ID, "world", "limit", "bot", "verdict", "why"}`, each warning
/// `{"finding": KIND, "world", "id", "message", "fix"}` and each note `{"note", "world", "id"}`.
pub(crate) fn json_lines(b: &Balance) -> Vec<Value> {
    let tenth = |x: f64| (x * 10.0).round() / 10.0;
    let mut out = vec![json!({"balance": b.worlds, "start": b.start, "fights": b.fights.len(), "warnings": b.findings.len()})];
    for f in &b.fights {
        out.push(json!({
            "fight": f.kind, "world": f.world, "id": f.id, "ids": f.ids, "what": f.what, "kit": f.kit, "health": f.health, "heals": f.heals,
            "seconds": f.seconds.map(tenth), "damage": f.damage.map(f64::round), "verdict": f.verdict, "why": f.why,
            "enemies": f.foes.iter().map(foe_json).collect::<Vec<_>>()
        }));
    }
    for p in &b.prices {
        out.push(json!({"price": p.price, "world": p.world, "id": p.id, "item": p.item, "name": p.name, "when": p.when, "money": p.money}));
    }
    for t in &b.trials {
        out.push(json!({"trial": t.id, "world": t.world, "limit": t.limit, "bot": t.bot, "verdict": t.verdict, "why": t.why}));
    }
    for f in &b.findings {
        out.push(json!({"finding": f.kind, "world": f.world, "id": f.id, "message": f.message, "fix": f.fix}));
    }
    for n in &b.notes {
        out.push(json!({"note": n.message, "world": n.world, "id": n.id}));
    }
    out
}

/// An enemy's numbers the check went by: `{"name", "class", "health", "defence", "weight", "approach", "recovery":
/// [MIN, MAX], "strikes": [{"damage", "chance", "cooldown": [MIN, MAX], "range": [MIN, MAX], "missile", "anger"}]}`
/// (ticks, 60 a second).
fn foe_json(f: &Foe) -> Value {
    let strikes: Vec<Value> = f
        .strikes
        .iter()
        .map(|s| json!({"damage": s.damage, "chance": s.chance, "cooldown": [s.delay.0, s.delay.1], "range": [s.trigger.0, s.trigger.1], "missile": s.missile, "anger": s.anger}))
        .collect();
    json!({"name": f.name, "class": f.class, "health": f.hp, "defence": f.defence, "weight": f.weight, "approach": f.approach, "recovery": [f.recovery.0, f.recovery.1], "strikes": strikes})
}

/// What `--level-balance` and the MCP server's `balance` judge: a world by number or file, or `campaign [FILE]`; with
/// `bot`, the player bot timed through its time trials (only a world's own level file in the levels folder: a file
/// elsewhere isn't what the bot would play). Err: (what went wrong, what to do).
pub(crate) fn answer(words: &[&str], atlas: &SolveAtlas, bot: bool) -> Result<Balance, (String, String)> {
    let usage = "--level-balance WORLD (a number), FILE, or campaign [FILE]; add --json for JSON lines, --no-bot to leave the time trials unjudged";
    let Some(&target) = words.first() else { return Err(("--level-balance needs a world".into(), usage.into())) };
    if target == "campaign" {
        let file = words.get(1).map_or_else(crate::play::campaign::path, std::path::PathBuf::from);
        let text = std::fs::read_to_string(&file).map_err(|e| (format!("{}: {e}", shown(&file)), "write the campaign first (docs/LEVEL-AI.md, A campaign), or name its file".to_string()))?;
        return campaign(&Campaign::parse(&text).0, atlas, bot).map_err(|e| (e, "check the campaign (--campaign-check)".into()));
    }
    let (file, pack) = match target.parse::<u32>() {
        Ok(n) => (path(n), n),
        Err(_) => {
            let f = std::path::PathBuf::from(target);
            let n = f.file_stem().and_then(|s| s.to_str()?.parse().ok()).unwrap_or(0);
            (f, n)
        }
    };
    let text = std::fs::read_to_string(&file).map_err(|e| (format!("{}: {e}", shown(&file)), "name one of the user's worlds (--level-catalog userworld) or a level file".to_string()))?;
    let own = std::fs::canonicalize(&file).ok().is_some_and(|f| std::fs::canonicalize(path(pack)).ok() == Some(f));
    Ok(judge_world(pack, &Edits::parse(&text).0, atlas, bot && own))
}

/// `--level-balance WORLD|FILE|campaign [FILE] [--json]` (part 77): the fights against what the hero has by then, the
/// prices against the NeoPoints there are by then, the time trials, and the warnings with their fixes. With `--json`
/// the answers are JSON lines (`json_lines`) and nothing else is on standard output. The player bot is run through
/// each time trial (part 75) unless `--no-bot`. The exit code is 1 when there are warnings, 2 when there was nothing
/// to judge.
pub(crate) fn command(rest: &[String]) -> i32 {
    let json = rest.iter().any(|a| a == "--json");
    let bot = !rest.iter().any(|a| a == "--no-bot");
    let words: Vec<&str> = rest.iter().map(String::as_str).filter(|a| *a != "--json" && *a != "--no-bot").collect();
    // The catalogue isn't needed (the numbers come from the disc here), so a levels folder with none isn't held up
    // building one.
    let b = match answer(&words, &SolveAtlas::of(None), bot) {
        Ok(b) => b,
        Err((error, fix)) => {
            if json {
                out!("{}", json!({"error": error, "fix": fix}));
            } else {
                eprintln!("{error} ({fix})");
            }
            return 2;
        }
    };
    if json {
        for v in json_lines(&b) {
            out!("{v}");
        }
    } else {
        for l in b.lines() {
            out!("{l}");
        }
    }
    i32::from(!b.findings.is_empty())
}
