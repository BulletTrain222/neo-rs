//! Text that fits (docs/EDITOR-ROADMAP.md part 76; this build's own tool, for AIs and people who write a level's
//! lines). Each piece of a level's text is measured with the game's own text layout (SPEC-0022 Text layout and glyph
//! drawing: the font's advances and the break search at a wrap width) against the place the game shows it, through the
//! same functions the app draws with: the dialogue box (hud_view.rs `box_lines` and `box_layout`, SPEC-0022 Dialogue
//! box layout), a question's two choices (`prompt_group`), the HUD's button prompts (`CAPTION_CELLS`, SPEC-0023
//! sections 30 and 33), the screen message (`message_lines`), the journal's rows (menus.rs's fonts and row words,
//! play/quests.rs `journal_lines`, SPEC-0035 section 14.3 and `neopets_sim::mappage::layout`), a sign's board
//! (sign_text.rs `board_layout`) and the counters' lines in the quest list (quest_view.rs, in Bevy's default font).
//! The fonts and the box's words are read from the disc at run time; nothing of the game's is kept here.
//!
//! What the game does with words too long for their place, and so what counts as not fitting:
//! - The dialogue box (a `say`, a `text`, a conversation's node, a sign read) wraps and grows, 10 pixels up and 11
//!   down a line. It never pages a level's words: only the disc's own stop codes page, and a level's words have none.
//!   From the eighth line its Next or Finish row is under the bottom of the 448-line screen, so more lines than the
//!   box shows with that row (7) don't fit.
//! - The screen message wraps at 448 pixels and shows its first 3 lines: the rest is cut.
//! - The journal wraps a quest's words and a row shows the lines it has room for (at most 18, for the row at the
//!   top): the rest is cut.
//! - A button prompt, a question's two choices, the speaker's name and the journal's title are one line each and are
//!   not wrapped: past their room they run into what is beside them or off the screen.
//! - A counter's line wraps in the quest list's box, taking more than one line.
//!
//! Characters: the box, the message, the prompts and the signs show plain ASCII (anything else is a question mark,
//! play/quests.rs `box_bytes`); the journal also takes Latin-1 (menus.rs `journal_bytes`; its font has the accented
//! vowels); a character whose code has no glyph in the font draws nothing; in the dialogue font `@ # ^ ~ _ = $` are
//! the button and NeoPoints icons (SPEC-0022 Fonts). Each `{NAME}` is measured as `STAND_IN`.

use crate::hud_view::{self, CANVAS, PROMPT_ICON};
use crate::play::quests;
use crate::play::BoxWords;
use neopets_data::frontend::Frontend;
use neopets_sim::level_edit::{self as le, Action, Edits, NodeNext, Piece, Problem, Speaker, Thing};
use serde_json::{json, Value};

/// What a `{NAME}` value is measured as.
pub const STAND_IN: i32 = 999;

/// Where a piece of text is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The dialogue box: `say`, `text`, a conversation's node.
    Dialogue,
    /// A sign's words: the dialogue box when it is read, and its board.
    Sign,
    /// The screen message (`message`).
    Message,
    /// A quest's words in the journal (`quest "NAME" "WORDS"`, a quest's steps and its `about`).
    Journal,
    /// A quest's name, the journal row's title.
    Title,
    /// A button prompt of the HUD, by slot (`le::PROMPT_BUTTONS`).
    Prompt(usize),
    /// One of a question's two choices: 0 the first (Circle, on the right), 1 the second (Triangle, on the left).
    Choice(usize),
    /// The speaker's name over the dialogue box.
    Name,
    /// A counter's line at the top of the quest list (`counter NAME "LABEL"`).
    Counter,
}

impl Place {
    /// The place's word (`--where`).
    pub fn word(self) -> &'static str {
        match self {
            Place::Dialogue => "dialogue",
            Place::Sign => "sign",
            Place::Message => "message",
            Place::Journal => "journal",
            Place::Title => "title",
            Place::Prompt(_) => "prompt",
            Place::Choice(_) => "choice",
            Place::Name => "name",
            Place::Counter => "counter",
        }
    }

    /// A place by its word, with `button` for a prompt (l1, l2, r1, r2, square, cross; square when left out) or a
    /// choice (circle or first, triangle or second; circle when left out).
    pub fn from_word(w: &str, button: Option<&str>) -> Result<Place, String> {
        Ok(match w {
            "dialogue" | "say" | "text" | "talk" => Place::Dialogue,
            "sign" => Place::Sign,
            "message" => Place::Message,
            "journal" | "quest" | "step" => Place::Journal,
            "title" => Place::Title,
            "name" | "speaker" => Place::Name,
            "counter" => Place::Counter,
            "prompt" => {
                let b = button.unwrap_or("square");
                Place::Prompt(le::PROMPT_BUTTONS.iter().position(|x| *x == b).ok_or_else(|| format!("no button prompt \"{b}\" (l1, l2, r1, r2, square or cross)"))?)
            }
            "choice" => Place::Choice(match button.unwrap_or("circle") {
                "circle" | "first" | "1" => 0,
                "triangle" | "second" | "2" => 1,
                b => return Err(format!("no choice \"{b}\" (circle or triangle)")),
            }),
            _ => return Err(format!("no place \"{w}\" (dialogue, prompt, choice, sign, message, journal, title, counter or name)")),
        })
    }

    /// The font it is drawn in (front-end font ids; the counter's isn't one of the game's).
    fn font(self, m: &Measures) -> usize {
        match self {
            Place::Dialogue | Place::Sign | Place::Message | Place::Name | Place::Counter => 0,
            Place::Prompt(_) | Place::Choice(_) => 1,
            Place::Journal => crate::menus::objective_font(m.fe).map_or(2, |f| f.0),
            Place::Title => crate::menus::title_font(m.fe).unwrap_or(0),
        }
    }

    /// The letter spacing it is drawn with.
    fn spacing(self) -> i32 {
        match self {
            Place::Prompt(k) => hud_view::CAPTION_SPACING[k.min(5)],
            Place::Choice(_) | Place::Name => -1,
            _ => 0,
        }
    }

    /// One line, not wrapped.
    fn one_line(self) -> bool {
        matches!(self, Place::Title | Place::Prompt(_) | Place::Choice(_) | Place::Name)
    }

    /// The words as the place's font gets them: ASCII (anything else a question mark), or Latin-1 in the journal.
    fn bytes(self, t: &str) -> Vec<u8> {
        match self {
            Place::Journal | Place::Title => crate::menus::journal_bytes(t),
            _ => quests::box_bytes(t),
        }
    }
}

/// What text is measured against, read from the disc: the front end's fonts and nodes, the box's words, the journal's
/// row words, and the design tables (the items' names a quest's rewards show).
pub struct Measures<'a> {
    pub fe: &'a Frontend,
    pub words: BoxWords,
    pub row_wrap: i32,
    pub bar_width: f32,
    pub design: Option<&'a neopets_data::design::DesignTables>,
}

/// The same, owned: read once from the disc (`load`), kept by a caller that measures many texts (the MCP server).
pub struct DiscText {
    pub fe: Frontend,
    pub words: BoxWords,
    pub rows: crate::menus::RowWords,
    pub design: Option<neopets_data::design::DesignTables>,
}

/// The disc's measures, read the first time they are asked for and kept (the level checker and the MCP server ask
/// often); a failure is tried again the next time.
pub fn disc() -> Result<&'static DiscText, String> {
    static DISC: std::sync::OnceLock<DiscText> = std::sync::OnceLock::new();
    if let Some(d) = DISC.get() {
        return Ok(d);
    }
    let d = DiscText::load()?;
    Ok(DISC.get_or_init(|| d))
}

