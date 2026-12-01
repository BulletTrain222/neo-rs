//! The speedrun timer, a built-in mod (the Mods page; this build's own feature, the user's
//! request of 2026-12-01; not in the original game). A run starts with a new game and ends at
//! the credits. Loading a save ends it, except a game over's Continue, which reloads the
//! session's save and keeps the run (its clock and splits; a quest or boss done again after the
//! reload is not split twice). The clock counts the game's 60 Hz ticks while play runs (it
//! stops on the pause page, the item screens and other menus) and, with Cutscenes set to
//! Included (the default), the story scenes and the movies too; with Left out it stops while a
//! movie plays or a script holds the hero for a scene. A split is taken when a quest is done
//! (its done flag set) and when a boss is beaten, and the last at the credits. Each split's time
//! is compared with the best time for that split: green when faster (a new best, kept), red when
//! slower. The best times are kept in private/speedrun.txt. It is drawn in the top right of the
//! screen, with no background: the clock, the best whole run, and the latest splits with their
//! times, best times and differences.

use crate::mod_manager::Mods;
use crate::play::Play;
use bevy::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// The best-times file.
pub const BEST_FILE: &str = "private/speedrun.txt";
/// How many of the latest splits are shown under the clock.
pub const SHOWN: usize = 6;
/// The split taken at the credits.
pub const END: &str = "The end";

/// One split of a run: its name, the run time then, and the best time for that split before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Split {
    pub name: String,
    pub time: f64,
    pub best: Option<f64>,
}

impl Split {
    /// The difference from the best time (negative: faster), when there was one.
    pub fn delta(&self) -> Option<f64> {
        self.best.map(|b| self.time - b)
    }
}

/// The best times: each split's best run time, and the best whole run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Best {
    pub splits: BTreeMap<String, f64>,
    pub run: Option<f64>,
}

impl Best {
    /// The file's text: "run = seconds" and "split seconds = name" lines.
    pub fn parse(text: &str) -> Self {
        let mut b = Best::default();
        for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k == "run" {
                b.run = v.parse().ok().filter(|t: &f64| t.is_finite() && *t > 0.0);
            } else if let Some(t) = k.strip_prefix("split ").and_then(|t| t.trim().parse::<f64>().ok()).filter(|t| t.is_finite() && *t >= 0.0) {
                if !v.is_empty() {
                    b.splits.insert(v.to_string(), t);
                }
            }
        }
        b
    }

    pub fn text(&self) -> String {
        let mut t = String::from("# neo-rs speedrun timer: the best times (the timer writes this file).\n");
        if let Some(r) = self.run {
            t += &format!("run = {r:.3}\n");
        }
        for (name, s) in &self.splits {
            t += &format!("split {s:.3} = {name}\n");
        }
        t
    }

    pub fn load() -> Self {
        std::fs::read_to_string(BEST_FILE).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all("private");
        if let Err(e) = std::fs::write(BEST_FILE, self.text()) {
            eprintln!("speedrun: could not save {BEST_FILE}: {e}");
        }
    }
}

/// A run in progress (or finished, shown until the next one).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    /// The clock in seconds.
    pub elapsed: f64,
    pub splits: Vec<Split>,
    pub finished: bool,
    /// The quests (by title) already split or done at the start.
    quests: BTreeSet<String>,
    /// The bosses (by world and name) seen standing since their last split: a boss splits when
    /// one of these is beaten, so one met again (the Juppie Monster's second fight, in the same
    /// world) splits again, and one that loads already beaten never does.
    standing: BTreeSet<(u32, String)>,
    /// How many times each boss name has split this run (a repeat is numbered).
    beaten: BTreeMap<String, u32>,
}

impl Run {
    /// A new run; `done` are the quests already done (not split).
    pub fn new(done: impl IntoIterator<Item = String>) -> Self {
        Run { quests: done.into_iter().collect(), ..Default::default() }
    }

