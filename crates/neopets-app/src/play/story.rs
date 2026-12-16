//! The HUD, signs and books of a user's level (docs/EDITOR-ROADMAP.md part 50): the `bar`, `message` and `prompt`
//! actions, the `press` areas and the `sign` pieces' Examine. The monster bar is the game's (SPEC-0023 section 10),
//! armed on the character a `bar` names; the prompts are the HUD's six button-prompt slots (SPEC-0023 sections 30 and
//! 33), drawn by hud_view.rs; a message is drawn in the game's screen-message font and colour (SPEC-0030 row 97) at a
//! place of this build's own. A `press` area's words and a sign's Examine (label 3 of table 13, the game's Examine
//! prompt) are Square captions of the chooser. The `book` pieces are the game's own book stations, added to the
//! world's (`World::apply_edits`), so the game's Read Book prompt and reader serve them.
use super::*;
use neopets_sim::level_edit::{self as le, Happening, Trigger};

/// The game's Examine prompt: label 3 of table 13 (sign_text.rs `EXAMINE`).
const EXAMINE: usize = 3;
/// How near the hero must face a sign to examine it: the talk prompt's facing rule (play/quests.rs `edit_talk_step`).
const FACING: f32 = -0.2;

/// What a user's level shows on the HUD now.
#[derive(Clone, Debug, Default)]
pub struct StoryHud {
    /// Each button-prompt slot's words (L1, L2, R1, R2, Square, Cross: `le::PROMPT_BUTTONS`), the world they were set in
    /// and the ticks left (None: until taken off).
    pub prompts: [Option<(u32, Vec<u8>, Option<u32>)>; 6],
    /// The screen message: its world, its words and the ticks left.
    pub message: Option<(u32, Vec<u8>, u32)>,
    /// The monster bar's character: its world, its added id and the name shown (None: its own).
    pub bar: Option<(u32, u32, Option<String>)>,
    /// This tick's Square caption from a `press` area or a sign, set by the chooser.
    pub caption: Option<Vec<u8>>,
}

impl StoryHud {
    /// The words of prompt slot `k` (0 to 5), while they show.
    pub fn prompt(&self, k: usize) -> Option<&[u8]> {
        self.prompts.get(k)?.as_ref().map(|(_, w, _)| w.as_slice())
    }
}

/// Seconds to ticks (at least one).
fn ticks(seconds: f32) -> u32 {
    ((seconds * 60.0).round() as u32).max(1)
}