impl DiscText {
    /// From the user's ISO (private/iso-path.txt), as the game reads it.
    pub fn load() -> Result<Self, String> {
        let root = std::env::current_dir().map_err(|e| e.to_string())?;
        let iso = neopets_data::iso_path(&root, None)?;
        let mut disc = neopets_data::Disc::open(&iso)?;
        disc.verify_neopets()?;
        let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
        Self::from_disc(&mut disc, &index)
    }

    /// From an open disc.
    pub fn from_disc(disc: &mut neopets_data::Disc, index: &neopets_data::archive::ArchiveIndex) -> Result<Self, String> {
        let fe = Frontend::parse(&index.read(disc, neopets_data::frontend::RESOURCE)?)?;
        let boot = neopets_data::archive::verified_boot_program(disc)?;
        let words = BoxWords::read(&boot)?;
        let rows = crate::menus::RowWords::read(&boot)?;
        let design = index.read(disc, neopets_data::design::RESOURCE).ok().and_then(|b| neopets_data::design::DesignTables::parse(&b).ok());
        Ok(Self { fe, words, rows, design })
    }

    pub fn measures(&self) -> Measures<'_> {
        Measures { fe: &self.fe, words: self.words, row_wrap: self.rows.wrap, bar_width: self.rows.bar_width, design: self.design.as_ref() }
    }
}

/// A character the place's font doesn't draw as itself: what shows instead, and what to write.
#[derive(Clone, Debug, PartialEq)]
pub struct Missing {
    pub ch: char,
    pub shows: String,
    pub write: Option<String>,
}

/// A piece of text measured in its place.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub place: Place,
    /// The words as measured (the values put in, as `STAND_IN`).
    pub measured: String,
    pub fits: bool,
    /// The lines as the game lays them out, each without the space or break it ends with, and their widths (pixels;
    /// letters for a counter).
    pub lines: Vec<String>,
    pub widths: Vec<i32>,
    /// The width each line has (the wrap width, or a one-line place's room), and the most lines the place shows.
    pub room: i32,
    pub most: usize,
    /// How many of the place it takes (boxes, messages; 1 when it fits), and the words cut into pieces that each fit
    /// (at the end of a sentence where one is near).
    pub pages: usize,
    pub split: Vec<String>,
    /// A one-line place's words cut back to what fits (at a word's end).
    pub shorten: Option<String>,
    /// What the place does with words, and what goes wrong with these when they don't fit.
    pub how: &'static str,
    pub over: Option<String>,
    pub missing: Vec<Missing>,
    pub empty: bool,
    /// A sign's board: its lines and how high one line of letters stands on it (world units).
    pub board: Option<(Vec<String>, f32)>,
}

/// The font's codes as text: each byte its Latin-1 letter (the box's are ASCII, the journal's Latin-1).
fn chars(b: &[u8]) -> String {
    b.iter().map(|&c| char::from(c)).collect()
}

/// A line's text without the space or break it ends with.
fn shown(bytes: &[u8], (a, b): (usize, usize)) -> (usize, usize) {
    let mut b = b.min(bytes.len());
    while b > a && matches!(bytes[b - 1], b' ' | b'\n') {
        b -= 1;
    }
    (a, b)
}

/// What a character turns into in a place: a code its font draws, a question mark, nothing or an icon.
fn missing(m: &Measures, place: Place, text: &str) -> Vec<Missing> {
    let mut out: Vec<Missing> = Vec::new();
    let font = m.fe.fonts.get(place.font(m));
    for ch in text.chars() {
        if ch == '\n' || out.iter().any(|x| x.ch == ch) {
            continue;
        }
        let shows = if place == Place::Counter {
            // The quest list is drawn in Bevy's default font, which has the plain letters only.
            (!(' '..='~').contains(&ch)).then(|| "nothing (the quest list's font has only the plain letters)".to_string())
        } else {
            let b = place.bytes(&ch.to_string());
            let code = b.first().copied().unwrap_or(b'?');
            let drawn = font.is_some_and(|f| f.glyph(code).is_some());
            if code == b'?' && ch != '?' {
                Some(if drawn { "?".to_string() } else { "nothing (it would be a ?, which the font hasn't got)".to_string() })
            } else if !drawn && font.is_some_and(|f| composite(f, code)) {
                Some("nothing (the game draws it as an accented letter, which this build doesn't draw yet)".to_string())
            } else if !drawn && ch != ' ' {
                Some("nothing (the font has no letter for it)".to_string())
            } else if place.font(m) == 0 && drawn {
                ICONS.iter().find(|(c, _)| *c == ch).map(|(_, what)| format!("the {what} icon"))
            } else {
                None
            }
        };
        if let Some(shows) = shows {
            out.push(Missing { ch, shows, write: plain(ch) });
        }
    }
    out
}

/// The dialogue font's button and currency icons (SPEC-0022 Fonts).
pub const ICONS: [(char, &str); 7] = [('@', "Triangle button's"), ('#', "Circle button's"), ('^', "Cross button's"), ('~', "Square button's"), ('_', "SELECT button's"), ('=', "START button's"), ('$', "NeoPoints")];

/// What to write for a character the fonts lack: the plain letter or mark nearest it.
fn plain(ch: char) -> Option<String> {
    const FROM: &str = "ÀÁÂÃÄÅàáâãäåÈÉÊËèéêëÌÍÎÏìíîïÒÓÔÕÖØòóôõöøÙÚÛÜùúûüÇçÑñÝýÿ";
    const TO: &str = "AAAAAAaaaaaaEEEEeeeeIIIIiiiiOOOOOOooooooUUUUuuuuCcNnYyy";
    if let Some(k) = FROM.chars().position(|c| c == ch) {
        return TO.chars().nth(k).map(String::from);
    }
    Some(
        match ch {
            '\u{2018}' | '\u{2019}' | '\u{2032}' | '`' => "'",
            '\u{201C}' | '\u{201D}' => "\"",
            '\u{2013}' | '\u{2014}' => "-",
            '\u{2026}' => "...",
            '\u{00A0}' => " ",
            'ß' => "ss",
            'Æ' => "AE",
            'æ' => "ae",
            _ => return None,
        }
        .to_string(),
    )
}

/// The most lines the dialogue box shows with its Next or Finish row on the screen (`box_layout`: the row's icons
/// below the frame's last line, the canvas 448 high).
pub fn box_most(m: &Measures) -> usize {
    let h = m.fe.fonts.first().map_or(21, |f| f.line_height());
    (1..=64)
        .take_while(|&l| {
            let b = hud_view::box_layout(&m.words, h, l);
            b.frame[1] >= 0 && b.frame[1] + b.frame[3] <= CANVAS[1] && b.prompt_y + PROMPT_ICON / 2 <= CANVAS[1]
        })
        .last()
        .unwrap_or(1) as usize
}

/// The most lines of words a journal row shows (the row at the top of the page; SPEC-0035 section 14.3).
fn journal_most(m: &Measures) -> usize {
    let line = crate::menus::objective_font(m.fe).map_or(14, |f| f.1);
    (1..=64).take_while(|&n| neopets_sim::mappage::layout(0, &[n], line).0.first().is_some_and(|l| l.lines == n)).last().unwrap_or(1)
}

