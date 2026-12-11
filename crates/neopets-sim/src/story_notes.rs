//! The story notes (docs/EDITOR-ROADMAP.md part 84; this build's own, for AIs and people who write the user's worlds,
//! not the game's): one notes file for each campaign of the user's (beside its campaign file), or for a world of the
//! user's that is in no campaign (beside its level file). It holds the story so far, its places (worlds, a line each),
//! its characters (a name and a line each), its story flags and values with what each means, and a style for names and
//! lines. An AI reads it before writing a world's quests and lines and adds to it after, so that quests in different
//! worlds fit together.
//!
//! The file is Markdown, so that a person reads it as it is: a first line `HEADER` (a Markdown comment), a `#` title,
//! then sections under fixed `##` headings. The story so far and the style are free text; the other sections are
//! lists whose items are lines of the level files' own kind (quoted words quoted as they quote them):
//!
//! ```text
//! <!-- neo-rs notes 1 -->
//! # The Reed Tales
//!
//! ## The story so far
//!
//! The hero came to Reed Village to find his sister.
//!
//! ## Places
//!
//! - world 91000 "A fishing village on the lake, where it starts."
//!
//! ## Characters
//!
//! - character "Lucy" "The baker's daughter, worried about her neggs."
//!
//! ## Flags and values
//!
//! - flag 300 "the sword is mended"
//! - value neggs "how many of Lucy's neggs the hero has found"
//!
//! ## Style
//!
//! Short lines; villagers say "aye".
//! ```
//!
//! The flags' and values' lines are part 49's flag notes' own lines (`flags.txt`), read by the same reader
//! (`level_edit::read_flag_notes`) into the same `FlagNotes`: a line moves between the two files as it is. Sections with
//! other headings, and lines of a list that can't be read, are kept as they are (the latter are said, with a fix).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::level_edit::{self as le, FlagNotes, Word};

/// The notes file's first line.
pub const HEADER: &str = "<!-- neo-rs notes 1 -->";

/// A section of the notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
    Story,
    Places,
    Characters,
    Meanings,
    Style,
}

impl Section {
    pub const ALL: [Section; 5] = [Section::Story, Section::Places, Section::Characters, Section::Meanings, Section::Style];

    /// Its heading as the file writes it.
    pub fn heading(self) -> &'static str {
        match self {
            Section::Story => "The story so far",
            Section::Places => "Places",
            Section::Characters => "Characters",
            Section::Meanings => "Flags and values",
            Section::Style => "Style",
        }
    }

    /// The section a heading names (its own words, or a short form), any case.
    pub fn of_heading(h: &str) -> Option<Section> {
        match h.trim().trim_end_matches(':').trim().to_lowercase().as_str() {
            "the story so far" | "story so far" | "story" => Some(Section::Story),
            "places" => Some(Section::Places),
            "characters" => Some(Section::Characters),
            "flags and values" | "flags" | "values" | "meanings" => Some(Section::Meanings),
            "style" => Some(Section::Style),
            _ => None,
        }
    }

    /// How one of its list's lines is written (for the fix of a line that can't be read).
    fn form(self) -> &'static str {
        match self {
            Section::Places => "- world WORLD \"WHAT IT IS\"",
            Section::Characters => "- character \"NAME\" \"WHO THEY ARE, IN A LINE\" (its sheet under it: two spaces, then - who|talks|knows \"WORDS\" or - lives WORLD)",
            Section::Meanings => "- flag N \"WHAT IT MEANS\" or - value NAME \"WHAT IT MEANS\"",
            Section::Story | Section::Style => "free text",
        }
    }
}

/// A character of the story: a name and a line, and its sheet (part 82): who they are, how they talk, what they know,
/// and the world they live in. Empty words: not written yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Character {
    pub name: String,
    pub line: String,
    pub who: String,
    pub talks: String,
    pub knows: String,
    pub lives: Option<u32>,
}

impl Character {
    /// A field's words (`lives` has none: it is a number).
    pub fn field(&self, f: Field) -> &str {
        match f {
            Field::Line => &self.line,
            Field::Who => &self.who,
            Field::Talks => &self.talks,
            Field::Knows => &self.knows,
            Field::Lives => "",
        }
    }

    fn field_mut(&mut self, f: Field) -> &mut String {
        match f {
            Field::Who => &mut self.who,
            Field::Talks => &mut self.talks,
            Field::Knows => &mut self.knows,
            Field::Line | Field::Lives => &mut self.line,
        }
    }
}

