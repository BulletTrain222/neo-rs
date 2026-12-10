//! The level editor's Timeline (docs/EDITOR-ROADMAP.md part 31; this build's own tool, laid out after Unity's
//! Timeline window): the picked event's actions in time, on rows for the camera, the hero, each added thing, the
//! sounds, the screen and the text, as `neopets_sim::cutscene` works them out from how the event runner plays them.
//! A playhead scrubs or plays the time; a key dragged along its row starts its action then (the event's waits are
//! written again); and while it previews, the view shows the shot up at that time, the added characters where the
//! actions have them, and the fade, the bars and the words over it. Stop gives the view and the characters back.

use super::*;
use neopets_sim::cutscene::{self, Key as TlKey, Row as TlRow};
use neopets_sim::level_edit::Action as Act;
use std::collections::BTreeMap;

/// The rows' names' width, a row's height and the ruler's.
const LABEL_W: f32 = 130.0;
const LANE_H: f32 = 22.0;
const RULER_H: f32 = 20.0;
/// The most rows, keys and ruler marks shown.
const ROWS: usize = 8;
const KEYS: usize = 48;
const TICKS: usize = 40;
/// The bars' height on the game's screen: 32 of its 448 lines each (SPEC-0052).
const BAR: f32 = 32.0 / 448.0;
/// Dragged keys land on twentieths of a second.
const SNAP: f32 = 0.05;

/// What the Timeline's clicks hit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TlHit {
    /// The bottom's tabs: the Project (false) or the Timeline (true); and the flag browser's (part 49).
    Tab(bool),
    FlagsTab,
    Play,
    Stop,
    Ruler,
    Lane(usize),
    Key(usize),
}

/// A part of the Timeline that is shown, placed or coloured as the time and the event stand.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TlPart {
    Panel,
    Body,
    Empty,
    RowName(usize),
    Lane(usize),
    Key(usize),
    Tick(usize),
    Head,
    Button(TlHit),
    /// Over the view: the fade, the bars (top or bottom) and the words.
    Fade,
    Bar(bool),
    Caption,
}

/// A text of the Timeline.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TlText {
    RowName(usize),
    Key(usize),
    Tick(usize),
    Time,
    Play,
    Title,
    Caption,
}

/// A level script's Timeline commands (`timeline at S`, `play`, `stop`, `move I S`).
#[derive(Clone, Copy, Debug)]
pub(crate) enum TlDo {
    At(f32),
    Play,
    Stop,
    Move(usize, f32),
}

/// A key being dragged: its action, where it was grabbed (seconds after its start), the mouse's x then, and the
/// start it would have now.
#[derive(Clone, Copy, Debug)]
struct Drag {
    index: usize,
    grab: f32,
    x0: f32,
    start: f32,
    moved: bool,
}

/// The Timeline's state, kept in the editor.
#[derive(Default)]
pub(crate) struct Tl {
    /// The Timeline's tab is in front of the Project's.
    pub(crate) shown: bool,
    /// The playhead, in seconds.
    t: f32,
    playing: bool,
    /// The preview is on (from a play, a scrub or a key clicked until Stop, another pick or the editor closing).
    live: bool,
    scrub: bool,
    drag: Option<Drag>,
    /// The key last clicked (its action's place in the list).
    picked: Option<usize>,
    /// The event shown.
    event: Option<u32>,
    /// The seconds the lanes show (kept while a key is dragged, so the lanes don't stretch under it).
    span: f32,
    /// The view and the characters' places before the preview, given back by Stop.
    saved_free: Option<FreeCam>,
    saved_actors: Vec<(u32, [f32; 3], [f32; 3])>,
    /// The time last previewed (a scrub runs the animations on to a new time).
    last: Option<f32>,
    pub(crate) script: Vec<TlDo>,
}

/// The seconds an action takes when the editor can tell: a once-through animation's clip.
fn guess<'a>(play: &'a crate::play::Play, names: &'a BTreeMap<(Option<u32>, String), u32>) -> impl Fn(&Act) -> Option<f32> + 'a {
    move |a| match a {
        Act::Anim { who, anim, .. } => anim.number(names, *who).and_then(|n| play.clip_seconds(*who, n)),
        _ => None,
    }
}