/// A one-line place's room: how wide its words may be (pixels).
fn room(m: &Measures, place: Place) -> i32 {
    let h = m.fe.fonts.first().map_or(21, |f| f.line_height());
    let frame = hud_view::box_layout(&m.words, h, 1).frame;
    match place {
        Place::Prompt(k) => {
            let x = hud_view::CAPTION_CELLS[k.min(5)].0;
            if x < hud_view::PROMPT_ICONS_X { hud_view::PROMPT_ICONS_X - PROMPT_ICON / 2 - x } else { CANVAS[0] - x }
        }
        Place::Choice(k) => {
            // The group about its x (`prompt_group`) kept inside the box's frame: its icon's left and its label's right.
            let x = if k == 0 { m.words.prompt_x.1 } else { m.words.prompt_x.0 };
            let half = PROMPT_ICON / 2;
            (0..CANVAS[0]).take_while(|&tw| {
                let gx = hud_view::prompt_group(x, tw);
                gx - half >= frame[0] && gx + half + tw <= frame[0] + frame[2]
            })
            .last()
            .unwrap_or(0)
        }
        Place::Name => frame[0] + frame[2] - (m.words.anchor + m.words.margin),
        Place::Title => {
            let node = |k: u32| m.fe.key(k).and_then(|n| m.fe.nodes.get(n));
            match (node(0x36), node(0x34)) {
                (Some(bar), Some(title)) => (bar.x as f32 + m.bar_width) as i32 - title.x as i32,
                _ => m.row_wrap,
            }
        }
        _ => m.words.wrap,
    }
}

/// The quest list's line: how many of Bevy's default font's letters it holds (a monospaced font: each letter its
/// advance at the list's size; the box's width less its padding).
pub fn list_columns() -> usize {
    let advance = default_font_advance().unwrap_or(0.6);
    ((crate::quest_view::LIST_WIDTH - 2.0 * crate::quest_view::LIST_PADDING) / (advance * crate::quest_view::LIST_FONT_PX)).floor().max(1.0) as usize
}

/// Bevy's default font's letter advance in ems (its widest advance: the font is monospaced), from the font file's
/// `head` and `hhea` tables.
fn default_font_advance() -> Option<f32> {
    let d = bevy::text::DEFAULT_FONT_DATA;
    let u16_at = |at: usize| d.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    let u32_at = |at: usize| d.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let table = |tag: &[u8; 4]| (0..u16_at(4)? as usize).find_map(|i| (d.get(12 + 16 * i..16 + 16 * i)? == tag).then(|| u32_at(20 + 16 * i)).flatten());
    let em = u16_at(table(b"head")? as usize + 18)? as f32;
    let widest = u16_at(table(b"hhea")? as usize + 10)? as f32;
    (em > 0.0).then_some(widest / em)
}

