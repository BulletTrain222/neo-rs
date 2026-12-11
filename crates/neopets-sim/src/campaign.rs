//! The user's campaign (docs/EDITOR-ROADMAP.md part 51; this build's own, from no spec): a set of the user's worlds
//! that a new game starts in, with the story flags, values, items and Neopoints it begins with, and the credits its
//! end rolls. One file, `campaign.txt` in the user's levels folder, read by the title's New Game when the campaign is
//! chosen there (or by `--campaign`); without it the game's own new game is as it was.
//!
//! ```text
//! neo-rs campaign 1
//! name "The Reed Tales"
//! world 91000
//! world 91001
//! start 91000 point 2
//! startpoint 2
//! act 2
//! kit off
//! flag 300 on
//! value chapter 1
//! item 12 3
//! money 500
//! credits before
//! credit title "The Reed Tales"
//! credit heading "Worlds"
//! credit "Me"
//! credit ""
//! ```
//!
//! `start WORLD [point P]` is where the new game begins (the world's start, or its point P). `startpoint K` applies the
//! game's own start index K (0 to 8) as its start-point chooser does (SPEC-0049 New game and start indices: the stage
//! rows' flags and the stage items); `act N` runs the game's act-start setup TriggerActStart(N) (SPEC-0049 Act-start
//! setup, SPEC-0053 3.7: the swap mode, the hero, the act's flag and its kit); `kit off` begins without the game's
//! new-game kit (SPEC-0021 New game). Then the `flag`, `value`, `item` and `money` lines, in that order. The credits
//! (SPEC-0026 Credits, rolled by an event's `credits` action) show the `credit` lines before the game's own rows,
//! after them, or `only` them; a `title` line is drawn in the colour of the game's title row, a `heading` in its role
//! headings' and the rest in its names' (SPEC-0035 G.5), an empty one is a blank row.
//!
//! The map page of a user's world (SPEC-0051's page, this build's picture): `<pack>.map.png` beside the world's level
//! file is a picture taken from straight above it, and `<pack>.map.txt` says which part of the world it shows
//! (`rect X0 Z0 X1 Z1`: its left, top, right and bottom edges in world x and z, at the 512 x 448 page).

use std::fmt::Write as _;

use crate::level_edit::{self as le, Action, Edits, LineError, Piece, Problem};

/// The first line of a campaign file; the number is the format's version.
pub const HEADER: &str = "neo-rs campaign 1";
/// The campaign's file in the user's levels folder.
pub const FILE: &str = "campaign.txt";
/// The user's own worlds' pack numbers.
pub const USER_WORLDS: std::ops::Range<u32> = 91_000..92_000;
/// The game's start indices (SPEC-0049) and acts (TriggerActStart 1 to 4).
pub const START_POINTS: u32 = 9;
pub const ACTS: std::ops::RangeInclusive<i32> = 1..=4;
/// The most of an item and the most Neopoints a campaign starts with.
pub const ITEM_MOST: u32 = 99;
pub const MONEY_MOST: i32 = 9_999_999;

/// Where the user's own credit lines go in the roll.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CreditsMode {
    /// Before the game's own rows.
    #[default]
    Before,
    /// After them.
    After,
    /// In their place.
    Only,
}

/// How a credit line is drawn: in the colour of the game's title row (style 0, set 1), of its role headings (style
/// 2, set 0) or of its names (style 3, set 0) (SPEC-0035 G.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreditStyle {
    Title,
    Heading,
    Name,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Credit {
    pub style: CreditStyle,
    pub text: String,
}

/// A credits row as the roll takes it: its text (None for a blank row), its style and its colour set.
pub type CreditRow = (Option<Vec<u8>>, u16, u16);

/// Blank rows between the user's lines and the game's.
pub const CREDIT_GAP: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Campaign {
    pub name: String,
    /// The campaign's worlds, in the order the file names them.
    pub worlds: Vec<u32>,
    /// The world a new game begins in, and its point (None: its start).
    pub start: Option<(u32, Option<u32>)>,
    /// The game's start index applied first (SPEC-0049), if any.
    pub start_point: Option<u32>,
    /// The game's act-start setup run (TriggerActStart), if any.
    pub act: Option<i32>,
    /// The game's new-game kit kept (the Farmer's Clothes and the Juppies).
    pub kit: bool,
    pub flags: Vec<(u32, bool)>,
    pub values: Vec<(String, i32)>,
    pub items: Vec<(u32, u32)>,
    pub money: i32,
    pub credits: CreditsMode,
    pub lines: Vec<Credit>,
}

