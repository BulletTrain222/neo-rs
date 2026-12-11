//! The level editor's flag browser (docs/EDITOR-ROADMAP.md part 49; this build's own tool): a third tab along the
//! bottom, beside the Project and the Timeline. It lists the game's story flags (0 to 742) with whether each is on
//! in the game now, what the disc's quest rows say of it (SPEC-0049's glosses, read from the disc at run time:
//! "done T", "start T"), where this level uses it, what it means in the story notes (part 84: the campaign's notes, or
//! the world's own, story_notes.rs) and the user's own note; and beside them the level's values with their numbers
//! now, their uses, their meanings and the user's notes. The notes are the user's, kept in their levels folder
//! (`flags.txt`, and the story notes' files), not in the source.

use super::*;
use neopets_sim::level_edit::{FlagNotes, Uses};

/// The story notes' meanings' colour (part 84): a pale gold, apart from the user's own notes.
const MEANING: Color = Color::srgb(0.93, 0.85, 0.55);

/// The flag rows and the value rows a page shows.
const FROWS: usize = 9;
const VROWS: usize = 9;
const ROW: f32 = 22.0;
/// The values' column's width.
const VALUES_W: f32 = 560.0;
/// The story notes' meanings' columns' widths (part 84).
const MEANING_W: f32 = 200.0;
const VALUE_MEANING_W: f32 = 140.0;
/// The game's story flags (`save::FLAGS`: 0 to 742).
const FLAGS: u32 = neopets_sim::save::FLAGS as u32;

/// What the flag browser's clicks hit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FlHit {
    /// Which flags are listed: used or noted, on in the game, or all.
    Mode,
    Prev,
    Next,
    /// Flag row k's note, and value row k's.
    Note(usize),
    ValueNote(usize),
}

/// A part of the flag browser shown or coloured as it stands.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FlPart {
    Panel,
    Row(usize),
    ValueRow(usize),
    Button(FlHit),
}

/// A text of the flag browser.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FlText {
    Mode,
    Page,
    Num(usize),
    On(usize),
    Gloss(usize),
    Uses(usize),
    Note(usize),
    Value(usize),
    Now(usize),
    ValueUses(usize),
    ValueNote(usize),
    /// What the story notes say a flag or a value means (part 84).
    Meaning(usize),
    ValueMeaning(usize),
}

/// The flag browser's state, kept in the editor.
#[derive(Default)]
pub(crate) struct Fl {
    /// Its tab is in front of the Project's and the Timeline's.
    pub(crate) shown: bool,
    /// 0 the flags this level uses or the user noted, 1 those on in the game now, 2 all.
    pub(crate) mode: u8,
    pub(crate) page: usize,
    /// The user's notes, and whether their file was read.
    pub(crate) notes: FlagNotes,
    read: bool,
    /// The flags and the values listed (worked out each frame while the tab is in front).
    pub(crate) rows: Vec<u32>,
    pub(crate) values: Vec<String>,
    pub(crate) uses: Uses,
    /// The disc's quest rows (for the glosses), read once.
    quests: Vec<neopets_sim::mappage::Quest>,
    /// Part 84: the story notes the world being edited is in (its campaign's, or its own), their file, and when and for
    /// which world they were last looked for (again each second, so that an AI's change shows).
    pub(crate) story: Option<neopets_sim::story_notes::Notes>,
    pub(crate) story_file: Option<PathBuf>,
    story_looked: Option<(u32, std::time::Instant)>,
}

/// The story notes of world `pack` looked for again (part 84), at most once a second.
fn load_story(fl: &mut Fl, pack: u32) {
    if fl.story_looked.is_some_and(|(p, at)| p == pack && at.elapsed().as_secs_f32() < 1.0) {
        return;
    }
    fl.story_looked = Some((pack, std::time::Instant::now()));
    let whose = crate::story_notes::of_world(pack);
    fl.story = crate::story_notes::load(&whose);
    fl.story_file = Some(whose.file());
}

/// The file of the user's notes on the flags and values: beside the levels, as theirs.
pub(crate) fn notes_path() -> PathBuf {
    folder().join("flags.txt")
}

/// The notes read from their file (none when it isn't there).
pub(crate) fn load_notes(ed: &mut Editor) {
    ed.fl.read = true;
    ed.fl.notes = neopets_sim::level_edit::read_flag_notes(&std::fs::read_to_string(notes_path()).unwrap_or_default());
}