/// A counter's line wrapped as the quest list wraps it: at spaces, `cols` letters a line.
fn list_lines(line: &str, cols: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in line.split(' ') {
        if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > cols {
            out.push(std::mem::take(&mut cur));
        } else if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    out.push(cur);
    out
}

/// The words with their values put in, as measured.
fn filled(text: &str) -> String {
    le::fill(text, |_| STAND_IN)
}

/// The original words' end at byte `cut` of their measured bytes: the first place beside a space or a break whose start
/// measures that long (a cut is at a space or a break, so never inside a `{NAME}`, which has none).
fn original_at(place: Place, text: &str, cut: usize) -> usize {
    let beside = |j: usize| j == 0 || j == text.len() || text[..j].ends_with(char::is_whitespace) || text[j..].starts_with(char::is_whitespace);
    text.char_indices().map(|(i, _)| i).chain([text.len()]).filter(|&j| beside(j)).find(|&j| place.bytes(&filled(&text[..j])).len() >= cut).unwrap_or(text.len())
}

/// A counter's label cut back so that its line fits the quest list's line (at a word's end where it can).
pub fn counter_label(label: &str, f: &Fit) -> String {
    let over = f.measured.chars().count().saturating_sub(f.room.max(0) as usize);
    let keep = label.chars().count().saturating_sub(over);
    let cut: String = label.chars().take(keep).collect();
    match cut.rfind(' ') {
        Some(k) if k > 0 && keep < label.chars().count() => cut[..k].to_string(),
        _ => cut.trim_end().to_string(),
    }
}

/// `text` measured in `place`.
pub fn fit(m: &Measures, place: Place, text: &str) -> Fit {
    let measured = filled(text);
    let bytes = place.bytes(&measured);
    let mut f = measure(m, place, &bytes);
    f.measured = measured;
    f.missing = missing(m, place, &f.measured);
    f.empty = text.trim().is_empty();
    if f.fits {
        return f;
    }
    if place.one_line() {
        // The longest start that fits: at a word's end, else at a letter.
        let font = m.fe.fonts.get(place.font(m));
        let width = |t: &str| font.map_or(0, |ft| ft.measure(&place.bytes(&filled(t)), place.spacing()));
        let ends: Vec<usize> = text.char_indices().map(|(i, _)| i).chain([text.len()]).collect();
        let at_word = ends.iter().copied().filter(|&j| j > 0 && text[j..].starts_with(' ') && width(&text[..j]) <= f.room).last();
        let at_letter = ends.iter().copied().filter(|&j| j > 0 && width(&text[..j]) <= f.room).last();
        f.shorten = at_word.or(at_letter).map(|j| text[..j].trim_end().to_string());
    } else if place != Place::Counter {
        f.split = split(m, place, text, f.most);
        f.pages = f.split.len().max(1);
    }
    f
}

/// A conversation's line with its three or four choices listed under it (`quests::talk_box_text`), measured in the
/// dialogue box as the game shows them together, as `check` measures such a node (part 82's outlines).
pub fn fit_listed(m: &Measures, text: &str, labels: &[String]) -> Fit {
    let asks: Vec<(String, u32)> = labels.iter().map(|l| (l.clone(), 0)).collect();
    let measured = filled(text);
    let (bytes, _) = quests::talk_box_text(quests::box_bytes(&measured), &asks);
    let mut f = measure(m, Place::Dialogue, &bytes);
    f.missing = missing(m, Place::Dialogue, &measured);
    f.measured = measured;
    f.empty = text.trim().is_empty();
    f
}

/// The lines of a wrapped place, as byte ranges with their breaks.
fn layout_lines(m: &Measures, place: Place, bytes: &[u8]) -> Vec<(usize, usize)> {
    match place {
        Place::Message => hud_view::message_lines(m.fe, bytes),
        Place::Journal => m.fe.wrap(place.font(m), bytes, m.row_wrap, 0),
        _ => hud_view::box_lines(m.fe, &m.words, bytes),
    }
}

/// The measured bytes laid out in `place` (a counter's are its line's letters).
pub fn measure(m: &Measures, place: Place, bytes: &[u8]) -> Fit {
    let font = m.fe.fonts.get(place.font(m));
    let text = |r: (usize, usize)| chars(&bytes[r.0..r.1]);
    let mut f = Fit {
        place,
        measured: chars(bytes),
        fits: true,
        lines: Vec::new(),
        widths: Vec::new(),
        room: 0,
        most: 1,
        pages: 1,
        split: Vec::new(),
        shorten: None,
        how: "",
        over: None,
        missing: Vec::new(),
        empty: false,
        board: None,
    };
    if place == Place::Counter {
        let cols = list_columns();
        let line = chars(bytes);
        f.lines = list_lines(&line, cols);
        f.widths = f.lines.iter().map(|l| l.chars().count() as i32).collect();
        f.room = cols as i32;
        f.how = "one line in the quest list's box at the top right (Bevy's default font); a longer one wraps there";
        f.fits = f.lines.len() <= 1;
        if !f.fits {
            f.over = Some(format!("\"{line}\" is {} letters; the quest list's line holds {cols}: it takes {} lines", line.chars().count(), f.lines.len()));
        }
        return f;
    }
    if place.one_line() {
        let w = font.map_or(0, |ft| ft.measure(bytes, place.spacing()));
        f.lines = vec![text((0, bytes.len()))];
        f.widths = vec![w];
        f.room = room(m, place);
        f.fits = w <= f.room;
        f.how = match place {
            Place::Prompt(_) => "one line beside the button's icon at the bottom of the screen, not wrapped",
            Place::Choice(_) => "one line beside its button's icon on the box's prompt row, not wrapped",
            Place::Name => "one line over the box, not wrapped",
            _ => "one line over the quest's words in the journal, not wrapped",
        };
        if !f.fits {
            f.over = Some(format!(
                "{w} pixels wide; {} has room for {}: it runs {}",
                match place {
                    Place::Prompt(k) => format!("the {} prompt", le::PROMPT_BUTTONS[k.min(5)].to_uppercase()),
                    Place::Choice(0) => "the first choice (Circle)".to_string(),
                    Place::Choice(_) => "the second choice (Triangle)".to_string(),
                    Place::Name => "the speaker's name".to_string(),
                    _ => "the journal's title".to_string(),
                },
                f.room,
                match place {
                    Place::Prompt(k) if hud_view::CAPTION_CELLS[k.min(5)].0 < hud_view::PROMPT_ICONS_X => "under the buttons' icons",
                    Place::Prompt(_) => "off the right of the screen",
                    Place::Choice(_) => "into the other choice or out of the box",
                    _ => "out past its frame",
                }
            ));
        }
        return f;
    }
    let lines = layout_lines(m, place, bytes);
    let lines: Vec<(usize, usize)> = if lines.is_empty() { vec![(0, 0)] } else { lines };
    f.lines = lines.iter().map(|&r| text(shown(bytes, r))).collect();
    f.widths = lines.iter().map(|&r| shown(bytes, r)).map(|(a, b)| font.map_or(0, |ft| ft.measure(&bytes[a..b], 0))).collect();
    let n = f.lines.len();
    match place {
        Place::Message => {
            f.room = hud_view::MESSAGE_WRAP;
            f.most = hud_view::MESSAGE_LINES;
            f.how = "wrapped at 448 pixels near the top of the screen; the first 3 lines show and the rest is cut";
            f.fits = n <= f.most;
            if !f.fits {
                f.over = Some(format!("{n} lines; the screen shows the first {}: from \"{}\" on is cut", f.most, f.lines[f.most]));
            }
        }
        Place::Journal => {
            f.room = m.row_wrap;
            f.most = journal_most(m);
            f.how = "wrapped in its journal row; a row shows the lines it has room for and the rest is cut";
            f.fits = n <= f.most;
            if !f.fits {
                f.over = Some(format!("{n} lines; a quest at the top of the journal shows {}, one lower down fewer: from \"{}\" on is cut", f.most, f.lines[f.most]));
            }
        }
        _ => {
            f.room = m.words.wrap;
            f.most = box_most(m);
            f.how = "wrapped in the dialogue box, which grows with its lines; a level's words are never paged";
            f.fits = n <= f.most;
            if !f.fits {
                f.over = Some(format!("{n} lines; the box shows {} with its Next/Finish row on the screen: from line {} the box runs off the bottom", f.most, f.most + 1));
            }
            if place == Place::Sign {
                let size = le::SIGN_BOARD;
                if let Some((lines, _, step, px)) = crate::sign_text::board_layout(m.fe, bytes, size) {
                    f.board = Some((lines.iter().map(|&r| text(shown(bytes, r))).collect(), step as f32 * px));
                }
            }
        }
    }
    f
}

/// The words cut into pieces that each fit `most` lines, each laid out afresh in its own place: a piece ends at the
/// last sentence's end in the second half of the lines that fit, else at the end of the last line that fits.
fn split(m: &Measures, place: Place, text: &str, most: usize) -> Vec<String> {
    let most = most.max(1);
    let mut out = Vec::new();
    let mut rest = text;
    for _ in 0..1000 {
        let bytes = place.bytes(&filled(rest));
        let lines = layout_lines(m, place, &bytes);
        if lines.len() <= most {
            break;
        }
        let end = lines[most - 1].1.min(bytes.len());
        let from = lines[most.div_ceil(2) - 1].0;
        let sentence = (from + 1..=end).rev().find(|&j| matches!(bytes[j - 1], b'.' | b'!' | b'?') && bytes.get(j).is_none_or(|b| matches!(b, b' ' | b'\n')));
        let at = original_at(place, rest, sentence.unwrap_or(end));
        if at == 0 || at >= rest.len() {
            break;
        }
        out.push(rest[..at].trim().to_string());
        rest = &rest[at..];
    }
    out.push(rest.trim().to_string());
    out.retain(|p| !p.is_empty());
    out
}

impl Fit {
    /// As data (docs/LEVEL-AI.md, Text that fits).
    pub fn json(&self) -> Value {
        let mut v = json!({
            "where": self.place.word(),
            "fits": self.fits,
            "measured": self.measured,
            "lines": self.lines,
            "widths": self.widths,
            "line_count": self.lines.len(),
            "room": self.room,
            "most_lines": self.most,
            "pages": self.pages,
            "what_happens": self.how,
            "empty": self.empty,
            "missing": self.missing.iter().map(|x| json!({"char": x.ch.to_string(), "shows": x.shows, "write": x.write})).collect::<Vec<_>>(),
        });
        if let Place::Prompt(k) = self.place {
            v["button"] = json!(le::PROMPT_BUTTONS[k.min(5)]);
        }
        if let Place::Choice(k) = self.place {
            v["button"] = json!(if k == 0 { "circle" } else { "triangle" });
        }
        if let Some(o) = &self.over {
            v["too_long"] = json!(o);
        }
        if !self.split.is_empty() {
            v["split"] = json!(self.split);
        }
        if let Some(s) = &self.shorten {
            v["shorten"] = json!(s);
        }
        if let Some((lines, high)) = &self.board {
            v["board"] = json!({"lines": lines, "letter_height": (f64::from(*high) * 1000.0).round() / 1000.0});
        }
        v
    }
}

/// The text a level's checker and the tool quote: its first words.
fn quoted(t: &str) -> String {
    let t = t.replace('\n', " ");
    if t.chars().count() > 32 { format!("\"{}...\"", t.chars().take(30).collect::<String>().trim_end()) } else { format!("\"{t}\"") }
}

/// A character as a warning names it.
fn char_word(ch: char) -> String {
    match ch {
        '(' => "the opening bracket".into(),
        ')' => "the closing bracket".into(),
        c => format!("\"{c}\""),
    }
}

/// A warning for each way a fit is wrong, each as (message, fix): too long (put it in `pieces` places, as `split`
/// gives it, or write it shorter), and characters the font doesn't draw as written (what to write instead).
fn fit_problems(what: &str, f: &Fit, pieces: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if !f.fits {
        let over = f.over.clone().unwrap_or_default();
        let fix = if f.split.len() > 1 {
            format!("put it in {} {pieces}, the first ending {}; --level-text-fit gives the pieces", f.split.len(), quoted(&last_words(&f.split[0])))
        } else if let Some(s) = &f.shorten {
            format!("write it shorter, as {}", quoted(s))
        } else {
            "write it shorter".to_string()
        };
        out.push((format!("{what} doesn't fit in the {}: {over}", place_name(f.place)), fix));
    }
    if !f.missing.is_empty() {
        let list: Vec<String> = f.missing.iter().map(|x| format!("{} shows as {}", char_word(x.ch), x.shows)).collect();
        let fix: Vec<String> = f
            .missing
            .iter()
            .map(|x| match &x.write {
                _ if x.shows.ends_with(" icon") => format!("take out {} unless you mean {}", char_word(x.ch), x.shows),
                Some(w) => format!("write \"{w}\" for {}", char_word(x.ch)),
                None => format!("take out {}", char_word(x.ch)),
            })
            .collect();
        out.push((format!("{what} has characters the game's font doesn't draw as written: {}", list.join("; ")), fix.join("; ")));
    }
    out
}

fn place_name(p: Place) -> &'static str {
    match p {
        Place::Dialogue | Place::Sign => "dialogue box",
        Place::Message => "screen message",
        Place::Journal => "journal",
        Place::Title => "journal's title",
        Place::Prompt(_) => "button prompt",
        Place::Choice(_) => "question's choice",
        Place::Name => "speaker's name",
        Place::Counter => "quest list",
    }
}