/// The picked event's actions, their keys and the whole length.
fn event_keys(ed: &Editor, play: &crate::play::Play) -> Option<(Vec<Act>, Vec<TlKey>, f32)> {
    let (_, e) = picked_event(ed)?;
    let g = guess(play, &ed.edits.anim_names);
    let (keys, total) = cutscene::keys(&e.actions, &g);
    Some((e.actions.clone(), keys, total))
}

/// The rows shown (the first `ROWS` in their order), and the keys on them with their row's place (the first `KEYS`).
fn layout(keys: &[TlKey]) -> (Vec<TlRow>, Vec<(usize, TlKey)>) {
    let mut rows: Vec<TlRow> = keys.iter().map(|k| k.row).collect();
    rows.sort();
    rows.dedup();
    rows.truncate(ROWS);
    let shown = keys.iter().filter_map(|k| rows.iter().position(|r| *r == k.row).map(|r| (r, *k))).take(KEYS).collect();
    (rows, shown)
}

/// The lanes' pixels a second: `span` seconds (4 at least) across them.
fn per_second(ui: &EditorUi, span: f32) -> f32 {
    (ui.size.x - insp_w() - LABEL_W).max(60.0) / span.max(4.0)
}

/// The time under the mouse's x (the lanes start after the rows' names, at the window's left).
fn time_at(ui: &EditorUi, x: f32, span: f32) -> f32 {
    ((x - LABEL_W) / per_second(ui, span)).max(0.0)
}

fn row_name(ed: &Editor, play: &crate::play::Play, win: &crate::level_add::AddWindow, r: TlRow) -> String {
    match r {
        TlRow::Camera => "Camera".to_string(),
        TlRow::Hero => "Hero".to_string(),
        TlRow::Thing(id) => name_of(ed, play, win, Sel::Piece(id)).0,
        TlRow::Sound => "Sounds".to_string(),
        TlRow::Screen => "Screen".to_string(),
        TlRow::Text => "Text".to_string(),
        TlRow::Other => "Other".to_string(),
    }
}

fn row_color(r: TlRow) -> Color {
    match r {
        TlRow::Camera => CAMERA_COLOR,
        TlRow::Hero | TlRow::Thing(_) => Kind::Character.color(),
        TlRow::Sound => Color::srgb(0.62, 0.50, 0.86),
        TlRow::Screen => Color::srgb(0.48, 0.66, 0.74),
        TlRow::Text => EVENT_COLOR,
        TlRow::Other => Color::srgb(0.62, 0.62, 0.62),
    }
}

/// A key's words: what its action does, shortly.
pub(crate) fn label(a: &Act) -> String {
    match a {
        Act::Camera { id, .. } => format!("camera {id}"),
        Act::Glide { id, .. } => format!("glide to {id}"),
        Act::CameraOff => "camera off".to_string(),
        Act::Ride { path, .. } => format!("ride path {path}"),
        Act::Track { keys, .. } => format!("track through {} cameras", keys.len()),
        Act::Walk { point, .. } => format!("walk to {point}"),
        Act::Place { point, .. } => format!("put at {point}"),
        Act::Face { at: Some(o), .. } => format!("face {o}"),
        Act::Face { at: None, .. } => "face the hero".to_string(),
        Act::Move { point, .. } => format!("move to {point}"),
        Act::Anim { anim, looped, .. } => format!("{}{}", anim.word(), if *looped { " (loop)" } else { "" }),
        Act::Sound { cue, .. } => format!("sound {cue}"),
        Act::Fade { out, .. } => if *out { "fade out" } else { "fade in" }.to_string(),
        Act::Letterbox { on, .. } => if *on { "bars on" } else { "bars off" }.to_string(),
        Act::Shake { strength, .. } => format!("shake {}", number(*strength)),
        Act::Haze(_) => "haze".to_string(),
        Act::Movie(n) => format!("movie {n}"),
        Act::Text(w) => w.clone(),
        Act::Say { who, text } => format!("{who}: {text}"),
        Act::Line { pack, n } => format!("line {n} of {pack}"),
        a => DoKind::of(a).name().to_lowercase(),
    }
}