impl Default for Campaign {
    fn default() -> Self {
        Campaign { name: String::new(), worlds: Vec::new(), start: None, start_point: None, act: None, kit: true, flags: Vec::new(), values: Vec::new(), items: Vec::new(), money: 0, credits: CreditsMode::Before, lines: Vec::new() }
    }
}

/// A line's words: bare words and quoted texts (`\"`, `\\` and `\n` inside quotes), as the level files have them.
fn words(line: &str) -> Result<Vec<(bool, String)>, String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut s = String::new();
            loop {
                match chars.next() {
                    None => return Err("a quote isn't closed".into()),
                    Some('"') => break,
                    Some('\\') => match chars.next() {
                        Some('n') => s.push('\n'),
                        Some(x) => s.push(x),
                        None => return Err("a quote isn't closed".into()),
                    },
                    Some(x) => s.push(x),
                }
            }
            out.push((true, s));
        } else {
            let mut s = String::new();
            while let Some(&x) = chars.peek() {
                if x.is_whitespace() || x == '"' {
                    break;
                }
                s.push(x);
                chars.next();
            }
            out.push((false, s));
        }
    }
    Ok(out)
}

fn quote(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => {}
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

struct Words {
    w: Vec<(bool, String)>,
    at: usize,
}

impl Words {
    fn bare(&mut self, what: &str) -> Result<String, String> {
        match self.w.get(self.at) {
            Some((false, s)) => {
                self.at += 1;
                Ok(s.clone())
            }
            _ => Err(format!("expected {what}")),
        }
    }
    fn number<T: std::str::FromStr>(&mut self, what: &str) -> Result<T, String> {
        let w = self.bare(what)?;
        w.parse().map_err(|_| format!("{what} should be a number, not \"{w}\""))
    }
    fn quoted(&mut self, what: &str) -> Result<String, String> {
        match self.w.get(self.at) {
            Some((true, s)) => {
                self.at += 1;
                Ok(s.clone())
            }
            _ => Err(format!("expected {what} in double quotes")),
        }
    }
    fn peek_bare(&self) -> Option<&str> {
        match self.w.get(self.at) {
            Some((false, s)) => Some(s),
            _ => None,
        }
    }
    fn end(&self) -> Result<(), String> {
        match self.w.get(self.at) {
            None => Ok(()),
            Some((_, s)) => Err(format!("didn't expect \"{s}\"")),
        }
    }
}

impl Campaign {
    /// Reads a campaign file; lines that can't be read are skipped and reported with their numbers.
    pub fn parse(text: &str) -> (Campaign, Vec<LineError>) {
        let mut c = Campaign::default();
        let mut errors = Vec::new();
        for (i, raw) in text.lines().enumerate() {
            let t = raw.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            if i == 0 || t == HEADER {
                if t != HEADER {
                    errors.push(LineError { line: i + 1, message: format!("a campaign file starts with \"{HEADER}\"") });
                }
                continue;
            }
            if let Err(message) = c.read_line(t) {
                errors.push(LineError { line: i + 1, message });
            }
        }
        (c, errors)
    }

    fn read_line(&mut self, t: &str) -> Result<(), String> {
        let mut c = Words { w: words(t)?, at: 0 };
        let w = c.bare("a keyword")?;
        if !le::has_form(le::CAMPAIGN_FORMS, &w) {
            return Err(format!("unknown line \"{w}\""));
        }
        match w.as_str() {
            "name" => self.name = c.quoted("the campaign's name")?,
            "world" => {
                let w: u32 = c.number("the world")?;
                if !USER_WORLDS.contains(&w) {
                    return Err(format!("a campaign's worlds are the user's own (91000 to 91999), not {w}"));
                }
                if !self.worlds.contains(&w) {
                    self.worlds.push(w);
                }
            }
            "start" => {
                let w: u32 = c.number("the world")?;
                if !USER_WORLDS.contains(&w) {
                    return Err(format!("a campaign starts in one of the user's own worlds (91000 to 91999), not {w}"));
                }
                let point = if c.peek_bare() == Some("point") {
                    c.at += 1;
                    Some(c.number("the point")?)
                } else {
                    None
                };
                self.start = Some((w, point));
            }
            "startpoint" => {
                let k: u32 = c.number("the start index")?;
                if k >= START_POINTS {
                    return Err(format!("the game's start indices are 0 to {}, not {k}", START_POINTS - 1));
                }
                self.start_point = Some(k);
            }
            "act" => {
                let n: i32 = c.number("the act")?;
                if !ACTS.contains(&n) {
                    return Err(format!("the game's acts are 1 to 4, not {n}"));
                }
                self.act = Some(n);
            }
            "kit" => {
                self.kit = match c.bare("on or off")?.as_str() {
                    "on" => true,
                    "off" => false,
                    w => return Err(format!("kit is on or off, not \"{w}\"")),
                }
            }
            "flag" => {
                let f: u32 = c.number("the flag number")?;
                if f > u16::MAX as u32 {
                    return Err(format!("a story flag is 0 to {}, not {f}", u16::MAX));
                }
                let on = match c.bare("on or off")?.as_str() {
                    "on" => true,
                    "off" => false,
                    w => return Err(format!("expected on or off, not \"{w}\"")),
                };
                self.flags.retain(|(g, _)| *g != f);
                self.flags.push((f, on));
            }
            "value" => {
                let name = c.bare("the value's name")?;
                if !le::value_name_ok(&name) {
                    return Err(format!("\"{name}\" can't name a value (letters, digits and _, starting with a letter)"));
                }
                let n: i32 = c.number("the number")?;
                self.values.retain(|(v, _)| *v != name);
                self.values.push((name, n));
            }
            "item" => {
                let id: u32 = c.number("the item")?;
                let n: u32 = if c.peek_bare().is_some() { c.number("how many")? } else { 1 };
                if id > u16::MAX as u32 {
                    return Err(format!("an item is 0 to {}, not {id}", u16::MAX));
                }
                if !(1..=ITEM_MOST).contains(&n) {
                    return Err(format!("a campaign starts with 1 to {ITEM_MOST} of an item, not {n}"));
                }
                self.items.push((id, n));
            }
            "money" => {
                let n: i32 = c.number("the Neopoints")?;
                if !(0..=MONEY_MOST).contains(&n) {
                    return Err(format!("a campaign starts with 0 to {MONEY_MOST} Neopoints, not {n}"));
                }
                self.money = n;
            }
            "credits" => {
                self.credits = match c.bare("before, after or only")?.as_str() {
                    "before" => CreditsMode::Before,
                    "after" => CreditsMode::After,
                    "only" => CreditsMode::Only,
                    w => return Err(format!("the credit lines go before, after or only, not \"{w}\"")),
                }
            }
            "credit" => {
                let style = match c.peek_bare() {
                    Some("title") => CreditStyle::Title,
                    Some("heading") => CreditStyle::Heading,
                    Some(w) => return Err(format!("a credit line is title, heading or plain, not \"{w}\"")),
                    None => CreditStyle::Name,
                };
                if style != CreditStyle::Name {
                    c.at += 1;
                }
                let text = c.quoted("the line")?;
                if text.contains('\n') {
                    return Err("a credit line is one line".into());
                }
                self.lines.push(Credit { style, text });
            }
            w => return Err(format!("unknown line \"{w}\"")),
        }
        c.end()
    }

    /// The file's text.
    pub fn write(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "{HEADER}");
        if !self.name.is_empty() {
            let _ = writeln!(s, "name {}", quote(&self.name));
        }
        for w in &self.worlds {
            let _ = writeln!(s, "world {w}");
        }
        if let Some((w, p)) = self.start {
            let _ = writeln!(s, "start {w}{}", p.map_or(String::new(), |p| format!(" point {p}")));
        }
        if let Some(k) = self.start_point {
            let _ = writeln!(s, "startpoint {k}");
        }
        if let Some(n) = self.act {
            let _ = writeln!(s, "act {n}");
        }
        if !self.kit {
            let _ = writeln!(s, "kit off");
        }
        for (f, on) in &self.flags {
            let _ = writeln!(s, "flag {f} {}", if *on { "on" } else { "off" });
        }
        for (v, n) in &self.values {
            let _ = writeln!(s, "value {v} {n}");
        }
        for (id, n) in &self.items {
            let _ = writeln!(s, "item {id} {n}");
        }
        if self.money != 0 {
            let _ = writeln!(s, "money {}", self.money);
        }
        if self.credits != CreditsMode::Before {
            let _ = writeln!(s, "credits {}", if self.credits == CreditsMode::After { "after" } else { "only" });
        }
        for l in &self.lines {
            let style = match l.style {
                CreditStyle::Title => "title ",
                CreditStyle::Heading => "heading ",
                CreditStyle::Name => "",
            };
            let _ = writeln!(s, "credit {style}{}", quote(&l.text));
        }
        s
    }

    /// Whether the campaign holds world `w` (its start world counts).
    pub fn has_world(&self, w: u32) -> bool {
        self.worlds.contains(&w) || self.start.is_some_and(|(s, _)| s == w)
    }

    /// The user's credit lines as rows of the roll: the font has the plain letters only (anything else shows as a
    /// question mark), an empty line is a blank row.
    pub fn credit_rows(&self) -> Vec<CreditRow> {
        self.lines
            .iter()
            .map(|l| {
                if l.text.trim().is_empty() {
                    return (None, 0, 0);
                }
                let text = l.text.chars().map(|c| if (' '..='~').contains(&c) { c as u8 } else { b'?' }).collect();
                match l.style {
                    CreditStyle::Title => (Some(text), 0, 1),
                    CreditStyle::Heading => (Some(text), 2, 0),
                    CreditStyle::Name => (Some(text), 3, 0),
                }
            })
            .collect()
    }

    /// The whole roll: the user's rows before or after the game's own (`CREDIT_GAP` blank rows between), or alone.
    pub fn credits_with(&self, game: &[CreditRow]) -> Vec<CreditRow> {
        let mine = self.credit_rows();
        let gap = || std::iter::repeat_n((None, 0u16, 0u16), CREDIT_GAP);
        match self.credits {
            CreditsMode::Only => mine,
            CreditsMode::Before if mine.is_empty() => game.to_vec(),
            CreditsMode::After if mine.is_empty() => game.to_vec(),
            CreditsMode::Before => mine.into_iter().chain(gap()).chain(game.iter().cloned()).collect(),
            CreditsMode::After => game.iter().cloned().chain(gap()).chain(mine).collect(),
        }
    }
}