/// A piece's last few words.
fn last_words(t: &str) -> String {
    let w: Vec<&str> = t.split_whitespace().collect();
    w[w.len().saturating_sub(4)..].join(" ")
}

/// The names a speaker may have in a user's world: its added characters' (the disc's name from the catalogue's
/// `character REGION RECORD NAME (GROUP)` lines, and the editor's `name`), the townsfolk its talks name, and the
/// heroes'.
fn speakers(edits: &Edits, catalog: &[String]) -> Vec<String> {
    let disc = |region: u32, ordinal: u32| {
        catalog.iter().find_map(|l| {
            let rest = l.strip_prefix(&format!("character {region} {ordinal} "))?;
            Some(rest.rfind(" (").map_or(rest, |k| &rest[..k]).trim().to_string())
        })
    };
    let mut out: Vec<String> = crate::play::HERO_NAMES.iter().map(|s| s.to_string()).collect();
    for (id, p) in &edits.pieces {
        match p {
            Piece::Added(a) => {
                if let Thing::Character { region, ordinal } = a.thing {
                    out.extend(disc(region, ordinal));
                    out.extend(edits.names.get(id).cloned());
                }
            }
            Piece::Talk(t) => {
                if let le::TalkWho::Town(n) = &t.who {
                    out.push(n.clone());
                }
            }
            _ => {}
        }
    }
    out.retain(|n| !n.trim().is_empty());
    out.dedup();
    out
}

/// Whether `who` names one of `names`: the same, or all its words among one's words (any case).
fn names_one(who: &str, names: &[String]) -> bool {
    let words = |s: &str| s.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();
    let w = words(who);
    !w.is_empty() && names.iter().any(|n| n.eq_ignore_ascii_case(who.trim()) || w.iter().all(|x| words(n).contains(x)))
}

/// The line a node or a step is on (`KEYWORD PIECE N ...`), else the piece's.
fn sub_line(text: &str, keyword: &str, id: u32, n: u32, piece: usize) -> usize {
    text.lines().position(|l| l.split_whitespace().take(3).eq([keyword, &id.to_string(), &n.to_string()])).map_or(piece, |k| k + 1)
}

