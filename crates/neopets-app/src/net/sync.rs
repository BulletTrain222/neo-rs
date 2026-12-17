//! Online play's state sync (docs/MULTIPLAYER.md; this build's feature): what the host sends of
//! its game after a tick, and how the joiner puts it over its own.

use super::*;

impl crate::play::Play {
    /// Host: what the joiner in `seat` (its hero is `others[seat]`) draws after this tick: player
    /// 1, its own hero, then the other joiners'.
    pub fn net_state(&self, generation: u32, seat: usize) -> State {
        // Each character's key (`Play::net_ordinals`).
        let ords = self.net_ordinals();
        let ord = |c: &crate::play::Character| ords.get(&c.id).copied().unwrap_or(c.ordinal as u32);
        let hero = |p: &crate::play::Player, who: usize| HeroState {
            who: who as u8,
            position: p.loco.position(),
            facing: p.loco.facing,
            state: p.loco.state,
            clip: p.hero.clip_state().action,
            hp: p.hero_hp,
            hp_max: p.hero_max,
            mp: p.hero_mp,
            mp_max: p.hero_mp_max,
            flash: p.hero_flash,
            down: p.down.is_some(),
            rate: p.loco.rate * p.loco.haste_rate(),
            drawn: p.weapon_drawn,
            raised: p.shield_raised,
            lock: p.lock_on.target.and_then(|id| self.characters.iter().find(|c| c.id == id)).map(|c| (c.pack, c.slot, ord(c))),
        };
        let p2 = self.others.get(seat);
        let mut items: Vec<(u16, u32)> = self.state.items.iter().map(|(&k, &v)| (k, v)).collect();
        items.sort_unstable();
        State {
            tick: self.ticks,
            generation,
            pack: self.world.pack,
            seat: seat.min(255) as u8,
            heroes: [hero(&self.player, self.hero_index), p2.map(|o| hero(o, o.who)).unwrap_or_default()],
            more: self.others.iter().enumerate().filter(|(k, _)| *k != seat).map(|(_, o)| hero(o, o.who)).take(2).collect(),
            eye: p2.map_or([0.0; 3], |o| o.camera.eye),
            focus: p2.map_or([0.0; 3], |o| o.camera.focus),
            characters: self
                .characters
                .iter()
                .map(|c| CharState { pack: c.pack, slot: c.slot, ordinal: ord(c), position: c.position, facing: c.facing, clip: c.anim.clip_state().action, rate: c.anim.rate(), hp: c.hp, dead: c.dying.is_some() || c.enemy.as_ref().is_some_and(|e| e.is_dead()), inactive: c.inactive })
                .collect(),
            flags: self.state.flags.iter().copied().collect(),
            items,
            neopoints: self.state.neopoints,
            talk: (self.dialogue_open || self.textbox.open).then(|| Talk {
                open: self.textbox.open,
                text: self.textbox.text.clone(),
                start: self.textbox.start as u32,
                end: self.textbox.end as u32,
                p: self.textbox.p,
                choice: self.textbox.choice,
                speaker: self.speaker.0.clone(),
                colour: self.speaker.1,
                labels: self.box_labels.clone(),
            })
            // Talk boxes set to Only the talker (report 448): another player's talk, and the camera it moves, are not
            // sent; this joiner plays on.
            .filter(|_| self.own_talk().is_none_or(|t| t == Some(seat))),
            cut: self.cut.filter(|c| c.state != 0 && c.last.is_some() && self.own_talk().is_none_or(|t| t == Some(seat))).map(|_| self.view()),
            events: Vec::new(),
            shots: self.shots.slots.iter().enumerate().filter_map(|(i, s)| Some((i as u8, (*s)?))).collect(),
            story: 0,
            has_story: true,
            panels: p2.map_or((false, [-1; 4], 4, -1, false, 255), |o| (o.quick.open, o.quick.entries, o.quick.selection as u8, o.quick.marker, o.mote_panel.open, o.mote_panel.selection)),
            // The joiner's Square caption: its talk prompt (label 8) over its door prompt, as
            // player 1's chooser shows them (a joiner's player can talk now).
            p2_prompt: p2.and_then(|o| if o.captions.1 { Some(8) } else { o.captions.0 }),
            // NEOPETS_NET_CAPTIONS=0 (diagnostic): none sent, as before.
            p2_caption: p2.and_then(|o| o.captions.4.clone()).filter(|_| !crate::envs::var("NEOPETS_NET_CAPTIONS").is_ok_and(|v| v.trim() == "0")),
            world_rev: 0,
            world: Some(WorldSync {
                pack: self.world.pack,
                breakables: self.world.breakables.iter().map(|b| b.state.clamp(0, 255) as u8).collect(),
                items: {
                    let mut v: Vec<(u32, u16, NetItem)> = self
                        .pools
                        .iter()
                        .flat_map(|(&pack, pool)| {
                            pool.slots.iter().enumerate().filter_map(move |(k, it)| {
                                let it = it.as_ref()?;
                                Some((pack, k as u16, NetItem { id: it.id, position: it.position, state: it.state, angle: it.angle, scale: it.drawn_scale(), direction: it.direction, price: it.price, reference: it.reference, full: it.s1 }))
                            })
                        })
                        .collect();
                    v.sort_by_key(|e| (e.0, e.1));
                    v
                },
                chars: {
                    let mut c: Vec<(u32, u8, u32)> = self.characters.iter().map(|c| (c.pack, c.slot, ord(c))).collect();
                    c.sort_unstable();
                    c
                },
                objects: self.world.object_anims.iter().enumerate().map(|(i, o)| (i as u16, o.state, o.speed, o.drawn as u8 | (o.scripted as u8) << 1)).collect(),
                reeds: self.net_reeds(),
                placed: {
                    let mut v: Vec<(u32, u16)> = self.placed_started.iter().map(|&(p, k)| (p, k.min(u16::MAX as usize) as u16)).collect();
                    v.sort_unstable();
                    v
                },
                bushes: self.net_bushes(),
            }),
            anim_times: self.world.object_anims.iter().enumerate().filter(|(_, o)| o.animating()).map(|(i, o)| (i as u16, o.time)).collect(),
            moving: self
                .pools
                .iter()
                .flat_map(|(&pack, pool)| pool.slots.iter().enumerate().filter_map(move |(k, it)| it.as_ref().filter(|it| !matches!(it.state, 1 | 3 | 4)).map(|it| (pack, k as u16, it.position, it.angle))))
                .collect(),
            show: Show {
                music: self.music.channels.map(|c| (c.stream, c.volume)),
                bank: (self.bank_music.playing, self.bank_music.volume, self.bank_music.started),
                intensity: (self.intensity.register2, self.intensity.excite),
                fade: (self.fade.colour, self.fade.alpha, self.fade.target, self.fade.step),
                // Bars up for another player's talk box (Talk boxes set to Only the talker, report 448) are not sent.
                bars: {
                    let b = if self.bars_owner.is_some_and(|t| t != Some(seat)) { Default::default() } else { self.bars };
                    (b.progress, b.target, b.step, b.done, b.held)
                },
                monster: self.monster_bar.target.map(|t| {
                    let m = &self.monster_bar;
                    (m.t, t, m.name.as_bytes().to_vec(), m.name_width, m.frame, m.fill)
                }),
                message: self.message.map(|(line, at)| (line, self.ticks.saturating_sub(at).min(u32::MAX as u64) as u32)),
                shake: self.shake_now.map(|o| (o.side, o.up, o.aim)),
            },
            page: if self.death.page.is_some() || self.death.flag_e { 2 } else { 0 },
            difficulty: self.scale_players() as u8,
            rtt: 0,
            cmd_ack: 0,
            input_seq: 0,
            input_extra: 0,
            equip: (self.equipment.entries, self.equipment.motes, self.cloak_worn),
            pet: self.petpet.as_ref().map(|p| (p.type_id, p.t, p.f)),
            colours: self.player_colours,
            pings: [0, u16::MAX, u16::MAX, u16::MAX],
            // The floating showcase item and its owner's player number (user report 447).
            showcase: self.showcase.as_ref().filter(|s| s.floating && !crate::envs::var("NEOPETS_NET_SHOWCASE").is_ok_and(|v| v.trim() == "0")).map(|s| (s.id, s.pack, s.angle, s.seat.map_or(1, |i| i + 2).min(255) as u8)),
            // Moved blocks: the moving ones every state, all the moved ones every half second.
            blocks: self
                .world
                .blocks
                .iter()
                .enumerate()
                .filter(|(_, b)| (b.moving || self.ticks % 30 == 0) && (0..3).any(|k| (b.position[k] - b.home[k]).abs() > 1e-3))
                .map(|(i, b)| (i as u16, b.position))
                .collect(),
        }
    }