/// Where a trip leads: (the piece it's on, the world, the point; None for a warp's entry record).
pub fn links(edits: &Edits) -> Vec<(u32, u32, Option<u32>)> {
    let mut out = Vec::new();
    let mut take = |id: u32, a: &Action| match a {
        Action::Go { pack, point } | Action::Exit { pack, point } => out.push((id, *pack, Some(*point))),
        Action::Warp { pack, .. } => out.push((id, *pack, None)),
        _ => {}
    };
    for (&id, p) in &edits.pieces {
        match p {
            Piece::Door(d) => take(id, &d.to),
            Piece::Event(e) => e.actions.iter().for_each(|a| take(id, a)),
            Piece::Talk(t) => t.nodes.values().flat_map(|n| &n.actions).for_each(|a| take(id, a)),
            _ => {}
        }
    }
    out
}

/// Whether a world's events or talks roll the credits.
pub fn rolls_credits(edits: &Edits) -> bool {
    edits.pieces.values().any(|p| match p {
        Piece::Event(e) => e.actions.contains(&Action::Credits),
        Piece::Talk(t) => t.nodes.values().any(|n| n.actions.contains(&Action::Credits)),
        _ => false,
    })
}

/// A campaign file's problems: its lines, its start, its worlds and the ways between them. `level` gives the text of
/// one of the user's worlds' level files (None when it has none).
pub fn check(text: &str, level: &dyn Fn(u32) -> Option<String>) -> (Campaign, Vec<Problem>) {
    let (c, errors) = Campaign::parse(text);
    let mut out: Vec<Problem> = errors.into_iter().map(|e| Problem { line: e.line, error: true, message: e.message }).collect();
    let find = |word: &str| text.lines().position(|l| l.trim_start().starts_with(word)).map(|k| k + 1);
    let line_of = |word: &str| find(word).unwrap_or(1);
    let mut worlds: std::collections::BTreeMap<u32, Edits> = std::collections::BTreeMap::new();
    for &w in c.worlds.iter().chain(c.start.iter().map(|(s, _)| s)) {
        if worlds.contains_key(&w) {
            continue;
        }
        match level(w) {
            Some(t) => {
                worlds.insert(w, Edits::parse(&t).0);
            }
            None => out.push(Problem { line: find(&format!("world {w}")).or_else(|| find(&format!("start {w}"))).unwrap_or(1), error: true, message: format!("world {w} isn't made (there is no {w}.txt in the levels folder)") }),
        }
    }
    match c.start {
        None => out.push(Problem { line: 1, error: true, message: "the campaign has no start: write start WORLD [point P]".into() }),
        Some((w, p)) => {
            if !c.worlds.contains(&w) {
                out.push(Problem { line: line_of("start "), error: false, message: format!("the start world {w} has no world line (it is counted as one of the campaign's)") });
            }
            if let (Some(p), Some(e)) = (p, worlds.get(&w)) {
                if !matches!(e.pieces.get(&p), Some(Piece::Point(_))) {
                    out.push(Problem { line: line_of("start "), error: true, message: format!("the campaign starts at point {p} of world {w}, which has no point {p}") });
                }
            }
        }
    }
    // The ways between the worlds: each leads somewhere there is, and stays in the campaign.
    for (&w, e) in &worlds {
        for (id, to, point) in links(e) {
            if !USER_WORLDS.contains(&to) {
                continue;
            }
            let line = line_of(&format!("world {w}"));
            if !c.has_world(to) {
                out.push(Problem { line, error: false, message: format!("world {w}'s piece {id} leads to world {to}, which isn't one of the campaign's") });
                continue;
            }
            let there = match worlds.get(&to) {
                Some(x) => x,
                None => continue,
            };
            if let Some(p) = point.filter(|&p| p != 0) {
                if !matches!(there.pieces.get(&p), Some(Piece::Point(_))) {
                    out.push(Problem { line, error: true, message: format!("world {w}'s piece {id} leads to point {p} of world {to}, which has no point {p}") });
                }
            }
        }
    }
    // Reached from the start by those ways.
    if let Some((s, _)) = c.start.filter(|(s, _)| worlds.contains_key(s)) {
        let mut seen = std::collections::BTreeSet::from([s]);
        let mut todo = vec![s];
        while let Some(w) = todo.pop() {
            for (_, to, _) in worlds.get(&w).map(links).unwrap_or_default() {
                if worlds.contains_key(&to) && seen.insert(to) {
                    todo.push(to);
                }
            }
        }
        for &w in c.worlds.iter().filter(|w| worlds.contains_key(w) && !seen.contains(w)) {
            out.push(Problem { line: line_of(&format!("world {w}")), error: false, message: format!("no way leads to world {w} from the start (a door, an exit or an event's go or exit)") });
        }
    }
    if !worlds.is_empty() && !worlds.values().any(rolls_credits) {
        out.push(Problem { line: 1, error: false, message: "no world's event rolls the credits (the campaign's end: an event's credits action)".into() });
    }
    if c.credits == CreditsMode::Only && c.lines.is_empty() {
        out.push(Problem { line: line_of("credits "), error: false, message: "credits only, but there are no credit lines: the roll is empty".into() });
    }
    out.sort_by_key(|p| (p.line, !p.error));
    (c, out)
}

