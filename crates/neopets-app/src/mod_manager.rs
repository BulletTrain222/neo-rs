//! The mod manager (this build's own feature, the user's request of 2026-11-29; not in the
//! original game). A mod is a folder in `mods/` beside the game with a `mod.txt` saying what it
//! is (mods/README.md). The Mods page (Options) lists the mods found there, switches each on or
//! off and sets their load order (a later mod wins where two change the same thing), and holds
//! the built-in mods that come with the game (the input display). The choices are kept in
//! private/mods.txt; `--no-mods` starts with every mod off for that run and keeps the choices.
//!
//! Mods hold files only: no code from a mod is run. Nothing from the disc may go in a mod; the
//! game's own content always comes from the player's ISO.
use bevy::prelude::*;
use std::path::{Path, PathBuf};

/// The mods folder, beside the game (the game's folder is the working directory).
pub const MODS_DIR: &str = "mods";
/// The player's choices: the built-in mods' settings and the mods in load order.
pub const MODS_FILE: &str = "private/mods.txt";
/// The file that makes a folder a mod.
pub const MANIFEST: &str = "mod.txt";
/// The largest mod.txt read.
const MANIFEST_LIMIT: u64 = 64 * 1024;
/// What a mod may say it adds that this version loads (none yet).
pub const SUPPORTED: [&str; 0] = [];

/// The input display's corners, sizes (name, scale) and button pictures.
pub const CORNERS: [&str; 4] = ["Bottom left", "Bottom right", "Top left", "Top right"];
pub const SIZES: [(&str, f32); 3] = [("Small", 0.75), ("Medium", 1.0), ("Large", 1.35)];
pub const STYLES: [&str; 2] = ["Xbox", "PlayStation"];
/// Play as's choices (play/play_as.rs): Tor himself, then the stand-ins, as private/mods.txt names them.
pub const PLAY_AS: [(&str, &str); 9] = [
    ("Tor", "tor"),
    ("Lucy", "lucy"),
    ("Papa Hubert", "hubert"),
    ("King Skarl", "skarl"),
    ("Black Knight", "knight"),
    ("Darkest Faerie", "darkest"),
    ("Vanity", "vanity"),
    ("Spite", "spite"),
    ("Malice", "malice"),
];
/// Roberta's Play as row shows her own name for choice 0; the others are `PLAY_AS`'s.
pub const ROBERTA_HERSELF: (&str, &str) = ("Roberta", "roberta");

/// Play as's choice `k` for hero `hero` (0 Tor, 1 Roberta): the Mods page's name and private/mods.txt's word.
pub fn play_as_choice(hero: usize, k: usize) -> (&'static str, &'static str) {
    if hero == 1 && k == 0 { ROBERTA_HERSELF } else { PLAY_AS.get(k).copied().unwrap_or(PLAY_AS[0]) }
}

/// Play as's sword and shield size (play/play_as.rs): the Mods page's name, private/mods.txt's word, and the size
/// (0: Fit, sized to the stand-in by its skeleton against Tor's; else that share of the items' own size).
pub const ITEM_SIZES: [(&str, &str, f32); 12] = [
    ("Fit", "fit", 0.0),
    ("50%", "50", 0.5),
    ("60%", "60", 0.6),
    ("70%", "70", 0.7),
    ("80%", "80", 0.8),
    ("90%", "90", 0.9),
    ("100%", "100", 1.0),
    ("110%", "110", 1.1),
    ("120%", "120", 1.2),
    ("130%", "130", 1.3),
    ("140%", "140", 1.4),
    ("150%", "150", 1.5),
];

/// What a mod's mod.txt says.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    /// The mod changes how the game plays ("type = gameplay"); else it only changes the look or
    /// sound ("cosmetic", the default). Achievements and the leaderboard will count a run with a
    /// gameplay mod on as modded.
    pub gameplay: bool,
    /// What it adds ("adds = texture, music").
    pub adds: Vec<String>,
}