/// A flag's or a value's note set (an empty note takes it away) and the notes file written again; what was done.
pub(crate) fn note(ed: &mut Editor, flag: Option<u32>, value: Option<&str>, text: &str) -> String {
    if !ed.fl.read {
        load_notes(ed);
    }
    let text = text.trim().replace('"', "'").replace('\n', " ");
    let what = match (flag, value) {
        (Some(f), _) if f < FLAGS => {
            if text.is_empty() {
                ed.fl.notes.flags.remove(&f);
            } else {
                ed.fl.notes.flags.insert(f, text.clone());
            }
            format!("Flag {f}")
        }
        (None, Some(v)) if neopets_sim::level_edit::value_name_ok(v) => {
            if text.is_empty() {
                ed.fl.notes.values.remove(v);
            } else {
                ed.fl.notes.values.insert(v.to_string(), text.clone());
            }
            format!("Value {v}")
        }
        (Some(f), _) => return format!("Flag {f} is not one of the game's (0 to {})", FLAGS - 1),
        _ => return "Not a value's name".to_string(),
    };
    let file = notes_path();
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(&file, neopets_sim::level_edit::flag_notes_text(&ed.fl.notes)) {
        Err(e) => format!("{}: {e}", file.display()),
        Ok(()) if text.is_empty() => format!("{what} has no note now"),
        Ok(()) => format!("{what}'s note kept in {}", file.display()),
    }
}

/// The flags and values listed as the mode stands (the page kept on the list).
fn work_out(ed: &mut Editor, play: &crate::play::Play) {
    if !ed.fl.read {
        load_notes(ed);
    }
    if ed.fl.quests.is_empty() {
        ed.fl.quests = play.map_tables().0;
    }
    ed.fl.uses = ed.edits.uses();
    load_story(&mut ed.fl, ed.pack);
    let fl = &mut ed.fl;
    let meant = fl.story.as_ref().map(|n| n.meanings.clone()).unwrap_or_default();
    fl.rows = match fl.mode {
        0 => {
            let mut v: Vec<u32> = fl.uses.flags.keys().chain(fl.notes.flags.keys()).chain(meant.flags.keys()).copied().filter(|f| *f < FLAGS).collect();
            v.sort_unstable();
            v.dedup();
            v
        }
        1 => (0..FLAGS).filter(|f| play.state.flag(*f as u16)).collect(),
        _ => (0..FLAGS).collect(),
    };
    let mut values: Vec<String> = fl.uses.values.keys().chain(fl.notes.values.keys()).chain(meant.values.keys()).chain(play.progress.values.keys()).cloned().collect();
    values.sort();
    values.dedup();
    fl.values = values;
    let pages = pages(fl);
    fl.page = fl.page.min(pages - 1);
}

fn pages(fl: &Fl) -> usize {
    fl.rows.len().div_ceil(FROWS).max(fl.values.len().div_ceil(VROWS)).max(1)
}

/// The flag browser's clicks (after the Timeline's), and its lists worked out while it is in front.
pub fn fl_input(mouse: Res<ButtonInput<MouseButton>>, mut ed: ResMut<Editor>, ui: Res<EditorUi>, play: Option<ResMut<PlayState>>) {
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let ed = &mut *ed;
    if !ed.open || !ed.fl.shown {
        return;
    }
    work_out(ed, play);
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(Hit::Fl(h)) = ui.under else { return };
    match h {
        FlHit::Mode => {
            ed.fl.mode = (ed.fl.mode + 1) % 3;
            ed.fl.page = 0;
        }
        FlHit::Prev => ed.fl.page = ed.fl.page.saturating_sub(1),
        FlHit::Next => ed.fl.page = (ed.fl.page + 1).min(pages(&ed.fl) - 1),
        FlHit::Note(k) => {
            if let Some(f) = ed.fl.rows.get(ed.fl.page * FROWS + k).copied() {
                ev_click(ed, play, EvField::FlagNote(f));
            }
        }
        FlHit::ValueNote(k) => {
            let k = ed.fl.page * VROWS + k;
            if k < ed.fl.values.len() {
                ev_click(ed, play, EvField::ValueNote(k));
            }
        }
    }
}

/// The mode's words.
fn mode_words(mode: u8) -> &'static str {
    match mode {
        0 => "Used or noted",
        1 => "On in the game",
        _ => "All flags",
    }
}

fn text_cell(r: &mut ChildSpawnerCommands, width: Option<f32>, txt: FlText, colour: Color) {
    r.spawn(Node { width: width.map_or(Val::Auto, px), flex_grow: if width.is_none() { 1.0 } else { 0.0 }, flex_shrink: 0.0, min_width: px(0), overflow: Overflow::clip(), padding: UiRect::horizontal(px(3)), ..default() }).with_children(|c| {
        c.spawn((Text::default(), font(12.0), TextColor(colour), TextLayout::no_wrap(), txt));
    });
}

