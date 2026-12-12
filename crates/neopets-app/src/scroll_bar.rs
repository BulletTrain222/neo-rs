//! The level editor's scroll bars (bug report 407: "I want a scroll bar for the hierarchy and the assets tabs and for
//! the models too and inspector"): one piece for every list the editor scrolls, as Unity's have them. A thin track at
//! the list's right edge holds a thumb whose length is the part of the list in view and whose place is where that part
//! is; the thumb is dragged to scroll, and a click on the track above or below it moves a page that way. The track is
//! hidden while the whole list fits.
//!
//! The lists keep their own first row (the Inspector its scrolled pixels): each frame each tells its bar where it is
//! (`Bars::set`) and takes the first row the bar asks for (`Bars::take`). The bars live in `EditorUi` (`ui.bars`);
//! `bar_input` runs after `ui_pointer` and `bar_show` after the lists have said where they are.

use super::{EditorUi, Hit};
use crate::level_editor::Editor;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use std::collections::HashMap;

/// A bar's width (logical pixels), and the shortest its thumb gets.
pub(crate) const WIDTH: f32 = 10.0;
const MIN_THUMB: f32 = 18.0;
/// The track, the thumb, and the thumb under the mouse or held.
const TRACK: Color = Color::srgb(0.16, 0.16, 0.16);
const THUMB: Color = Color::srgb(0.38, 0.38, 0.38);
const THUMB_HOT: Color = Color::srgb(0.52, 0.52, 0.52);

/// The lists with a bar.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Bar {
    /// The Hierarchy's rows.
    Hierarchy,
    /// The Project panel's folders' tree.
    Folders,
    /// The Project panel's tiles (the open folder's models, plants, items and the rest), by rows.
    Tiles,
    /// The Inspector, by pixels.
    Inspector,
}

impl Bar {
    /// Its name in a script's words (`bar NAME ...`).
    pub(crate) fn named(word: &str) -> Option<Bar> {
        match word {
            "hierarchy" => Some(Bar::Hierarchy),
            "folders" => Some(Bar::Folders),
            "tiles" | "assets" => Some(Bar::Tiles),
            "inspector" => Some(Bar::Inspector),
            _ => None,
        }
    }
}

/// Where a list is: the first unit in view (a row, or a pixel), how many units are in view, and how many there are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Span {
    pub first: f32,
    pub shown: f32,
    pub total: f32,
}

impl Span {
    /// The last first unit there can be (the list's end at the bottom of the view).
    pub(crate) fn last(&self) -> f32 {
        (self.total - self.shown).max(0.0)
    }

    /// Whether the list is longer than its view (else its bar is hidden).
    pub(crate) fn needed(&self) -> bool {
        self.total > self.shown + 1e-3
    }

    /// The thumb on a track `len` long: its top and its length (pixels).
    pub(crate) fn thumb(&self, len: f32) -> (f32, f32) {
        if !self.needed() || len <= 0.0 {
            return (0.0, len.max(0.0));
        }
        let size = (len * self.shown / self.total).max(MIN_THUMB).min(len);
        let last = self.last();
        let top = if last > 0.0 { (len - size) * (self.first / last).clamp(0.0, 1.0) } else { 0.0 };
        (top, size)
    }

    /// The first unit when the thumb's top is `top` down a track `len` long.
    pub(crate) fn first_at(&self, top: f32, len: f32) -> f32 {
        let room = len - self.thumb(len).1;
        if room <= 0.0 {
            return 0.0;
        }
        (top / room).clamp(0.0, 1.0) * self.last()
    }

    /// A page down (or up) from here.
    pub(crate) fn page(&self, down: bool) -> f32 {
        let step = (self.shown - 1.0).max(1.0);
        (self.first + if down { step } else { -step }).clamp(0.0, self.last())
    }
}

/// A bar's track (its own `Hit`, so a click on it is the bar's) and its thumb.
#[derive(Component)]
pub(crate) struct Track(pub Bar);
#[derive(Component)]
pub(crate) struct Thumb(pub Bar);

/// The bars: where each list is, the first unit a bar asks its list for, and the thumb being dragged (its bar, and how
/// far down the thumb the mouse took it).
#[derive(Default)]
pub(crate) struct Bars {
    spans: HashMap<Bar, Span>,
    asked: HashMap<Bar, f32>,
    drag: Option<(Bar, f32)>,
}

impl Bars {
    /// A list says where it is this frame.
    pub(crate) fn set(&mut self, bar: Bar, span: Span) {
        self.spans.insert(bar, span);
    }

    /// Where a list last said it was.
    pub(crate) fn span(&self, bar: Bar) -> Option<Span> {
        self.spans.get(&bar).copied()
    }

    /// The first unit a bar asks its list to show (once).
    pub(crate) fn take(&mut self, bar: Bar) -> Option<f32> {
        self.asked.remove(&bar)
    }