/// A line of a list section that couldn't be read: kept as it is, and said.
#[derive(Clone, Debug, PartialEq)]
pub struct Loose {
    pub section: Section,
    /// Its line in the file (from 1).
    pub line: usize,
    pub text: String,
    pub why: String,
}

impl Loose {
    /// How to write it so that it reads.
    pub fn fix(&self) -> String {
        format!("write it as {} (or take it out of the list)", self.section.form())
    }
}

/// The notes as read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes {
    /// The `#` line's words.
    pub title: String,
    /// Text between the title and the first section, kept as it is.
    pub intro: String,
    pub story: String,
    /// Each world's line.
    pub places: BTreeMap<u32, String>,
    /// In the file's order.
    pub characters: Vec<Character>,
    /// What each story flag and value means (part 49's form of line).
    pub meanings: FlagNotes,
    pub style: String,
    /// Sections of other headings (the heading's words and the text under it), kept as they are.
    pub other: Vec<(String, String)>,
    pub loose: Vec<Loose>,
    /// While reading: the character the last `- character` line named.
    last_named: Option<usize>,
}

/// A text's lines joined again, the blank lines at its ends taken away.
fn joined(lines: &[&str]) -> String {
    lines.join("\n").trim_matches('\n').trim_end().to_string()
}

/// A list line's words after its `- `, or why it can't be read.
fn item_words(t: &str) -> Result<Vec<Word>, String> {
    le::words(t)
}

fn bare(w: Option<&Word>) -> Option<&str> {
    match w {
        Some(Word::Bare(s)) => Some(s),
        _ => None,
    }
}

fn quoted(w: Option<&Word>) -> Option<&str> {
    match w {
        Some(Word::Quoted(s)) => Some(s),
        _ => None,
    }
}