    /// Joiner: another player's hero is `who` as the host has it: its model and animation are
    /// player 1's when the same hero, else the waiting partner's. (This side's own choice made
    /// player 3's hero Roberta while the host had Tor; a copy of player 1 drew Tor's model for
    /// Roberta.)
    fn net_who(&mut self, k: usize, who: usize) {
        let Some(o) = self.others.get_mut(k) else { return };
        if o.who == who {
            return;
        }
        if who == self.hero_index.min(1) {
            (o.hero, o.model) = (self.player.hero.clone(), self.player.model.clone());
            o.outfit = self.outfits[who];
        } else if let Some(r) = self.parked.as_ref() {
            (o.hero, o.model) = (r.anim.clone(), r.model.clone());
            o.outfit = self.outfits[who];
        }
        o.who = who;
    }

    /// Joiner: the host's state after this side's tick. Player 1 is the host's hero; player 2
    /// (`others[0]`) is this side's, followed by the camera.
    pub fn apply_net_state(&mut self, s: &State) {
        // The host's optional co-op difficulty (its enemies' full health for the bars here).
        // 0 is Easy (neopets_sim::difficulty's scale numbers).
        self.difficulty_host = Some(s.difficulty as u32);
        let put = |p: &mut crate::play::Player, h: &HeroState| {
            p.loco.teleport(h.position, h.facing);
            p.loco.state = h.state;
            if p.hero.clip_state().action != h.clip {
                p.hero.request(h.clip, true);
            }
            (p.hero_hp, p.hero_max, p.hero_mp, p.hero_mp_max, p.hero_flash) = (h.hp, h.hp_max, h.mp, h.mp_max, h.flash);
            p.hero.set_rate(h.rate);
            (p.weapon_drawn, p.shield_raised) = (h.drawn, h.raised);
            p.down = h.down.then_some(0);
            // The joiner is not sent the timer: "Down" alone.
            p.down_line = h.down.then(|| b"Down".to_vec());
        };
        // User reports 449 and 450: the host's own hero switch (player 1 to Roberta or back) is
        // made here too, as the host made it (before, this side drew player 1 as the hero of its
        // welcome until it next joined). NEOPETS_NET_P1_SWITCH=0 gives the old rule (diagnostic).
        if (s.heroes[0].who as usize).min(1) != self.hero_index.min(1) && self.parked.is_some() && !crate::envs::var("NEOPETS_NET_P1_SWITCH").is_ok_and(|v| v.trim() == "0") {
            self.exchange_heroes();
            info!("net: player 1 switched heroes on the host: {}", self.last_swap);
        }
        put(&mut self.player, &s.heroes[0]);
        if self.others.is_empty() {
            self.add_player();
        }
        // The host's floating showcase item (user report 447).
        self.net_showcase = s.showcase;
        // Each character's key as the host makes it (`Play::net_ordinals`).
        let ords = self.net_ordinals();
        let ord = |c: &crate::play::Character| ords.get(&c.id).copied().unwrap_or(c.ordinal as u32);
        // Each player's Strafe lock-on enemy as the host has it, as this side's character (its
        // arrow; this side's own strafe faces it in `predict_own`).
        let lock_of = |h: &HeroState| h.lock.and_then(|(pack, slot, ordinal)| self.characters.iter().find(|c| c.pack == pack && c.slot == slot && ord(c) == ordinal).map(|c| c.id));
        let locks: Vec<Option<u64>> = s.heroes.iter().chain(&s.more).map(lock_of).collect();
        self.player.lock_on.target = locks[0];
        if let Some(o) = self.others.first_mut() {
            o.lock_on.target = locks[1];
        }
        self.net_who(0, s.heroes[1].who as usize);
        // This side's own player moved at once from this side's controller (`predict_own`) while
        // the host has it moving freely: the host's place for the input it applied is compared
        // with this side's for that input, and the difference eased away (a large one, as a
        // knockback or a door, put right at once). Otherwise (an attack, a hit, a fall, a scene)
        // the host's player is shown as before.
        let h1 = s.heroes[1];
        // The input the host had played (a start of the prediction runs this side's later ticks
        // again from here).
        self.predict.host_seq = s.input_seq;
        // The host's attack state agrees with a swing this side started (instant attacks).
        let host_free = (crate::play::free_move(h1.state) || (h1.state == neopets_sim::hero::ATTACK && (self.predict.attacking || self.predict.attack_grace > 0))) && !h1.down && s.cut.is_none();
        self.predict.host_busy = !host_free;
        let predicting = self.predict.active && host_free;
        if let Some(o) = self.others.first_mut().filter(|_| predicting) {
            // The host's place is its place after input `input_seq` (a player whose next controls
            // had not come was held, not moved on: net/mod.rs `feed_inputs`). Only a state new
            // from the host is compared (net/mod.rs `next_state` fills a tick with no new state
            // with the last one, or with it carried on by its movement: the same input number
            // with a guessed place).
            let fresh = std::mem::replace(&mut self.predict.compared, s.tick) != s.tick;
            if let Some(at) = self.predict.at(s.input_seq).filter(|_| fresh) {
                let err = [h1.position[0] - at[0], h1.position[1] - at[1], h1.position[2] - at[2]];
                let d = (err[0] * err[0] + err[1] * err[1] + err[2] * err[2]).sqrt();
                if d > crate::play::PREDICT_SNAP {
                    // Far apart (the host moved the player: a knockback, staying together, a
                    // door): the host's player as it is (its place and state), and this side's
                    // ticks since run again from there by the next tick's `predict_own` (before,
                    // the place alone was moved and the two went on apart for half a second, the
                    // host's player standing where this side's was walking).
                    self.predict.snaps += 1;
                    put(o, &h1);
                    self.predict.history.clear();
                    self.predict.active = false;
                } else if d > 0.02 {
                    // A share of the difference, added to where the player is now (and to the
                    // moves kept), not a move to the host's place, which is some ticks old
                    // (moving there put the player behind again and again). Moved, not
                    // teleported: a teleport stands the player still.
                    let ease = crate::play::predict_ease(d);
                    let c = err.map(|e| e * ease);
                    for k in 0..3 {
                        o.loco.body.position[k] += c[k];
                    }
                    for e in self.predict.history.iter_mut() {
                        for k in 0..3 {
                            e.1[k] += c[k];
                        }
                    }
                    self.predict.corrections += 1;
                }
                self.predict.largest = self.predict.largest.max(d);
                // Apart for a while (not a jump: a snap takes those): show the host's player as
                // it is for a second.
                self.predict.stuck = if d > crate::play::PREDICT_STUCK_OFF { self.predict.stuck + 1 } else { 0 };
                if self.predict.stuck >= crate::play::PREDICT_STUCK_STATES {
                    self.predict.stuck = 0;
                    self.predict.cooldown = crate::play::PREDICT_COOLDOWN;
                    self.predict.cooldowns += 1;
                    o.loco.body.position = h1.position;
                }
                if crate::envs::var_os("NEOPETS_TRACE_PREDICT").is_some() {
                    let here = o.loco.position();
                    println!("PREDICT tick {} input {} off by {:.3} (host {:?} state {}, here then {:?}, here now {:?} state {})", self.ticks, s.input_seq, d, h1.position.map(|v| (v * 100.0).round() / 100.0), h1.state, at.map(|v| (v * 100.0).round() / 100.0), here.map(|v| (v * 100.0).round() / 100.0), o.loco.state);
                }
            }
            (o.hero_hp, o.hero_max, o.hero_mp, o.hero_mp_max, o.hero_flash) = (h1.hp, h1.hp_max, h1.mp, h1.mp_max, h1.flash);
            // (The weapon stays out while this side's swing goes on.)
            (o.weapon_drawn, o.shield_raised) = (h1.drawn || self.predict.attacking, h1.raised);
            o.down = None;
            o.down_line = None;
        } else if let Some(o) = self.others.first_mut() {
            self.predict.history.clear();
            put(o, &h1);
            o.camera.eye = s.eye;
            o.camera.focus = s.focus;
            // Player 2 is not run on this side: its animation steps here (player 1's in the tick),
            // and its pendulum chains (Roberta's head tails) after the pose.
            let _ = o.hero.tick();
            o.hero.chain_step(o.loco.position(), o.loco.facing);
        }
        if let Some(o) = self.others.first_mut() {
            // Player 2's panels as the host has them (the joiner's HUD shows them).
            let pn = &s.panels;
            (o.quick.open, o.quick.entries, o.quick.selection, o.quick.marker) = (pn.0, pn.1, pn.2 as usize, pn.3);
            (o.mote_panel.open, o.mote_panel.selection) = (pn.4, pn.5);
            o.captions.0 = s.p2_prompt;
            o.captions.4 = s.p2_caption.clone();
        }
        self.net_seat = s.seat as usize;
        self.player_colours = s.colours;
        // The host's moved blocks (a crate pushed by any player): their place and box follow
        // (before, a joiner drew the crate where it started while the host's hero stood on it
        // where it had been pushed; user report 151). The box follows the place by itself
        // (`Block::shape`: the corner plus the displacement from home), as a push moves it on the
        // host; the corner was moved too before user reports 457 and 458, which put the joiner's
        // box twice as far from home as the crate it drew, so a joiner standing on a pushed crate
        // sank into it on its own screen. NEOPETS_NET_BLOCK_CORNER=1 (diagnostic): the corner
        // moved too, as before.
        if s.pack == self.world.pack {
            let corner_too = crate::envs::var("NEOPETS_NET_BLOCK_CORNER").is_ok_and(|v| v.trim() == "1");
            for &(i, p) in &s.blocks {
                if let Some(b) = self.world.blocks.get_mut(i as usize) {
                    let d = [p[0] - b.position[0], p[1] - b.position[1], p[2] - b.position[2]];
                    if d.iter().any(|v| v.abs() > 1e-4) {
                        b.position = p;
                        if corner_too {
                            b.corner = [b.corner[0] + d[0], b.corner[1] + d[1], b.corner[2] + d[2]];
                        }
                    }
                }
            }
        }
        // This side's player's HUD timers run down as the host's do in its co-op step (before,
        // the panels a new player shows for 4 seconds stayed up for good on the joiner: the
        // equipment icons in the middle of the screen).
        if !self.dialogue_open {
            if let Some(o) = self.others.first_mut() {
                let v = neopets_sim::hud::Values { hp: o.hero_hp, hp_max: o.hero_max, mp: o.hero_mp, mp_max: o.hero_mp_max, poisoned: o.statuses.active(neopets_sim::status::POISON) };
                o.hud.tick(v, o.quick.open, &self.hud_words);
                o.hud.tick_icons();
            }
        }
        self.same_hero_outfits();
        // The other joiners' heroes (players 3 and 4), drawn and animated as the host has them.
        let want = 1 + s.more.len();
        while self.others.len() < want && self.add_player() {}
        self.others.truncate(want);
        for (k, h) in s.more.iter().enumerate() {
            self.net_who(k + 1, h.who as usize);
            let Some(o) = self.others.get_mut(k + 1) else { break };
            put(o, h);
            o.lock_on.target = locks.get(k + 2).copied().flatten();
            let _ = o.hero.tick();
            o.hero.chain_step(o.loco.position(), o.loco.facing);
        }
        // The other players' held items (their weapon and shield as drawn), worked out here as
        // the host does in their co-op step (before, no other player had a sword here).
        for i in 0..self.others.len() {
            self.swap_player(i);
            let saved = (self.hero_index, self.weapon, self.shield);
            let who = self.player.who.min(1);
            self.hero_index = who;
            self.weapon = self.equipment.entries[0][who];
            self.shield = self.equipment.entries[1][who];
            self.player.items_drawn = self.hero_items();
            (self.hero_index, self.weapon, self.shield) = saved;
            self.swap_player(i);
        }
        for c in self.characters.iter_mut() {
            // States carry only the characters that changed (and a few in turn); a character the
            // host's set lacks (made by this side's own game) is hidden.
            let o = ords.get(&c.id).copied().unwrap_or(c.ordinal as u32);
            let Some(h) = s.characters.iter().find(|h| h.pack == c.pack && h.slot == c.slot && h.ordinal == o) else {
                let known = s.world.as_ref().is_none_or(|w| w.chars.binary_search(&(c.pack, c.slot, o)).is_ok());
                if !known && Some(c.id) != self.pet_char {
                    c.inactive = true;
                }
                continue;
            };
            c.inactive = h.inactive;
            c.position = h.position;
            c.facing = h.facing;
            if let Some(w) = c.walker.as_mut() {
                w.body.position = h.position;
            }
            // The host's clip and rate hold until its next state (this side's own enemy and
            // townsfolk steps ask for other clips each tick).
            c.anim.pin(h.clip, h.rate);
            self.net_pinned = true;
            c.hp = h.hp;
            if h.dead {
                if let Some(e) = c.enemy.as_mut().filter(|e| !e.is_dead()) {
                    e.die(&mut self.rng);
                }
            }
        }
        // The enemies the host's spawners made, made here too (`net_spawned`).
        self.net_spawned(s);
        // The host's talk box in place of this side's own, and its scripted camera.
        match &s.talk {
            Some(t) => {
                self.dialogue_open = true;
                self.textbox.open = t.open;
                self.textbox.text = t.text.clone();
                self.textbox.start = t.start as usize;
                self.textbox.end = t.end as usize;
                self.textbox.p = t.p;
                self.textbox.choice = t.choice;
                self.speaker = (t.speaker.clone(), t.colour);
                self.box_labels = t.labels.clone();
            }
            None => {
                self.dialogue_open = false;
                self.textbox.open = false;
            }
        }
        self.net_cut = s.cut;
        // The host's music, fade, letterbox, monster bar, message and shake.
        {
            let sh = &s.show;
            for (c, &(stream, volume)) in self.music.channels.iter_mut().zip(sh.music.iter()) {
                c.stream = stream;
                c.volume = volume;
            }
            (self.bank_music.playing, self.bank_music.volume, self.bank_music.started) = sh.bank;
            (self.intensity.register2, self.intensity.excite) = sh.intensity;
            self.fade = neopets_sim::scene::Fade { colour: sh.fade.0, alpha: sh.fade.1, target: sh.fade.2, step: sh.fade.3 };
            self.bars = neopets_sim::scene::Bars { progress: sh.bars.0, target: sh.bars.1, step: sh.bars.2, done: sh.bars.3, held: sh.bars.4 };
            match &sh.monster {
                Some((t, target, name, nw, frame, fill)) => {
                    let m = &mut self.monster_bar;
                    m.t = *t;
                    m.target = Some(*target);
                    m.name = String::from_utf8_lossy(name).into_owned();
                    m.name_width = *nw;
                    m.frame = *frame;
                    m.fill = *fill;
                }
                None => self.monster_bar.target = None,
            }
            self.message = sh.message.map(|(line, age)| (line, self.ticks.saturating_sub(age as u64)));
            self.shake_now = sh.shake.map(|(side, up, aim)| neopets_sim::shake::Offset { side, up, aim });
        }
        // The host's breakables (a break here as the host's) and world items.
        if let Some(ws) = s.world.as_ref() {
            if ws.pack == self.world.pack {
                for (i, &st) in ws.breakables.iter().enumerate() {
                    let here = self.world.breakables.get(i).map(|b| b.state);
                    match (here, st) {
                        (Some(h), 2) if h != 2 => self.net_break(i),
                        (Some(h), st) if h != st as i32 && st != 2 => self.world.breakables[i].state = st as i32,
                        _ => {}
                    }
                }
            }
            let packs: Vec<u32> = self.pools.keys().copied().collect();
            for pack in packs {
                if pack != ws.pack && self.other.as_ref().is_none_or(|o| o.pack != pack) {
                    continue;
                }
                let pool = self.pools.entry(pack).or_default();
                let mine: Vec<(usize, u16)> = pool.slots.iter().enumerate().filter_map(|(k, it)| it.as_ref().map(|it| (k, it.id))).collect();
                for (k, id) in mine {
                    if !ws.items.iter().any(|e| e.0 == pack && e.1 as usize == k && e.2.id == id) {
                        pool.slots[k] = None;
                    }
                }
            }
            for (pack, k, it) in &ws.items {
                if *pack != ws.pack && self.other.as_ref().is_none_or(|o| o.pack != *pack) {
                    continue;
                }
                let pool = self.pools.entry(*pack).or_default();
                let k = *k as usize;
                if pool.slots.len() <= k {
                    continue;
                }
                // The size the host's item grows to (bug report 462: a drop first sent at a quarter of its size stayed
                // that small here): this side's own step grows it there over half a second (from age 0), as the
                // host's does. NEOPETS_NET_ITEM_FULL=0: the size of the first sync kept (the old rule).
                let old_size = crate::envs::var("NEOPETS_NET_ITEM_FULL").is_ok_and(|v| v.trim() == "0");
                let full = if it.full > 0.0 && !old_size { it.full } else { it.scale };
                if let Some(w) = pool.slots[k].as_mut().filter(|w| !old_size && w.id == it.id && w.s1 != full) {
                    (w.s0, w.s1, w.age) = (w.scale, full, 0.0);
                }
                if pool.slots[k].is_none_or(|w| w.id != it.id) {
                    pool.slots[k] = Some(neopets_sim::items::WorldItem {
                        id: it.id,
                        position: it.position,
                        state: it.state,
                        spin: 0.0,
                        vy: 0.0,
                        hs: 0.0,
                        // Fully shown (life is the item's fade, drawn as its opacity: 0 drew the
                        // host's dropped Neopoints invisible here), and never expiring on this
                        // side (a lifetime of 0 had this side's own tick remove it each tick):
                        // the host's list removes it.
                        life: 1.0,
                        lifetime: f32::INFINITY,
                        // Still growing: from age 0, so it grows to its full size (bug report 462).
                        age: if it.scale < full { 0.0 } else { 10.0 },
                        reference: it.reference,
                        angle: it.angle,
                        direction: it.direction,
                        scale: it.scale,
                        s0: it.scale,
                        s1: full,
                        delay: 0.0,
                        token: 0,
                        flag: 0,
                        map: 0,
                        charm: false,
                        price: it.price,
                        reserved: false,
                    });
                }
            }
        }
        // The host's reeds (any player's cut, the host's own game deciding it): a reed the host
        // has falling falls here too, launched away from the nearest player, and one the host
        // has gone is gone (a joiner arriving after the cut).
        if let Some(ws) = s.world.as_ref() {
            let players: Vec<[f32; 3]> = std::iter::once(self.player.loco.position()).chain(self.others.iter().map(|o| o.loco.position())).collect();
            for (pack, patch, n, states) in &ws.reeds {
                let Some(p) = self.foliage.get_mut(pack).and_then(|v| v.get_mut(*patch as usize)) else { continue };
                for k in 0..(*n as usize).min(p.reeds.len()).min(p.plants.len()) {
                    let host = states.get(k / 4).map_or(0, |b| (b >> (2 * (k % 4))) & 3);
                    let r = &mut p.reeds[k];
                    if host == 0 || r.state >= host {
                        continue;
                    }
                    if host >= 2 {
                        r.state = 2;
                        continue;
                    }
                    let at = p.plants[k].position;
                    let near = players.iter().copied().min_by(|a, b| (at[0] - a[0]).hypot(at[2] - a[2]).total_cmp(&(at[0] - b[0]).hypot(at[2] - b[2]))).unwrap_or(at);
                    r.cut([at[0] - near[0], 0.0, at[2] - near[2]]);
                }
            }
        }
        // The placed effects the host's scripts started (bug reports 455 and 456), and the cut bushes (463).
        if let Some(ws) = s.world.as_ref() {
            self.net_placed_in(&ws.placed);
            self.net_bushes_in(&ws.bushes);
        }
        // The host's animated objects: states, speeds and flags from the world sync, the moving
        // ones' times from each state.
        if let Some(ws) = s.world.as_ref().filter(|w| w.pack == self.world.pack) {
            for &(i, st, speed, bits) in &ws.objects {
                if let Some(o) = self.world.object_anims.get_mut(i as usize) {
                    (o.state, o.speed, o.drawn, o.scripted) = (st, speed, bits & 1 != 0, bits & 2 != 0);
                }
            }
        }
        if s.pack == self.world.pack {
            for &(i, t) in &s.anim_times {
                if let Some(o) = self.world.object_anims.get_mut(i as usize) {
                    o.time = t;
                }
            }
        }
        for &(pack, k, at, angle) in &s.moving {
            if let Some(Some(it)) = self.pools.get_mut(&pack).and_then(|p| p.slots.get_mut(k as usize)) {
                it.position = at;
                it.angle = angle;
            }
        }
        // The host's shots in place of this side's.
        self.shots.slots = Default::default();
        for (i, sh) in &s.shots {
            if let Some(slot) = self.shots.slots.get_mut(*i as usize) {
                *slot = Some(*sh);
            }
        }
        // The host's petpet: the same type here (its package loads and its character is then
        // placed by the host's), its times kept to the host's so it leaves only with the host's;
        // none when the host has none.
        match (s.pet, self.petpet.as_mut()) {
            (Some((ty, t, f)), Some(p)) if p.type_id == ty => (p.t, p.f) = (t, f),
            (Some((ty, t, f)), _) => self.activate_pet(ty, t, f),
            (None, Some(_)) => self.deactivate_pet(),
            (None, None) => {}
        }
        // The party's equipment and cloak (the joiner's item screen shows them).
        (self.equipment.entries, self.equipment.motes, self.cloak_worn) = s.equip;
        self.state.flags = s.flags.iter().copied().collect();
        self.state.items = s.items.iter().copied().collect();
        self.state.neopoints = s.neopoints;
    }
}