/// The text problems of a level (warnings, each with its fix): lines too long for their place, characters its fonts
/// don't draw (both with the disc's `m`), empty lines, speakers that aren't the world's characters (a user's world, with
/// the catalogue's lines), and choices that lead nowhere. Each comes with its fix apart from its message (for
/// `level_tools::Checked::fixes`: the text form's `fix:` line, `--json`'s and the MCP server's `fix`).
pub fn check(edits: &Edits, text: &str, pack: u32, catalog: Option<&[String]>, m: Option<&Measures>) -> Vec<(Problem, String)> {
    let lines = le::piece_lines(text);
    let mut out = Vec::new();
    let mut warn = |line: usize, message: String, fix: &str| out.push((Problem { line, error: false, message }, fix.to_string()));
    let names = catalog.filter(|_| crate::play::quests::is_user_world(pack)).map(|c| speakers(edits, c));
    let speaker_ok = |who: &str| names.as_ref().is_none_or(|n| names_one(who, n));
    let speaker_list = || names.as_ref().map_or(String::new(), |n| n.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", "));
    let item = |id: u32| m.and_then(|m| m.design).map_or_else(|| format!("item {id}"), |d| quests::item_name(d, id));
    let fill = |t: &str| filled(t);
    // A text in a place: its fit's problems.
    let measured = |line: usize, what: &str, place: Place, t: &str, pieces: &str, warn: &mut dyn FnMut(usize, String, &str)| {
        if let Some(m) = m {
            for (p, fix) in fit_problems(what, &fit(m, place, t), pieces) {
                warn(line, p, &fix);
            }
        }
    };
    // An event's or a node's actions.
    let actions = |line: usize, owner: &str, acts: &[Action], warn: &mut dyn FnMut(usize, String, &str)| {
        for a in acts {
            match a {
                Action::Text(t) | Action::Say { text: t, .. } => {
                    let what = match a {
                        Action::Say { who, .. } => format!("{owner}'s say \"{who}\""),
                        _ => format!("{owner}'s text"),
                    };
                    if t.trim().is_empty() {
                        warn(line, format!("{what} is empty: the box opens with nothing in it"), "give it words, or take the action away");
                    } else {
                        let pieces = if matches!(a, Action::Say { .. }) { "`say` actions" } else { "`text` actions" };
                        measured(line, &what, Place::Dialogue, t, pieces, warn);
                    }
                    if let Action::Say { who, .. } = a {
                        if !speaker_ok(who) {
                            warn(line, format!("{what}: \"{who}\" isn't a character of this world"), &format!("use one of its characters' names: {}; or use `text` for no name", speaker_list()));
                        }
                        if let Some(m) = m {
                            for (p, fix) in fit_problems(&format!("{owner}'s speaker \"{who}\""), &fit(m, Place::Name, who), "") {
                                warn(line, p, &fix);
                            }
                        }
                    }
                }
                Action::Message { text: Some(t), .. } => measured(line, &format!("{owner}'s message"), Place::Message, t, "`message` actions, each waiting for the last with `wait`", warn),
                Action::Prompt { button, text: Some(t), .. } => {
                    let k = *button as usize;
                    measured(line, &format!("{owner}'s prompt {}", le::PROMPT_BUTTONS.get(k).copied().unwrap_or("?")), Place::Prompt(k), t, "", warn);
                }
                Action::Counter { name, label: Some(l), of, .. } => {
                    let what = format!("{owner}'s counter {name}");
                    if l.trim().is_empty() {
                        warn(line, format!("{what} has no label: it shows \": 3\""), &format!("give it one, as `counter {name} \"Coins\"`"));
                    } else if let Some(m) = m {
                        let shown = of.map_or(STAND_IN.to_string(), |n| n.to_string());
                        let f = fit(m, Place::Counter, &quests::counter_line(l, &shown, *of));
                        if !f.fits {
                            let fix = format!("write a shorter label, as `counter {name} \"{}\"`", counter_label(l, &f));
                            warn(line, format!("{what} doesn't fit on one line of the quest list: {}", f.over.clone().unwrap_or_default()), &fix);
                        }
                        for (p, fix) in fit_problems(&what, &Fit { fits: true, ..f }, "") {
                            warn(line, p, &fix);
                        }
                    }
                }
                Action::Quest { name, text: t } => {
                    if t.trim().is_empty() {
                        warn(line, format!("{owner}'s quest \"{name}\" has no words: the journal shows its name over nothing"), "give it words");
                    } else {
                        measured(line, &format!("{owner}'s quest \"{name}\""), Place::Journal, t, "steps of a `quest` piece", warn);
                    }
                    measured(line, &format!("{owner}'s quest \"{name}\"'s name"), Place::Title, name, "", warn);
                }
                _ => {}
            }
        }
    };
    for (&id, p) in &edits.pieces {
        let line = lines.get(&id).copied().unwrap_or(0);
        match p {
            Piece::Event(e) => actions(line, &format!("event {id}"), &e.actions, &mut warn),
            Piece::Sign(s) => measured(line, &format!("sign {id}"), Place::Sign, &s.text, "signs, or say the rest with an event's `text`", &mut warn),
            Piece::Talk(t) => {
                for (&n, node) in &t.nodes {
                    let at = sub_line(text, "node", id, n, line);
                    let what = format!("talk {id} node {n}");
                    let asks = match &node.next {
                        NodeNext::Ask(c) => c.clone(),
                        _ => Vec::new(),
                    };
                    let does_nothing = |nd: &le::Node| nd.text.trim().is_empty() && nd.actions.is_empty() && matches!(nd.next, NodeNext::End | NodeNext::Then(0));
                    if node.text.trim().is_empty() && asks.is_empty() && node.actions.is_empty() {
                        warn(at, format!("{what} has no words and no actions: it does nothing"), "give it words, or send the node before it on past it with `then`");
                    } else if node.text.trim().is_empty() && asks.len() == 2 {
                        warn(at, format!("{what} asks with no words: the question's box is empty"), "give it words: the question itself");
                    } else if !node.text.trim().is_empty() {
                        if let Speaker::Named(who) = &node.speaker {
                            if !speaker_ok(who) {
                                warn(at, format!("{what}'s speaker \"{who}\" isn't a character of this world"), &format!("use one of its characters' names: {}; or write `hero` or `none`", speaker_list()));
                            }
                            if let Some(m) = m {
                                for (p, fix) in fit_problems(&format!("{what}'s speaker \"{who}\""), &fit(m, Place::Name, who), "") {
                                    warn(at, p, &fix);
                                }
                            }
                        }
                        if asks.len() > 2 {
                            // The list under the line (`talk_box_text`), measured with it.
                            if let Some(m) = m {
                                let (bytes, _) = quests::talk_box_text(quests::box_bytes(&fill(&node.text)), &asks);
                                let f = measure(m, Place::Dialogue, &bytes);
                                if !f.fits {
                                    let over = f.over.clone().unwrap_or_default();
                                    warn(at, format!("{what} doesn't fit in the dialogue box with its {} choices under it: {over}", asks.len()), "put some of its words on a node before it, going on to this one with `then`");
                                }
                                for (p, fix) in fit_problems(&what, &Fit { fits: true, ..fit(m, Place::Dialogue, &node.text) }, "") {
                                    warn(at, p, &fix);
                                }
                            }
                        } else {
                            measured(at, &what, Place::Dialogue, &node.text, "nodes, each going on to the next with `then`", &mut warn);
                        }
                    }
                    for (k, (label, to)) in asks.iter().enumerate() {
                        let c = format!("{what}'s choice {}", k + 1);
                        if label.trim().is_empty() {
                            warn(at, format!("{c} has no words: it shows only its button"), "give it words");
                        } else if asks.len() == 2 {
                            measured(at, &format!("{c} {}", quoted(label)), Place::Choice(k), label, "", &mut warn);
                        } else if let Some(m) = m {
                            for (p, fix) in fit_problems(&format!("{c} {}", quoted(label)), &Fit { fits: true, ..fit(m, Place::Dialogue, label) }, "") {
                                warn(at, p, &fix);
                            }
                        }
                        if t.nodes.get(to).is_some_and(does_nothing) {
                            warn(at, format!("{c} {} leads nowhere: node {to} says nothing, does nothing and ends the talk", quoted(label)), &format!("give node {to} words or actions, or send the choice to 0 to end the talk"));
                        }
                    }
                    actions(at, &what, &node.actions, &mut warn);
                }
            }
            Piece::Quest(q) => {
                measured(line, &format!("quest {id}'s name"), Place::Title, &q.name, "", &mut warn);
                for (&n, s) in &q.steps {
                    let at = sub_line(text, "step", id, n, line);
                    if s.text.trim().is_empty() {
                        warn(at, format!("quest {id}'s step {n} has no words: the journal shows \"Step {n} of {}: \"", q.steps.len()), "give it words");
                        continue;
                    }
                    let journal = quests::journal_lines(Some(q), false, n, fill(&s.text), &fill, &item).join("\n");
                    measured(at, &format!("quest {id}'s step {n} in the journal, with the quest's about and rewards,"), Place::Journal, &journal, "steps, the step's words then the next step's", &mut warn);
                }
            }
            _ => {}
        }
    }
    out
}

/// `--level-text-fit "TEXT" [--where W] [--speaker NAME] [--button B] [--json]` (and `--fonts`): its answers as data,
/// for the command line and the MCP server (part 66) to call in-process with the disc's measures.
pub fn answers(m: &Measures, args: &[String]) -> Vec<Value> {
    let mut text: Vec<&str> = Vec::new();
    let (mut place, mut speaker, mut button, mut fonts) = ("dialogue", None, None, false);
    let mut i = 0;
    while i < args.len() {
        let next = args.get(i + 1).map(String::as_str);
        match args[i].as_str() {
            "--where" => {
                place = next.unwrap_or("");
                i += 1;
            }
            "--speaker" => {
                speaker = next;
                i += 1;
            }
            "--button" => {
                button = next;
                i += 1;
            }
            "--json" => {}
            "--fonts" => fonts = true,
            w => text.push(w),
        }
        i += 1;
    }
    if fonts {
        return font_answers(m);
    }
    if text.is_empty() {
        return vec![json!({"error": "no text to measure", "fix": "give the words in quotes: --level-text-fit \"Hello there\" --where dialogue"})];
    }
    vec![answer(m, &text.join(" "), place, button, speaker)]
}

/// One text measured where it is shown (`where`: dialogue, prompt, choice, sign, message, journal, title, counter or
/// name; `button` a prompt's or a choice's), the speaker's name with it if given: the answer `--level-text-fit` and the
/// MCP server's `text_fit` give, or `{error, fix}`. The words are as the level file has them (`\n` a new line).
pub fn answer(m: &Measures, text: &str, place: &str, button: Option<&str>, speaker: Option<&str>) -> Value {
    let place = match Place::from_word(place, button) {
        Ok(p) => p,
        Err(e) => return json!({"error": e, "fix": "where is dialogue, prompt, choice, sign, message, journal, title, counter or name; button is a prompt's (l1, l2, r1, r2, square, cross) or a choice's (circle, triangle)"}),
    };
    let words = unescape(text);
    let mut v = if place == Place::Counter {
        // A counter's line as the list shows it, with two digits of two.
        let f = fit(m, place, &quests::counter_line(&words, "99", Some(99)));
        let mut v = f.json();
        if !f.fits {
            v["shorten"] = json!(counter_label(&words, &f));
        }
        v
    } else {
        fit(m, place, &words).json()
    };
    if let Some(s) = speaker {
        v["speaker"] = fit(m, Place::Name, s).json();
    }
    v
}