/// Read a mod.txt: "key = value" lines, '#' starts a comment line. The name is required.
/// Returns the manifest (None when it cannot be used) and the problems found.
pub fn parse_manifest(text: &str) -> (Option<Manifest>, Vec<String>) {
    let mut m = Manifest::default();
    let mut problems = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            problems.push(format!("A line without \"=\": {}", short(line, 40)));
            continue;
        };
        let v = v.trim().to_string();
        match k.trim().to_ascii_lowercase().as_str() {
            "name" => m.name = v,
            "version" => m.version = v,
            "author" => m.author = v,
            "description" => m.description = v,
            "type" => match v.to_ascii_lowercase().as_str() {
                "gameplay" => m.gameplay = true,
                "cosmetic" => m.gameplay = false,
                _ => problems.push(format!("Unknown type \"{}\" (cosmetic or gameplay)", short(&v, 20))),
            },
            "adds" => m.adds = v.split(',').map(|a| a.trim().to_ascii_lowercase()).filter(|a| !a.is_empty()).collect(),
            other => problems.push(format!("Unknown key \"{}\"", short(other, 20))),
        }
    }
    if m.name.is_empty() {
        problems.insert(0, "No name (a \"name = ...\" line)".into());
        return (None, problems);
    }
    for a in &m.adds {
        if !SUPPORTED.contains(&a.as_str()) {
            problems.push(format!("Adds \"{}\", which this version cannot load yet", short(a, 20)));
        }
    }
    (Some(m), problems)
}

fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n).collect::<String>() + "..."
    }
}

/// A mod folder found in the mods folder, in load order.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    pub folder: String,
    pub on: bool,
    pub manifest: Option<Manifest>,
    pub problems: Vec<String>,
}

/// The mods: the built-in ones' settings and the installed ones in load order.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Mods {
    pub input_display: bool,
    pub input_corner: usize,
    pub input_size: usize,
    pub input_style: usize,
    /// The speedrun timer (speedrun.rs): on or off, and whether its clock counts the story
    /// scenes and movies (on by default, the user's choice).
    pub speedrun: bool,
    pub speedrun_cutscenes: bool,
    /// Extra save slots (user reports 213 and 336): the load and save screens show 8 slots
    /// instead of the original's 4, and 4 more each time all of them are in use (no limit).
    pub extra_saves: bool,
    /// Readable signs (sign_text.rs; the user's idea of 2026-12-03): the signposts' boards show
    /// the words their Examine prompt gives instead of the disc's made-up script.
    pub readable_signs: bool,
    /// Whinny riding (the user's request of 2026-12-07): Square by a Whinny gets on it (play.rs
    /// `ride_offer`).
    pub whinny_riding: bool,
    /// Whinny races (the user's request of 2026-12-09): a door beside Meridell's spin wheel leads to
    /// a racetrack where six Whinnies race and the player bets Neopoints (play/race.rs).
    pub whinny_races: bool,
    /// Stacked health bars (the user's request in report 399): every monster's health bar stacks, up to three, as the
    /// Faerie Sisters' always do (play.rs `bar_stack`).
    pub stacked_bars: bool,
    /// Strafe lock-on (the user's request of 2026-12-15; neopets-sim lock_on.rs, play.rs `lock_on_step`,
    /// lock_arrow.rs): holding L2 locks onto the enemy nearest the view's centre, with an arrow over it.
    pub lock_on: bool,
    /// Play as (play/play_as.rs): who Tor is drawn as, an index into `PLAY_AS` (0: Tor himself).
    pub play_as: usize,
    /// Play as for Roberta: who she is drawn as, an index into `PLAY_AS` (0: Roberta herself).
    pub play_as_roberta: usize,
    /// Play as's sword and shield size, an index into `ITEM_SIZES` (0: Fit).
    pub play_as_size: usize,
    /// The Best times row was pressed once: a second press clears them (not saved).
    pub clear_armed: bool,
    /// A request to clear the best times, taken by the timer.
    pub clear_best: bool,
    pub installed: Vec<Installed>,
    /// Started with `--no-mods`: every mod is off this run (the choices are kept).
    pub safe: bool,
}

impl Default for Mods {
    fn default() -> Self {
        Self { input_display: false, input_corner: 0, input_size: 1, input_style: 0, speedrun: false, speedrun_cutscenes: true, extra_saves: false, readable_signs: false, whinny_riding: false, whinny_races: false, stacked_bars: false, lock_on: false, play_as: 0, play_as_roberta: 0, play_as_size: 0, clear_armed: false, clear_best: false, installed: Vec::new(), safe: false }
    }
}

