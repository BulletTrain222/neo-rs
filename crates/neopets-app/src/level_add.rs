//! The level editor's Add window (docs/LEVEL-EDITOR.md, part 3), a tool of this build and not part of the game: a
//! searchable list of what can be put in a level from the disc (the characters the developer menu's spawner lists,
//! the placed objects of every world as models, and the item pickups), read from the disc when first opened (nothing
//! is stored), and the chosen one added ahead of the camera (`level_editor::add_thing`).

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use neopets_data::archive::ArchiveIndex;
use neopets_data::Disc;
use neopets_sim::level_edit::Thing;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError};

use crate::dev_spawn::SpawnEntry;
use crate::level_editor::{Editor, EditorPanel};
use crate::orbit::Orbit;
use crate::PlayState;

const TABS: [&str; 3] = ["Characters", "Models", "Items"];
const ROWS: usize = 16;

/// One thing the list offers.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub detail: String,
    pub thing: Thing,
}

/// One world's placed objects that have a model: the world's pack, its map area, and each object's number and
/// rough size (its mesh box times its size in the level).
struct WorldObjects {
    pack: u32,
    area: Option<i32>,
    objects: Vec<(u32, Option<[f32; 3]>)>,
}

fn world_objects(disc: &mut Disc, index: &ArchiveIndex, pack: u32) -> Option<WorldObjects> {
    let bytes = index.read(disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let area = neopets_data::travel::map_area(&bytes, &chain.chunks);
    let objects = neopets_data::world::objects(&bytes, &chain.chunks)
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            let o = o.as_ref()?;
            o.tree.as_ref()?;
            let size = neopets_sim::level_edit::Place::from_matrix(&o.rest).size;
            Some((i as u32, o.mesh_box.map(|(_, b)| [b[0] * size[0], b[1] * size[1], b[2] * size[2]])))
        })
        .collect();
    Some(WorldObjects { pack, area, objects })
}

#[derive(Resource, Default)]
pub struct AddWindow {
    open: bool,
    tab: usize,
    filter: String,
    /// Each tab's list, and whether it is still being read from the disc.
    lists: [Vec<Entry>; 3],
    reading: [bool; 3],
    characters: Option<Mutex<Receiver<Vec<SpawnEntry>>>>,
    worlds: Option<Mutex<Receiver<WorldObjects>>>,
    started: bool,
    /// The filtered list (indices into the tab's list), the cursor in it and the first row shown.
    view: Vec<usize>,
    at: usize,
    top: usize,
    note: String,
    /// The world being edited, whose models are listed first.
    here: u32,
}

impl AddWindow {
    fn refilter(&mut self) {
        let word = self.filter.to_lowercase();
        let list = &self.lists[self.tab];
        self.view = (0..list.len()).filter(|&i| list[i].name.to_lowercase().contains(&word) || list[i].detail.to_lowercase().contains(&word)).collect();
        let here = self.here;
        // Models by world (this one first) and number; the rest by name.
        self.view.sort_by_cached_key(|&i| match list[i].thing {
            Thing::Model { pack, object } => (pack != here, pack, object, String::new()),
            _ => (false, 0, 0, list[i].name.to_lowercase()),
        });
        self.at = self.at.min(self.view.len().saturating_sub(1));
        self.keep_in_view();
    }

    fn keep_in_view(&mut self) {
        if self.at < self.top {
            self.top = self.at;
        } else if self.at >= self.top + ROWS {
            self.top = self.at + 1 - ROWS;
        }
        self.top = self.top.min(self.view.len().saturating_sub(ROWS));
    }

    fn step(&mut self, by: i32) {
        self.at = (self.at as i32 + by).clamp(0, self.view.len().saturating_sub(1) as i32) as usize;
        self.keep_in_view();
    }

    fn set_tab(&mut self, tab: usize) {
        self.tab = tab % TABS.len();
        self.at = 0;
        self.top = 0;
        self.refilter();
    }

    fn picked(&self) -> Option<Entry> {
        self.view.get(self.at).map(|&i| self.lists[self.tab][i].clone())
    }

