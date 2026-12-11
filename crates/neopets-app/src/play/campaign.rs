//! The user's campaign in play (docs/EDITOR-ROADMAP.md part 51; the file is `neopets_sim::campaign`'s, this build's
//! own): the file the title's New Game reads, the new game it starts, the credits it rolls, and the map page of the
//! user's worlds (their pictures and icons).
use super::*;
use neopets_sim::campaign::{self as cp, Campaign};
use neopets_sim::level_edit as le;

/// `--campaign [FILE]`: the campaign file named, or the levels folder's; None without the switch.
pub fn wanted() -> Option<std::path::PathBuf> {
    let args: Vec<String> = std::env::args().collect();
    let k = args.iter().position(|a| a == "--campaign")?;
    Some(args.get(k + 1).filter(|a| !a.starts_with("--")).map_or_else(path, std::path::PathBuf::from))
}

/// The levels folder's campaign file.
pub fn path() -> std::path::PathBuf {
    crate::level_editor::folder().join(cp::FILE)
}

/// The campaign there is: `--campaign`'s file, else the levels folder's. None when there is no file, it has no start,
/// or the level editor's edits are off (`--no-edits`); a line it can't read is reported and left out.
pub fn read() -> Option<Campaign> {
    if !crate::level_editor::edits_on() {
        return None;
    }
    let file = wanted().unwrap_or_else(path);
    let text = std::fs::read_to_string(&file).ok()?;
    let (c, errors) = Campaign::parse(&text);
    for e in &errors {
        eprintln!("{}:{}: {}", file.display(), e.line, e.message);
    }
    c.start.is_some().then_some(c)
}

/// The campaign's name as the title shows it (the front end's fonts have the plain letters; anything else shows as a
/// question mark): its own, else "the user's campaign".
pub fn title_name(c: &Campaign) -> Vec<u8> {
    let name = if c.name.trim().is_empty() { "the user's campaign" } else { c.name.as_str() };
    name.chars().map(|c| if (' '..='~').contains(&c) { c as u8 } else { b'?' }).collect()
}

/// A world's map picture and its side file, beside its level file.
pub fn map_png(pack: u32) -> std::path::PathBuf {
    crate::level_editor::folder().join(format!("{pack}.map.png"))
}

pub fn map_txt(pack: u32) -> std::path::PathBuf {
    crate::level_editor::folder().join(format!("{pack}.map.txt"))
}

impl World {
    /// This world's map picture, if it is one of the user's and has one (`map_png` and `map_txt`): the part of the
    /// world it shows and the picture file's time.
    pub fn read_map_picture(&mut self) {
        let pack = self.land_of.unwrap_or(self.pack);
        self.user_map_rect = None;
        if !quests::is_user_world(pack) {
            return;
        }
        let stamp = std::fs::metadata(map_png(pack)).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64);
        let rect = std::fs::read_to_string(map_txt(pack)).ok().and_then(|t| cp::read_map_rect(&t));
        if let (Some(r), Some(s)) = (rect, stamp) {
            self.user_map_rect = Some((r, s));
        }
    }
}

impl Play {
    /// A campaign's new game, from the game's new game (`Play::load` and its kit): the kit taken away if the campaign
    /// says so, the game's start index applied as its start-point chooser applies one (SPEC-0049 New game and start
    /// indices: the stage rows' flags, then the stages' item grants), the act's setup run (TriggerActStart, SPEC-0053
    /// 3.7), then the campaign's own flags, values, items and Neopoints; the movies the new game queued dropped (the
    /// campaign's story is the user's), and the hero taken to its start world (`enter_user_world`). Returns a line
    /// saying what it did.
    pub fn start_campaign(&mut self, c: &Campaign) -> String {
        if !c.kit {
            self.state.items.clear();
        }
        if let Some(k) = c.start_point {
            let k = (k as usize).min(START_STAGES.len() - 1);
            let flags: Vec<u16> = START_STAGES[k].iter().flat_map(|&s| self.design.stage_flags(s)).collect();
            for f in flags {
                self.state.set(f, true);
            }
            self.stage_grants(k);
        }
        if let Some(n) = c.act {
            self.act_start(n);
        }
        for &(f, on) in &c.flags {
            if let Ok(f) = u16::try_from(f) {
                self.state.set(f, on);
            }
        }
        for (name, n) in &c.values {
            self.progress.values.insert(name.clone(), *n);
        }
        for &(id, n) in &c.items {
            if let Ok(id) = u16::try_from(id) {
                self.grant(id, n);
            }
        }
        self.state.neopoints = self.state.neopoints.saturating_add(c.money);
        self.equipment_step();
        self.state.movie_queue.clear();
        self.progress.campaign = true;
        let Some((world, point)) = c.start else { return "The campaign has no start".into() };
        self.enter_user_world(world, point);
        let line = format!(
            "campaign \"{}\" started in world {world}{} (start index {}, act {}, kit {}): {} flags, {} values, {} items, {} NP",
            c.name,
            point.map_or(String::new(), |p| format!(" at point {p}")),
            c.start_point.map_or("none".into(), |k| k.to_string()),
            c.act.map_or("none".into(), |n| n.to_string()),
            if c.kit { "kept" } else { "off" },
            self.state.flags.len(),
            self.progress.values.len(),
            self.state.items.values().filter(|&&n| n > 0).count(),
            self.state.neopoints,
        );
        line
    }