    /// A first unit asked of a list (a drag, a click on the track, a script's `bar`).
    pub(crate) fn ask(&mut self, bar: Bar, first: f32) {
        self.asked.insert(bar, first);
    }

    /// The thumb being dragged, if any.
    pub(crate) fn held(&self) -> Option<Bar> {
        self.drag.map(|d| d.0)
    }

    /// Everything let go (the editor closing).
    pub(crate) fn clear(&mut self) {
        *self = Bars::default();
    }
}

/// A bar spawned in `parent` (whose box it lies at the right edge of, from `top` down to its bottom): its track, and the
/// thumb in it.
pub(crate) fn spawn(parent: &mut ChildSpawnerCommands, bar: Bar, top: f32) {
    parent
        .spawn((
            Node { position_type: PositionType::Absolute, right: px(0), top: px(top), bottom: px(0), width: px(WIDTH), display: Display::None, ..default() },
            BackgroundColor(TRACK),
            Hit::Bar(bar),
            Track(bar),
        ))
        .with_children(|t| {
            t.spawn((
                Node { position_type: PositionType::Absolute, left: px(2), right: px(2), top: px(0), height: px(MIN_THUMB), border_radius: BorderRadius::all(px(3)), ..default() },
                BackgroundColor(THUMB),
                Thumb(bar),
            ));
        });
}

/// A track's top and length on the screen (logical pixels).
fn track_line(node: &ComputedNode, at: &UiGlobalTransform) -> (f32, f32) {
    let s = node.inverse_scale_factor();
    let len = node.size().y * s;
    (at.translation.y * s - len / 2.0, len)
}

/// The bars' mouse: a press on a thumb takes it (it follows the mouse until the button is let go), a press on the track
/// beside the thumb moves a page toward the press. While a thumb is held the panels take the mouse as the bar's.
pub fn bar_input(mouse: Res<ButtonInput<MouseButton>>, mut ed: ResMut<Editor>, mut ui: ResMut<EditorUi>, tracks: Query<(&Track, &ComputedNode, &UiGlobalTransform)>) {
    if !ed.open {
        if ui.bars.drag.is_some() {
            ui.bars.clear();
        }
        return;
    }
    let ui = &mut *ui;
    let line = |bar: Bar| tracks.iter().find(|t| t.0 .0 == bar).map(|(_, n, at)| track_line(n, at));
    // A script's (docs/LEVEL-AI.md): `bar print` says where each list is and its bar; `bar NAME at F` puts the mouse on
    // that bar's track at F of its length (0 its top, 1 its bottom), for `down`, another `bar NAME at`, and `up`.
    let size = ui.size.max(Vec2::ONE);
    let mut cursor = None;
    ed.test_do.retain(|a| {
        let words: Vec<&str> = a.split_whitespace().collect();
        match words.as_slice() {
            ["bar", "print"] => {
                for bar in [Bar::Hierarchy, Bar::Folders, Bar::Tiles, Bar::Inspector] {
                    let span = ui.bars.span(bar).unwrap_or_default();
                    let thumb = line(bar).map_or(String::new(), |(_, len)| {
                        let (at, size) = span.thumb(len);
                        format!(", its thumb {at:.0} to {:.0} of {len:.0}", at + size)
                    });
                    println!("script: bar {bar:?}: {:.0} to {:.0} of {:.0} in view; the bar {}{thumb}", span.first, span.first + span.shown.min(span.total), span.total, if span.needed() { "shown" } else { "hidden (all of it fits)" });
                }
                false
            }
            ["bar", name, "at", f] => {
                match (Bar::named(name), f.parse::<f32>()) {
                    (Some(bar), Ok(f)) => match tracks.iter().find(|t| t.0 .0 == bar) {
                        Some((_, n, at)) => {
                            let (top, len) = track_line(n, at);
                            let x = at.translation.x * n.inverse_scale_factor();
                            cursor = Some(Vec2::new(x, top + f.clamp(0.0, 1.0) * len) / size);
                        }
                        None => println!("script: there is no {name} bar"),
                    },
                    _ => println!("script: bar hierarchy|folders|tiles|inspector at F (0 to 1)"),
                }
                false
            }
            _ => true,
        }
    });
    if cursor.is_some() {
        ed.test_cursor = cursor;
    }
    if let Some((bar, grab)) = ui.bars.drag {
        if !mouse.pressed(MouseButton::Left) {
            ui.bars.drag = None;
        } else {
            if let (Some((top, len)), Some(span), Some(c)) = (line(bar), ui.bars.span(bar), ui.cursor) {
                let first = span.first_at(c.y - top - grab, len);
                ui.bars.ask(bar, first);
            }
            ui.under = Some(Hit::Bar(bar));
        }
        return;
    }
    let (Some(Hit::Bar(bar)), Some(c)) = (ui.under, ui.cursor) else { return };
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let (Some((top, len)), Some(span)) = (line(bar), ui.bars.span(bar)) else { return };
    let (at, size) = span.thumb(len);
    let y = c.y - top;
    if y >= at && y <= at + size {
        ui.bars.drag = Some((bar, y - at));
    } else {
        ui.bars.ask(bar, span.page(y > at));
    }
}