/// The map page's picture size (SPEC-0051 section 1: a 512 x 448 picture).
pub const PAGE: [f32; 2] = [512.0, 448.0];
/// The first line of a map picture's side file.
pub const MAP_HEADER: &str = "neo-rs map 1";

/// The side file of a world's map picture: the part of the world it shows.
pub fn map_rect_text(r: [f32; 4]) -> String {
    format!("{MAP_HEADER}\nrect {} {} {} {}\n", r[0], r[1], r[2], r[3])
}

/// Reads `map_rect_text`'s text: the rect, when its edges are numbers and it has a size.
pub fn read_map_rect(text: &str) -> Option<[f32; 4]> {
    let line = text.lines().map(str::trim).find(|l| l.starts_with("rect "))?;
    let v: Vec<f32> = line.split_whitespace().skip(1).map(|w| w.parse::<f32>().ok().filter(|x| x.is_finite())).collect::<Option<_>>()?;
    (v.len() == 4 && v[2] > v[0] && v[3] > v[1]).then(|| [v[0], v[1], v[2], v[3]])
}

/// Where world (x, z) falls on the page: x from the rect's left edge to its right across 512, z from its top edge to
/// its bottom down 448 (world +x to the right and +z down, as the game's pages have them in 75 of its 77 areas).
pub fn map_point(r: [f32; 4], x: f32, z: f32) -> (f32, f32) {
    (PAGE[0] * (x - r[0]) / (r[2] - r[0]), PAGE[1] * (z - r[1]) / (r[3] - r[1]))
}