impl Mods {
    /// Read private/mods.txt's text. The installed list keeps only the folders and their on/off
    /// choices; `scan` fills in what each folder holds.
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            let index = |n: usize, now: usize| v.parse::<usize>().ok().filter(|&i| i < n).unwrap_or(now);
            match k.trim() {
                "input display" => s.input_display = v == "on",
                "input display corner" => s.input_corner = index(CORNERS.len(), s.input_corner),
                "input display size" => s.input_size = index(SIZES.len(), s.input_size),
                "input display buttons" => s.input_style = index(STYLES.len(), s.input_style),
                "speedrun timer" => s.speedrun = v == "on",
                "speedrun cutscenes" => s.speedrun_cutscenes = v != "off",
                "extra save slots" => s.extra_saves = v == "on",
                "readable signs" => s.readable_signs = v == "on",
                "whinny riding" => s.whinny_riding = v == "on",
                "whinny races" => s.whinny_races = v == "on",
                "stacked health bars" => s.stacked_bars = v == "on",
                "strafe lock-on" => s.lock_on = v == "on",
                "play as" => s.play_as = PLAY_AS.iter().position(|c| c.1 == v).unwrap_or(0),
                "play as roberta" => s.play_as_roberta = PLAY_AS.iter().position(|c| c.1 == v).unwrap_or(0),
                "play as item size" => s.play_as_size = ITEM_SIZES.iter().position(|c| c.1 == v).unwrap_or(0),
                k @ ("mod on" | "mod off") if !v.is_empty() && !s.installed.iter().any(|m| m.folder == v) => {
                    s.installed.push(Installed { folder: v.to_string(), on: k == "mod on", manifest: None, problems: Vec::new() });
                }
                _ => {}
            }
        }
        s
    }

    /// private/mods.txt's text.
    pub fn text(&self) -> String {
        let mut t = String::from("# neo-rs mods (the Mods page writes this file).\n# The built-in mods' settings, then each mod folder in load order: a later mod wins.\n");
        t += &format!("input display = {}\n", if self.input_display { "on" } else { "off" });
        t += &format!("input display corner = {}\n", self.input_corner);
        t += &format!("input display size = {}\n", self.input_size);
        t += &format!("input display buttons = {}\n", self.input_style);
        t += &format!("speedrun timer = {}\n", if self.speedrun { "on" } else { "off" });
        t += &format!("speedrun cutscenes = {}\n", if self.speedrun_cutscenes { "on" } else { "off" });
        t += &format!("extra save slots = {}\n", if self.extra_saves { "on" } else { "off" });
        t += &format!("readable signs = {}\n", if self.readable_signs { "on" } else { "off" });
        t += &format!("whinny riding = {}\n", if self.whinny_riding { "on" } else { "off" });
        t += &format!("whinny races = {}\n", if self.whinny_races { "on" } else { "off" });
        t += &format!("stacked health bars = {}\n", if self.stacked_bars { "on" } else { "off" });
        t += &format!("strafe lock-on = {}\n", if self.lock_on { "on" } else { "off" });
        t += &format!("play as = {}\n", PLAY_AS.get(self.play_as).map_or("tor", |c| c.1));
        t += &format!("play as roberta = {}\n", play_as_choice(1, self.play_as_roberta).1);
        t += &format!("play as item size = {}\n", ITEM_SIZES.get(self.play_as_size).map_or("fit", |c| c.1));
        for m in &self.installed {
            t += &format!("mod {} = {}\n", if m.on { "on" } else { "off" }, m.folder);
        }
        t
    }

    /// The saved choices and the mods folder as it is now; `safe` for `--no-mods`.
    pub fn load(safe: bool) -> Self {
        let mut s = std::fs::read_to_string(MODS_FILE).map(|t| Self::parse(&t)).unwrap_or_default();
        s.safe = safe;
        // NEOPETS_EXTRA_SAVES=1 (diagnostic): Extra save slots on for this run (not saved unless
        // the Mods page is changed).
        s.extra_saves |= crate::envs::var_os("NEOPETS_EXTRA_SAVES").is_some();
        // NEOPETS_READABLE_SIGNS=1 (diagnostic): Readable signs on for this run, the same way.
        s.readable_signs |= crate::envs::var_os("NEOPETS_READABLE_SIGNS").is_some();
        // NEOPETS_WHINNY_RIDING=1 (diagnostic): Whinny riding on for this run, the same way.
        s.whinny_riding |= crate::envs::var_os("NEOPETS_WHINNY_RIDING").is_some();
        // NEOPETS_WHINNY_RACES=1 (diagnostic): Whinny races on for this run, the same way.
        s.whinny_races |= crate::envs::var_os("NEOPETS_WHINNY_RACES").is_some();
        // NEOPETS_STACKED_BARS=1 (diagnostic): Stacked health bars on for this run, the same way.
        s.stacked_bars |= crate::envs::var_os("NEOPETS_STACKED_BARS").is_some();
        // NEOPETS_LOCK_ON=1 (diagnostic): Strafe lock-on on for this run, the same way.
        s.lock_on |= crate::envs::var_os("NEOPETS_LOCK_ON").is_some();
        // NEOPETS_PLAY_AS=lucy or hubert (diagnostic): Play as for this run, the same way.
        if let Some(k) = crate::envs::var("NEOPETS_PLAY_AS").ok().and_then(|v| PLAY_AS.iter().position(|c| c.1 == v.trim())) {
            s.play_as = k;
        }
        // NEOPETS_PLAY_AS_ROBERTA=lucy, knight and so on (diagnostic): Play as for Roberta for this run, the same way.
        if let Some(k) = crate::envs::var("NEOPETS_PLAY_AS_ROBERTA").ok().and_then(|v| PLAY_AS.iter().position(|c| c.1 == v.trim())) {
            s.play_as_roberta = k;
        }
        // NEOPETS_PLAY_AS_SIZE=fit or 50 to 150 (diagnostic): Play as's sword and shield size for this run.
        if let Some(k) = crate::envs::var("NEOPETS_PLAY_AS_SIZE").ok().and_then(|v| ITEM_SIZES.iter().position(|c| c.1 == v.trim())) {
            s.play_as_size = k;
        }
        s.scan(Path::new(MODS_DIR));
        s
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all("private");
        if let Err(e) = std::fs::write(MODS_FILE, self.text()) {
            eprintln!("mods: could not save {MODS_FILE}: {e}");
        }
    }

    /// Look in the mods folder: the folders already listed keep their place and choice, new ones
    /// are added at the end (off, in name order), and folders that are gone leave the list.
    pub fn scan(&mut self, dir: &Path) {
        let mut folders: Vec<String> = std::fs::read_dir(dir)
            .map(|rd| {
                rd.flatten()
                    // Real folders only (no links), and not hidden ones.
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                    .filter_map(|e| e.file_name().into_string().ok())
                    .filter(|n| !n.starts_with('.'))
                    .collect()
            })
            .unwrap_or_default();
        folders.sort_by_key(|n| n.to_lowercase());
        let mut list: Vec<Installed> = self.installed.iter().filter(|m| folders.contains(&m.folder)).cloned().collect();
        for f in folders {
            if !list.iter().any(|m| m.folder == f) {
                list.push(Installed { folder: f, on: false, manifest: None, problems: Vec::new() });
            }
        }
        for m in &mut list {
            let (manifest, problems) = read_manifest(&dir.join(&m.folder));
            m.manifest = manifest;
            m.problems = problems;
            // A mod that cannot be read cannot be on.
            if m.manifest.is_none() {
                m.on = false;
            }
        }
        self.installed = list;
    }

    /// Change built-in setting `which` (0 the input display, 1 its corner, 2 its size, 3 its
    /// buttons, 4 the speedrun timer, 5 its cutscenes, 6 its best times: a first press arms the
    /// clear, a second clears; 7 the extra save slots; 8 readable signs; 9 Whinny riding; 10 Whinny
    /// races; 11 stacked health bars; 12 Play as for Tor; 13 for Roberta; 14 its held item size; 15
    /// strafe lock-on) by
    /// `delta`, wrapping.
    pub fn change_built_in(&mut self, which: usize, delta: i32) {
        let step = |i: usize, n: usize| (i as i32 + delta).rem_euclid(n as i32) as usize;
        if which != 6 {
            self.clear_armed = false;
        }
        match which {
            0 => self.input_display = !self.input_display,
            1 => self.input_corner = step(self.input_corner, CORNERS.len()),
            2 => self.input_size = step(self.input_size, SIZES.len()),
            3 => self.input_style = step(self.input_style, STYLES.len()),
            4 => self.speedrun = !self.speedrun,
            5 => self.speedrun_cutscenes = !self.speedrun_cutscenes,
            6 if self.clear_armed => {
                self.clear_armed = false;
                self.clear_best = true;
            }
            6 => self.clear_armed = true,
            7 => self.extra_saves = !self.extra_saves,
            8 => self.readable_signs = !self.readable_signs,
            9 => self.whinny_riding = !self.whinny_riding,
            10 => self.whinny_races = !self.whinny_races,
            11 => self.stacked_bars = !self.stacked_bars,
            12 => self.play_as = step(self.play_as, PLAY_AS.len()),
            13 => self.play_as_roberta = step(self.play_as_roberta, PLAY_AS.len()),
            14 => self.play_as_size = step(self.play_as_size, ITEM_SIZES.len()),
            15 => self.lock_on = !self.lock_on,
            _ => {}
        }
    }

    /// The load and save screens' mode: 8 with Extra save slots on (not in a `--no-mods` run),
    /// which `Flow::slot_count` grows with the file, else the original's 4.
    pub fn save_slots(&self) -> usize {
        if self.extra_saves && !self.safe { neopets_sim::save::SLOTS } else { crate::menus::SLOTS_SHOWN }
    }

    /// Readable signs this run (not in a `--no-mods` run).
    pub fn readable_signs_on(&self) -> bool {
        self.readable_signs && !self.safe
    }

    /// Whinny riding this run (not in a `--no-mods` run).
    pub fn whinny_riding_on(&self) -> bool {
        self.whinny_riding && !self.safe
    }

    /// Whinny races this run (not in a `--no-mods` run).
    pub fn whinny_races_on(&self) -> bool {
        self.whinny_races && !self.safe
    }

    /// Stacked health bars for every monster this run (not in a `--no-mods` run; the Faerie Sisters' stack anyway).
    pub fn stacked_bars_on(&self) -> bool {
        self.stacked_bars && !self.safe
    }

    /// Strafe lock-on this run (not in a `--no-mods` run).
    pub fn lock_on_on(&self) -> bool {
        self.lock_on && !self.safe
    }

    /// Who Tor is drawn as this run, an index into `PLAY_AS` (Tor himself in a `--no-mods` run).
    pub fn play_as_on(&self) -> usize {
        if self.safe { 0 } else { self.play_as }
    }

    /// Who Roberta is drawn as this run, an index into `PLAY_AS` (Roberta herself in a `--no-mods` run).
    pub fn play_as_roberta_on(&self) -> usize {
        if self.safe { 0 } else { self.play_as_roberta }
    }

    /// The stand-in's sword and shield size: 0 to fit them to it, else that share of their own size.
    pub fn play_as_item_size(&self) -> f32 {
        ITEM_SIZES.get(self.play_as_size).map_or(0.0, |c| c.2)
    }

    pub fn speedrun_on(&self) -> bool {
        self.speedrun && !self.safe
    }

    /// Switch installed mod k on or off (a mod whose mod.txt cannot be used stays off).
    pub fn toggle(&mut self, k: usize) {
        if let Some(m) = self.installed.get_mut(k).filter(|m| m.manifest.is_some()) {
            m.on = !m.on;
        }
    }

    /// Move installed mod k one place earlier (`up`) or later in the load order.
    pub fn move_mod(&mut self, k: usize, up: bool) {
        let n = self.installed.len();
        if up && k > 0 && k < n {
            self.installed.swap(k, k - 1);
        } else if !up && k + 1 < n {
            self.installed.swap(k, k + 1);
        }
    }

    pub fn input_display_on(&self) -> bool {
        self.input_display && !self.safe
    }

    /// Whether a mod that changes how the game plays is on this run.
    #[allow(dead_code)]
    pub fn gameplay_on(&self) -> bool {
        !self.safe && self.installed.iter().any(|m| m.on && m.manifest.as_ref().is_some_and(|x| x.gameplay))
    }

    /// Installed mod k's row: its name, and on, off or broken.
    pub fn row(&self, k: usize) -> Option<(String, String)> {
        let m = self.installed.get(k)?;
        let name = m.manifest.as_ref().map_or(m.folder.as_str(), |x| x.name.as_str());
        let value = match (&m.manifest, m.on, self.safe) {
            (None, ..) => "Broken",
            (_, true, true) => "Off this run",
            (_, true, false) => "On",
            (_, false, _) => "Off",
        };
        Some((short(name, 34), value.into()))
    }

    /// Installed mod k's details for the help line.
    pub fn details(&self, k: usize) -> String {
        let Some(m) = self.installed.get(k) else {
            return "No mods in the mods folder yet. Each mod is a folder there with a mod.txt (mods/README.md says how to write one): open the folder below, put a mod in it, then Reload mods.".into();
        };
        let mut t = match &m.manifest {
            Some(x) => {
                let mut t = x.name.clone();
                if !x.version.is_empty() {
                    t += &format!(" {}", x.version);
                }
                if !x.author.is_empty() {
                    t += &format!(" by {}", x.author);
                }
                t += if x.gameplay { " (changes how the game plays)" } else { " (cosmetic)" };
                t += ".";
                if !x.description.is_empty() {
                    t += &format!(" {}", x.description);
                }
                t
            }
            None => "This folder's mod.txt cannot be used, so the mod stays off.".into(),
        };
        t += &format!(" Folder: mods/{}.", m.folder);
        if !m.problems.is_empty() {
            t += &format!(" Problems: {}.", m.problems.join("; "));
        }
        t += " Left or right switches it on or off; L2 and R2 move it earlier or later in the load order.";
        if self.safe {
            t = format!("Started with --no-mods: every mod is off this run (your choices are kept). {t}");
        }
        t
    }

    /// One line for the log: what was found and what is on.
    pub fn summary(&self) -> String {
        let on: Vec<&str> = self.installed.iter().filter(|m| m.on).map(|m| m.folder.as_str()).collect();
        format!(
            "mods: {} found in {MODS_DIR}/, on: {}; input display {}{}",
            self.installed.len(),
            if on.is_empty() { "none".to_string() } else { on.join(", ") },
            if self.input_display { "on" } else { "off" },
            if self.safe { " (--no-mods: all off this run)" } else { "" }
        )
    }
}