/// The bars drawn: each track shown while its list is longer than its view, its thumb placed by where the list is.
pub fn bar_show(ed: Res<Editor>, ui: Res<EditorUi>, mut tracks: Query<(&Track, &ComputedNode, &mut Node), Without<Thumb>>, mut thumbs: Query<(&Thumb, &mut Node, &mut BackgroundColor), Without<Track>>) {
    if !ed.open {
        return;
    }
    let mut lens = HashMap::new();
    for (t, n, mut node) in &mut tracks {
        let span = ui.bars.span(t.0).unwrap_or_default();
        let display = if span.needed() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        lens.insert(t.0, n.size().y * n.inverse_scale_factor());
    }
    for (t, mut node, mut bg) in &mut thumbs {
        let (Some(span), Some(&len)) = (ui.bars.span(t.0), lens.get(&t.0)) else { continue };
        let (at, size) = span.thumb(len);
        if node.top != px(at) {
            node.top = px(at);
        }
        if node.height != px(size) {
            node.height = px(size);
        }
        let hot = ui.bars.held() == Some(t.0) || ui.under == Some(Hit::Bar(t.0));
        let c = if hot { THUMB_HOT } else { THUMB };
        if bg.0 != c {
            bg.0 = c;
        }
    }
}

/// The Inspector's scrolled body (bug report 407): its view's height and its content's (logical pixels).
#[derive(Component)]
pub(crate) struct InspectorBody;

/// The Inspector scrolled (bug report 407): by the wheel over it, by its bar, and kept within its content; it tells its
/// bar where it is.
pub fn inspector_scroll(ed: Res<Editor>, mut ui: ResMut<EditorUi>, mut body: Query<(&ComputedNode, &mut ScrollPosition), With<InspectorBody>>, scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>) {
    if !ed.open {
        return;
    }
    let Ok((n, mut at)) = body.single_mut() else { return };
    let s = n.inverse_scale_factor();
    let (shown, total) = (n.size().y * s, n.content_size.y * s);
    let mut span = Span { first: at.0.y, shown, total: total.max(shown) };
    let lines = match scroll.unit {
        bevy::input::mouse::MouseScrollUnit::Line => scroll.delta.y,
        bevy::input::mouse::MouseScrollUnit::Pixel => scroll.delta.y / crate::PIXELS_PER_LINE,
    };
    let mut first = span.first;
    if lines != 0.0 && ui.over == Some(super::Pane::Inspector) && ui.bars.held().is_none() {
        first -= lines * 3.0 * super::ROW_H;
    }
    if let Some(f) = ui.bars.take(Bar::Inspector) {
        first = f;
    }
    first = first.clamp(0.0, span.last()).round();
    if first != at.0.y {
        at.0.y = first;
    }
    span.first = first;
    ui.bars.set(Bar::Inspector, span);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Report 407: the thumb's length is the part in view, its place where that part is; dragged, it gives the first
    /// row back; a page moves the view less one row, kept within the list.
    #[test]
    fn the_thumb_shows_the_view_and_gives_the_first_row_back() {
        // 100 rows, 20 in view, on a track 200 long: a thumb 40 long, 160 of room.
        let mut s = Span { first: 0.0, shown: 20.0, total: 100.0 };
        assert!(s.needed());
        assert_eq!(s.thumb(200.0), (0.0, 40.0));
        s.first = 80.0;
        assert_eq!(s.thumb(200.0), (160.0, 40.0));
        s.first = 40.0;
        assert_eq!(s.thumb(200.0), (80.0, 40.0));
        assert_eq!(s.first_at(80.0, 200.0), 40.0);
        assert_eq!(s.first_at(-5.0, 200.0), 0.0);
        assert_eq!(s.first_at(500.0, 200.0), 80.0);
        assert_eq!((s.page(true), s.page(false)), (59.0, 21.0));
        s.first = 75.0;
        assert_eq!(s.page(true), 80.0);
        // A long list keeps a thumb that can be taken.
        let long = Span { first: 0.0, shown: 10.0, total: 100_000.0 };
        assert_eq!(long.thumb(200.0).1, MIN_THUMB);
        // A list that fits has no bar, and its thumb is the whole track.
        let fits = Span { first: 0.0, shown: 20.0, total: 12.0 };
        assert!(!fits.needed());
        assert_eq!(fits.thumb(200.0), (0.0, 200.0));
        assert_eq!(fits.first_at(50.0, 200.0), 0.0);
        assert_eq!(Bar::named("assets"), Some(Bar::Tiles));
    }
}