fn head_cell(r: &mut ChildSpawnerCommands, width: Option<f32>, words: &str) {
    r.spawn(Node { width: width.map_or(Val::Auto, px), flex_grow: if width.is_none() { 1.0 } else { 0.0 }, flex_shrink: 0.0, min_width: px(0), overflow: Overflow::clip(), padding: UiRect::horizontal(px(3)), ..default() }).with_children(|c| {
        c.spawn((Text::new(words), font(11.0), TextColor(DIM), TextLayout::no_wrap()));
    });
}

fn note_field(r: &mut ChildSpawnerCommands, width: Option<f32>, hit: FlHit, txt: FlText) {
    r.spawn((
        Node {
            width: width.map_or(Val::Auto, px),
            flex_grow: if width.is_none() { 1.0 } else { 0.0 },
            flex_shrink: 0.0,
            height: px(18),
            min_width: px(0),
            padding: UiRect::horizontal(px(4)),
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        BackgroundColor(FIELD),
        BorderColor::all(EDGE),
        Hit::Fl(hit),
        FlPart::Button(hit),
    ))
    .with_children(|f| {
        f.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), txt));
    });
}

fn fl_button(r: &mut ChildSpawnerCommands, label: &str, hit: FlHit, txt: Option<FlText>) {
    r.spawn((
        Node { padding: UiRect::axes(px(8), px(1)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), align_items: AlignItems::Center, ..default() },
        BackgroundColor(BUTTON),
        BorderColor::all(EDGE),
        Hit::Fl(hit),
        FlPart::Button(hit),
    ))
    .with_children(|b| {
        let mut t = b.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
        if let Some(x) = txt {
            t.insert(x);
        }
    });
}

/// The flag browser, in the Project's place along the bottom (shown by its tab).
pub(crate) fn spawn(commands: &mut Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(insp_w()),
                bottom: px(STATUS_H),
                height: px(proj_h()),
                flex_direction: FlexDirection::Column,
                border: UiRect::top(px(1)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(BG),
            BorderColor::all(EDGE),
            GlobalZIndex(5006),
            Hit::Pane(Pane::Timeline),
            EditorPanel,
            FlPart::Panel,
            Docked { right: Some(by_insp(0.0)), height: Some(by_proj(0.0)), ..default() },
            Visibility::Hidden,
        ))
        .with_children(|p| {
            // The tabs; which flags are listed, the page and its buttons.
            p.spawn((Node { height: px(TAB_H), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, justify_content: JustifyContent::SpaceBetween, ..default() }, BackgroundColor(STRIP))).with_children(|s| {
                timeline::tabs_in(s, 2);
                s.spawn(Node { height: px(TAB_H), align_items: AlignItems::Center, column_gap: px(6), padding: UiRect::right(px(6)), ..default() }).with_children(|r| {
                    r.spawn((Text::new("Flags:"), font(12.0), TextColor(DIM), TextLayout::no_wrap()));
                    fl_button(r, "", FlHit::Mode, Some(FlText::Mode));
                    r.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), FlText::Page));
                    fl_button(r, "<", FlHit::Prev, None);
                    fl_button(r, ">", FlHit::Next, None);
                });
            });
            p.spawn(Node { flex_grow: 1.0, flex_direction: FlexDirection::Row, column_gap: px(8), padding: UiRect::all(px(4)), ..default() }).with_children(|b| {
                // The story flags.
                b.spawn(Node { flex_grow: 1.0, min_width: px(0), flex_direction: FlexDirection::Column, ..default() }).with_children(|c| {
                    c.spawn(Node { height: px(ROW), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        head_cell(r, Some(40.0), "Flag");
                        head_cell(r, Some(34.0), "Now");
                        head_cell(r, Some(210.0), "The disc's quest rows (game)");
                        head_cell(r, None, "This level");
                        head_cell(r, Some(MEANING_W), "What it means (story notes)");
                        head_cell(r, Some(200.0), "Your note (click to type)");
                    });
                    for k in 0..FROWS {
                        c.spawn((
                            Node { height: px(ROW), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() },
                            BackgroundColor(if k % 2 == 0 { Color::srgba(1.0, 1.0, 1.0, 0.035) } else { Color::NONE }),
                            FlPart::Row(k),
                            Visibility::Hidden,
                        ))
                        .with_children(|r| {
                            text_cell(r, Some(40.0), FlText::Num(k), TEXT);
                            text_cell(r, Some(34.0), FlText::On(k), DIM);
                            text_cell(r, Some(210.0), FlText::Gloss(k), DIM);
                            text_cell(r, None, FlText::Uses(k), TEXT);
                            text_cell(r, Some(MEANING_W), FlText::Meaning(k), MEANING);
                            note_field(r, Some(200.0), FlHit::Note(k), FlText::Note(k));
                        });
                    }
                });
                // The level's values.
                b.spawn((Node { width: px(VALUES_W), flex_shrink: 0.0, flex_direction: FlexDirection::Column, border: UiRect::left(px(1)), padding: UiRect::left(px(6)), ..default() }, BorderColor::all(EDGE))).with_children(|c| {
                    c.spawn(Node { height: px(ROW), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        head_cell(r, Some(100.0), "Value");
                        head_cell(r, Some(44.0), "Now");
                        head_cell(r, Some(140.0), "This level");
                        head_cell(r, Some(VALUE_MEANING_W), "Means (story notes)");
                        head_cell(r, None, "Your note");
                    });
                    for k in 0..VROWS {
                        c.spawn((
                            Node { height: px(ROW), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() },
                            BackgroundColor(if k % 2 == 0 { Color::srgba(1.0, 1.0, 1.0, 0.035) } else { Color::NONE }),
                            FlPart::ValueRow(k),
                            Visibility::Hidden,
                        ))
                        .with_children(|r| {
                            text_cell(r, Some(100.0), FlText::Value(k), TEXT);
                            text_cell(r, Some(44.0), FlText::Now(k), TEXT);
                            text_cell(r, Some(140.0), FlText::ValueUses(k), TEXT);
                            text_cell(r, Some(VALUE_MEANING_W), FlText::ValueMeaning(k), MEANING);
                            note_field(r, None, FlHit::ValueNote(k), FlText::ValueNote(k));
                        });
                    }
                });
            });
        });
}