    /// Take a split: compared with the best time for its name, which it replaces when faster
    /// (true: the best times changed).
    pub fn split(&mut self, name: String, best: &mut Best) -> bool {
        let before = best.splits.get(&name).copied();
        let faster = before.is_none_or(|b| self.elapsed < b);
        if faster {
            best.splits.insert(name.clone(), self.elapsed);
        }
        self.splits.push(Split { name, time: self.elapsed, best: before });
        faster
    }

    /// A quest now done (every stage's done flag set), split once.
    pub fn quest_done(&mut self, title: &str, best: &mut Best) -> bool {
        if self.finished || !self.quests.insert(title.to_string()) {
            return false;
        }
        self.split(title.to_string(), best)
    }

    /// A boss in world `pack` seen this frame, standing or `beaten`: the split when one seen
    /// standing is beaten, named "Juppie Monster 2" from its second fight on (each fight keeps
    /// its own best time).
    pub fn boss_seen(&mut self, pack: u32, name: &str, beaten: bool, best: &mut Best) -> bool {
        let key = (pack, name.to_string());
        if !beaten {
            self.standing.insert(key);
            return false;
        }
        if self.finished || !self.standing.remove(&key) {
            return false;
        }
        let n = self.beaten.entry(name.to_string()).or_insert(0);
        *n += 1;
        let label = if *n > 1 { format!("{name} {n}") } else { name.to_string() };
        self.split(label, best)
    }

    /// The credits: the last split, and the whole run against the best run.
    pub fn finish(&mut self, best: &mut Best) -> bool {
        if self.finished {
            return false;
        }
        let mut changed = self.split(END.to_string(), best);
        self.finished = true;
        if best.run.is_none_or(|b| self.elapsed < b) {
            best.run = Some(self.elapsed);
            changed = true;
        }
        changed
    }
}

/// A clock reading: m:ss.cc, or h:mm:ss.cc from an hour.
pub fn clock(t: f64) -> String {
    let cs = (t.max(0.0) * 100.0).floor() as u64;
    let (h, m, s, c) = (cs / 360_000, cs / 6000 % 60, cs / 100 % 60, cs % 100);
    if h > 0 { format!("{h}:{m:02}:{s:02}.{c:02}") } else { format!("{m}:{s:02}.{c:02}") }
}

/// A difference: a sign, then seconds (or m:ss from a minute) to tenths.
pub fn delta(d: f64) -> String {
    let sign = if d < 0.0 { '-' } else { '+' };
    let a = d.abs();
    if a >= 60.0 {
        let ds = (a * 10.0).floor() as u64;
        format!("{sign}{}:{:02}.{}", ds / 600, ds / 10 % 60, ds % 10)
    } else {
        format!("{sign}{:.1}", (a * 10.0).floor() / 10.0)
    }
}

/// The timer's state across frames.
#[derive(Resource, Default)]
pub struct Speedrun {
    pub run: Option<Run>,
    pub best: Best,
    loaded: bool,
    /// The game ticks seen last frame (a smaller value means a new game state).
    last_ticks: u64,
    /// The game the run belongs to has started (play shown at least once).
    armed: bool,
    /// The quests, read when the run starts: each title with the done flags of its stage rows
    /// (the quest table has a row per stage, all with the quest's title).
    quests: Vec<(String, Vec<i32>)>,
}

impl Speedrun {
    /// The quests the run splits on: (title, its stages' done flags).
    pub fn quest_rows(&self) -> &[(String, Vec<i32>)] {
        &self.quests
    }
}

/// The quest rows grouped by title, in the order their titles first appear: (title, the done
/// flags of its rows). A row with no title is a quest of its own, named by its flag.
pub fn group_quests(rows: impl IntoIterator<Item = (i32, String)>) -> Vec<(String, Vec<i32>)> {
    let mut out: Vec<(String, Vec<i32>)> = Vec::new();
    for (flag, title) in rows {
        let name = if title.is_empty() { format!("Quest {flag}") } else { title };
        match out.iter_mut().find(|q| q.0 == name) {
            Some(q) => q.1.push(flag),
            None => out.push((name, vec![flag])),
        }
    }
    out
}