/// A colour a little lighter (a picked or hovered key).
fn lighter(c: Color) -> Color {
    let s = c.to_srgba();
    Color::srgb((s.red + 0.15).min(1.0), (s.green + 0.15).min(1.0), (s.blue + 0.15).min(1.0))
}

/// The bottom's tabs, the Project's, the Timeline's and the flag browser's (`front`: 0, 1 or 2 is in front).
pub(crate) fn tabs_in(s: &mut ChildSpawnerCommands, front: u8) {
    s.spawn(Node { height: px(TAB_H), flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, ..default() }).with_children(|r| {
        for (k, (title, hit)) in [("Project", TlHit::Tab(false)), ("Timeline", TlHit::Tab(true)), ("Flags", TlHit::FlagsTab)].into_iter().enumerate() {
            let on = k as u8 == front;
            r.spawn((
                Node { height: px(TAB_H - 3.0), padding: UiRect::horizontal(px(12)), align_items: AlignItems::Center, ..default() },
                BackgroundColor(if on { TAB } else { STRIP }),
                Hit::Tl(hit),
                TlPart::Button(hit),
            ))
            .with_children(|t| {
                t.spawn((Text::new(title), font(12.0), TextColor(if on { TEXT } else { DIM }), TextLayout::no_wrap()));
            });
        }
    });
}

/// The Project's tab strip, with the Timeline's tab beside its own.
pub(crate) fn project_tabs(ui: &mut ChildSpawnerCommands) {
    ui.spawn((Node { height: px(TAB_H), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, ..default() }, BackgroundColor(STRIP))).with_children(|s| tabs_in(s, 0));
}

fn tl_button(r: &mut ChildSpawnerCommands, label: &str, hit: TlHit, txt: Option<TlText>) {
    r.spawn((
        Node { padding: UiRect::axes(px(8), px(1)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), align_items: AlignItems::Center, ..default() },
        BackgroundColor(BUTTON),
        BorderColor::all(EDGE),
        Hit::Tl(hit),
        TlPart::Button(hit),
    ))
    .with_children(|b| {
        let mut t = b.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
        if let Some(x) = txt {
            t.insert(x);
        }
    });
}