/// The flag browser shown as the lists, the game and the typing stand.
pub fn fl_show(
    ed: Res<Editor>,
    ui: Res<EditorUi>,
    play: Option<Res<PlayState>>,
    mut parts: Query<(&FlPart, &mut Node, &mut Visibility, Option<&mut BackgroundColor>)>,
    mut texts: Query<(&FlText, &mut Text, &mut TextColor)>,
) {
    if !ed.open {
        return;
    }
    let Some(play) = play else { return };
    let play = &play.play;
    let fl = &ed.fl;
    let flag = |k: usize| fl.rows.get(fl.page * FROWS + k).copied();
    let value = |k: usize| fl.values.get(fl.page * VROWS + k);
    let typing = |f: EvField| match &ed.ev_typing {
        Some((g, text)) if *g == f => Some(if ed.fresh { text.clone() } else { format!("{text}_") }),
        _ => None,
    };
    for (part, mut node, mut vis, bg) in &mut parts {
        let mut colour: Option<Color> = None;
        let on = match *part {
            FlPart::Panel => {
                let d = if fl.shown { Display::Flex } else { Display::None };
                if node.display != d {
                    node.display = d;
                }
                fl.shown
            }
            FlPart::Row(k) => flag(k).is_some(),
            FlPart::ValueRow(k) => value(k).is_some(),
            FlPart::Button(h) => {
                let field = match h {
                    FlHit::Note(k) => flag(k).map(EvField::FlagNote),
                    FlHit::ValueNote(k) => value(k).map(|_| EvField::ValueNote(fl.page * VROWS + k)),
                    _ => None,
                };
                let hover = ui.under == Some(Hit::Fl(h));
                colour = Some(match (h, field) {
                    (FlHit::Note(_) | FlHit::ValueNote(_), Some(f)) if ed.ev_typing.as_ref().is_some_and(|(g, _)| *g == f) => TYPING,
                    (FlHit::Note(_) | FlHit::ValueNote(_), _) if hover => Color::srgb(0.2, 0.2, 0.2),
                    (FlHit::Note(_) | FlHit::ValueNote(_), _) => FIELD,
                    _ if hover => BUTTON_HOVER,
                    _ => BUTTON,
                });
                true
            }
        };
        let v = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
        if let (Some(c), Some(mut bg)) = (colour, bg) {
            if bg.0 != c {
                bg.0 = c;
            }
        }
    }
    if !fl.shown {
        return;
    }
    let uses = |v: Option<&Vec<String>>| v.map_or(String::new(), |u| u.join("; "));
    for (tx, mut text, mut tc) in &mut texts {
        let (s, c) = match *tx {
            FlText::Mode => (mode_words(fl.mode).to_string(), TEXT),
            FlText::Page => (
                format!("{} flag{}, {} value{}; page {} of {}", fl.rows.len(), if fl.rows.len() == 1 { "" } else { "s" }, fl.values.len(), if fl.values.len() == 1 { "" } else { "s" }, fl.page + 1, pages(fl)),
                TEXT,
            ),
            FlText::Num(k) => (flag(k).map_or(String::new(), |f| f.to_string()), TEXT),
            FlText::On(k) => match flag(k).map(|f| play.state.flag(f as u16)) {
                Some(true) => ("on".to_string(), Color::srgb(0.55, 0.85, 0.45)),
                Some(false) => ("off".to_string(), DIM),
                None => (String::new(), DIM),
            },
            FlText::Gloss(k) => (flag(k).and_then(|f| neopets_sim::mappage::flag_gloss(&fl.quests, f as i32)).unwrap_or_default(), DIM),
            FlText::Uses(k) => (flag(k).map_or(String::new(), |f| uses(fl.uses.flags.get(&f))), TEXT),
            FlText::Note(k) => match flag(k) {
                Some(f) => match typing(EvField::FlagNote(f)) {
                    Some(t) => (t, Color::WHITE),
                    None => (fl.notes.flags.get(&f).cloned().unwrap_or_default(), TEXT),
                },
                None => (String::new(), TEXT),
            },
            FlText::Meaning(k) => (flag(k).and_then(|f| fl.story.as_ref()?.flag(f).map(str::to_string)).unwrap_or_default(), MEANING),
            FlText::ValueMeaning(k) => (value(k).and_then(|v| fl.story.as_ref()?.value(v).map(str::to_string)).unwrap_or_default(), MEANING),
            FlText::Value(k) => (value(k).cloned().unwrap_or_default(), TEXT),
            FlText::Now(k) => (value(k).map_or(String::new(), |v| play.progress.value(v).to_string()), TEXT),
            FlText::ValueUses(k) => (value(k).map_or(String::new(), |v| uses(fl.uses.values.get(v))), TEXT),
            FlText::ValueNote(k) => match value(k) {
                Some(v) => match typing(EvField::ValueNote(fl.page * VROWS + k)) {
                    Some(t) => (t, Color::WHITE),
                    None => (fl.notes.values.get(v).cloned().unwrap_or_default(), TEXT),
                },
                None => (String::new(), TEXT),
            },
        };
        if text.0 != s {
            text.0 = s;
        }
        if tc.0 != c {
            tc.0 = c;
        }
    }
}

