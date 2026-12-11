//! The play-test panel (docs/EDITOR-ROADMAP.md part 37; a tool of this build's, not the game's). While the level
//! editor's Play runs, a panel on the right watches the level's values, quests, timers, counters, spawners and story
//! flags, logs its events and their actions as they run, fires an event by hand, resets the level's state, and turns
//! god mode and fly on and off. ` (the key under Esc) frees the mouse to click it; the hero stands meanwhile.

use super::ui::{font, BUTTON, BUTTON_HOVER, BUTTON_ON, DIM, EDGE, TAB, TEXT};
use super::*;
use bevy::window::PrimaryWindow;
use std::collections::BTreeSet;

/// The event rows shown at once, and the log's lines.
const EVENT_ROWS: usize = 8;
const LOG_LINES: usize = 14;

/// The panel's state while a play-test runs.
#[derive(Resource, Default)]
pub struct TestPanel {
    /// Hidden by its Hide button (` shows it again), or by a script's `test panel off`.
    pub hidden: bool,
    /// The mouse is on the panel (`): the cursor is free and the hero takes no input.
    pub mouse: bool,
    /// The story flags as the test began (its Reset puts them back) and the game's tick then.
    start: Option<(BTreeSet<u16>, u64)>,
    /// The first event row shown.
    top: usize,
}

impl TestPanel {
    /// The level's state reset (the Reset button, a script's `reset level`): the story flags put back as they were
    /// when the test began, then `Play::reset_level_state`.
    pub(crate) fn reset(&self, play: &mut crate::play::Play) {
        if let Some((flags, _)) = &self.start {
            let changed = play.state.flags.symmetric_difference(flags).count();
            play.state.flags = flags.clone();
            play.test_note(format!("story flags put back as the test began ({changed} changed)"));
        }
        play.reset_level_state();
    }

    /// The panel's watch: `Play::test_watch`, and the story flags turned on and off since the test began.
    pub(crate) fn watch(&self, play: &crate::play::Play) -> Vec<String> {
        let mut out = play.test_watch();
        if let Some((on, off)) = self.flags_since(play) {
            let list = |v: Vec<u16>| if v.is_empty() { "none".to_string() } else { v.iter().map(u16::to_string).collect::<Vec<_>>().join(" ") };
            out.push(format!("Flags since the test began: on {}; off {}", list(on), list(off)));
        }
        out
    }

    /// The story flags turned on and off since the test began (none while no test runs; the live link's read too).
    pub(crate) fn flags_since(&self, play: &crate::play::Play) -> Option<(Vec<u16>, Vec<u16>)> {
        let (start, _) = self.start.as_ref()?;
        let now = &play.state.flags;
        Some((now.difference(start).copied().collect(), start.difference(now).copied().collect()))
    }

    /// The log's last lines, each with its time since the test began.
    pub(crate) fn log(&self, play: &crate::play::Play, lines: usize) -> Vec<String> {
        let from = self.start.as_ref().map_or(0, |s| s.1);
        let skip = play.test_log.len().saturating_sub(lines);
        play.test_log.iter().skip(skip).map(|(t, l)| format!("{:>6.1}  {l}", t.saturating_sub(from) as f32 / 60.0)).collect()
    }
}

#[derive(Component)]
pub(crate) struct TestRoot;

/// The panel's buttons.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) enum TestHit {
    God,
    Fly,
    Reset,
    Editor,
    Hide,
    Prev,
    Next,
    /// The Fire button of event row k.
    Fire(usize),
}

/// The panel's words that change.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum TestTxt {
    God,
    Fly,
    Mouse,
    Watch,
    Events,
    Row(usize),
    Log,
}

/// Event row k (hidden when there is no event for it).
#[derive(Component)]
pub(crate) struct TestRow(usize);