/// The Timeline, in the Project's place along the bottom (shown by its tab), and the preview's fade, bars and words
/// over the view.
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
            Docked { right: Some(by_insp(0.0)), height: Some(by_proj(0.0)), ..default() },
            BackgroundColor(BG),
            BorderColor::all(EDGE),
            GlobalZIndex(5005),
            Hit::Pane(Pane::Timeline),
            EditorPanel,
            TlPart::Panel,
            Visibility::Hidden,
        ))
        .with_children(|p| {
            // The tabs; the event's name, Play and Stop, and the time.
            p.spawn((Node { height: px(TAB_H), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, justify_content: JustifyContent::SpaceBetween, ..default() }, BackgroundColor(STRIP))).with_children(|s| {
                tabs_in(s, 1);
                s.spawn(Node { height: px(TAB_H), align_items: AlignItems::Center, column_gap: px(6), padding: UiRect::right(px(6)), ..default() }).with_children(|r| {
                    r.spawn((Text::default(), font(12.0), TextColor(DIM), TextLayout::no_wrap(), TlText::Title));
                    tl_button(r, "Play", TlHit::Play, Some(TlText::Play));
                    tl_button(r, "Stop", TlHit::Stop, None);
                    r.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), TlText::Time));
                });
            });
            p.spawn((Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, ..default() }, TlPart::Body, Visibility::Hidden)).with_children(|b| {
                // The ruler: seconds marked along it; a click or drag on it moves the playhead.
                b.spawn(Node { height: px(RULER_H), flex_shrink: 0.0, flex_direction: FlexDirection::Row, ..default() }).with_children(|r| {
                    r.spawn(Node { width: px(LABEL_W), flex_shrink: 0.0, padding: UiRect::left(px(6)), align_items: AlignItems::Center, ..default() }).with_children(|l| {
                        l.spawn((Text::new("seconds"), font(11.0), TextColor(DIM), TextLayout::no_wrap()));
                    });
                    r.spawn((Node { flex_grow: 1.0, height: px(RULER_H), overflow: Overflow::clip(), ..default() }, BackgroundColor(FIELD), Hit::Tl(TlHit::Ruler))).with_children(|ru| {
                        for i in 0..TICKS {
                            ru.spawn((Node { position_type: PositionType::Absolute, left: px(0), top: px(3), ..default() }, Text::default(), font(10.0), TextColor(DIM), TextLayout::no_wrap(), TlPart::Tick(i), TlText::Tick(i), Visibility::Hidden));
                        }
                    });
                });
                // The rows: their names, and their lanes with the keys and the playhead over them.
                b.spawn(Node { flex_grow: 1.0, flex_direction: FlexDirection::Row, ..default() }).with_children(|r| {
                    r.spawn(Node { width: px(LABEL_W), flex_shrink: 0.0, flex_direction: FlexDirection::Column, ..default() }).with_children(|l| {
                        for i in 0..ROWS {
                            l.spawn((Node { height: px(LANE_H), flex_shrink: 0.0, padding: UiRect::left(px(6)), align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() }, TlPart::RowName(i), Visibility::Hidden)).with_children(|n| {
                                n.spawn((Text::default(), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), TlText::RowName(i)));
                            });
                        }
                    });
                    r.spawn(Node { flex_grow: 1.0, overflow: Overflow::clip(), ..default() }).with_children(|lanes| {
                        for i in 0..ROWS {
                            lanes.spawn((
                                Node { position_type: PositionType::Absolute, left: px(0), right: px(0), top: px(i as f32 * LANE_H), height: px(LANE_H), ..default() },
                                BackgroundColor(if i % 2 == 0 { Color::srgba(1.0, 1.0, 1.0, 0.035) } else { Color::NONE }),
                                Hit::Tl(TlHit::Lane(i)),
                                TlPart::Lane(i),
                                Visibility::Hidden,
                            ));
                        }
                        for k in 0..KEYS {
                            lanes
                                .spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(0),
                                        top: px(0),
                                        width: px(10),
                                        height: px(LANE_H - 6.0),
                                        padding: UiRect::horizontal(px(3)),
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip(),
                                        border: UiRect::all(px(1)),
                                        border_radius: BorderRadius::all(px(3)),
                                        ..default()
                                    },
                                    BackgroundColor(BUTTON),
                                    BorderColor::all(EDGE),
                                    Hit::Tl(TlHit::Key(k)),
                                    TlPart::Key(k),
                                    Visibility::Hidden,
                                ))
                                .with_children(|t| {
                                    t.spawn((Text::default(), font(11.0), TextColor(Color::srgb(0.08, 0.08, 0.08)), TextLayout::no_wrap(), TlText::Key(k)));
                                });
                        }
                        lanes.spawn((Node { position_type: PositionType::Absolute, left: px(0), top: px(0), bottom: px(0), width: px(2), ..default() }, BackgroundColor(Color::srgb(0.92, 0.32, 0.26)), TlPart::Head, Visibility::Hidden));
                    });
                });
            });
            p.spawn((Node { position_type: PositionType::Absolute, top: px(TAB_H + 40.0), left: px(0), right: px(0), justify_content: JustifyContent::Center, ..default() }, TlPart::Empty)).with_children(|e| {
                e.spawn((Text::new("Pick an event to see its actions on the timeline"), font(13.0), TextColor(DIM), TextLayout::no_wrap()));
            });
        });
    // Over the view while previewing: the fade, the bars and the words.
    let view = |top: Val, bottom: Val, height: Val| Node { position_type: PositionType::Absolute, left: px(hier_w()), right: px(insp_w()), top, bottom, height, ..default() };
    // Their edges follow the panels' sizes (report 379).
    let dock = |bottom: bool| Docked { left: Some(by_hier(0.0)), right: Some(by_insp(0.0)), bottom: bottom.then(|| by_proj(STATUS_H)), ..default() };
    commands.spawn((view(px(TOOLBAR_H + TAB_H), px(proj_h() + STATUS_H), Val::Auto), dock(true), BackgroundColor(Color::NONE), GlobalZIndex(5003), EditorPanel, TlPart::Fade, Visibility::Hidden));
    commands.spawn((view(px(TOOLBAR_H + TAB_H), Val::Auto, px(0)), dock(false), BackgroundColor(Color::BLACK), GlobalZIndex(5004), EditorPanel, TlPart::Bar(true), Visibility::Hidden));
    commands.spawn((view(Val::Auto, px(proj_h() + STATUS_H), px(0)), dock(true), BackgroundColor(Color::BLACK), GlobalZIndex(5004), EditorPanel, TlPart::Bar(false), Visibility::Hidden));
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: px(hier_w() + 40.0), right: px(insp_w() + 40.0), bottom: px(proj_h() + STATUS_H + 36.0), justify_content: JustifyContent::Center, ..default() },
            Docked { left: Some(by_hier(40.0)), right: Some(by_insp(40.0)), bottom: Some(by_proj(STATUS_H + 36.0)), ..default() },
            GlobalZIndex(5004),
            EditorPanel,
            TlPart::Caption,
            Visibility::Hidden,
        ))
        .with_children(|c| {
            c.spawn((Node { padding: UiRect::axes(px(14), px(8)), border_radius: BorderRadius::all(px(6)), max_width: px(640), ..default() }, BackgroundColor(Color::srgba(0.04, 0.05, 0.12, 0.88)))).with_children(|b| {
                b.spawn((Text::default(), font(16.0), TextColor(Color::WHITE), TlText::Caption));
            });
        });
}

