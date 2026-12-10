//! The level editor's cutscene timeline (docs/EDITOR-ROADMAP.md part 31; this build's own editor tool, not the
//! game's): an event's actions laid out in time as the event runner plays them, and moved in time by writing the
//! waits between them again.
//!
//! The runner starts an action once the ones before it let it: a `wait` holds the rest for its seconds, and an
//! action that holds (a text box until it is read, a glide, a ride or a track, and a fade, the bars, a walk, a move
//! or a once-through animation with `wait`) holds them until it ends. Every other action starts with the one before
//! it. A text box's time is the reader's: the timeline gives it `READ` seconds.

use crate::level_edit::{Action, Clip};

/// The timeline's rows, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Row {
    Camera,
    Hero,
    /// An added character or model, by id.
    Thing(u32),
    Sound,
    /// Fades, the bars, shakes, the haze and movies.
    Screen,
    Text,
    Other,
}

/// One action on the timeline: its place in the event's list, its row, when it starts, how long it lasts (0: at
/// once) and whether the actions after it wait for it to end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub index: usize,
    pub row: Row,
    pub start: f32,
    pub len: f32,
    pub holds: bool,
}

/// The seconds a text box is given on the timeline (the game waits for the player to read it).
pub const READ: f32 = 2.0;
/// A walk's and a once-through animation's seconds when the editor can't tell.
pub const WALK: f32 = 2.0;
pub const ANIM: f32 = 1.0;

/// The row an action is drawn on.
pub fn row(a: &Action) -> Row {
    match a {
        Action::Camera { .. } | Action::Glide { .. } | Action::CameraOff | Action::Ride { .. } | Action::Track { .. } => Row::Camera,
        Action::Walk { who: None, .. } | Action::Face { who: None, .. } | Action::Anim { who: None, .. } => Row::Hero,
        Action::Walk { who: Some(t), .. } | Action::Face { who: Some(t), .. } | Action::Anim { who: Some(t), .. } | Action::Place { id: t, .. } | Action::Home { who: t, .. } | Action::Move { id: t, .. } | Action::Effect { id: t, .. } | Action::Animate { id: t, object: false, .. } | Action::Mover { id: t, .. } | Action::Gate { id: t, .. } | Action::Turn { id: t, .. } | Action::React { id: t, .. } | Action::Block { id: t, .. } => Row::Thing(*t),
        Action::Sound { .. } | Action::Loop { .. } | Action::Music(_) | Action::Sting(_) => Row::Sound,
        Action::Fade { .. } | Action::Letterbox { .. } | Action::Shake { .. } | Action::Haze(_) | Action::Movie(_) | Action::Credits => Row::Screen,
        // Part 50: the HUD's words and bar.
        Action::Message { .. } | Action::Prompt { .. } => Row::Screen,
        Action::Bar { id: Some(t), .. } => Row::Thing(*t),
        Action::Text(_) | Action::Say { .. } | Action::Line { .. } => Row::Text,
        _ => Row::Other,
    }
}