impl Notes {
    /// Notes read from their file's text. Lines it can't read are kept (`loose`) and said.
    pub fn read(text: &str) -> Notes {
        let mut n = Notes::default();
        // The file cut into its parts: before the first section, then each section's heading and lines.
        let mut head: Vec<&str> = Vec::new();
        let mut parts: Vec<(String, Vec<(usize, &str)>)> = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if let Some(h) = line.strip_prefix("## ") {
                parts.push((h.trim().to_string(), Vec::new()));
            } else if let Some((_, body)) = parts.last_mut() {
                body.push((i + 1, line));
            } else {
                head.push(line);
            }
        }
        let mut intro = Vec::new();
        for l in head {
            let t = l.trim();
            if t.starts_with("<!--") && t.contains("neo-rs notes") {
                continue;
            }
            match l.strip_prefix("# ") {
                Some(title) if n.title.is_empty() && intro.iter().all(|x: &&str| x.trim().is_empty()) => n.title = title.trim().to_string(),
                _ => intro.push(l),
            }
        }
        n.intro = joined(&intro);
        let add_text = |to: &mut String, more: String| {
            if more.is_empty() {
                return;
            }
            if !to.is_empty() {
                to.push_str("\n\n");
            }
            to.push_str(&more);
        };
        for (heading, body) in parts {
            let lines: Vec<&str> = body.iter().map(|(_, l)| *l).collect();
            match Section::of_heading(&heading) {
                Some(Section::Story) => add_text(&mut n.story, joined(&lines)),
                Some(Section::Style) => add_text(&mut n.style, joined(&lines)),
                None => n.other.push((heading, joined(&lines))),
                Some(s) => {
                    // The character the lines under it are about (part 82's sheets).
                    let mut under: Option<usize> = None;
                    for (at, l) in body {
                        if l.trim().is_empty() {
                            continue;
                        }
                        let r = if l.starts_with(char::is_whitespace) && s == Section::Characters { n.read_sheet(under, l) } else { n.read_item(s, l) };
                        match r {
                            Ok(()) if s == Section::Characters && !l.starts_with(char::is_whitespace) => under = n.last_named.take(),
                            Ok(()) => {}
                            Err(why) => {
                                if !l.starts_with(char::is_whitespace) {
                                    under = None;
                                }
                                n.loose.push(Loose { section: s, line: at, text: l.to_string(), why });
                            }
                        }
                    }
                }
            }
        }
        n
    }

    /// A line of a character's sheet, under its `- character` line (part 82): `- who|talks|knows "WORDS"` or `- lives
    /// WORLD`.
    fn read_sheet(&mut self, under: Option<usize>, l: &str) -> Result<(), String> {
        let Some(k) = under else { return Err("a line of a sheet with no character above it".into()) };
        let Some(t) = l.trim_start().strip_prefix("- ").or_else(|| l.trim_start().strip_prefix("* ")) else {
            return Err("it isn't an item of the character's sheet (a line starting with \"- \")".into());
        };
        let w = item_words(t)?;
        let c = &mut self.characters[k];
        match (bare(w.first()).and_then(Field::of_word), w.get(1), w.len()) {
            (Some(Field::Lives), Some(Word::Bare(n)), 2) => match n.parse::<u32>() {
                Ok(world) => {
                    c.lives = Some(world);
                    Ok(())
                }
                Err(_) => Err(format!("lives is a world's number, not \"{n}\"")),
            },
            (Some(f), Some(Word::Quoted(x)), 2) if f != Field::Lives && f != Field::Line => {
                if x.contains('\n') {
                    return Err("its words are more than one line".into());
                }
                *c.field_mut(f) = x.trim().to_string();
                Ok(())
            }
            _ => Err("a sheet's line is who, talks or knows with its words in quotes, or lives and a world's number".into()),
        }
    }

    /// One line of a list section read into the notes.
    fn read_item(&mut self, s: Section, l: &str) -> Result<(), String> {
        let Some(t) = l.trim_start().strip_prefix("- ").or_else(|| l.trim_start().strip_prefix("* ")) else {
            return Err("it isn't an item of the list (a line starting with \"- \")".into());
        };
        if l.starts_with(char::is_whitespace) {
            return Err("an item under an item: this list has none".into());
        }
        let w = item_words(t)?;
        let one_line = |s: &str| if s.contains('\n') { Err("its words are more than one line".to_string()) } else { Ok(()) };
        match s {
            Section::Places => match (bare(w.first()), bare(w.get(1)).and_then(|x| x.parse::<u32>().ok()), quoted(w.get(2)), w.len()) {
                (Some("world"), Some(world), Some(line), 3) => {
                    one_line(line)?;
                    self.places.insert(world, line.trim().to_string());
                    Ok(())
                }
                _ => Err("a place is a world's number and its line in quotes".into()),
            },
            Section::Characters => match (bare(w.first()), quoted(w.get(1)), w.len()) {
                (Some("character"), Some(name), 2 | 3) if !name.trim().is_empty() => {
                    let line = match w.get(2) {
                        None => String::new(),
                        Some(Word::Quoted(x)) => x.trim().to_string(),
                        Some(_) => return Err("a character's line is in quotes".into()),
                    };
                    one_line(name)?;
                    one_line(&line)?;
                    let c = self.character_mut(name.trim());
                    c.line = line;
                    let k = self.characters.iter().position(|c| c.name.eq_ignore_ascii_case(name.trim()));
                    self.last_named = k;
                    Ok(())
                }
                _ => Err("a character is a name in quotes, then a line in quotes".into()),
            },
            Section::Meanings => {
                let one = le::read_flag_notes(t);
                if let Some(f) = one.flags.keys().next() {
                    if u32::from(crate::save::FLAGS) <= *f {
                        return Err(format!("the game's story flags are 0 to {}", crate::save::FLAGS - 1));
                    }
                }
                if one.flags.is_empty() && one.values.is_empty() {
                    return Err("a meaning is flag N or value NAME, then what it means in quotes".into());
                }
                self.meanings.flags.extend(one.flags);
                self.meanings.values.extend(one.values);
                Ok(())
            }
            Section::Story | Section::Style => Ok(()),
        }
    }

    /// The character of that name (any case), made at the end of the list when there is none.
    fn character_mut(&mut self, name: &str) -> &mut Character {
        let k = match self.characters.iter().position(|c| c.name.eq_ignore_ascii_case(name)) {
            Some(k) => k,
            None => {
                self.characters.push(Character { name: name.to_string(), ..Character::default() });
                self.characters.len() - 1
            }
        };
        &mut self.characters[k]
    }

    /// The character of that name (any case).
    pub fn character(&self, name: &str) -> Option<&Character> {
        self.characters.iter().find(|c| c.name.eq_ignore_ascii_case(name.trim()))
    }

    /// What a story flag means, as the notes say.
    pub fn flag(&self, f: u32) -> Option<&str> {
        self.meanings.flags.get(&f).map(String::as_str)
    }

    /// What a value means, as the notes say.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.meanings.values.get(name).map(String::as_str)
    }

    /// The notes as their file writes them: every section under its heading (the empty ones too, so that a reader sees
    /// what goes where), then the sections of other headings; lines that couldn't be read at the end of their section.
    pub fn write(&self) -> String {
        let mut s = format!("{HEADER}\n# {}\n", if self.title.trim().is_empty() { "Story notes" } else { self.title.trim() });
        if !self.intro.is_empty() {
            let _ = write!(s, "\n{}\n", self.intro);
        }
        for sec in Section::ALL {
            let _ = write!(s, "\n## {}\n\n", sec.heading());
            let mut body = String::new();
            match sec {
                Section::Story => body = self.story.clone(),
                Section::Style => body = self.style.clone(),
                Section::Places => {
                    for (w, l) in &self.places {
                        let _ = writeln!(body, "- world {w} {}", le::quote(l));
                    }
                }
                Section::Characters => {
                    for c in &self.characters {
                        let _ = write!(body, "- character {}", le::quote(&c.name));
                        if !c.line.is_empty() {
                            let _ = write!(body, " {}", le::quote(&c.line));
                        }
                        body.push('\n');
                        // Its sheet (part 82), under it.
                        for f in [Field::Who, Field::Talks, Field::Knows] {
                            let t = c.field(f);
                            if !t.is_empty() {
                                let _ = writeln!(body, "  - {} {}", f.word(), le::quote(t));
                            }
                        }
                        if let Some(w) = c.lives {
                            let _ = writeln!(body, "  - lives {w}");
                        }
                    }
                }
                Section::Meanings => {
                    let t = le::flag_notes_text(&self.meanings);
                    for l in t.lines().skip(1) {
                        let _ = writeln!(body, "- {l}");
                    }
                }
            }
            for x in self.loose.iter().filter(|x| x.section == sec) {
                let _ = writeln!(body, "{}", x.text);
            }
            let body = body.trim_end();
            if !body.is_empty() {
                let _ = writeln!(s, "{body}");
            }
        }
        for (h, t) in &self.other {
            let _ = write!(s, "\n## {h}\n\n");
            if !t.is_empty() {
                let _ = writeln!(s, "{t}");
            }
        }
        s
    }

    /// Changes made to the notes, all or none: the notes after them and what each did, or the first refused (its
    /// place in the list, what is wrong and how to put it right).
    pub fn apply(&self, changes: &[Change]) -> Result<(Notes, Vec<String>), Refused> {
        let mut n = self.clone();
        let mut done = Vec::new();
        for (i, c) in changes.iter().enumerate() {
            let r = n.apply_one(c).map_err(|(error, fix)| Refused { index: i, error, fix })?;
            done.push(r);
        }
        Ok((n, done))
    }

    fn apply_one(&mut self, c: &Change) -> Result<String, (String, String)> {
        let one_line = |what: &str, t: &str| {
            if t.contains('\n') {
                Err((format!("{what} is more than one line"), "write it on one line (the story so far, the style and a section of your own may have several)".to_string()))
            } else {
                Ok(())
            }
        };
        let set_text = |to: &mut String, text: &str, add: bool, what: &str| -> String {
            let t = text.trim();
            if add {
                if !t.is_empty() {
                    if !to.is_empty() {
                        to.push_str("\n\n");
                    }
                    to.push_str(t);
                }
                format!("{what}: a paragraph added")
            } else {
                *to = t.to_string();
                if t.is_empty() { format!("{what} cleared") } else { format!("{what} set") }
            }
        };
        Ok(match c {
            Change::Title(t) => {
                one_line("the title", t)?;
                self.title = t.trim().to_string();
                "the title set".to_string()
            }
            Change::Story { text, add } => set_text(&mut self.story, text, *add, "the story so far"),
            Change::Style { text, add } => set_text(&mut self.style, text, *add, "the style"),
            Change::Place { world, line } => {
                one_line("a place's line", line)?;
                if *world == 0 {
                    return Err(("world 0 isn't a world".into(), "give the world's number (your worlds are 91000 to 91999)".into()));
                }
                if line.trim().is_empty() {
                    self.places.remove(world);
                    format!("world {world} taken off the places")
                } else {
                    self.places.insert(*world, line.trim().to_string());
                    format!("world {world}'s line set")
                }
            }
            Change::Character { name, field, text } => {
                let name = name.trim();
                if name.is_empty() {
                    return Err(("a character with no name".into(), "give the character's name, as it is said over the dialogue box".into()));
                }
                one_line("a character's name", name)?;
                one_line(&format!("a character's {}", field.word()), text)?;
                let t = text.trim();
                match field {
                    Field::Lives if t.is_empty() => {
                        self.character_mut(name).lives = None;
                        format!("{name}'s world taken away")
                    }
                    Field::Lives => match t.parse::<u32>() {
                        Ok(w) if w > 0 => {
                            self.character_mut(name).lives = Some(w);
                            format!("{name}'s world set")
                        }
                        _ => return Err((format!("lives is a world's number, not \"{t}\""), "give the number of the world the character lives in (your worlds are 91000 to 91999)".into())),
                    },
                    f => {
                        *self.character_mut(name).field_mut(*f) = t.to_string();
                        format!("{name}'s {} {}", f.word(), if t.is_empty() { "taken away" } else { "set" })
                    }
                }
            }
            Change::Forget(name) => {
                let before = self.characters.len();
                self.characters.retain(|c| !c.name.eq_ignore_ascii_case(name.trim()));
                if self.characters.len() == before {
                    let names: Vec<String> = self.characters.iter().map(|c| format!("\"{}\"", c.name)).collect();
                    return Err((format!("the notes have no character \"{}\"", name.trim()), if names.is_empty() { "the notes have no characters yet".to_string() } else { format!("give one of theirs: {}", names.join(", ")) }));
                }
                format!("{} taken off the characters", name.trim())
            }
            Change::Flag { flag, meaning } => {
                one_line("a flag's meaning", meaning)?;
                if u32::from(crate::save::FLAGS) <= *flag {
                    return Err((format!("flag {flag} isn't one of the game's story flags"), format!("give a story flag from 0 to {}", crate::save::FLAGS - 1)));
                }
                let m = meaning.trim().replace('"', "'");
                if m.is_empty() {
                    self.meanings.flags.remove(flag);
                    format!("flag {flag}'s meaning taken away")
                } else {
                    self.meanings.flags.insert(*flag, m);
                    format!("flag {flag}'s meaning set")
                }
            }
            Change::Value { name, meaning } => {
                one_line("a value's meaning", meaning)?;
                if !le::value_name_ok(name) || le::TEXT_NAMES.contains(&name.as_str()) {
                    return Err((format!("\"{name}\" isn't a value's name"), "give a value's name as the level's actions give it: letters, digits and _, not first a digit (and not money, hp, maxhp, time, clock or players)".into()));
                }
                let m = meaning.trim().replace('"', "'");
                if m.is_empty() {
                    self.meanings.values.remove(name);
                    format!("value {name}'s meaning taken away")
                } else {
                    self.meanings.values.insert(name.clone(), m);
                    format!("value {name}'s meaning set")
                }
            }
            Change::Section { heading, text } => {
                let h = heading.trim();
                one_line("a section's heading", h)?;
                if h.is_empty() {
                    return Err(("a section with no heading".into(), "give the section's heading".into()));
                }
                if let Some(s) = Section::of_heading(h) {
                    return Err((format!("\"{h}\" is the notes' own section {}", s.heading()), "change it with its own change (story, place, character, flag, value or style)".into()));
                }
                let t = text.trim().to_string();
                match self.other.iter().position(|(x, _)| x.eq_ignore_ascii_case(h)) {
                    Some(k) if t.is_empty() => {
                        self.other.remove(k);
                        format!("section \"{h}\" taken away")
                    }
                    Some(k) => {
                        self.other[k].1 = t;
                        format!("section \"{h}\" set")
                    }
                    None if t.is_empty() => return Err((format!("the notes have no section \"{h}\""), "give the heading of one of the notes' own sections".into())),
                    None => {
                        self.other.push((h.to_string(), t));
                        format!("section \"{h}\" added")
                    }
                }
            }
        })
    }
}