/// A level script's `flags print`: the listed flags and values, each with the game's gloss, its uses, its meaning in the
/// story notes (part 84) and the note.
pub(crate) fn report(ed: &mut Editor, play: &crate::play::Play) -> Vec<String> {
    // The story notes read again now (an AI's change just made shows).
    ed.fl.story_looked = None;
    work_out(ed, play);
    let fl = &ed.fl;
    let story = match (&fl.story, &fl.story_file) {
        (Some(_), Some(f)) => crate::level_tools::shown(f),
        _ => "none".to_string(),
    };
    let mut out = vec![format!("flags: {} listed ({}), {} values; notes in {}; story notes {story}", fl.rows.len(), mode_words(fl.mode), fl.values.len(), notes_path().display())];
    let meaning = |f: Option<u32>, v: Option<&str>| {
        let n = fl.story.as_ref();
        match (f, v) {
            (Some(f), _) => n.and_then(|n| n.flag(f)).unwrap_or_default().to_string(),
            (None, Some(v)) => n.and_then(|n| n.value(v)).unwrap_or_default().to_string(),
            _ => String::new(),
        }
    };
    for f in fl.rows.iter().take(64) {
        out.push(format!(
            "flag {f} {}: game \"{}\", level \"{}\", meaning \"{}\", note \"{}\"",
            if play.state.flag(*f as u16) { "on" } else { "off" },
            neopets_sim::mappage::flag_gloss(&fl.quests, *f as i32).unwrap_or_default(),
            fl.uses.flags.get(f).map_or(String::new(), |u| u.join("; ")),
            meaning(Some(*f), None),
            fl.notes.flags.get(f).cloned().unwrap_or_default()
        ));
    }
    for v in &fl.values {
        out.push(format!(
            "value {v} = {}: level \"{}\", meaning \"{}\", note \"{}\"",
            play.progress.value(v),
            fl.uses.values.get(v).map_or(String::new(), |u| u.join("; ")),
            meaning(None, Some(v)),
            fl.notes.values.get(v).cloned().unwrap_or_default()
        ));
    }
    out
}