/// An action's seconds on the timeline and whether the ones after it wait for them. `guess` gives a walk's or a
/// once-through animation's seconds when it can (else `WALK` and `ANIM`).
pub fn span(a: &Action, guess: &dyn Fn(&Action) -> Option<f32>) -> (f32, bool) {
    match a {
        Action::Text(_) | Action::Say { .. } | Action::Line { .. } => (READ, true),
        Action::Glide { seconds, .. } | Action::Ride { seconds, .. } => (*seconds, true),
        Action::Track { keys, .. } => (keys.iter().map(|k| k.0).sum(), true),
        Action::Move { seconds, wait, .. } => (*seconds, *wait),
        Action::Fade { seconds, wait, .. } | Action::Letterbox { seconds, wait, .. } => (*seconds, *wait),
        Action::Shake { seconds, .. } => (*seconds, false),
        Action::Message { text: Some(_), seconds } => (*seconds, false),
        Action::Prompt { text: Some(_), seconds: Some(s), .. } => (*s, false),
        Action::Walk { wait, .. } | Action::Home { wait, .. } => (guess(a).unwrap_or(WALK), *wait),
        Action::Anim { anim: Clip::Stop, .. } | Action::Anim { looped: true, .. } => (0.0, false),
        Action::Anim { wait, .. } => (guess(a).unwrap_or(ANIM), *wait),
        // Part 45: an added model's clip played through, a mover on its way to an end.
        Action::Animate { wait, .. } | Action::Mover { wait, .. } => (if *wait { guess(a).unwrap_or(ANIM) } else { 0.0 }, *wait),
        // Part 53: a gate on its way, a statue's turn (half a second and its half-second rest), a reaction's clip.
        Action::Gate { wait, .. } | Action::React { wait, .. } => (if *wait { guess(a).unwrap_or(ANIM) } else { 0.0 }, *wait),
        Action::Turn { wait, .. } => (if *wait { crate::puzzle::TURN_SECONDS } else { 0.0 }, *wait),
        _ => (0.0, false),
    }
}

/// The event's actions on the timeline (a wait isn't a key: it spaces the others), and the whole length.
pub fn keys(actions: &[Action], guess: &dyn Fn(&Action) -> Option<f32>) -> (Vec<Key>, f32) {
    let mut out = Vec::new();
    let (mut t, mut end) = (0.0f32, 0.0f32);
    for (index, a) in actions.iter().enumerate() {
        if let Action::Wait(s) = a {
            t += s;
            end = end.max(t);
            continue;
        }
        let (len, holds) = span(a, guess);
        out.push(Key { index, row: row(a), start: t, len, holds });
        end = end.max(t + len);
        if holds {
            t += len;
        }
    }
    (out, end)
}

/// The actions with the one at `index` (a key's, not a wait) moved to start at `start` seconds: the others keep
/// their times, the waits between them are written again (to 1/100 s), and one that would start while an action
/// before it holds the rest starts when that one ends. Actions at the same time keep their order. A wait at the end
/// of the list stays, so the event keeps its length.
pub fn moved(actions: &[Action], index: usize, start: f32, guess: &dyn Fn(&Action) -> Option<f32>) -> Vec<Action> {
    let (keys, end) = keys(actions, guess);
    if !keys.iter().any(|k| k.index == index) {
        return actions.to_vec();
    }
    let mut order: Vec<(f32, usize)> = keys.iter().map(|k| (if k.index == index { start.max(0.0) } else { k.start }, k.index)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out = Vec::new();
    let mut t = 0.0f32;
    for (s, i) in order {
        let gap = round2(s - t);
        if gap > 0.0 {
            out.push(Action::Wait(gap));
            t += gap;
        }
        let a = &actions[i];
        out.push(a.clone());
        let (len, holds) = span(a, guess);
        if holds {
            t += len;
        }
    }
    if matches!(actions.last(), Some(Action::Wait(_))) {
        let gap = round2(end - t);
        if gap > 0.0 {
            out.push(Action::Wait(gap));
        }
    }
    out
}

/// The actions with `a` put in to start at `start` seconds (after any at that time), the others keeping theirs.
pub fn inserted(actions: &[Action], a: Action, start: f32, guess: &dyn Fn(&Action) -> Option<f32>) -> Vec<Action> {
    let mut v = actions.to_vec();
    // After the list's end wait, so the others' times stand; `moved` puts it in its place.
    v.push(a);
    let i = v.len() - 1;
    let mut out = moved(&v, i, start, guess);
    // A wait that ended the list before it ends it again.
    if matches!(actions.last(), Some(Action::Wait(_))) && !matches!(out.last(), Some(Action::Wait(_))) {
        let (_, end) = keys(actions, guess);
        let (_, now) = keys(&out, guess);
        let gap = round2(end - now);
        if gap > 0.0 {
            out.push(Action::Wait(gap));
        }
    }
    out
}

/// What the screen shows `t` seconds into the timeline (the editor's preview): how far a fade covers it and in what
/// colour (0 clear, 1 covered), how far the bars are in (0 to 1), a shake's strength while it runs, and the words of
/// a text box up then. A fade in starts from covered and an `off` of the bars from fully in, as the game's do.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Screen {
    pub fade: f32,
    pub colour: [u8; 3],
    pub bars: f32,
    pub shake: f32,
    pub text: Option<String>,
}