/// The level file's escapes in a quoted word (level_edit's `words`): `\n` a new line, a backslash before anything else
/// that thing.
fn unescape(t: &str) -> String {
    let mut out = String::new();
    let mut chars = t.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n') => out.push('\n'),
                Some(x) => out.push(x),
                None => out.push('\\'),
            },
            (c, false) => out.push(c),
        }
    }
    out
}

/// Whether a font's code is one of its composite (accented) letters: a mode 4 map value past its glyphs (SPEC-0022
/// Fonts: a vowel with an accent drawn over it). This build doesn't draw them yet (frontend.rs `Font::glyph`).
fn composite(f: &neopets_data::frontend::Font, code: u8) -> bool {
    f.mode == 4 && f.map.get(code as usize).is_some_and(|&v| v as usize > f.glyphs.len())
}

/// What each of the game's fonts draws: the plain letters it has and hasn't, the Latin-1 letters and marks it has
/// glyphs for (codes 128 to 255), its composite accented letters, and its icons.
pub fn font_answers(m: &Measures) -> Vec<Value> {
    let uses = ["the dialogue box, its speaker's name, the screen message and the signs", "the prompts, the question's choices and the box's Next and Finish", "the journal's quest words"];
    m.fe.fonts
        .iter()
        .enumerate()
        .map(|(k, f)| {
            let has = |c: u8| f.glyph(c).is_some();
            let plain: String = (b' '..=b'~').filter(|&c| has(c) && !(k == 0 && ICONS.iter().any(|(i, _)| *i as u8 == c))).map(char::from).collect();
            let lacks: String = (b'!'..=b'~').filter(|&c| !has(c)).map(char::from).collect();
            let latin1: String = (128u8..=255).filter(|&c| has(c)).map(char::from).collect();
            let composites: String = (128u8..=255).filter(|&c| composite(f, c)).map(char::from).collect();
            let icons: Vec<Value> = ICONS.iter().filter(|(c, _)| k == 0 && has(*c as u8)).map(|(c, what)| json!({"char": c.to_string(), "draws": format!("the {what} icon")})).collect();
            json!({"font": k, "used_for": uses.get(k).copied().unwrap_or(""), "line_height": f.line_height(), "draws": plain, "lacks": lacks, "latin1": latin1, "composites": composites, "icons": icons})
        })
        .collect()
}

/// `--level-text-fit ...` on the command line: one JSON object a line with `--json`, else a few lines for people.
pub fn cli(rest: &[String]) -> i32 {
    let json_out = rest.iter().any(|a| a == "--json");
    let answers = match disc() {
        Ok(d) => answers(&d.measures(), rest),
        Err(e) => vec![json!({"error": format!("the game's fonts weren't read: {e}"), "fix": "set the ISO with Set-ISO.cmd (private/iso-path.txt)"})],
    };
    let failed = answers.iter().any(|v| v.get("error").is_some());
    for v in &answers {
        if json_out {
            println!("{v}");
        } else if let Some(e) = v.get("error") {
            eprintln!("{} ({})", e.as_str().unwrap_or(""), v["fix"].as_str().unwrap_or(""));
        } else if v.get("font").is_some() {
            println!("font {}: {} (line height {})", v["font"], v["used_for"].as_str().unwrap_or(""), v["line_height"]);
            println!("  draws: {}", v["draws"].as_str().unwrap_or(""));
            println!("  lacks: {}", v["lacks"].as_str().unwrap_or(""));
            println!("  Latin-1: {}", v["latin1"].as_str().unwrap_or(""));
            println!("  accented (not drawn by this build yet): {}", v["composites"].as_str().unwrap_or(""));
            for i in v["icons"].as_array().into_iter().flatten() {
                println!("  {} draws {}", i["char"].as_str().unwrap_or(""), i["draws"].as_str().unwrap_or(""));
            }
        } else {
            for l in text_lines(v) {
                println!("{l}");
            }
        }
    }
    i32::from(failed)
}

/// A fit's answer for people, from its data.
fn text_lines(v: &Value) -> Vec<String> {
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let mut out = vec![format!(
        "{}: {} ({} lines, {} shown; room {}): {}",
        s("where"),
        if v["fits"].as_bool() == Some(true) { "fits" } else { "doesn't fit" },
        v["line_count"],
        v["most_lines"],
        v["room"],
        s("what_happens")
    )];
    for (k, l) in v["lines"].as_array().into_iter().flatten().enumerate() {
        out.push(format!("  line {}: {l} ({})", k + 1, v["widths"][k]));
    }
    if v.get("too_long").is_some() {
        out.push(format!("  too long: {}", s("too_long")));
    }
    for (k, p) in v["split"].as_array().into_iter().flatten().enumerate() {
        out.push(format!("  piece {}: {p}", k + 1));
    }
    if v.get("shorten").is_some() {
        out.push(format!("  shorten it to: {}", v["shorten"]));
    }
    for x in v["missing"].as_array().into_iter().flatten() {
        out.push(format!("  {} shows as {}{}", x["char"], x["shows"].as_str().unwrap_or(""), x["write"].as_str().map_or(String::new(), |w| format!(" (write {w:?})"))));
    }
    if v["empty"].as_bool() == Some(true) {
        out.push("  it is empty".into());
    }
    if let Some(b) = v.get("board") {
        out.push(format!("  on the sign's board: {} lines, the letters {} high", b["lines"].as_array().map_or(0, Vec::len), b["letter_height"]));
    }
    if let Some(sp) = v.get("speaker") {
        out.push(format!("  the speaker's name: {} ({} of {} pixels)", if sp["fits"].as_bool() == Some(true) { "fits" } else { "doesn't fit" }, sp["widths"][0], sp["room"]));
    }
    out
}