/// A quest is done when every stage row's done flag is set.
fn quest_finished(p: &Play, flags: &[i32]) -> bool {
    !flags.is_empty() && flags.iter().all(|&f| p.state.flag(f as u16))
}

/// Whether the hero is in a story scene: a script holds it, a camera track plays, or the
/// letterbox bars are up.
fn in_scene(p: &Play) -> bool {
    p.held || p.cut.is_some() || p.bars.progress > 0.0
}

/// One frame: the run's start (a new game, once play shows), the clock, the splits and the end.
pub fn step(time: Res<Time>, mut mods: ResMut<Mods>, state: Option<Res<crate::PlayState>>, movies: Option<Res<crate::movie_view::Movies>>, mut sr: ResMut<Speedrun>) {
    if !sr.loaded {
        sr.loaded = true;
        sr.best = Best::load();
    }
    // The Mods page's Best times, pressed twice: forget them.
    if mods.clear_best {
        mods.clear_best = false;
        sr.best = Best::default();
        sr.best.save();
    }
    let Some(state) = state else { return };
    let movie = movies.as_ref().is_some_and(|m| m.playing());
    if advance(&mut sr, &state.play, mods.speedrun_on(), mods.speedrun_cutscenes, movie, time.delta_secs_f64(), state.play.spawned) {
        sr.best.save();
    }
}

/// One frame of the timer for game state `p`: `on` the mod, `include` its Cutscenes, `movie` a
/// movie playing and `dt` the frame's real seconds (a movie's time), `playing` play shown (a new
/// game's run starts then). Returns whether the best times changed (the caller keeps them).
pub fn advance(sr: &mut Speedrun, p: &Play, on: bool, include: bool, movie: bool, dt: f64, playing: bool) -> bool {
    let ticks = p.ticks;
    // A new game state (a new game or a load) replaced the old one: the old run ends, unless it
    // is a game over's Continue of the same game (its clock and splits go on).
    if ticks < sr.last_ticks && !p.speedrun_continued {
        sr.run = None;
        sr.armed = false;
    }
    let ticked = ticks.saturating_sub(sr.last_ticks);
    sr.last_ticks = ticks;
    if !on {
        return false;
    }
    // A loaded save makes no run; a new game's run starts on the first frame of play, with the
    // quest rows read then.
    if !p.speedrun_eligible {
        if sr.run.as_ref().is_some_and(|r| !r.finished) {
            sr.run = None;
        }
        return false;
    }
    if playing && !sr.armed {
        sr.armed = true;
        sr.quests = group_quests(p.map_tables().0.iter().filter(|q| q.done >= 0).map(|q| (q.done, String::from_utf8_lossy(&q.title).trim().to_string())));
        let done: Vec<String> = sr.quests.iter().filter(|q| quest_finished(p, &q.1)).map(|q| q.0.clone()).collect();
        sr.run = Some(Run::new(done));
    }
    let scene = in_scene(p);
    let Speedrun { run, best, quests, .. } = sr;
    let Some(run) = run.as_mut().filter(|r| !r.finished) else { return false };
    if movie {
        if include {
            run.elapsed += dt;
        }
    } else if include || !scene {
        run.elapsed += ticked as f64 / 60.0;
    }
    let mut changed = false;
    for (title, _) in quests.iter().filter(|q| quest_finished(p, &q.1)) {
        changed |= run.quest_done(title, best);
    }
    for c in p.characters.iter().filter(|c| !c.name.is_empty()) {
        if let Some(beaten) = Play::boss_beaten(c) {
            changed |= run.boss_seen(c.pack, &c.name, beaten, best);
        }
    }
    if p.state.flag(368) {
        changed |= run.finish(best);
    }
    changed
}

/// The overlay's root and its text rows.
#[derive(Component)]
pub struct TimerRoot;
#[derive(Component)]
pub struct TimerLine(usize);