impl Play {
    /// One action of part 50's.
    pub(super) fn story_do(&mut self, a: le::Action) {
        let pack = self.world.pack;
        let fill = |p: &Play, t: &str| quests::box_bytes(&le::fill(t, |n| p.text_value(n)));
        match a {
            le::Action::Bar { id: Some(id), name } => self.story.bar = Some((pack, id, name)),
            le::Action::Bar { id: None, .. } => {
                // The game's own bar of a hit enemy is left alone.
                if let Some((_, id, _)) = self.story.bar.take() {
                    let handle = self.story_handle(pack, id);
                    if handle.is_some() && self.monster_bar.target == handle {
                        self.monster_bar.t = 0;
                    }
                }
            }
            le::Action::Message { text: Some(t), seconds } => {
                let words = fill(self, &t);
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      MESSAGE on tick {} for {seconds} s: {}", self.ticks, String::from_utf8_lossy(&words));
                }
                self.story.message = Some((pack, words, ticks(seconds)));
            }
            le::Action::Message { text: None, .. } => self.story.message = None,
            le::Action::Prompt { button, text, seconds } => {
                let k = button as usize;
                if k >= self.story.prompts.len() {
                    return;
                }
                let words = text.map(|t| fill(self, &t));
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      PROMPT {} on tick {}: {:?}", le::PROMPT_BUTTONS[k], self.ticks, words.as_deref().map(String::from_utf8_lossy));
                }
                self.story.prompts[k] = words.map(|w| (pack, w, seconds.map(ticks)));
            }
            _ => {}
        }
    }

    /// The words prompt slot `k` shows on the HUD now. The game's HUD has one icon place a row (SPEC-0023 section 33:
    /// the icons stacked at x 295; L1's, R1's and Square's on the top row, L2's, R2's and Cross's on the bottom one,
    /// R1's caption in Square's cell and R2's in Cross's), so a row shows one prompt (this build's own rule, as the
    /// game never shows two): Square's (the game's own Square prompts too) before R1's before L1's, and Cross's before
    /// R2's before L2's.
    pub fn shown_prompt(&self, k: usize) -> Option<&[u8]> {
        let row = if [4, 2, 0].contains(&k) { [4, 2, 0] } else { [5, 3, 1] };
        let set = |j: usize| if j == 4 { self.square_caption().is_some() } else { self.story.prompt(j).is_some() };
        let first = row.into_iter().find(|&j| set(j))?;
        if first == k { self.story.prompt(k) } else { None }
    }

    /// The character handle of added thing `id` of world `pack`, while it is in play.
    fn story_handle(&self, pack: u32, id: u32) -> Option<u64> {
        match self.added_here.get(&(pack, id)) {
            Some(AddedState::Here(_, handle, _)) => Some(*handle),
            _ => None,
        }
    }

    /// Each in-play tick: what belongs to another world goes; the prompts' and the message's time runs (not while a
    /// text box is up, as the HUD's timers stand then); the monster bar is armed again on its character while it
    /// stands (the game arms it on every hit: SPEC-0023 section 10, T = 600), so the game's zero-health cut takes it
    /// down once it falls.
    pub(super) fn story_step(&mut self) {
        let pack = self.world.pack;
        let open = self.dialogue_open;
        for slot in &mut self.story.prompts {
            if slot.as_ref().is_some_and(|(p, _, _)| *p != pack) {
                *slot = None;
            }
            if let Some((_, _, Some(left))) = slot.as_mut().filter(|_| !open) {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    *slot = None;
                }
            }
        }
        if self.story.message.as_ref().is_some_and(|(p, _, _)| *p != pack) {
            self.story.message = None;
        }
        if let Some((_, _, left)) = self.story.message.as_mut().filter(|_| !open) {
            *left = left.saturating_sub(1);
            if *left == 0 {
                self.story.message = None;
            }
        }
        if self.story.bar.as_ref().is_some_and(|(p, _, _)| *p != pack) {
            self.story.bar = None;
        }
        let Some((_, id, name)) = self.story.bar.clone() else { return };
        let Some(handle) = self.story_handle(pack, id) else { return };
        let Some(c) = self.characters.iter().find(|c| c.id == handle && c.dying.is_none() && c.hp > 0) else { return };
        let name = name.unwrap_or_else(|| c.name.clone());
        let width = self.name_font.as_ref().map_or(10, |(f, sp)| f.measure(name.as_bytes(), *sp));
        let max = c.row.map_or(c.hp.max(1), |r| r.hit_points as i32);
        let (cid, hp) = (c.id, c.hp);
        self.monster_bar.arm(cid, &name, width, hp, max, &self.monster_words);
    }

    /// The chooser's step for a user's level (after the wheel's, before the talk): a `press` area the hero stands in
    /// (the lowest id that can run) shows its words as the Square caption, and Square sets it off; else a sign within
    /// its reach that he faces shows the game's Examine prompt, and Square shows its words in the text box. Whether
    /// one claimed Square.
    pub(super) fn story_square_step(&mut self) -> bool {
        self.story.caption = None;
        let feet = self.player.loco.position();
        let press = self.world.user_events.iter().find_map(|(&id, e)| match &e.trigger {
            Trigger::Press(words) if e.contains(feet) && !self.world.event_run.spent(id, e) && self.event_ok(id, e) => Some((id, words.clone())),
            _ => None,
        });
        if let Some((id, words)) = press {
            self.story.caption = Some(quests::box_bytes(&words));
            if self.square_now {
                self.square_now = false;
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      PRESS {id} on tick {}", self.ticks);
                }
                self.happened.push(Happening::Press(id));
                // Whose Square it was (player 2's chooser runs this too), for the event's hero actions.
                let who = self.stepping();
                self.world.event_setter.insert(id, who);
            }
            return true;
        }
        let f = self.player.loco.facing;
        let sign = self
            .world
            .user_signs
            .iter()
            .filter_map(|(&id, s)| {
                let d = s.near(feet)?;
                let (dx, dz) = (s.place.at[0] - feet[0], s.place.at[2] - feet[2]);
                (d <= 0.75 || (dx * f[0] + dz * f[2]) / d >= FACING).then_some((d, id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, id)) = sign else { return false };
        let Some(label) = self.labels.get(EXAMINE).filter(|l| !l.is_empty()).cloned() else { return false };
        self.story.caption = Some(label);
        if self.square_now {
            self.square_now = false;
            let text = self.world.user_signs.get(&id).map(|s| quests::box_bytes(&le::fill(&s.text, |n| self.text_value(n)))).unwrap_or_default();
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      SIGN {id} read on tick {}: {}", self.ticks, String::from_utf8_lossy(&text));
            }
            self.open_text(b"", &text);
        }
        true
    }

    /// What part 50 shows now, for the level script's `story`: each prompt slot set (its words and ticks left), the
    /// message, the bar's character and the game's monster bar, the Square caption, the clock's colour, the world's
    /// book stations (the game's own, then the user's) and the book the hero stands in, and a text box's words.
    pub(crate) fn story_report(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (k, slot) in self.story.prompts.iter().enumerate() {
            if let Some((_, w, left)) = slot {
                let waits = if k != 4 && self.shown_prompt(k).is_none() { ", waiting" } else { "" };
                out.push(format!("prompt {} {:?}{}{waits}", le::PROMPT_BUTTONS[k], String::from_utf8_lossy(w), left.map_or(String::new(), |t| format!(" ({t} ticks left)"))));
            }
        }
        if let Some((_, w, left)) = &self.story.message {
            out.push(format!("message {:?} ({left} ticks left)", String::from_utf8_lossy(w)));
        }
        if let Some((_, id, name)) = &self.story.bar {
            out.push(format!("bar on {id}{}", name.as_ref().map_or(String::new(), |n| format!(" named {n:?}"))));
        }
        let b = &self.monster_bar;
        if b.t > 0 {
            let on = b.target.and_then(|h| self.added_here.iter().find_map(|(&(p, id), s)| matches!(s, AddedState::Here(_, x, _) if *x == h && p == self.world.pack).then_some(id)));
            let hp = b.target.and_then(|h| self.characters.iter().find(|c| c.id == h)).map_or(-1, |c| c.hp);
            out.push(format!("monster bar {:?} on {} hp {hp} frame {} fill {} t {}", b.name, on.map_or("a character of the game's".to_string(), |id| format!("added {id}")), b.frame, b.fill, b.t));
        }
        if let Some(c) = self.square_caption() {
            out.push(format!("square caption {:?}", String::from_utf8_lossy(c)));
        }
        if self.state.timer.visible {
            out.push(format!("clock colour {:?}", self.state.timer.colour));
        }
        let own = self.world.own_books.unwrap_or(self.world.books.len());
        out.push(format!(
            "books: {} of the game's, the user's {:?}; pending {} cursor {}",
            own,
            self.world.books[own.min(self.world.books.len())..].iter().map(|(_, v)| *v).collect::<Vec<_>>(),
            self.books.pending,
            self.books.cursor
        ));
        if self.dialogue_open {
            out.push("text box open".to_string());
        }
        out
    }
}