/// A field of a character that a change sets: its line, and its sheet's (part 82).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Line,
    Who,
    Talks,
    Knows,
    Lives,
}

impl Field {
    pub const ALL: [Field; 5] = [Field::Line, Field::Who, Field::Talks, Field::Knows, Field::Lives];

    pub fn word(self) -> &'static str {
        match self {
            Field::Line => "line",
            Field::Who => "who",
            Field::Talks => "talks",
            Field::Knows => "knows",
            Field::Lives => "lives",
        }
    }

    pub fn of_word(w: &str) -> Option<Field> {
        Field::ALL.into_iter().find(|f| f.word() == w)
    }
}

/// One change to the notes. An empty text takes an entry away.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Title(String),
    /// The story so far set, or (`add`) a paragraph added to it.
    Story { text: String, add: bool },
    Style { text: String, add: bool },
    Place { world: u32, line: String },
    Character { name: String, field: Field, text: String },
    /// A character taken off the list.
    Forget(String),
    Flag { flag: u32, meaning: String },
    Value { name: String, meaning: String },
    /// A section of the user's own: its heading and text.
    Section { heading: String, text: String },
}

/// A change refused: which (from 0), what is wrong and how to put it right.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub index: usize,
    pub error: String,
    pub fix: String,
}

/// How the changes are written as words (`--level-notes ... set ...`, the script's `notes set ...`).
pub const CHANGE_FORMS: &str = "set story|style|title TEXT, add story|style TEXT, set place WORLD TEXT, set character NAME [line|who|talks|knows|lives] TEXT, set flag N TEXT, set value NAME TEXT, set section HEADING TEXT, or remove place WORLD|character NAME|flag N|value NAME|section HEADING";