/// A mod folder's mod.txt.
fn read_manifest(folder: &Path) -> (Option<Manifest>, Vec<String>) {
    let mut path = folder.join(MANIFEST);
    // Linux file names keep their case: a Mod.txt or MOD.TXT (as Windows lets it be named) is
    // the mod's mod.txt too.
    if !path.exists() {
        if let Some(p) = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(MANIFEST))) {
            path = p;
        }
    }
    match std::fs::metadata(&path) {
        Err(_) => return (None, vec!["No mod.txt, so this folder is not a mod".into()]),
        Ok(md) if !md.is_file() => return (None, vec!["mod.txt is not a file".into()]),
        Ok(md) if md.len() > MANIFEST_LIMIT => return (None, vec!["mod.txt is larger than 64 KB".into()]),
        Ok(_) => {}
    }
    match std::fs::read(&path).map(String::from_utf8) {
        Ok(Ok(text)) => parse_manifest(text.trim_start_matches('\u{feff}')),
        Ok(Err(_)) => (None, vec!["mod.txt is not UTF-8 text".into()]),
        Err(e) => (None, vec![format!("mod.txt cannot be read: {e}")]),
    }
}

/// Open the mods folder in the file manager (made first when missing).
pub fn open_folder() {
    let dir = PathBuf::from(MODS_DIR);
    let _ = std::fs::create_dir_all(&dir);
    let dir = std::path::absolute(&dir).unwrap_or(dir);
    crate::win_shell::open(dir.as_os_str());
}