    /// How the game stands against a campaign's start (the level script's `campaign`): the world, whether the game is
    /// a campaign's, and how many of its flags, values and items are as it set them, with the Neopoints.
    pub fn campaign_report(&self, c: &Campaign) -> String {
        let flags = c.flags.iter().filter(|&&(f, on)| u16::try_from(f).is_ok_and(|f| self.state.flag(f) == on)).count();
        let values = c.values.iter().filter(|(v, n)| self.progress.values.get(v) == Some(n)).count();
        let items = c.items.iter().filter(|&&(id, n)| u16::try_from(id).is_ok_and(|id| matches!(id, 135..=139) || self.state.items.get(&id).is_some_and(|&k| k >= n))).count();
        let p = self.player.loco.position();
        format!(
            "campaign \"{}\": world {} at {:.1} {:.1} {:.1}, a campaign's game {}, flags {flags} of {} as set, values {values} of {}, items {items} of {} held, {} NP",
            c.name,
            self.edit_pack(),
            p[0],
            p[1],
            p[2],
            if self.progress.campaign { "yes" } else { "no" },
            c.flags.len(),
            c.values.len(),
            c.items.len(),
            self.state.neopoints
        )
    }

    /// The map page of the user's world the hero is in (part 51), when it has a picture: its name (the level's, else
    /// its number), the picture and the part of the world it shows, and its map icons.
    pub fn user_map(&self) -> Option<crate::menus::UserMap> {
        let pack = self.edit_pack();
        if !quests::is_user_world(pack) {
            return None;
        }
        let (rect, stamp) = self.world.user_map_rect?;
        let ascii = |t: &str| t.chars().map(|c| if (' '..='~').contains(&c) { c as u8 } else { b'?' }).collect::<Vec<u8>>();
        let name = self.world.user_level.as_ref().map(|l| l.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("World {pack}"));
        let mut icons: Vec<([f32; 2], u8, Vec<u8>)> = self.world.user_map_icons.values().map(|m| ([m.place.at[0], m.place.at[2]], m.kind, ascii(&m.label))).collect();
        // The user's quests under way (parts 49 and 124): a step's marker in this world, or the way toward the world
        // another step is done in, as the game's quest icons (main or side), labelled with the quest's name.
        for r in self.journal_quests() {
            if let Some((_, x, z)) = r.marker.filter(|m| m.0 == crate::menus::USER_AREA) {
                icons.push(([x, z], u8::from(r.side), ascii(&r.name)));
            }
        }
        Some(crate::menus::UserMap { pack, name: ascii(&name), rect, picture: map_png(pack), stamp, icons })
    }

    /// The part of the user's world `pack` a map picture shows when none is given (part 51): its pieces' places (an
    /// area's whole box) and its start, with a margin, at the page's shape (`neopets_sim::campaign::shot_rect`); and
    /// the height its ground is taken at (the start's, else the hero's).
    pub fn map_shot_rect(&self, pack: u32) -> ([f32; 4], f32) {
        let edits = crate::level_editor::stored(pack);
        let mut b = ([f32::MAX; 2], [f32::MIN; 2]);
        let take = |b: &mut ([f32; 2], [f32; 2]), at: [f32; 3], r: [f32; 2]| {
            b.0 = [b.0[0].min(at[0] - r[0]), b.0[1].min(at[2] - r[1])];
            b.1 = [b.1[0].max(at[0] + r[0]), b.1[1].max(at[2] + r[1])];
        };
        for p in edits.pieces.values() {
            let place = p.place();
            let r = match p {
                le::Piece::Event(e) if !e.trigger.has_area() => continue,
                le::Piece::Solid(_) | le::Piece::Hill(_) | le::Piece::Water(_) | le::Piece::Cut(_) | le::Piece::Event(_) | le::Piece::Door(_) | le::Piece::Paint(_) => [place.size[0] * 0.5, place.size[2] * 0.5],
                _ => [1.0, 1.0],
            };
            take(&mut b, place.at, r);
            if let le::Piece::Path(x) = p {
                for q in x.world_points() {
                    take(&mut b, q, [x.width * 0.5; 2]);
                }
            }
        }
        if let Some(s) = edits.start {
            take(&mut b, s.at, [1.0, 1.0]);
        }
        let hero = self.player.loco.position();
        if b.0[0] > b.1[0] {
            take(&mut b, hero, [20.0, 20.0]);
        }
        let y = edits.start.map_or(hero[1], |s| s.at[1]);
        (cp::shot_rect(b.0, b.1), y)
    }
}