/// The part of the world a picture of the box from `lo` to `hi` (x, z) shows: the box with a margin of a tenth (at
/// least 4 units) each way, widened to the page's shape about its middle.
pub fn shot_rect(lo: [f32; 2], hi: [f32; 2]) -> [f32; 4] {
    let margin = |d: f32| (d * 0.1).max(4.0);
    let (mx, mz) = (margin((hi[0] - lo[0]).abs()), margin((hi[1] - lo[1]).abs()));
    page_rect([lo[0].min(hi[0]) - mx, lo[1].min(hi[1]) - mz], [lo[0].max(hi[0]) + mx, lo[1].max(hi[1]) + mz])
}

/// The box from `lo` to `hi` (x, z) widened to the page's shape about its middle (at least 1 unit across).
pub fn page_rect(lo: [f32; 2], hi: [f32; 2]) -> [f32; 4] {
    let (cx, cz) = ((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5);
    let (mut w, mut h) = ((hi[0] - lo[0]).abs().max(1.0), (hi[1] - lo[1]).abs().max(1.0));
    let aspect = PAGE[0] / PAGE[1];
    if w / h > aspect {
        h = w / aspect;
    } else {
        w = h * aspect;
    }
    [cx - w * 0.5, cz - h * 0.5, cx + w * 0.5, cz + h * 0.5]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "neo-rs campaign 1
name \"The Reed Tales\"
world 91000
world 91001
start 91000 point 2
startpoint 2
act 2
kit off
flag 300 on
flag 12 off
value chapter 1
item 12 3
money 500
credits after
credit title \"The Reed Tales\"
credit heading \"Worlds\"
credit \"Me \\\"too\\\"\"
credit \"\"
";

    #[test]
    fn a_campaign_reads_and_writes_back() {
        let (c, errors) = Campaign::parse(SAMPLE);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(c.name, "The Reed Tales");
        assert_eq!(c.worlds, vec![91000, 91001]);
        assert_eq!(c.start, Some((91000, Some(2))));
        assert_eq!((c.start_point, c.act, c.kit, c.money), (Some(2), Some(2), false, 500));
        assert_eq!(c.flags, vec![(300, true), (12, false)]);
        assert_eq!(c.values, vec![("chapter".to_string(), 1)]);
        assert_eq!(c.items, vec![(12, 3)]);
        assert_eq!(c.credits, CreditsMode::After);
        assert_eq!(c.lines[2], Credit { style: CreditStyle::Name, text: "Me \"too\"".into() });
        assert_eq!(c.write(), SAMPLE);
        assert_eq!(Campaign::parse(&c.write()).0, c);
        // Left out: the kit, no act or start index, the credits before the game's.
        let (d, _) = Campaign::parse("neo-rs campaign 1\nstart 91003\n");
        assert_eq!((d.kit, d.act, d.start_point, d.credits, d.start), (true, None, None, CreditsMode::Before, Some((91003, None))));
        assert_eq!(d.write(), "neo-rs campaign 1\nstart 91003\n");
    }

    #[test]
    fn bad_campaign_lines_are_refused() {
        for bad in ["world 909", "start 1300", "startpoint 9", "act 5", "act 0", "kit maybe", "flag 70000 on", "flag 3 yes", "value 9x 1", "item 12 0", "item 12 100", "money -1", "credits first", "credit bold \"x\"", "credit \"a\\nb\"", "credit x", "start 91000 point", "colour 3", "world 91000 91001"] {
            let (_, errors) = Campaign::parse(&format!("{HEADER}\n{bad}\n"));
            assert_eq!(errors.len(), 1, "{bad}: {errors:?}");
            assert_eq!(errors[0].line, 2, "{bad}");
        }
        assert_eq!(Campaign::parse("neo-rs level 1\nstart 91000\n").1.len(), 1, "the header");
    }

    #[test]
    fn the_credits_go_before_after_or_alone() {
        let game: Vec<CreditRow> = vec![(Some(b"Game".to_vec()), 0, 1), (None, 5, 0)];
        let (mut c, _) = Campaign::parse("neo-rs campaign 1\ncredit title \"T\"\ncredit heading \"H\"\ncredit \"N\u{e9}\"\ncredit \" \"\n");
        assert_eq!(c.credit_rows(), vec![(Some(b"T".to_vec()), 0, 1), (Some(b"H".to_vec()), 2, 0), (Some(b"N?".to_vec()), 3, 0), (None, 0, 0)]);
        let all = c.credits_with(&game);
        assert_eq!(all.len(), 4 + CREDIT_GAP + 2);
        assert_eq!((&all[0], &all[4 + CREDIT_GAP]), (&(Some(b"T".to_vec()), 0, 1), &game[0]));
        c.credits = CreditsMode::After;
        let all = c.credits_with(&game);
        assert_eq!((&all[0], &all[2 + CREDIT_GAP]), (&game[0], &(Some(b"T".to_vec()), 0, 1)));
        c.credits = CreditsMode::Only;
        assert_eq!(c.credits_with(&game).len(), 4);
        assert_eq!(Campaign::default().credits_with(&game), game, "no lines: the game's own");
    }

    #[test]
    fn a_campaign_is_checked_against_its_worlds() {
        let worlds = |w: u32| -> Option<String> {
            match w {
                91000 => Some("neo-rs level 1\npoint 2 at 0 0 0\ndoor 3 go 91001 4 touch at 0 0 10 size 4 4 1\nevent 5 enter do exit 91002 1\n".into()),
                91001 => Some("neo-rs level 1\npoint 4 at 0 0 0\nevent 6 enter do credits\nevent 7 enter do go 91000 9\n".into()),
                91002 => Some("neo-rs level 1\n".into()),
                91005 => Some("neo-rs level 1\n".into()),
                _ => None,
            }
        };
        let (_, problems) = check("neo-rs campaign 1\nworld 91000\nworld 91001\nworld 91005\nstart 91000 point 2\n", &worlds);
        let says = |p: &[Problem], s: &str, error: bool| p.iter().any(|q| q.message.contains(s) && q.error == error);
        assert!(says(&problems, "leads to world 91002, which isn't one of the campaign's", false), "{problems:?}");
        assert!(says(&problems, "leads to point 9 of world 91000, which has no point 9", true), "{problems:?}");
        assert!(says(&problems, "no way leads to world 91005", false), "{problems:?}");
        assert!(!says(&problems, "rolls the credits", false), "{problems:?}");
        assert_eq!(problems.len(), 3, "{problems:?}");
        let (_, problems) = check("neo-rs campaign 1\nworld 91003\nstart 91002 point 7\ncredits only\n", &worlds);
        assert!(says(&problems, "world 91003 isn't made", true), "{problems:?}");
        assert!(says(&problems, "the start world 91002 has no world line", false), "{problems:?}");
        assert!(says(&problems, "which has no point 7", true), "{problems:?}");
        assert!(says(&problems, "no world's event rolls the credits", false), "{problems:?}");
        assert!(says(&problems, "there are no credit lines", false), "{problems:?}");
        assert!(says(&check("neo-rs campaign 1\n", &worlds).1, "the campaign has no start", true));
    }

    #[test]
    fn exits_map_icons_and_credits_in_a_level() {
        let text = "neo-rs level 1\nstart at 0 0 0\npoint 2 at 0 0 9\ndoor 3 go 91001 4 touch at 0 0 10 size 4 4 1\ndoor 4 go 91000 2 exit touch at 0 0 -10 size 4 4 1\nmapicon 5 side \"The \\\"old\\\" well\" at 1 0 2\nmapicon 6 treasure \"X\" at -3 1 4 turn 90 0 0\nevent 7 enter do exit 91001 2; credits\n";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(&e.pieces[&3], Piece::Door(d) if d.touch && !d.exit && d.to == Action::Go { pack: 91001, point: 4 }));
        assert!(matches!(&e.pieces[&4], Piece::Door(d) if d.touch && d.exit));
        assert_eq!(e.pieces[&5], Piece::MapIcon(le::MapIcon { place: le::Place { at: [1.0, 0.0, 2.0], ..Default::default() }, kind: 1, label: "The \"old\" well".into() }));
        assert!(matches!(&e.pieces[&6], Piece::MapIcon(m) if m.kind == 2 && m.place.turn[0] == 90.0));
        let Piece::Event(ev) = &e.pieces[&7] else { panic!() };
        assert_eq!(ev.actions, vec![Action::Exit { pack: 91001, point: 2 }, Action::Credits]);
        let w = e.write();
        assert_eq!(Edits::parse(&w).0, e, "{w}");
        for line in ["door 3 go 91001 4 touch at 0 0 10 size 4 4 1\n", "door 4 go 91000 2 exit touch at 0 0 -10 size 4 4 1\n", "mapicon 5 side \"The \\\"old\\\" well\" at 1 0 2\n", "event 7 enter do exit 91001 2; credits\n"] {
            assert!(w.contains(line), "{line}{w}");
        }
        assert_eq!(links(&e), vec![(3, 91001, Some(4)), (4, 91000, Some(2)), (7, 91001, Some(2))]);
        assert!(rolls_credits(&e));
        assert!(le::check(text, 91000, true).1.iter().all(|p| !p.error), "{:?}", le::check(text, 91000, true).1);
        // An exit to a point of this world that isn't there; a bad icon.
        assert!(le::check("neo-rs level 1\nstart at 0 0 0\nevent 1 enter do exit 91000 5\n", 91000, true).1.iter().any(|p| p.error && p.message.contains("goes to point 5 of this world")));
        for bad in ["mapicon 1 big \"x\"", "mapicon 1 main x", "mapicon 1 main \"a\\nb\"", "door 1 go 91000 0 touchy at 0 0 0"] {
            assert_eq!(Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.len(), 1, "{bad}");
        }
        // A campaign's game is marked in the progress.
        let p = le::Progress { campaign: true, ..Default::default() };
        let t = le::Progress::write_slots(&[(7, p.clone())]);
        assert!(t.contains("campaign\n"), "{t}");
        assert_eq!(le::Progress::parse_slots(&t).0, vec![(7, p)]);
    }

    #[test]
    fn a_map_picture_shows_its_rect() {
        let r = shot_rect([-10.0, -20.0], [30.0, 20.0]);
        // 40 by 40 and a margin of 4 each way: 48 high, widened to the page's shape.
        assert!(((r[3] - r[1]) - 48.0).abs() < 1e-4, "{r:?}");
        assert!(((r[2] - r[0]) / (r[3] - r[1]) - 512.0 / 448.0).abs() < 1e-5, "{r:?}");
        assert!(((r[0] + r[2]) * 0.5 - 10.0).abs() < 1e-4 && ((r[1] + r[3]) * 0.5).abs() < 1e-4, "{r:?}");
        let (x, y) = map_point(r, 10.0, 0.0);
        assert!((x - 256.0).abs() < 1e-3 && (y - 224.0).abs() < 1e-3);
        let (x, y) = map_point(r, r[0], r[3]);
        assert!(x.abs() < 1e-3 && (y - 448.0).abs() < 1e-3);
        // A wide box keeps its width.
        let w = shot_rect([0.0, 0.0], [200.0, 10.0]);
        assert!(((w[2] - w[0]) - 240.0).abs() < 1e-3, "{w:?}");
        let t = map_rect_text([-1.5, 2.0, 30.25, 40.0]);
        assert_eq!(t, "neo-rs map 1\nrect -1.5 2 30.25 40\n");
        assert_eq!(read_map_rect(&t), Some([-1.5, 2.0, 30.25, 40.0]));
        assert_eq!(read_map_rect("neo-rs map 1\nrect 1 2 1 4\n"), None, "no width");
        assert_eq!(read_map_rect("neo-rs map 1\nrect 1 2 x 4\n"), None);
    }
}