    /// The lists are read once, each on its own disc handle, the first time the window opens; the item names come
    /// from the design tables the game already has.
    fn start(&mut self, archive: &crate::Archive, play: &crate::play::Play) {
        if self.started {
            return;
        }
        self.started = true;
        self.lists[2] = (0..1024u16)
            .filter_map(|id| {
                let name = play.debug_item_name(id)?;
                let name = name.trim();
                (!name.is_empty()).then(|| Entry { name: name.to_string(), detail: format!("item {id}"), thing: Thing::Item { id: id as u32 } })
            })
            .collect();
        match (archive.disc.reopen(), archive.disc.reopen()) {
            (Ok(mut a), Ok(mut b)) => {
                let index = archive.index.clone();
                let (send, found) = std::sync::mpsc::channel();
                std::thread::spawn(move || crate::dev_spawn::scan(&mut a, &index, |list| drop(send.send(list))));
                self.characters = Some(Mutex::new(found));
                let index = archive.index.clone();
                let packs = crate::dev_menu::worlds(play);
                let (send, found) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    for pack in packs {
                        if let Some(w) = world_objects(&mut b, &index, pack) {
                            if send.send(w).is_err() {
                                return;
                            }
                        }
                    }
                });
                self.worlds = Some(Mutex::new(found));
                self.reading = [true, true, false];
            }
            (Err(e), _) | (_, Err(e)) => self.note = format!("The disc could not be read: {e}"),
        }
    }

    /// What has arrived from the disc since the last frame.
    fn receive(&mut self, play: &crate::play::Play) {
        let mut grew = [false; 3];
        if let Some(found) = self.characters.as_ref().and_then(|f| f.lock().ok()) {
            loop {
                match found.try_recv() {
                    Ok(list) => {
                        self.lists[0].extend(list.into_iter().map(|e| Entry {
                            detail: format!("{}, region {}", e.group.word(), e.region),
                            thing: Thing::Character { region: e.region, ordinal: e.ordinal as u32 },
                            name: e.name,
                        }));
                        grew[0] = true;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.reading[0] = false;
                        break;
                    }
                }
            }
        }
        if let Some(found) = self.worlds.as_ref().and_then(|f| f.lock().ok()) {
            loop {
                match found.try_recv() {
                    Ok(w) => {
                        let area = w.area.and_then(|m| play.area_name(m)).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("World {}", w.pack));
                        self.lists[1].extend(w.objects.into_iter().map(|(object, size)| Entry {
                            name: format!("{area}, object {object}"),
                            detail: match size {
                                Some([x, y, z]) => format!("world {}, about {x:.1} x {y:.1} x {z:.1}", w.pack),
                                None => format!("world {}", w.pack),
                            },
                            thing: Thing::Model { pack: w.pack, object },
                        }));
                        grew[1] = true;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.reading[1] = false;
                        break;
                    }
                }
            }
        }
        if grew[self.tab] {
            self.refilter();
        }
    }
}

#[derive(Component)]
pub struct AddNode;
#[derive(Component)]
pub struct AddSearch;
#[derive(Component)]
pub struct AddCount;
#[derive(Component)]
pub struct AddNote;
#[derive(Component)]
pub struct AddTab(usize);
#[derive(Component)]
pub struct AddRow(usize);
#[derive(Component)]
pub struct AddName(usize);
#[derive(Component)]
pub struct AddDetail(usize);

const PANEL: Color = Color::srgba(0.05, 0.06, 0.10, 0.96);
const ROW: Color = Color::srgba(1.0, 1.0, 1.0, 0.04);
const ROW_HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.10);
const ROW_CURSOR: Color = Color::srgba(0.95, 0.75, 0.25, 0.28);
const TAB_ON: Color = Color::srgba(0.95, 0.75, 0.25, 0.35);
const GOLD: Color = Color::srgb(0.98, 0.80, 0.35);
const TEXT: Color = Color::srgb(0.92, 0.93, 0.96);
const DIM: Color = Color::srgb(0.60, 0.63, 0.70);
const ON: Color = Color::srgb(0.45, 0.90, 0.50);

fn font(size: f32) -> TextFont {
    TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }
}