/// The panel: shown while a play-test from the editor runs, its clicks, and its words.
#[allow(clippy::too_many_arguments)]
pub fn test_panel(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut ed: ResMut<Editor>,
    play: Option<ResMut<PlayState>>,
    mut dev: ResMut<DevMenu>,
    mut panel: ResMut<TestPanel>,
    roots: Query<Entity, With<TestRoot>>,
    mut hits: Query<(&TestHit, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, &mut BackgroundColor)>,
    mut texts: Query<(&TestTxt, &mut Text)>,
    mut rows: Query<(&TestRow, &mut Node)>,
) {
    let Some(mut state) = play else { return };
    let play = &mut state.play;
    let despawn = |commands: &mut Commands| {
        for e in &roots {
            commands.entity(e).despawn();
        }
    };
    // A play-test runs while the editor's Play has left it and the hero is still in its world.
    if ed.played.is_none() || ed.open {
        despawn(&mut commands);
        if panel.start.is_some() || panel.mouse || dev.test_mouse {
            *panel = TestPanel::default();
            dev.test_mouse = false;
        }
        return;
    }
    if panel.start.is_none() {
        panel.start = Some((play.state.flags.clone(), play.ticks));
    }
    if keys.just_pressed(KeyCode::Backquote) {
        if panel.hidden {
            panel.hidden = false;
            panel.mouse = true;
        } else {
            panel.mouse = !panel.mouse;
        }
    }
    if panel.hidden {
        panel.mouse = false;
    }
    let shown = !panel.hidden && !play.menu_open;
    dev.test_mouse = shown && panel.mouse;
    if !shown {
        despawn(&mut commands);
        return;
    }
    if roots.is_empty() {
        spawn(&mut commands);
        return;
    }
    // The button under the mouse (or a script's `at`).
    let mut under = None;
    if let Some(w) = windows.iter().next().filter(|_| panel.mouse || ed.test_cursor.is_some()) {
        let cursor = match ed.test_cursor {
            Some(f) => Some(f * Vec2::new(w.width(), w.height())),
            None => w.cursor_position(),
        };
        if let Some(p) = cursor.map(|c| c * w.scale_factor()) {
            for (hit, node, t, seen, _) in &hits {
                if seen.get() && node.contains_point(*t, p) {
                    under = Some(*hit);
                }
            }
        }
    }
    let events = play.test_events();
    if mouse.just_pressed(MouseButton::Left) {
        match under {
            Some(TestHit::God) => {
                play.cheats.god = !play.cheats.god;
                let line = format!("god mode {}", if play.cheats.god { "on" } else { "off" });
                play.test_note(line);
            }
            Some(TestHit::Fly) => {
                play.cheats.fly = !play.cheats.fly;
                let line = format!("fly {}", if play.cheats.fly { "on" } else { "off" });
                play.test_note(line);
            }
            Some(TestHit::Reset) => panel.reset(play),
            Some(TestHit::Editor) => ed.reopen = true,
            Some(TestHit::Hide) => {
                panel.hidden = true;
                panel.mouse = false;
            }
            Some(TestHit::Prev) => panel.top = panel.top.saturating_sub(EVENT_ROWS),
            Some(TestHit::Next) => {
                if panel.top + EVENT_ROWS < events.len() {
                    panel.top += EVENT_ROWS;
                }
            }
            Some(TestHit::Fire(k)) => {
                if let Some(&(id, ..)) = events.get(panel.top + k) {
                    play.fire_event(id);
                }
            }
            None => {}
        }
    }
    if panel.top >= events.len() {
        panel.top = events.len().saturating_sub(1) / EVENT_ROWS * EVENT_ROWS;
    }
    for (hit, _, _, _, mut bg) in &mut hits {
        let on = match hit {
            TestHit::God => play.cheats.god,
            TestHit::Fly => play.cheats.fly,
            _ => false,
        };
        let c = if under == Some(*hit) {
            BUTTON_HOVER
        } else if on {
            BUTTON_ON
        } else {
            BUTTON
        };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (row, mut node) in &mut rows {
        let d = if panel.top + row.0 < events.len() { Display::Flex } else { Display::None };
        if node.display != d {
            node.display = d;
        }
    }
    let watch = panel.watch(play).join("\n");
    let log = panel.log(play, LOG_LINES);
    let log = if log.is_empty() { "Nothing has run yet".to_string() } else { log.join("\n") };
    for (t, mut text) in &mut texts {
        let s = match *t {
            TestTxt::God => format!("God {}", if play.cheats.god { "on" } else { "off" }),
            TestTxt::Fly => format!("Fly {}", if play.cheats.fly { "on" } else { "off" }),
            TestTxt::Mouse => {
                if panel.mouse {
                    "The mouse is on this panel (the hero waits): ` gives it back to the game".to_string()
                } else {
                    "` frees the mouse to click this panel. Fly: jump rises, Square sinks, R1 is fast".to_string()
                }
            }
            TestTxt::Watch => watch.clone(),
            TestTxt::Events => match events.len() {
                0 => "Events: none in this world".to_string(),
                n if n <= EVENT_ROWS => format!("Events ({n})"),
                n => format!("Events {} to {} of {n}", panel.top + 1, (panel.top + EVENT_ROWS).min(n)),
            },
            TestTxt::Row(k) => events.get(panel.top + k).map_or(String::new(), |(id, trigger, spent)| format!("{id}  {trigger}{}", if *spent { "  (spent)" } else { "" })),
            TestTxt::Log => log.clone(),
        };
        if text.0 != s {
            text.0 = s;
        }
    }
}

/// A button of the panel.
fn button(ui: &mut ChildSpawnerCommands, label: &str, hit: TestHit, txt: Option<TestTxt>) {
    ui.spawn((
        Node { padding: UiRect::axes(px(8), px(2)), margin: UiRect::right(px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), align_items: AlignItems::Center, ..default() },
        BackgroundColor(BUTTON),
        BorderColor::all(EDGE),
        hit,
    ))
    .with_children(|b| {
        let mut t = b.spawn((Text::new(label), font(12.0), TextColor(TEXT), TextLayout::no_wrap()));
        if let Some(txt) = txt {
            t.insert(txt);
        }
    });
}

/// A section's title strip, with what else goes on it.
fn header(p: &mut ChildSpawnerCommands, title: &str, txt: Option<TestTxt>, more: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::horizontal(px(6)), margin: UiRect::top(px(4)), column_gap: px(4), ..default() }, BackgroundColor(TAB))).with_children(|h| {
        let mut t = h.spawn((Text::new(title), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { flex_grow: 1.0, ..default() }));
        if let Some(txt) = txt {
            t.insert(txt);
        }
        more(h);
    });
}