/// NEOPETS_SIGNS_FLIP_AT="6,12" (diagnostic): Readable signs switched over that many seconds
/// after the start (not saved), for checking that the drawn scenes are built again without
/// working the Mods page in a hidden window.
pub fn flip_signs(time: Res<Time<bevy::time::Real>>, mods: Option<ResMut<Mods>>, mut plan: Local<Option<Vec<(f32, bool)>>>) {
    let plan = plan.get_or_insert_with(|| crate::envs::var("NEOPETS_SIGNS_FLIP_AT").unwrap_or_default().split(',').filter_map(|v| v.trim().parse().ok()).map(|at| (at, false)).collect());
    let Some(mut mods) = mods else { return };
    let now = time.elapsed_secs();
    for (at, done) in plan.iter_mut() {
        if !*done && now >= *at {
            *done = true;
            mods.readable_signs = !mods.readable_signs;
            info!("NEOPETS_SIGNS_FLIP_AT: readable signs {} at {now:.1} s", if mods.readable_signs { "on" } else { "off" });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_txt_is_read_with_its_problems() {
        let (m, p) = parse_manifest("# a comment\nname = Brighter Sky\nversion = 1.0\nauthor = Someone\ndescription = A sky.\ntype = cosmetic\nadds = texture\n");
        let m = m.expect("usable");
        assert_eq!((m.name.as_str(), m.version.as_str(), m.author.as_str(), m.gameplay), ("Brighter Sky", "1.0", "Someone", false));
        assert_eq!(m.adds, ["texture"]);
        assert_eq!(p, ["Adds \"texture\", which this version cannot load yet"]);
        let (m, p) = parse_manifest("type = gameplay\ncolour = red\nno equals here");
        assert!(m.is_none() && p[0].starts_with("No name") && p.len() == 3, "{p:?}");
        let (m, _) = parse_manifest("Name = Hard Mode\nTYPE = Gameplay\n");
        assert!(m.is_some_and(|m| m.gameplay), "keys and the type ignore case");
    }

    #[test]
    fn speedrun_settings_round_trip_and_clear_needs_two_presses() {
        let mut s = Mods::default();
        assert!(!s.speedrun && s.speedrun_cutscenes, "the timer is off and counts cutscenes by default");
        s.change_built_in(4, 1);
        s.change_built_in(5, 1);
        let t = Mods::parse(&s.text());
        assert!(t.speedrun && !t.speedrun_cutscenes);
        s.change_built_in(6, 1);
        assert!(s.clear_armed && !s.clear_best);
        s.change_built_in(6, 1);
        assert!(!s.clear_armed && s.clear_best);
        // Another row in between disarms it.
        s.clear_best = false;
        s.change_built_in(6, 1);
        s.change_built_in(5, 1);
        s.change_built_in(6, 1);
        assert!(s.clear_armed && !s.clear_best);
    }

    #[test]
    fn choices_round_trip_and_the_load_order_moves() {
        let mut s = Mods::parse("input display = on\ninput display corner = 3\ninput display size = 9\nmod on = B\nmod off = A\nmod on = B\n");
        assert!(s.input_display && s.input_corner == 3 && s.input_size == 1, "a bad size keeps the default");
        assert_eq!(s.installed.iter().map(|m| (m.folder.as_str(), m.on)).collect::<Vec<_>>(), [("B", true), ("A", false)], "a repeated folder is listed once");
        let mut t = Mods::parse(&s.text());
        t.safe = s.safe;
        assert_eq!(t, s);
        s.move_mod(1, true);
        assert_eq!(s.installed[0].folder, "A");
        s.move_mod(0, true);
        s.move_mod(1, false);
        assert_eq!(s.installed[0].folder, "A", "the ends stay put");
        s.change_built_in(1, 1);
        assert_eq!(s.input_corner, 0, "the corner wraps");
        s.change_built_in(0, -1);
        assert!(!s.input_display);
        s.change_built_in(8, 1);
        assert!(Mods::parse(&s.text()).readable_signs, "readable signs round trip");
        s.change_built_in(9, 1);
        assert!(Mods::parse(&s.text()).whinny_riding && s.whinny_riding_on(), "Whinny riding round trip");
        assert!(!s.whinny_races, "Whinny races start off");
        s.change_built_in(10, 1);
        assert!(Mods::parse(&s.text()).whinny_races && s.whinny_races_on(), "Whinny races round trip");
        assert!(!s.stacked_bars, "Stacked health bars start off");
        s.change_built_in(11, 1);
        assert!(Mods::parse(&s.text()).stacked_bars && s.stacked_bars_on(), "Stacked health bars round trip");
        assert!(!s.lock_on, "Strafe lock-on starts off");
        s.change_built_in(15, 1);
        assert!(Mods::parse(&s.text()).lock_on && s.lock_on_on(), "Strafe lock-on round trip");
        assert!(!Mods { safe: true, ..s.clone() }.lock_on_on(), "Strafe lock-on is off in a --no-mods run");
        assert_eq!(s.play_as, 0, "Play as starts as Tor");
        s.change_built_in(12, 1);
        assert_eq!((Mods::parse(&s.text()).play_as, s.play_as_on()), (1, 1), "Play as Lucy round trip");
        s.change_built_in(12, 1);
        assert_eq!(Mods::parse(&s.text()).play_as, 2, "Play as Papa Hubert round trip");
        s.change_built_in(12, -3);
        assert_eq!(Mods::parse(&s.text()).play_as, 8, "Play as wraps the other way, to Malice");
        s.change_built_in(12, 1);
        assert_eq!(s.play_as, 0, "and back to Tor");
        assert_eq!(Mods::parse("play as = knight").play_as, 4, "the Black Knight by his word");
        assert_eq!(Mods::parse("play as = nobody").play_as, 0, "an unknown name is Tor");
        assert_eq!((s.play_as_size, s.play_as_item_size()), (0, 0.0), "the sword and shield size starts at Fit");
        assert_eq!(s.play_as_roberta, 0, "Roberta plays as herself at first");
        assert!(s.text().contains("play as roberta = roberta\n"), "written as herself");
        s.change_built_in(13, 5);
        assert_eq!((Mods::parse(&s.text()).play_as_roberta, s.play_as_roberta_on()), (5, 5), "Roberta as the Darkest Faerie round trip");
        assert_eq!(Mods::parse("play as roberta = lucy").play_as_roberta, 1, "Roberta as Lucy by her word");
        assert_eq!(Mods::parse("play as roberta = roberta").play_as_roberta, 0, "and as herself");
        assert_eq!(play_as_choice(1, 0).0, "Roberta");
        assert_eq!(play_as_choice(0, 0).0, "Tor");
        s.change_built_in(14, 1);
        assert_eq!((Mods::parse(&s.text()).play_as_size, s.play_as_item_size()), (1, 0.5), "50% round trip");
        s.change_built_in(14, -2);
        assert_eq!((Mods::parse(&s.text()).play_as_size, s.play_as_item_size()), (11, 1.5), "Fit wraps back to 150%");
        assert_eq!(Mods::parse("play as item size = 80").play_as_item_size(), 0.8, "a size by its word");
        assert_eq!(Mods::parse("play as item size = huge").play_as_size, 0, "an unknown size is Fit");
        s.safe = true;
        s.input_display = true;
        assert!(!s.input_display_on(), "--no-mods turns the built-in mods off too");
    }

    #[test]
    fn the_scan_keeps_the_order_and_adds_new_folders_off() {
        let dir = std::env::temp_dir().join(format!("neo-rs-mods-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (f, text) in [("zeta", Some("name = Zeta\ntype = gameplay\n")), ("alpha", Some("name = Alpha\n")), ("broken", Some("version = 2\n")), ("empty", None)] {
            std::fs::create_dir_all(dir.join(f)).unwrap();
            if let Some(t) = text {
                std::fs::write(dir.join(f).join(MANIFEST), t).unwrap();
            }
        }
        std::fs::write(dir.join("README.md"), "not a folder").unwrap();
        let mut s = Mods::parse("mod on = zeta\nmod on = gone\nmod on = broken\n");
        s.scan(&dir);
        let order: Vec<(&str, bool)> = s.installed.iter().map(|m| (m.folder.as_str(), m.on)).collect();
        assert_eq!(order, [("zeta", true), ("broken", false), ("alpha", false), ("empty", false)], "kept first, then new by name; a gone folder leaves; a broken one is off");
        assert!(s.gameplay_on());
        assert_eq!(s.row(0), Some(("Zeta".into(), "On".into())));
        assert_eq!(s.row(1), Some(("broken".into(), "Broken".into())));
        s.toggle(1);
        assert!(!s.installed[1].on, "a broken mod cannot be switched on");
        assert!(s.details(3).contains("No mod.txt"));
        s.safe = true;
        assert_eq!(s.row(0).unwrap().1, "Off this run");
        assert!(!s.gameplay_on());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