/// The preview started: the view and (on first sight) the characters' places kept to give back.
fn start(ed: &mut Editor, dev: &DevMenu) {
    if !ed.tl.live {
        ed.tl.live = true;
        ed.tl.saved_free = dev.free;
        ed.tl.saved_actors.clear();
        ed.tl.last = None;
    }
}

/// The preview stopped: the characters back, and the view (`view`; not when the editor has closed, where the
/// game's camera has it).
fn stop(ed: &mut Editor, play: &mut crate::play::Play, dev: &mut DevMenu, view: bool) {
    if ed.tl.live {
        play.preview_actors_back(&ed.tl.saved_actors);
        if view {
            dev.free = ed.tl.saved_free;
        }
    }
    ed.tl.live = false;
    ed.tl.playing = false;
    ed.tl.scrub = false;
    ed.tl.saved_actors.clear();
    ed.tl.saved_free = None;
    ed.tl.last = None;
}

/// Action `index` of the picked event moved to start at `start` seconds (`cutscene::moved`), as one change.
fn move_key(ed: &mut Editor, play: &mut crate::play::Play, actions: &[Act], index: usize, start: f32, names: &BTreeMap<(Option<u32>, String), u32>) {
    let Some(a) = actions.get(index).filter(|a| !matches!(a, Act::Wait(_))) else {
        ed.say("There's no key there");
        return;
    };
    let what = label(a);
    let new = {
        let g = guess(play, names);
        cutscene::moved(actions, index, start, &g)
    };
    let at = {
        let g = guess(play, names);
        let (keys, _) = cutscene::keys(&new, &g);
        keys.iter().find(|k| new[k.index] == *a).map_or(start, |k| k.start)
    };
    let changed = event_change(ed, play, |e| e.actions = new);
    ed.say(if changed { format!("\"{what}\" starts at {} s", number(at)) } else { format!("\"{what}\" already starts at {} s", number(at)) });
    ed.tl.picked = None;
    ed.tl.last = None;
}