fn spawn(commands: &mut Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(34),
                right: px(8),
                width: px(390),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                padding: UiRect::all(px(8)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            // Opaque: the game's quest list and counters at the top right don't show through it.
            BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
            GlobalZIndex(5004),
            TestRoot,
        ))
        .with_children(|p| {
            p.spawn((Text::new("Play-test"), font(14.0), TextColor(Color::WHITE), TextLayout::no_wrap()));
            p.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, row_gap: px(4), ..default() }).with_children(|r| {
                button(r, "", TestHit::God, Some(TestTxt::God));
                button(r, "", TestHit::Fly, Some(TestTxt::Fly));
                button(r, "Reset level", TestHit::Reset, None);
                button(r, "Editor  Ctrl+P", TestHit::Editor, None);
                button(r, "Hide", TestHit::Hide, None);
            });
            p.spawn((Text::new(""), font(11.0), TextColor(DIM), TestTxt::Mouse));
            header(p, "Watch", None, |_| {});
            p.spawn((Text::new(""), font(12.0), TextColor(TEXT), TestTxt::Watch));
            header(p, "Events", Some(TestTxt::Events), |h| {
                button(h, "Prev", TestHit::Prev, None);
                button(h, "Next", TestHit::Next, None);
            });
            for k in 0..EVENT_ROWS {
                p.spawn((Node { height: px(22), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(6)), ..default() }, TestRow(k))).with_children(|r| {
                    r.spawn((Text::new(""), font(12.0), TextColor(TEXT), TextLayout::no_wrap(), Node { flex_grow: 1.0, overflow: Overflow::clip(), ..default() }, TestTxt::Row(k)));
                    button(r, "Fire", TestHit::Fire(k), None);
                });
            }
            header(p, "Log", None, |_| {});
            p.spawn((Text::new(""), font(11.0), TextColor(TEXT), TestTxt::Log));
        });
}