/// A change from its words: `set flag 300 the sword is mended` (the words after the key are its text, joined by
/// spaces; a quoted text is one word), `add story ...`, `remove flag 300`. Err: what is wrong, and the forms.
pub fn change_from_words(words: &[String]) -> Result<Change, (String, String)> {
    let fix = || format!("write it as {CHANGE_FORMS}");
    let w = |k: usize| words.get(k).map(String::as_str);
    // The words after the key, joined; quotes round them all (a shell that passed them on) taken off.
    let rest = |k: usize| {
        let t = words.get(k..).map(|r| r.join(" ")).unwrap_or_default();
        match t.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
            Some(inner) if !inner.contains('"') => inner.to_string(),
            _ => t,
        }
    };
    let number = |k: usize, what: &str| -> Result<u32, (String, String)> {
        let x = w(k).ok_or_else(|| (format!("{what} is missing"), fix()))?;
        x.parse::<u32>().map_err(|_| (format!("{what} is a number, not \"{x}\""), fix()))
    };
    let key = |k: usize, what: &str| -> Result<String, (String, String)> { w(k).filter(|x| !x.trim().is_empty()).map(str::to_string).ok_or_else(|| (format!("{what} is missing"), fix())) };
    let verb = w(0).unwrap_or("");
    let remove = verb == "remove";
    if !matches!(verb, "set" | "add" | "remove") {
        return Err((format!("\"{verb}\": a change starts with set, add or remove"), fix()));
    }
    let text = |k: usize| if remove { String::new() } else { rest(k) };
    match (verb, w(1).unwrap_or("")) {
        ("set" | "add", "story") => Ok(Change::Story { text: rest(2), add: verb == "add" }),
        ("set" | "add", "style") => Ok(Change::Style { text: rest(2), add: verb == "add" }),
        ("set", "title") => Ok(Change::Title(rest(2))),
        ("set" | "remove", "place") => Ok(Change::Place { world: number(2, "the world")?, line: text(3) }),
        ("remove", "character") => Ok(Change::Forget(key(2, "the character's name")?)),
        ("set", "character") => {
            let name = key(2, "the character's name")?;
            match w(3).and_then(Field::of_word) {
                Some(field) => Ok(Change::Character { name, field, text: rest(4) }),
                None => Ok(Change::Character { name, field: Field::Line, text: rest(3) }),
            }
        }
        ("set" | "remove", "flag") => Ok(Change::Flag { flag: number(2, "the flag")?, meaning: text(3) }),
        ("set" | "remove", "value") => Ok(Change::Value { name: key(2, "the value's name")?, meaning: text(3) }),
        ("set" | "remove", "section") => Ok(Change::Section { heading: key(2, "the section's heading")?, text: text(3) }),
        (_, what) => Err((format!("\"{verb} {what}\" isn't a change of the notes"), fix())),
    }
}