/// The screen at `t` seconds (`Screen`), from the keys started by then.
pub fn screen_at(actions: &[Action], t: f32, guess: &dyn Fn(&Action) -> Option<f32>) -> Screen {
    let (keys, _) = keys(actions, guess);
    let mut s = Screen::default();
    for k in keys.iter().filter(|k| k.start <= t) {
        let p = if k.len > 0.0 { ((t - k.start) / k.len).clamp(0.0, 1.0) } else { 1.0 };
        let up = t < k.start + k.len;
        match &actions[k.index] {
            Action::Fade { out, colour, .. } => {
                s.fade = if *out { p } else { 1.0 - p };
                s.colour = *colour;
            }
            Action::Letterbox { on, .. } => s.bars = if *on { p } else { 1.0 - p },
            Action::Shake { strength, .. } => s.shake = if up { *strength } else { 0.0 },
            Action::Text(w) if up => s.text = Some(w.clone()),
            Action::Say { who, text } if up => s.text = Some(format!("{who}: {text}")),
            Action::Line { pack, n } if up => s.text = Some(format!("(line {n} of world {pack})")),
            Action::Text(_) | Action::Say { .. } | Action::Line { .. } => s.text = None,
            _ => {}
        }
    }
    s
}

fn round2(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &Action) -> Option<f32> {
        None
    }

    fn sample() -> Vec<Action> {
        vec![
            Action::Letterbox { on: true, seconds: 0.5, wait: true },
            Action::Wait(1.0),
            Action::Camera { id: 1, look: false, at: None },
            Action::Say { who: "Lucy".into(), text: "Hi".into() },
            Action::Glide { id: 2, seconds: 3.0 },
            Action::Sound { cue: 4, at: None, bank: None },
            Action::Wait(0.5),
            Action::Text("Bye".into()),
        ]
    }

    #[test]
    fn the_keys_start_when_the_runner_starts_them() {
        let (keys, end) = keys(&sample(), &none);
        let at: Vec<(usize, Row, f32, f32, bool)> = keys.iter().map(|k| (k.index, k.row, k.start, k.len, k.holds)).collect();
        assert_eq!(
            at,
            vec![
                (0, Row::Screen, 0.0, 0.5, true),
                (2, Row::Camera, 1.5, 0.0, false),
                (3, Row::Text, 1.5, READ, true),
                (4, Row::Camera, 3.5, 3.0, true),
                (5, Row::Sound, 6.5, 0.0, false),
                (7, Row::Text, 7.0, READ, true),
            ]
        );
        assert_eq!(end, 9.0);
        // A walk's guessed seconds hold the rest only with wait; a looped animation takes none.
        let walk = [Action::Walk { who: Some(3), point: 1, wait: true }, Action::Anim { who: Some(3), anim: Clip::Number(2), looped: true, wait: true }, Action::Heal];
        let (k, _) = super::keys(&walk, &|a| matches!(a, Action::Walk { .. }).then_some(4.0));
        assert_eq!(k.iter().map(|k| (k.row, k.start, k.len)).collect::<Vec<_>>(), vec![(Row::Thing(3), 0.0, 4.0), (Row::Thing(3), 4.0, 0.0), (Row::Other, 4.0, 0.0)]);
    }

    #[test]
    fn a_moved_key_keeps_the_others_where_they_were() {
        let a = sample();
        // In its own place nothing changes.
        assert_eq!(moved(&a, 5, 6.5, &none), a);
        // The sound later, into the last text's reading: it starts when the text is read.
        let b = moved(&a, 5, 8.0, &none);
        assert_eq!(&b[4..], &[Action::Glide { id: 2, seconds: 3.0 }, Action::Wait(0.5), Action::Text("Bye".into()), Action::Sound { cue: 4, at: None, bank: None }]);
        assert_eq!(keys(&b, &none).0.iter().find(|k| k.row == Row::Sound).map(|k| k.start), Some(9.0));
        // The camera earlier, into the bars' time: it starts as they end, and the speech keeps its time.
        let c = moved(&a, 2, 0.2, &none);
        assert_eq!(&c[..4], &[Action::Letterbox { on: true, seconds: 0.5, wait: true }, Action::Camera { id: 1, look: false, at: None }, Action::Wait(1.0), Action::Say { who: "Lucy".into(), text: "Hi".into() }]);
        // A glide moved later: the waits round to a hundredth.
        let d = moved(&a, 4, 4.333, &none);
        let k = keys(&d, &none).0;
        assert_eq!(k.iter().find(|k| k.index == d.iter().position(|x| matches!(x, Action::Glide { .. })).unwrap()).map(|k| k.start), Some(4.33));
        // A wait that ends the list stays.
        let e = vec![Action::Text("a".into()), Action::Wait(2.0)];
        assert_eq!(moved(&e, 0, 0.0, &none), e);
        assert_eq!(moved(&e, 0, 1.0, &none), vec![Action::Wait(1.0), Action::Text("a".into()), Action::Wait(1.0)]);
        // A wait isn't a key.
        assert_eq!(moved(&a, 1, 3.0, &none), a);
    }

    #[test]
    fn the_screen_at_a_time_has_its_fades_bars_shake_and_words() {
        let s = sample();
        assert_eq!(screen_at(&s, 0.25, &none).bars, 0.5);
        assert_eq!(screen_at(&s, 0.25, &none).text, None);
        assert_eq!(screen_at(&s, 2.0, &none).bars, 1.0);
        assert_eq!(screen_at(&s, 2.0, &none).text.as_deref(), Some("Lucy: Hi"));
        // The glide's three seconds: the box has gone.
        assert_eq!(screen_at(&s, 5.0, &none).text, None);
        assert_eq!(screen_at(&s, 7.5, &none).text.as_deref(), Some("Bye"));
        let f = vec![
            Action::Fade { out: true, seconds: 1.0, colour: [255, 255, 255], wait: false },
            Action::Shake { seconds: 1.0, strength: 2.0 },
            Action::Wait(2.0),
            Action::Fade { out: false, seconds: 2.0, colour: [0, 0, 0], wait: false },
        ];
        let at = |t: f32| screen_at(&f, t, &none);
        assert_eq!((at(0.5).fade, at(0.5).colour, at(0.5).shake), (0.5, [255, 255, 255], 2.0));
        assert_eq!((at(1.5).fade, at(1.5).shake), (1.0, 0.0));
        assert_eq!((at(3.0).fade, at(3.0).colour), (0.5, [0, 0, 0]));
        assert_eq!(at(9.0).fade, 0.0);
    }

    #[test]
    fn an_inserted_key_lands_at_its_time() {
        let a = sample();
        let b = inserted(&a, Action::Shake { seconds: 1.0, strength: 1.0 }, 4.0, &none);
        let k = keys(&b, &none).0;
        let shake = k.iter().find(|k| k.row == Row::Screen && k.index != 0).unwrap();
        // 4 s falls in the glide (3.5 to 6.5), which holds the rest: it starts as the glide ends.
        assert_eq!(shake.start, 6.5);
        let c = inserted(&a, Action::Heal, 1.0, &none);
        assert_eq!(&c[..4], &[Action::Letterbox { on: true, seconds: 0.5, wait: true }, Action::Wait(0.5), Action::Heal, Action::Wait(0.5)]);
        assert_eq!(keys(&c, &none).1, 9.0);
    }
}