/// The window, hidden until it is asked for; made with the editor's panel and taken away with it (it is one of the
/// editor's panels, so a click on it is not a click in the view).
pub(crate) fn spawn_window(commands: &mut Commands) {
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, right: px(12), top: px(12), width: px(580), flex_direction: FlexDirection::Column, padding: UiRect::all(px(12)), row_gap: px(3), display: Display::None, ..default() },
            crate::ui_fit::FitToWindow::Right,
            BackgroundColor(PANEL),
            GlobalZIndex(5010),
            Interaction::default(),
            EditorPanel,
            AddNode,
        ))
        .with_children(|ui| {
            ui.spawn((Text::new("Add to the level"), font(20.0), TextColor(GOLD)));
            ui.spawn((
                Text::new("Type to search, Backspace to erase, Up/Down or wheel to move, Tab for the lists, Enter or click to add ahead of the camera, Esc to close"),
                font(12.0),
                TextColor(DIM),
            ));
            ui.spawn(Node { flex_direction: FlexDirection::Row, margin: UiRect::vertical(px(4)), ..default() }).with_children(|row| {
                for (k, name) in TABS.iter().enumerate() {
                    row.spawn((Button, Node { padding: UiRect::axes(px(10), px(3)), margin: UiRect::right(px(6)), ..default() }, BackgroundColor(ROW), AddTab(k))).with_children(|b| {
                        b.spawn((Text::new(*name), font(14.0), TextColor(TEXT), TextLayout::no_wrap()));
                    });
                }
            });
            ui.spawn((Text::default(), font(14.0), TextColor(TEXT), AddSearch));
            ui.spawn((Text::default(), font(12.0), TextColor(DIM), AddCount));
            for k in 0..ROWS {
                ui.spawn((
                    Button,
                    Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, column_gap: px(12), padding: UiRect::axes(px(8), px(2)), min_height: px(22), ..default() },
                    BackgroundColor(ROW),
                    AddRow(k),
                ))
                .with_children(|row| {
                    row.spawn((Text::default(), font(14.0), TextColor(TEXT), TextLayout::no_wrap(), AddName(k)));
                    row.spawn((Text::default(), font(12.0), TextColor(DIM), TextLayout::no_wrap(), AddDetail(k)));
                });
            }
            ui.spawn((Text::default(), font(13.0), TextColor(ON), Node { margin: UiRect::top(px(4)), ..default() }, AddNote));
        });
}

/// The chosen thing added ahead of the camera (a model at its size in its own level), and the window closed. A model
/// that can't be drawn, or an item with no model in this world (most items' models come with the levels that use
/// them; the coins, potions and a few others are everywhere), is not added.
fn choose(win: &mut AddWindow, ed: &mut Editor, play: &mut crate::play::Play, archive: Option<&mut crate::Archive>, models: &mut crate::added_view::AddedModels, camera: &Transform, e: Entry) {
    let (size, bounds) = match e.thing {
        Thing::Model { pack, object } => match archive.and_then(|a| models.load(a, pack, object)) {
            Some(s) => (s.size, Some((s.lo, s.hi))),
            None => {
                win.note = format!("{} has no model that can be drawn", e.name);
                return;
            }
        },
        Thing::Item { id } => {
            let pack = play.world.pack;
            if !archive.is_some_and(|a| matches!(crate::item_model(&mut a.disc, &a.index, &mut None, id, pack), Ok(Some(_)))) {
                win.note = format!("{} has no model in this world, so it couldn't be seen", e.name);
                return;
            }
            ([1.0; 3], None)
        }
        Thing::Character { .. } => ([1.0; 3], None),
    };
    crate::level_editor::add_thing(ed, play, camera, e.thing, size, bounds, &e.name);
    win.note.clear();
    win.open = false;
}

