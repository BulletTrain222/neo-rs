//! A test tool of this build (the original has only save points): F9 opens the save-state list.
//! The top row makes a new state under a name the player types; any other row loads its state
//! (Enter) or deletes it (Delete twice). There is no limit on the count: each state is its own
//! pair of files in the states folder (`crate::states_dir`). Under the list are the four saves of a
//! memory card image for an emulator (`crate::emulator`): 1 to 4 put the row's state on one, with
//! Shift they empty it, S twice puts the save slots there and E shows the card's file. The game is paused while the list
//! is up, and the hero and the game menus get no input.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::dev_menu::DevMenu;

/// One saved state as the list shows it.
struct Entry {
    id: String,
    name: String,
    date: String,
    pack: String,
    /// The place name the state's save holds, as the emulator section shows it (report 334).
    place: String,
}

/// The list's state while it is up.
#[derive(Resource, Default)]
pub struct StatesMenu {
    cursor: usize,
    entries: Vec<Entry>,
    /// The name being typed for a new state.
    naming: Option<String>,
    /// Delete was pressed once on this row; a second press deletes.
    confirm: Option<usize>,
    /// The game speed to give back on close.
    speed: usize,
    /// The memory card's four saves, as shown.
    card: Vec<String>,
    /// S was pressed once: a second press puts the save slots on the card.
    slots_confirm: bool,
    /// A line under the list (the last thing that happened).
    line: String,
    /// NEOPETS_TEST_STATES opened the list once (diagnostic, for a screenshot).
    tested: bool,
    /// NEOPETS_LOAD_STATE has had its load.
    auto_loaded: bool,
}

#[derive(Component)]
pub struct StatesPanel;

/// The states in the folder, newest first.
impl Entry {
    /// Its row in the list: the name, then the place name (as the emulator section shows a
    /// card's save), the world number and the date.
    fn line(&self) -> String {
        let place = if self.place.is_empty() || self.place == "Empty" { String::new() } else { format!("{}, ", self.place) };
        format!("{}   ({place}world {}, {})", self.name, self.pack, self.date)
    }
}

/// Whole wheel notches from this frame's wheel turns ((line units, y) each; up is positive):
/// lines count one each, pixels 40 to a row, the remainder kept in `rest`.
fn wheel_steps(turns: impl Iterator<Item = (bool, f32)>, rest: &mut f32) -> i32 {
    let mut steps = 0.0;
    for (lines, y) in turns {
        if lines {
            steps += y;
        } else {
            *rest += y / 40.0;
        }
    }
    let whole = rest.trunc();
    *rest -= whole;
    (steps + whole).round() as i32
}

fn read_entries() -> Vec<Entry> {
    let dir = crate::states_dir();
    let mut v: Vec<Entry> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if path.extension()? != "txt" {
                return None;
            }
            let id = path.file_stem()?.to_string_lossy().to_string();
            if !std::path::Path::new(&format!("{dir}/{id}.bin")).exists() {
                return None;
            }
            let text = std::fs::read_to_string(&path).ok()?;
            let mut lines = text.lines();
            let pack = lines.next().and_then(|l| l.split_whitespace().next()).unwrap_or("?").to_string();
            let name = lines.next().unwrap_or("").to_string();
            let date = lines.next().unwrap_or("").to_string();
            let place = crate::read_save(&format!("{dir}/{id}.bin")).and_then(|f| f.slots.into_iter().next()).map(|s| String::from_utf8_lossy(s.location()).trim().to_string()).unwrap_or_default();
            Some(Entry { id, name, date, pack, place })
        })
        .collect();
    // The ids are "s" and the save's Unix seconds (and "-k" for a second one in that second).
    let key = |id: &str| {
        let (s, k) = id.trim_start_matches('s').split_once('-').unwrap_or((id.trim_start_matches('s'), "1"));
        (s.parse::<u64>().unwrap_or(0), k.parse::<u32>().unwrap_or(1))
    };
    v.sort_by(|a, b| key(&b.id).cmp(&key(&a.id)));
    v
}