/// The colours: the clock, a split's name and time, faster (green) and slower (red), and the
/// one-pixel shadow that keeps the text readable with no background.
const WHITE: Color = Color::srgba(1.0, 1.0, 1.0, 0.95);
const NAME: Color = Color::srgba(0.85, 0.87, 0.9, 0.9);
const GREEN: Color = Color::srgb(0.3, 0.9, 0.4);
const RED: Color = Color::srgb(0.95, 0.3, 0.3);
const SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.75);
/// The column header, dimmer than the splits.
const HEAD: Color = Color::srgba(0.75, 0.77, 0.8, 0.7);

/// Draw the timer in the top right: the clock, the best run, then the latest splits (name,
/// time, best time and the difference from it, green or red).
pub fn draw(mut commands: Commands, mods: Res<Mods>, sr: Res<Speedrun>, roots: Query<Entity, With<TimerRoot>>, mut lines: Query<(&TimerLine, &mut Text, &mut TextColor, &mut Visibility)>) {
    let show = mods.speedrun_on() && sr.run.is_some();
    if !show {
        for e in &roots {
            commands.entity(e).despawn();
        }
        return;
    }
    if roots.is_empty() {
        spawn(&mut commands);
        return;
    }
    let Some(run) = sr.run.as_ref() else { return };
    // Line 0 the clock (white; green or red once finished, against the best run before it),
    // line 1 the best whole run, then a column header and up to SHOWN splits, newest last:
    // green when faster than their best, red when slower, grey the first time. Each line has
    // a shadow copy (odd indices).
    let start = run.splits.len().saturating_sub(SHOWN);
    let tint = |s: &Split| match s.delta() {
        Some(d) if d < 0.0 => GREEN,
        Some(_) => RED,
        None => NAME,
    };
    // A finished run's clock takes its last split's colour (the end against the best run).
    let clock_colour = run.splits.last().filter(|s| run.finished && s.best.is_some()).map_or(WHITE, tint);
    let best_run = format!("Best run {:>11}", sr.best.run.map_or("-".to_string(), clock));
    let mut rows: Vec<(String, Color)> = vec![(clock(run.elapsed), clock_colour), (best_run, NAME)];
    if start < run.splits.len() {
        rows.push((columns("Split", "Time", "Best", "+/-"), HEAD));
    }
    for s in &run.splits[start..] {
        // The best time it was compared with, and the difference ("-" with no best time yet).
        let (b, d) = (s.best.map_or("-".to_string(), clock), s.delta().map_or("-".to_string(), delta));
        rows.push((columns(&short(&s.name), &clock(s.time), &b, &d), tint(s)));
    }
    for (line, mut text, mut colour, mut vis) in &mut lines {
        let (k, shadow) = (line.0 / 2, line.0 % 2 == 1);
        match rows.get(k) {
            Some((t, c)) => {
                if text.0 != *t {
                    text.0 = t.clone();
                }
                let want = if shadow { SHADOW } else { *c };
                if colour.0 != want {
                    colour.0 = want;
                }
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

/// A split line in fixed columns (the font is monospaced): the name, the time, the best time,
/// the difference.
fn columns(name: &str, time: &str, best: &str, diff: &str) -> String {
    format!("{name:<24}{time:>11}{best:>11}{diff:>8}")
}

/// A split name cut to fit the column.
fn short(name: &str) -> String {
    const MAX: usize = 24;
    if name.chars().count() > MAX { format!("{}...", name.chars().take(MAX - 3).collect::<String>()) } else { name.to_string() }
}

fn spawn(commands: &mut Commands) {
    let root = commands
        .spawn((
            Node { position_type: PositionType::Absolute, top: Val::Px(12.0), right: Val::Px(16.0), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, ..default() },
            GlobalZIndex(40),
            TimerRoot,
        ))
        .id();
    // The clock, the best run, the column header and SHOWN splits.
    for k in 0..SHOWN + 3 {
        let size = if k == 0 { 30.0 } else { 16.0 };
        // Each row: a shadow one pixel down and right, and the text over it.
        let row = commands.spawn(Node { margin: UiRect::bottom(Val::Px(if k < 2 { 4.0 } else { 1.0 })), ..default() }).id();
        let shadow = commands
            .spawn((Text::new(""), TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }, TextColor(SHADOW), Node { position_type: PositionType::Absolute, left: Val::Px(1.5), top: Val::Px(1.5), ..default() }, TimerLine(2 * k + 1), Visibility::Hidden))
            .id();
        let text = commands.spawn((Text::new(""), TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }, TextColor(WHITE), TimerLine(2 * k), Visibility::Hidden)).id();
        commands.entity(row).add_children(&[shadow, text]);
        commands.entity(root).add_child(row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_compare_with_the_best_times() {
        let mut best = Best::default();
        let mut run = Run::new(["Old".to_string()]);
        run.elapsed = 100.0;
        // An already-done quest makes no split; a new one does, and is the first best.
        assert!(!run.quest_done("Old", &mut best));
        assert!(run.quest_done("Meet the King", &mut best));
        assert_eq!(run.splits[0].delta(), None);
        assert!(!run.quest_done("Meet the King", &mut best), "once per run");
        run.elapsed = 300.0;
        assert!(!run.boss_seen(989, "Black Knight", false, &mut best), "standing");
        assert!(run.boss_seen(989, "Black Knight", true, &mut best));
        assert!(!run.boss_seen(989, "Black Knight", true, &mut best), "once while beaten");
        // A boss that loads already beaten makes no split.
        assert!(!run.boss_seen(800, "Ixi Chieftain", true, &mut best));
        // Met again standing and beaten again: a second fight, numbered.
        run.boss_seen(989, "Black Knight", false, &mut best);
        run.elapsed = 400.0;
        assert!(run.boss_seen(989, "Black Knight", true, &mut best));
        assert_eq!(run.splits.last().map(|s| s.name.as_str()), Some("Black Knight 2"));
        run.elapsed = 900.0;
        assert!(run.finish(&mut best));
        assert_eq!(best.run, Some(900.0));
        // A second run: faster on the quest (green, a new best), slower on the boss (red).
        let mut two = Run::new(Vec::<String>::new());
        two.elapsed = 90.0;
        assert!(two.quest_done("Meet the King", &mut best));
        assert_eq!(two.splits[0].delta(), Some(-10.0));
        two.elapsed = 320.0;
        two.boss_seen(989, "Black Knight", false, &mut best);
        assert!(!two.boss_seen(989, "Black Knight", true, &mut best));
        assert_eq!(two.splits[1].delta(), Some(20.0));
        assert_eq!(best.splits["Meet the King"], 90.0);
        assert_eq!(best.splits["Black Knight"], 300.0);
        // The file keeps them.
        assert_eq!(Best::parse(&best.text()), best);
    }

    #[test]
    fn quest_rows_group_by_title() {
        let g = group_quests([(108, "Herding Whinnies".to_string()), (109, "Herding Whinnies".to_string()), (111, "Talk to Mum".to_string()), (110, "Herding Whinnies".to_string()), (5, String::new())]);
        assert_eq!(g, [("Herding Whinnies".to_string(), vec![108, 109, 110]), ("Talk to Mum".to_string(), vec![111]), ("Quest 5".to_string(), vec![5])]);
    }

    #[test]
    fn clock_and_delta_text() {
        assert_eq!(clock(83.456), "1:23.45");
        assert_eq!(clock(3723.0), "1:02:03.00");
        assert_eq!(delta(-1.26), "-1.2");
        assert_eq!(delta(75.5), "+1:15.5");
        assert_eq!(short("A quest title far too long to show whole"), "A quest title far too...");
        // Every split line and the header are the same width, so the columns line up.
        let head = columns("Split", "Time", "Best", "+/-");
        let line = columns(&short("A quest title far too long to show whole"), &clock(3723.0), &clock(83.456), &delta(-75.5));
        assert_eq!((head.len(), line.len()), (54, 54));
        assert_eq!(columns("Talk to Mum", "0:02.51", "0:01.50", "+1.0"), "Talk to Mum                 0:02.51    0:01.50    +1.0");
    }
}