/// A line's words as a change takes them: quoted words are one word each (`set character "Sir Aldwin" line "..."`).
pub fn split_words(line: &str) -> Result<Vec<String>, String> {
    Ok(le::words(line)?
        .into_iter()
        .map(|w| match w {
            Word::Bare(s) | Word::Quoted(s) => s,
            Word::Semi => ";".to_string(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "<!-- neo-rs notes 1 -->
# The Reed Tales

Notes for the two glens.

## The story so far

The hero came to Reed Village to find his sister.

She was last seen at the mill.

## Places

- world 91000 \"A fishing village on the lake, where it starts.\"
- world 91001 \"The old mill north of the village.\"
the mill burned down once

## Characters

- character \"Lucy\" \"The baker's daughter, worried about her neggs.\"
- character \"Sir Aldwin\"

## Flags and values

- flag 300 \"the sword is mended\"
- value neggs \"how many of Lucy's neggs the hero has found\"
- flag 9000 \"no such flag\"

## Style

Short lines. Villagers say \"aye\".

## Ideas

A boat race later.
";

    fn without_loose(n: &Notes) -> Notes {
        Notes { loose: Vec::new(), ..n.clone() }
    }

    #[test]
    fn the_file_reads_into_its_parts() {
        let n = Notes::read(FILE);
        assert_eq!(n.title, "The Reed Tales");
        assert_eq!(n.intro, "Notes for the two glens.");
        assert_eq!(n.story, "The hero came to Reed Village to find his sister.\n\nShe was last seen at the mill.");
        assert_eq!(n.places.get(&91001).map(String::as_str), Some("The old mill north of the village."));
        assert_eq!(n.characters, vec![Character { name: "Lucy".into(), line: "The baker's daughter, worried about her neggs.".into(), ..Character::default() }, Character { name: "Sir Aldwin".into(), line: String::new(), ..Character::default() }]);
        assert_eq!((n.flag(300), n.value("neggs")), (Some("the sword is mended"), Some("how many of Lucy's neggs the hero has found")));
        assert_eq!(n.style, "Short lines. Villagers say \"aye\".");
        assert_eq!(n.other, vec![("Ideas".to_string(), "A boat race later.".to_string())]);
        // The lines that can't be read are kept, each with its line and why.
        assert_eq!(n.loose.len(), 2, "{:?}", n.loose);
        assert_eq!((n.loose[0].section, n.loose[0].line), (Section::Places, 16));
        assert!(n.loose[1].why.contains("0 to 742") && n.loose[1].fix().contains("- flag N"), "{:?}", n.loose[1]);
    }

    #[test]
    fn written_and_read_again_it_is_the_same() {
        let n = Notes::read(FILE);
        let text = n.write();
        assert!(text.starts_with("<!-- neo-rs notes 1 -->\n# The Reed Tales\n\nNotes for the two glens.\n\n## The story so far\n"), "{text}");
        assert!(text.contains("## Places\n\n- world 91000 \"A fishing village on the lake, where it starts.\"\n- world 91001 \"The old mill north of the village.\"\nthe mill burned down once\n"), "{text}");
        assert!(text.contains("## Flags and values\n\n- flag 300 \"the sword is mended\"\n- value neggs \"how many of Lucy's neggs the hero has found\"\n- flag 9000"), "{text}");
        assert!(text.ends_with("## Ideas\n\nA boat race later.\n"), "{text}");
        let again = Notes::read(&text);
        assert_eq!(without_loose(&again), without_loose(&n));
        assert_eq!(again.loose.iter().map(|l| &l.text).collect::<Vec<_>>(), n.loose.iter().map(|l| &l.text).collect::<Vec<_>>());
        assert_eq!(again.write(), text);
        // An empty file is written with every section's heading.
        let empty = Notes::default().write();
        assert_eq!(empty, "<!-- neo-rs notes 1 -->\n# Story notes\n\n## The story so far\n\n\n## Places\n\n\n## Characters\n\n\n## Flags and values\n\n\n## Style\n\n");
        assert_eq!(Notes::read(&empty), Notes { title: "Story notes".into(), ..Notes::default() });
    }

    #[test]
    fn a_characters_sheet_reads_and_writes() {
        let text = "## Characters\n\n- character \"Lucy\" \"The baker's daughter.\"\n  - who \"Nineteen.\"\n  - talks \"Warm; calls the hero love.\"\n  - lives 91000\n  - hair \"red\"\n- character \"Bob\"\n  - knows \"Where the key is.\"\n";
        let n = Notes::read(text);
        let lucy = n.character("lucy").unwrap();
        assert_eq!((lucy.who.as_str(), lucy.talks.as_str(), lucy.knows.as_str(), lucy.lives), ("Nineteen.", "Warm; calls the hero love.", "", Some(91000)));
        assert_eq!(n.character("Bob").unwrap().knows, "Where the key is.");
        assert_eq!(n.loose.len(), 1, "{:?}", n.loose);
        assert!(n.loose[0].text.contains("hair"));
        let w = n.write();
        assert!(w.contains("- character \"Lucy\" \"The baker's daughter.\"\n  - who \"Nineteen.\"\n  - talks \"Warm; calls the hero love.\"\n  - lives 91000\n"), "{w}");
        assert_eq!(Notes::read(&w).characters, n.characters);
        // A sheet's line with no character above it.
        assert_eq!(Notes::read("## Characters\n  - who \"x\"\n").loose.len(), 1);
        // Changed: each field, and lives a number.
        let words = |s: &str| change_from_words(&split_words(s).unwrap()).unwrap();
        let (m, _) = n.apply(&[words("set character Lucy talks \"Short and kind.\""), words("set character Lucy lives 91001"), words("set character Bob who")]).unwrap();
        assert_eq!((m.character("Lucy").unwrap().talks.as_str(), m.character("Lucy").unwrap().lives), ("Short and kind.", Some(91001)));
        assert!(n.apply(&[words("set character Lucy lives far")]).unwrap_err().error.contains("world's number"));
    }

    #[test]
    fn the_flag_lines_are_part_49s() {
        // The same line in flags.txt and in the notes means the same.
        let line = "flag 300 \"the sword is mended\"";
        let flags = le::read_flag_notes(&format!("{}\n{line}\n", le::FLAG_NOTES_HEADER));
        let n = Notes::read(&format!("## Flags and values\n- {line}\n"));
        assert_eq!(n.meanings, flags);
    }

    #[test]
    fn changes_go_in_all_or_none() {
        let n = Notes::read(FILE);
        let words = |s: &str| change_from_words(&split_words(s).unwrap()).unwrap();
        let (m, done) = n
            .apply(&[
                words("set flag 301 \"the mill's key is found\""),
                words("set flag 300"),
                words("add story The hero found the key."),
                words("set character \"Sir Aldwin\" A knight of Meridell."),
                words("set character Lucy line \"Now a baker herself.\""),
                words("set place 91002 \"The lake shore.\""),
                words("remove value neggs"),
                words("set section Ideas \"A boat race, then a fair.\""),
            ])
            .unwrap();
        assert_eq!(done.len(), 8);
        assert_eq!((m.flag(301), m.flag(300), m.value("neggs")), (Some("the mill's key is found"), None, None));
        assert!(m.story.ends_with("at the mill.\n\nThe hero found the key."), "{}", m.story);
        assert_eq!(m.character("sir aldwin").map(|c| c.line.as_str()), Some("A knight of Meridell."));
        assert_eq!(m.character("Lucy").map(|c| c.line.as_str()), Some("Now a baker herself."));
        assert_eq!((m.places.len(), m.other[0].1.as_str()), (3, "A boat race, then a fair."));
        // One change refused: none goes in, and the refusal says which, what and how.
        let r = n.apply(&[words("set flag 5 \"fine\""), words("set flag 800 \"too high\"")]).unwrap_err();
        assert_eq!(r.index, 1);
        assert!(r.error.contains("flag 800") && r.fix.contains("0 to 742"), "{r:?}");
        let r = n.apply(&[words("set value 9lives \"x\"")]).unwrap_err();
        assert!(r.error.contains("isn't a value's name"), "{r:?}");
        let r = n.apply(&[words("remove character Nobody")]).unwrap_err();
        assert!(r.fix.contains("\"Lucy\""), "{r:?}");
        let r = n.apply(&[Change::Flag { flag: 1, meaning: "two\nlines".into() }]).unwrap_err();
        assert!(r.error.contains("more than one line"), "{r:?}");
        assert!(n.apply(&[words("set section Places \"x\"")]).is_err());
        // Words given as a shell gives them (each its own word, or the text quoted as one).
        let given = |w: &[&str]| change_from_words(&w.iter().map(|x| x.to_string()).collect::<Vec<_>>()).unwrap();
        assert_eq!(given(&["set", "character", "Sir Aldwin", "\"A knight.\""]), Change::Character { name: "Sir Aldwin".into(), field: Field::Line, text: "A knight.".into() });
        assert_eq!(given(&["set", "flag", "3", "the", "bell"]), Change::Flag { flag: 3, meaning: "the bell".into() });
        // Words that aren't a change.
        assert!(change_from_words(&split_words("set colour 3 red").unwrap()).unwrap_err().1.contains("set flag N TEXT"));
        assert!(change_from_words(&split_words("set flag x red").unwrap()).unwrap_err().0.contains("a number"));
    }
}