impl StatesMenu {
    fn read_card(&mut self, ids: &[u32]) {
        self.card = crate::emulator::card_lines(self.entries.iter().map(|e| (e.id.as_str(), e.name.as_str())), ids);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn states_menu(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    gamepads: Query<&Gamepad>,
    mut menu: ResMut<StatesMenu>,
    mut dev: ResMut<DevMenu>,
    play: Option<ResMut<crate::PlayState>>,
    archive: Option<ResMut<crate::Archive>>,
    mut panels: Query<(Entity, &mut Text), With<StatesPanel>>,
    mut movies: Option<ResMut<crate::movie_view::Movies>>,
    settings: Res<crate::display::DisplaySettings>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut wheel_rest: Local<f32>,
) {
    let typed: Vec<Key> = typed.read().filter(|k| k.state.is_pressed()).map(|k| k.logical_key.clone()).collect();
    // The mouse wheel moves the cursor a row a notch (user report 343); a touchpad's pixels add
    // up to rows of 40. Read every frame, so turns made while the list is shut are dropped.
    let notches = wheel_steps(wheel.read().map(|w| (w.unit == bevy::input::mouse::MouseScrollUnit::Line, w.y)), &mut wheel_rest);
    let Some(mut play) = play else { return };
    // NEOPETS_LOAD_STATE=name (or id): that save state loaded once, as soon as play has run a
    // few ticks (over a new game's opening movies, which are dropped), as the list's Enter does
    // (a test tool, e.g. to host from a state without opening the list).
    let mut archive = archive;
    if !menu.auto_loaded && play.play.ticks > 2 {
        if let Ok(want) = crate::envs::var("NEOPETS_LOAD_STATE") {
            menu.auto_loaded = true;
            let want = want.trim().to_lowercase();
            let found = read_entries().into_iter().find(|e| e.id.to_lowercase() == want || e.name.trim().to_lowercase() == want);
            match (found, archive.as_deref_mut()) {
                (Some(e), Some(a)) => {
                    let crate::Archive { disc, index } = a;
                    match crate::load_state(disc, index, &play.play, &e.id) {
                        Some(Ok(new)) => {
                            play.play = new;
                            if let Some(m) = movies.as_deref_mut() {
                                m.drop_all();
                            }
                            match a.disc.reopen() {
                                Ok(second) => commands.insert_resource(crate::Streamer::start(second, a.index.clone(), play.play.boot.clone())),
                                Err(err) => error!("No loader thread, streaming is off: {err}"),
                            }
                            dev.toast = Some((format!("Loaded \"{}\"", e.name), 150));
                            info!("NEOPETS_LOAD_STATE: loaded \"{}\" ({})", e.name, e.id);
                        }
                        Some(Err(err)) => error!("NEOPETS_LOAD_STATE: could not load {}: {err}", e.id),
                        None => error!("NEOPETS_LOAD_STATE: {}'s files are gone", e.id),
                    }
                }
                (None, _) => error!("NEOPETS_LOAD_STATE: no save state named {want}"),
                (_, None) => error!("NEOPETS_LOAD_STATE: no disc"),
            }
        }
    }
    let pad = |b: GamepadButton| gamepads.iter().any(|g| g.just_pressed(b));
    if !dev.states_open {
        // F9 opens the list, unless the report note or the developer menu has the keys.
        let test = !menu.tested && crate::envs::var_os("NEOPETS_TEST_STATES").is_some() && play.play.ticks > 120;
        // F9 is a developer tool: only in Dev mode (the Gameplay page).
        if ((settings.dev_mode && keys.just_pressed(KeyCode::F9)) || test) && !dev.debug.note_open && !dev.open {
            menu.tested = true;
            menu.speed = dev.note_begin();
            dev.states_open = true;
            menu.entries = read_entries();
            menu.read_card(&play.play.world_keys.1);
            menu.slots_confirm = false;
            menu.cursor = 0;
            menu.naming = None;
            menu.confirm = None;
            menu.line = String::new();
        } else {
            return;
        }
    } else if let Some(mut name) = menu.naming.take() {
        // Typing the new state's name: Enter saves, Esc goes back to the list.
        let mut done = None;
        for k in &typed {
            match k {
                Key::Enter => done = Some(true),
                Key::Escape => done = Some(false),
                Key::Backspace => {
                    name.pop();
                }
                Key::Space => name.push(' '),
                Key::Character(c) if name.chars().count() < 60 => name.push_str(c),
                _ => {}
            }
        }
        if pad(GamepadButton::East) {
            done = Some(false);
        }
        match done {
            Some(true) => {
                let label = if name.trim().is_empty() { "Unnamed".to_string() } else { name.trim().to_string() };
                match crate::save_state(&play.play, &label) {
                    Ok(_) => {
                        menu.entries = read_entries();
                        menu.cursor = 1;
                        menu.line = format!("Saved \"{label}\"");
                    }
                    Err(e) => menu.line = format!("Could not save: {e}"),
                }
            }
            Some(false) => menu.line = String::new(),
            None => menu.naming = Some(name),
        }
    } else {
        let rows = menu.entries.len() + 1;
        let close = keys.just_pressed(KeyCode::F9) || typed.contains(&Key::Escape) || pad(GamepadButton::East);
        if keys.just_pressed(KeyCode::ArrowDown) || pad(GamepadButton::DPadDown) {
            menu.cursor = (menu.cursor + 1) % rows;
            menu.confirm = None;
        }
        if keys.just_pressed(KeyCode::ArrowUp) || pad(GamepadButton::DPadUp) {
            menu.cursor = (menu.cursor + rows - 1) % rows;
            menu.confirm = None;
        }
        // The wheel: up moves up the list, down moves down; it stops at the ends.
        if notches != 0 {
            menu.cursor = (menu.cursor as i32 - notches).clamp(0, rows as i32 - 1) as usize;
            menu.confirm = None;
        }
        let enter = typed.contains(&Key::Enter) || pad(GamepadButton::South);
        if close {
            dev.states_open = false;
            dev.note_end(menu.speed);
        } else if enter && menu.cursor == 0 {
            if play.play.state_ready() {
                menu.naming = Some(String::new());
                menu.line = String::new();
            } else {
                menu.line = "Not during a scene: close the list and try again when it ends".into();
            }
        } else if enter {
            let k = menu.cursor - 1;
            let (id, name) = (menu.entries[k].id.clone(), menu.entries[k].name.clone());
            match archive {
                Some(mut archive) => {
                    let crate::Archive { disc, index } = &mut *archive;
                    match crate::load_state(disc, index, &play.play, &id) {
                        Some(Ok(new)) => {
                            play.play = new;
                            match archive.disc.reopen() {
                                Ok(second) => commands.insert_resource(crate::Streamer::start(second, archive.index.clone(), play.play.boot.clone())),
                                Err(e) => error!("No loader thread, streaming is off: {e}"),
                            }
                            dev.states_open = false;
                            dev.note_end(menu.speed);
                            dev.toast = Some((format!("Loaded \"{name}\""), 150));
                        }
                        Some(Err(e)) => menu.line = format!("Could not load: {e}"),
                        None => menu.line = "That state's files are gone".into(),
                    }
                }
                None => menu.line = "No disc to load from".into(),
            }
        } else if let Some(row) = [(KeyCode::Digit1, KeyCode::Numpad1), (KeyCode::Digit2, KeyCode::Numpad2), (KeyCode::Digit3, KeyCode::Numpad3), (KeyCode::Digit4, KeyCode::Numpad4)]
            .iter()
            .position(|&(a, b)| keys.just_pressed(a) || keys.just_pressed(b))
        {
            (menu.confirm, menu.slots_confirm) = (None, false);
            let ids = &play.play.world_keys.1;
            let n = row + 1;
            let done = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
                crate::emulator::empty_row(row).map(|_| format!("Save {n} of the memory card is empty now"))
            } else if menu.cursor == 0 {
                Err(format!("pick a save state first, then press {n}"))
            } else {
                let e = &menu.entries[menu.cursor - 1];
                crate::emulator::put_state(&e.id, row, ids).map(|_| format!("\"{}\" is save {n} of the memory card", e.name))
            };
            menu.line = match done {
                Ok(what) => format!("{what}. E shows the file to copy"),
                Err(e) => format!("Card not changed: {e}"),
            };
            menu.read_card(ids);
        } else if keys.just_pressed(KeyCode::KeyS) {
            menu.confirm = None;
            if std::mem::replace(&mut menu.slots_confirm, true) {
                menu.slots_confirm = false;
                let ids = &play.play.world_keys.1;
                menu.line = match crate::emulator::put_slots(ids) {
                    Ok((_, n)) => format!("The memory card has your save slots {}. E shows the file to copy", n.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")),
                    Err(e) => format!("Card not changed: {e}"),
                };
                menu.read_card(ids);
            } else {
                menu.line = "Press S again to put your save slots on the card over all four of its saves".into();
            }
        } else if keys.just_pressed(KeyCode::KeyE) {
            (menu.confirm, menu.slots_confirm) = (None, false);
            menu.line = match crate::emulator::made() {
                Some(path) => {
                    crate::emulator::show(&path);
                    format!("Copy {path} into your emulator's memory card folder and put it in slot 1")
                }
                None => "There is no memory card yet: pick a save state and press 1 to 4".into(),
            };
        } else if menu.cursor > 0 && (keys.just_pressed(KeyCode::Delete) || pad(GamepadButton::West)) {
            let k = menu.cursor - 1;
            if menu.confirm == Some(k) {
                let dir = crate::states_dir();
                let e = &menu.entries[k];
                let gone = std::fs::remove_file(format!("{dir}/{}.bin", e.id)).and_then(|_| std::fs::remove_file(format!("{dir}/{}.txt", e.id)));
                menu.line = match gone {
                    Ok(()) => format!("Deleted \"{}\"", e.name),
                    Err(err) => format!("Could not delete: {err}"),
                };
                menu.confirm = None;
                menu.entries = read_entries();
                menu.cursor = menu.cursor.min(menu.entries.len());
            } else {
                menu.confirm = Some(k);
                menu.line = format!("Press Delete again to delete \"{}\"", menu.entries[k].name);
            }
        }
    }
    if !dev.states_open {
        for (e, _) in &panels {
            commands.entity(e).despawn();
        }
        return;
    }
    // The panel's text.
    let mut body = String::from("SAVE STATES\n\n");
    if let Some(name) = &menu.naming {
        body.push_str(&format!("Name for the new state:\n\n  {name}_\n\nEnter saves, Esc goes back"));
    } else {
        let row = |k: usize, text: String| format!("{} {text}\n", if menu.cursor == k { ">" } else { " " });
        body.push_str(&row(0, "+ New save state".into()));
        // Up to 10 rows around the cursor, so a long list scrolls.
        let first = menu.cursor.saturating_sub(5).min(menu.entries.len().saturating_sub(10));
        if first > 0 {
            body.push_str("   ...\n");
        }
        for (k, e) in menu.entries.iter().enumerate().skip(first).take(10) {
            body.push_str(&row(k + 1, e.line()));
        }
        if first + 10 < menu.entries.len() {
            body.push_str("   ...\n");
        }
        if menu.entries.is_empty() {
            body.push_str("\n  (no save states yet)\n");
        }
        body.push_str("\nUp/Down pick, Enter makes or loads, Delete deletes, F9 or Esc closes");
        body.push_str("\n\nMEMORY CARD FOR YOUR EMULATOR\n\n");
        for l in &menu.card {
            body.push_str(&format!("  {l}\n"));
        }
        body.push_str("\n1 to 4 put the picked state on that save, Shift + 1 to 4 empties it\nS puts your save slots on the card, E shows the card's file");
    }
    if !menu.line.is_empty() {
        body.push_str(&format!("\n\n{}", menu.line));
    }
    match panels.iter_mut().next() {
        Some((_, mut t)) => {
            if t.0 != body {
                t.0 = body;
            }
        }
        None => {
            commands.spawn((
                Text::new(body),
                TextFont { font_size: bevy::text::FontSize::Px(16.0), ..default() },
                TextColor(Color::srgb(1.0, 0.95, 0.75)),
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
                Node { position_type: PositionType::Absolute, left: percent(20), right: percent(20), top: percent(8), padding: UiRect::all(px(14)), ..default() },
                GlobalZIndex(5000),
                StatesPanel,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_moves_a_row_a_notch() {
        let mut rest = 0.0;
        assert_eq!(wheel_steps([(true, 1.0), (true, 1.0)].into_iter(), &mut rest), 2);
        assert_eq!(wheel_steps([(true, -1.0)].into_iter(), &mut rest), -1);
        // A touchpad: 30 pixels make no row, 30 more make one, with 20 kept.
        assert_eq!(wheel_steps([(false, 30.0)].into_iter(), &mut rest), 0);
        assert_eq!(wheel_steps([(false, 30.0)].into_iter(), &mut rest), 1);
        assert!((rest - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_row_names_the_place_like_the_emulator_section() {
        let e = |place: &str| Entry { id: "s1".into(), name: "boss".into(), date: "12.05.26 10:00".into(), pack: "985".into(), place: place.into() };
        assert_eq!(e("Here").line(), "boss   (Here, world 985, 12.05.26 10:00)");
        // A save with no place name (or the empty slot's "Empty") shows the world alone.
        assert_eq!(e("").line(), "boss   (world 985, 12.05.26 10:00)");
        assert_eq!(e("Empty").line(), "boss   (world 985, 12.05.26 10:00)");
    }
}