/// The Timeline's clicks and drags, a level script's Timeline commands, the playing time and the preview; and an
/// animation tried from the Inspector, run on. After the panels' clicks (`ui_input`).
pub fn tl_input(mouse: Res<ButtonInput<MouseButton>>, time: Res<Time<bevy::time::Real>>, mut ed: ResMut<Editor>, ui: Res<EditorUi>, play: Option<ResMut<PlayState>>, mut dev: ResMut<DevMenu>) {
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let ed = &mut *ed;
    if !ed.open {
        // The editor closed (or Play left it): the characters back; the view is the game's again.
        if ed.tl.live {
            stop(ed, play, &mut dev, false);
        }
        if ed.anim_try.is_some() {
            stop_try(ed, play);
        }
        ed.tl.drag = None;
        return;
    }
    // A tried animation runs on while what it was tried on stays picked.
    if let Some((who, n, sel, _)) = ed.anim_try {
        if ed.selected != sel {
            stop_try(ed, play);
        } else {
            match who {
                Some(id) => play.preview_anim(id, Some(n)),
                None => play.preview_hero_anim(n),
            }
        }
    }
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(Hit::Tl(TlHit::Tab(on))) = ui.under {
            ed.tl.shown = on;
            ed.fl.shown = false;
        }
        if let Some(Hit::Tl(TlHit::FlagsTab)) = ui.under {
            ed.tl.shown = false;
            ed.fl.shown = true;
        }
    }
    let event = picked_event(ed).map(|(id, _)| id);
    if event != ed.tl.event || !ed.tl.shown {
        if ed.tl.live {
            stop(ed, play, &mut dev, true);
        }
        if event != ed.tl.event {
            ed.tl.event = event;
            ed.tl.t = 0.0;
            ed.tl.drag = None;
            ed.tl.picked = None;
        }
    }
    if !ed.tl.shown {
        return;
    }
    let names = ed.edits.anim_names.clone();
    let Some((actions, keys, total)) = event_keys(ed, play) else {
        for d in ed.tl.script.drain(..) {
            println!("script: timeline: {d:?} needs an event picked");
        }
        return;
    };
    if ed.tl.drag.is_none() {
        ed.tl.span = total + 1.0;
    }
    let span = ed.tl.span;
    for d in std::mem::take(&mut ed.tl.script) {
        match d {
            TlDo::At(s) => {
                start(ed, &dev);
                ed.tl.playing = false;
                ed.tl.t = s.clamp(0.0, total);
                ed.tl.last = None;
            }
            TlDo::Play => {
                start(ed, &dev);
                if ed.tl.t >= total - 1e-3 {
                    ed.tl.t = 0.0;
                }
                ed.tl.playing = true;
                ed.tl.last = None;
            }
            TlDo::Stop => {
                stop(ed, play, &mut dev, true);
                ed.tl.t = 0.0;
            }
            TlDo::Move(i, s) => {
                move_key(ed, play, &actions, i, s, &names);
                return;
            }
        }
    }
    let cursor_t = ui.cursor.map(|c| time_at(&ui, c.x, span));
    if mouse.just_pressed(MouseButton::Left) {
        match ui.under {
            Some(Hit::Tl(TlHit::Play)) => {
                if ed.tl.playing {
                    ed.tl.playing = false;
                } else {
                    start(ed, &dev);
                    if ed.tl.t >= total - 1e-3 {
                        ed.tl.t = 0.0;
                    }
                    ed.tl.playing = true;
                    ed.tl.last = None;
                }
            }
            Some(Hit::Tl(TlHit::Stop)) => {
                stop(ed, play, &mut dev, true);
                ed.tl.t = 0.0;
            }
            Some(Hit::Tl(TlHit::Ruler | TlHit::Lane(_))) => {
                start(ed, &dev);
                ed.tl.playing = false;
                ed.tl.scrub = true;
            }
            Some(Hit::Tl(TlHit::Key(k))) => {
                let (_, shown) = layout(&keys);
                if let (Some((_, key)), Some(c), Some(ct)) = (shown.get(k), ui.cursor, cursor_t) {
                    ed.tl.drag = Some(Drag { index: key.index, grab: ct - key.start, x0: c.x, start: key.start, moved: false });
                    ed.tl.picked = Some(key.index);
                }
            }
            _ => {}
        }
    }
    if mouse.pressed(MouseButton::Left) {
        if let (true, Some(ct)) = (ed.tl.scrub, cursor_t) {
            ed.tl.t = ct.min(total);
        }
        if let (Some(d), Some(c), Some(ct)) = (ed.tl.drag.as_mut(), ui.cursor, cursor_t) {
            if d.moved || (c.x - d.x0).abs() >= 3.0 {
                d.moved = true;
                d.start = ((ct - d.grab).max(0.0) / SNAP).round() * SNAP;
            }
        }
    } else {
        ed.tl.scrub = false;
        if let Some(d) = ed.tl.drag.take() {
            if d.moved {
                move_key(ed, play, &actions, d.index, d.start, &names);
                return;
            }
            // A click on a key: the playhead to its start, and what it does said.
            if let Some(a) = actions.get(d.index) {
                ed.say(format!("{} at {} s: {}", DoKind::of(a).name(), number(d.start), label(a)));
            }
            start(ed, &dev);
            ed.tl.playing = false;
            ed.tl.t = d.start;
        }
    }
    if ed.tl.playing {
        ed.tl.t += time.delta_secs();
        if ed.tl.t >= total {
            ed.tl.t = total;
            ed.tl.playing = false;
        }
    }
    if ed.tl.live {
        let t = ed.tl.t;
        match play.preview_shot(&actions, &keys, t) {
            Some((eye, f, ..)) => {
                let (e, f) = (Vec3::from(eye), Vec3::from(f));
                if f.length_squared() > 1e-8 {
                    dev.free = Some(FreeCam::looking(e, e + f));
                }
            }
            None => dev.free = ed.tl.saved_free,
        }
        let fresh = !ed.tl.playing && ed.tl.last != Some(t);
        if fresh || ed.tl.playing {
            play.preview_actors(&actions, &keys, t, &names, &mut ed.tl.saved_actors, fresh);
        }
        ed.tl.last = Some(t);
    }
}