/// The window's keys, wheel and clicks, and the lists arriving from the disc. Runs after the editor's keys (which
/// wait while it is up, `Editor::adding`) and before its mouse; `Editor::adding` stays on for the frame the window
/// closes, so the click or key that closed it does nothing else.
#[allow(clippy::too_many_arguments)]
pub fn add_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    (rows, tabs, node): (Query<(&Interaction, &AddRow), Changed<Interaction>>, Query<(&Interaction, &AddTab), Changed<Interaction>>, Query<&Interaction, With<AddNode>>),
    mut archive: Option<ResMut<crate::Archive>>,
    play: Option<ResMut<PlayState>>,
    cameras: Query<&Transform, With<Orbit>>,
    mut models: ResMut<crate::added_view::AddedModels>,
    mut ed: ResMut<Editor>,
    mut win: ResMut<AddWindow>,
) {
    let win = &mut *win;
    ed.adding = win.open;
    if !ed.open {
        win.open = false;
        ed.adding = false;
        ed.want_add = false;
        return;
    }
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let Some(camera) = cameras.iter().next().copied() else { return };
    if std::mem::take(&mut ed.want_add) && !win.open {
        win.open = true;
        ed.adding = true;
        win.here = play.world.pack;
        win.note.clear();
        if let Some(a) = archive.as_deref() {
            win.start(a, play);
        }
        win.refilter();
        // The key that opened it isn't typed into the search.
        return;
    }
    win.receive(play);
    // NEOPETS_EDITOR_TEST's "add ..." actions (diagnostic): `add window`, `add tab k`, `add search word`, `add print`
    // (the list so far, to the log), `add choose` (the window's cursor), and `add model P O`, `add character R O`, `add item I` straight in.
    let acts: Vec<String> = ed.test_do.iter().filter(|a| a.starts_with("add ")).cloned().collect();
    ed.test_do.retain(|a| !a.starts_with("add "));
    for act in acts {
        let words: Vec<&str> = act.split_whitespace().collect();
        let num = |k: usize| words.get(k).and_then(|w| w.parse::<u32>().ok());
        match words.get(1).copied() {
            Some("window") => {
                ed.want_add = true;
            }
            Some("tab") => win.set_tab(num(2).unwrap_or(0) as usize),
            Some("search") => {
                win.filter = words[2..].join(" ");
                win.at = 0;
                win.top = 0;
                win.refilter();
            }
            Some("print") => {
                for &i in win.view.iter().take(40) {
                    let e = &win.lists[win.tab][i];
                    info!("add window: {} | {}", e.name, e.detail);
                }
            }
            Some("choose") => {
                if let Some(e) = win.picked() {
                    choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &camera, e);
                }
            }
            Some(kind) => {
                let thing = match (kind, num(2), num(3)) {
                    ("model", Some(pack), Some(object)) => Thing::Model { pack, object },
                    ("character", Some(region), Some(ordinal)) => Thing::Character { region, ordinal },
                    ("item", Some(id), _) => Thing::Item { id },
                    _ => continue,
                };
                let name = match &thing {
                    Thing::Item { id } => play.debug_item_name(*id as u16).unwrap_or_else(|| format!("Item {id}")),
                    Thing::Model { pack, object } => format!("Object {object} of world {pack}"),
                    Thing::Character { .. } => win.lists[0].iter().find(|e| e.thing == thing).map_or("A character".to_string(), |e| e.name.clone()),
                };
                choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &camera, Entry { name, detail: String::new(), thing });
            }
            None => {}
        }
    }
    if !win.open {
        return;
    }
    let over = node.iter().any(|i| *i != Interaction::None);
    if keys.just_pressed(KeyCode::Escape) || (mouse.just_pressed(MouseButton::Left) && !over) {
        win.open = false;
        return;
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        win.step(-1);
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        win.step(1);
    }
    if keys.just_pressed(KeyCode::PageUp) {
        win.step(-(ROWS as i32));
    }
    if keys.just_pressed(KeyCode::PageDown) {
        win.step(ROWS as i32);
    }
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / crate::PIXELS_PER_LINE,
    };
    if lines != 0.0 && over {
        win.step(-(lines.round() as i32).clamp(-5, 5) * 2);
    }
    if keys.just_pressed(KeyCode::Tab) {
        let back = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        win.set_tab(win.tab + if back { TABS.len() - 1 } else { 1 });
    }
    for (i, t) in &tabs {
        if *i == Interaction::Pressed {
            win.set_tab(t.0);
        }
    }
    let mut changed = false;
    for key in keys.get_just_pressed() {
        if let Some(c) = crate::dev_spawn::typed(*key) {
            win.filter.push(c);
            changed = true;
        }
    }
    if keys.just_pressed(KeyCode::Backspace) && win.filter.pop().is_some() {
        changed = true;
    }
    if changed {
        win.at = 0;
        win.top = 0;
        win.refilter();
    }
    let mut chosen = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    for (i, r) in &rows {
        if *i == Interaction::Pressed && win.top + r.0 < win.view.len() {
            win.at = win.top + r.0;
            chosen = true;
        }
    }
    if chosen {
        if let Some(e) = win.picked() {
            choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &camera, e);
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn add_show(
    win: Res<AddWindow>,
    ed: Res<Editor>,
    mut node: Query<&mut Node, With<AddNode>>,
    mut texts: ParamSet<(Query<&mut Text, With<AddSearch>>, Query<&mut Text, With<AddCount>>, Query<&mut Text, With<AddNote>>, Query<(&mut Text, &AddName)>, Query<(&mut Text, &AddDetail)>)>,
    mut rows: Query<(&Interaction, &AddRow, &mut BackgroundColor), Without<AddTab>>,
    mut tabs: Query<(&Interaction, &AddTab, &mut BackgroundColor), Without<AddRow>>,
) {
    let open = win.open && ed.open;
    let shown = if open { Display::Flex } else { Display::None };
    for mut n in &mut node {
        if n.display != shown {
            n.display = shown;
        }
    }
    if !open {
        return;
    }
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    for mut t in &mut texts.p0() {
        set(&mut t, format!("Search: {}_", win.filter));
    }
    for mut t in &mut texts.p1() {
        let reading = if win.reading[win.tab] { "; reading the disc" } else { "" };
        set(&mut t, format!("{} of {} {}{reading}", win.view.len(), win.lists[win.tab].len(), TABS[win.tab].to_lowercase()));
    }
    for mut t in &mut texts.p2() {
        set(&mut t, win.note.clone());
    }
    let entry = |k: usize| win.view.get(win.top + k).map(|&i| &win.lists[win.tab][i]);
    for (mut t, n) in &mut texts.p3() {
        set(&mut t, entry(n.0).map_or(String::new(), |e| e.name.clone()));
    }
    for (mut t, d) in &mut texts.p4() {
        set(&mut t, entry(d.0).map_or(String::new(), |e| e.detail.clone()));
    }
    for (i, r, mut bg) in &mut rows {
        bg.0 = if win.top + r.0 == win.at && entry(r.0).is_some() {
            ROW_CURSOR
        } else if *i == Interaction::Hovered {
            ROW_HOVER
        } else {
            ROW
        };
    }
    for (i, t, mut bg) in &mut tabs {
        bg.0 = if t.0 == win.tab {
            TAB_ON
        } else if *i == Interaction::Hovered {
            ROW_HOVER
        } else {
            ROW
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, thing: Thing) -> Entry {
        Entry { name: name.to_string(), detail: String::new(), thing }
    }

    #[test]
    fn models_list_this_world_first_and_the_rest_by_name() {
        let mut w = AddWindow { here: 909, tab: 1, ..Default::default() };
        w.lists[1] = vec![
            entry("b", Thing::Model { pack: 12, object: 3 }),
            entry("a", Thing::Model { pack: 909, object: 7 }),
            entry("c", Thing::Model { pack: 12, object: 1 }),
            entry("d", Thing::Model { pack: 909, object: 2 }),
        ];
        w.refilter();
        assert_eq!(w.view, [3, 1, 2, 0]);
        w.lists[2] = vec![entry("Zeta", Thing::Item { id: 1 }), entry("alpha", Thing::Item { id: 2 })];
        w.set_tab(2);
        assert_eq!(w.view, [1, 0]);
        w.filter = "zet".into();
        w.refilter();
        assert_eq!(w.view, [0]);
        assert_eq!(w.picked().map(|e| e.thing), Some(Thing::Item { id: 1 }));
    }

    #[test]
    fn the_search_also_matches_the_detail() {
        let mut w = AddWindow::default();
        w.lists[0] = vec![Entry { name: "Whinny".into(), detail: "Enemy, region 910".into(), thing: Thing::Character { region: 910, ordinal: 0 } }];
        w.filter = "910".into();
        w.refilter();
        assert_eq!(w.view, [0]);
    }
}