/// The script command `textbox` (docs/LEVEL-AI.md): the open box's page as it is drawn now, a line each.
pub fn box_report(fe: &Frontend, words: &BoxWords, page: &[u8]) -> Vec<String> {
    let lines = hud_view::box_lines(fe, words, page);
    let mut out = vec![format!("textbox {} lines", lines.len())];
    out.extend(lines.iter().enumerate().map(|(k, &r)| {
        let (a, b) = shown(page, r);
        format!("textbox line {}: {}", k + 1, chars(&page[a..b]))
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use neopets_data::frontend::{Font, Glyph};

    /// A synthetic font (no disc): every code from 32 to 126 has a glyph `advance` wide, but the codes in `lacks`;
    /// line height `h` (glyph record 1's height).
    fn font(advance: i16, h: i16, lacks: &[u8]) -> Font {
        let mut map = vec![0u8; 256];
        let mut glyphs = Vec::new();
        for c in 32u8..=126 {
            if lacks.contains(&c) {
                continue;
            }
            glyphs.push(Glyph { width: advance, height: h, advance, ..Glyph::default() });
            map[c as usize] = glyphs.len() as u8;
        }
        Font { asset: 0, mode: 4, first: 32, last: 126, map, glyphs }
    }

    /// The box's words, made up: a wrap of 100, the frame's terms, and the two choices at 40 and 120.
    fn words() -> BoxWords {
        BoxWords { margin: 20, width_term: 16, height_terms: (20, 4), prompt_x: (40, 120), wrap: 100, anchor: 30, ..BoxWords::default() }
    }

    fn with<T>(fonts: Vec<Font>, f: impl FnOnce(&Measures) -> T) -> T {
        let fe = Frontend { fonts, ..Frontend::default() };
        f(&Measures { fe: &fe, words: words(), row_wrap: 60, bar_width: 0.0, design: None })
    }

    #[test]
    fn wrapping_at_the_box_width() {
        // Ten pixels a letter, the space too: 100 wide holds ten letters; "aaaa bbbb " is ten, "cccc" goes on.
        with(vec![font(10, 21, b"z"), font(5, 17, b""), font(7, 14, b"")], |m| {
            let f = fit(m, Place::Dialogue, "aaaa bbbb cccc dddd");
            assert_eq!(f.lines, vec!["aaaa bbbb", "cccc dddd"]);
            assert_eq!(f.widths, vec![90, 90]);
            assert!(f.fits && f.missing.is_empty() && !f.empty, "{f:?}");
            // A new line breaks it, and a value is measured as 999.
            let f = fit(m, Place::Dialogue, "ab\\ncd {coins}");
            assert_eq!(f.lines, vec!["ab\\ncd 999"], "an escape is the file's, not the text's");
            let f = fit(m, Place::Dialogue, "ab\ncd {coins}");
            assert_eq!(f.lines, vec!["ab", "cd 999"]);
            // The message: wrapped at 448, its lines' trailing spaces off.
            let f = fit(m, Place::Message, "one two");
            assert_eq!((f.lines.clone(), f.room, f.most), (vec!["one two".to_string()], 448, 3));
        });
    }

    #[test]
    fn a_line_too_long_for_the_box() {
        with(vec![font(10, 21, b""), font(5, 17, b""), font(7, 14, b"")], |m| {
            // The box's prompt row: 345 - 10 L + 21 L + 1 + 16 <= 448 holds to 7 lines.
            assert_eq!(box_most(m), 7);
            let words: Vec<String> = (0..20).map(|k| if k % 5 == 4 { "end.".to_string() } else { format!("w{k:03}") }).collect();
            let text = words.join(" ");
            let f = fit(m, Place::Dialogue, &text);
            // Two words (ten letters with the space) a line: 10 lines.
            assert_eq!(f.lines.len(), 10, "{f:?}");
            assert!(!f.fits && f.over.as_ref().is_some_and(|o| o.contains("10 lines")), "{f:?}");
            assert_eq!(f.pages, 2);
            // The first piece ends at a sentence's end in its second half (line 5 ends "end."), and each piece fits.
            assert!(f.split[0].ends_with("end.") && f.split.concat().replace(' ', "") == text.replace(' ', ""), "{:?}", f.split);
            for p in &f.split {
                assert!(fit(m, Place::Dialogue, p).fits, "{p}");
            }
            // One line places: a choice has the room its group keeps inside the frame, and too long is shortened at a
            // word.
            let c = fit(m, Place::Choice(0), "aa bb cc dd ee ff gg hh ii jj kk");
            assert!(!c.fits && c.shorten.as_ref().is_some_and(|s| fit(m, Place::Choice(0), s).fits && s.ends_with(|ch: char| ch != ' ')), "{c:?}");
            // The message shows three lines: the fourth is cut.
            let msg = fit(m, Place::Message, &"word ".repeat(400));
            assert!(!msg.fits && msg.split.len() > 1, "{msg:?}");
        });
    }

    #[test]
    fn a_missing_character() {
        with(vec![font(10, 21, b"z@"), font(5, 17, b""), font(7, 14, b"")], |m| {
            let f = fit(m, Place::Dialogue, "zoo caf\u{e9} \u{2019}#");
            let shows: Vec<(char, &str, Option<&str>)> = f.missing.iter().map(|x| (x.ch, x.shows.as_str(), x.write.as_deref())).collect();
            assert_eq!(shows[0], ('z', "nothing (the font has no letter for it)", None));
            assert_eq!(shows[1], ('\u{e9}', "?", Some("e")));
            assert_eq!(shows[2], ('\u{2019}', "?", Some("'")));
            // "#" is a letter of this font, and in the dialogue font it is the Circle button's icon.
            assert_eq!(shows[3], ('#', "the Circle button's icon", None));
            assert_eq!(shows.len(), 4);
        });
    }

    #[test]
    fn the_checker_warns_of_long_empty_and_lost_lines() {
        let level = "neo-rs level 1\nname \"T\"\nstart at 0 0 0\nadd 1 character 700 2 at 0 0 5\nname 1 \"Lucy\"\n\
            event 2 enter do say \"Lucy\" \"Short.\"\n\
            event 3 enter do text \"\"\n\
            event 4 enter do say \"Nobody\" \"Hello.\"\n\
            event 5 enter do say \"Lucy\" \"aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq rr ss tt uu vv ww xx yy zz\"\n\
            talk 6 1\nnode 6 1 \"Lucy\" \"Well?\" ask \"Yes\" 2 \"No\" 0\nnode 6 2 none \"\"\n";
        let (edits, parse) = le::Edits::parse(level);
        assert!(parse.is_empty(), "{parse:?}");
        let catalog = vec!["character 700 2 Lucy (townsfolk)".to_string()];
        with(vec![font(10, 21, b""), font(5, 17, b""), font(7, 14, b"")], |m| {
            let found = check(&edits, level, 91000, Some(&catalog), Some(m));
            let problems: Vec<&Problem> = found.iter().map(|(p, _)| p).collect();
            let said = |line: usize, words: &str| problems.iter().any(|p| p.line == line && !p.error && p.message.contains(words));
            assert!(said(7, "is empty"), "{problems:?}");
            assert!(said(8, "\"Nobody\" isn't a character of this world"), "{problems:?}");
            assert!(said(9, "doesn't fit in the dialogue box"), "{problems:?}");
            assert!(said(11, "leads nowhere"), "{problems:?}");
            assert!(said(12, "no words and no actions"), "{problems:?}");
            assert!(!problems.iter().any(|p| p.line == 6), "the short line fits: {problems:?}");
            // Each warning has its fix, apart from its message (the checker's fix line, --json's and MCP's fix).
            for (p, fix) in &found {
                assert!(!fix.is_empty() && !p.message.contains(fix.as_str()), "no fix of its own: {} / {fix}", p.message);
            }
            let fix = |line: usize| found.iter().find(|(p, _)| p.line == line).map(|(_, f)| f.as_str()).unwrap_or("");
            assert!(fix(9).starts_with("put it in "), "{found:?}");
            assert!(fix(8).starts_with("use one of its characters' names: \"Tor\""), "{found:?}");
            // Without the disc, the empty, speaker and choice checks still run.
            let plain = check(&edits, level, 91000, Some(&catalog), None);
            assert!(plain.iter().any(|(p, _)| p.line == 7) && !plain.iter().any(|(p, _)| p.line == 9), "{plain:?}");
        });
    }

    #[test]
    fn the_ai_guide_has_text_that_fits() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`neopets-app --level-text-fit \"TEXT\"", "`--where`", "--fonts --json`", "`textbox`", "`textfit WHERE", "`split`", "`shorten`", "`missing`"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn the_quest_lists_letters() {
        // Bevy's default font is monospaced: its advance is the same for every letter, a fraction of its em.
        let a = default_font_advance().expect("the default font's metrics");
        assert!((0.3..1.0).contains(&a));
        assert_eq!(list_lines("Coins collected: 3 / 10", 12), vec!["Coins", "collected: 3", "/ 10"]);
    }
}