/// The Timeline shown as the event and the time stand, the Project hidden behind it, and the preview's fade, bars
/// and words.
#[allow(clippy::too_many_arguments)]
pub fn tl_show(
    ed: Res<Editor>,
    ui: Res<EditorUi>,
    play: Option<Res<PlayState>>,
    win: Res<crate::level_add::AddWindow>,
    mut parts: Query<(&TlPart, &mut Node, &mut Visibility, Option<&mut BackgroundColor>), Without<crate::level_add::AddNode>>,
    mut texts: Query<(&TlText, &mut Text)>,
    mut project: Query<(&mut Node, &mut Visibility), (With<crate::level_add::AddNode>, Without<TlPart>)>,
) {
    if !ed.open {
        return;
    }
    let Some(play) = play else { return };
    let play = &play.play;
    let tl = &ed.tl;
    for (mut node, mut vis) in &mut project {
        let (d, v) = if tl.shown || ed.fl.shown { (Display::None, Visibility::Hidden) } else { (Display::Flex, Visibility::Inherited) };
        if node.display != d {
            node.display = d;
        }
        if *vis != v {
            *vis = v;
        }
    }
    let ev = picked_event(&ed);
    let g = guess(play, &ed.edits.anim_names);
    let (keys, total) = ev.map_or((Vec::new(), 0.0), |(_, e)| cutscene::keys(&e.actions, &g));
    let (rows, shown) = layout(&keys);
    let span = if tl.drag.is_some() { tl.span } else { total + 1.0 };
    let pps = per_second(&ui, span);
    let screen = ev.filter(|_| tl.live && tl.shown).map(|(_, e)| cutscene::screen_at(&e.actions, tl.t, &g));
    let step = [0.25f32, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0].into_iter().find(|s| s * pps >= 44.0).unwrap_or(120.0);
    let view_h = (ui.size.y - TOOLBAR_H - TAB_H - proj_h() - STATUS_H).max(0.0);
    let hover = |h: TlHit| ui.under == Some(Hit::Tl(h));
    for (part, mut node, mut vis, bg) in &mut parts {
        let mut colour: Option<Color> = None;
        let on = match *part {
            TlPart::Panel => {
                let d = if tl.shown { Display::Flex } else { Display::None };
                if node.display != d {
                    node.display = d;
                }
                tl.shown
            }
            TlPart::Body => ev.is_some(),
            TlPart::Empty => ev.is_none(),
            TlPart::RowName(i) | TlPart::Lane(i) => i < rows.len(),
            TlPart::Key(k) => match shown.get(k) {
                Some((r, key)) => {
                    let start = tl.drag.filter(|d| d.moved && d.index == key.index).map_or(key.start, |d| d.start);
                    let (left, top, width) = (px(start * pps), px(*r as f32 * LANE_H + 3.0), px((key.len * pps).max(10.0)));
                    if node.left != left {
                        node.left = left;
                    }
                    if node.top != top {
                        node.top = top;
                    }
                    if node.width != width {
                        node.width = width;
                    }
                    let c = row_color(key.row);
                    colour = Some(if tl.picked == Some(key.index) || hover(TlHit::Key(k)) { lighter(c) } else { c });
                    true
                }
                None => false,
            },
            TlPart::Tick(i) => {
                let s = i as f32 * step;
                let left = px(s * pps + 2.0);
                if node.left != left {
                    node.left = left;
                }
                s <= span.max(4.0)
            }
            TlPart::Head => {
                let left = px(tl.t * pps - 1.0);
                if node.left != left {
                    node.left = left;
                }
                ev.is_some()
            }
            TlPart::Button(h) => {
                colour = Some(match h {
                    TlHit::Tab(on) if on == tl.shown && !ed.fl.shown => TAB,
                    TlHit::FlagsTab if ed.fl.shown => TAB,
                    TlHit::Tab(_) | TlHit::FlagsTab if hover(h) => BUTTON,
                    TlHit::Tab(_) | TlHit::FlagsTab => STRIP,
                    TlHit::Play if tl.playing => BUTTON_ON,
                    _ if hover(h) => BUTTON_HOVER,
                    _ => BUTTON,
                });
                true
            }
            TlPart::Fade => match &screen {
                Some(s) if s.fade > 0.0 => {
                    colour = Some(Color::srgba_u8(s.colour[0], s.colour[1], s.colour[2], (s.fade.clamp(0.0, 1.0) * 255.0) as u8));
                    true
                }
                _ => false,
            },
            TlPart::Bar(_) => match &screen {
                Some(s) if s.bars > 0.0 => {
                    let h = px(s.bars * BAR * view_h);
                    if node.height != h {
                        node.height = h;
                    }
                    true
                }
                _ => false,
            },
            TlPart::Caption => screen.as_ref().is_some_and(|s| s.text.is_some()),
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
    for (tx, mut text) in &mut texts {
        let s = match *tx {
            TlText::RowName(i) => rows.get(i).map_or(String::new(), |r| row_name(&ed, play, &win, *r)),
            TlText::Key(k) => shown.get(k).and_then(|(_, key)| ev.and_then(|(_, e)| e.actions.get(key.index))).map_or(String::new(), label),
            TlText::Tick(i) => number(i as f32 * step),
            TlText::Time if ev.is_some() => format!("{:.2} / {:.2} s{}", tl.t, total, if tl.live { "   previewing: Stop gives the view back" } else { "" }),
            TlText::Time => String::new(),
            TlText::Play => if tl.playing { "Pause" } else { "Play" }.to_string(),
            TlText::Title => ev.map_or(String::new(), |(id, _)| name_of(&ed, play, &win, Sel::Piece(id)).0),
            TlText::Caption => screen.as_ref().and_then(|s| s.text.clone()).unwrap_or_default(),
        };
        if text.0 != s {
            text.0 = s;
        }
    }
}

/// A level script's `timeline keys`: the picked event's keys (each action's place in the list, row, start, seconds
/// and words), and while previewing what the screen and the shot are at the playhead.
pub(crate) fn report(ed: &Editor, play: &crate::play::Play) -> Vec<String> {
    let Some((actions, keys, total)) = event_keys(ed, play) else { return vec!["timeline: no event picked".to_string()] };
    let mut out = vec![format!("timeline: {} keys over {} s", keys.len(), number(total))];
    for k in &keys {
        out.push(format!("key {} on {:?} at {} for {}{}: {}", k.index, k.row, number(k.start), number(k.len), if k.holds { " (holds)" } else { "" }, label(&actions[k.index])));
    }
    if ed.tl.live {
        let g = guess(play, &ed.edits.anim_names);
        let s = cutscene::screen_at(&actions, ed.tl.t, &g);
        out.push(format!("at {} s: fade {} of {:?}, bars {}, shake {}, words {:?}", number(ed.tl.t), number(s.fade), s.colour, number(s.bars), number(s.shake), s.text));
        match play.preview_shot(&actions, &keys, ed.tl.t) {
            Some((e, f, ..)) => out.push(format!("shot eye {:.2} {:.2} {:.2} looking {:.2} {:.2} {:.2}", e[0], e[1], e[2], f[0], f[1], f[2])),
            None => out.push("no shot up".to_string()),
        }
        for (id, ..) in &ed.tl.saved_actors {
            if let Some((p, a)) = play.added_position(*id) {
                out.push(format!("character {id} at {:.2} {:.2} {:.2} playing {a}", p[0], p[1], p[2]));
            }
        }
    }
    out
}
