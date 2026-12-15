//! Engine-independent simulation boundary. No recovered gameplay is implemented yet.
#![forbid(unsafe_code)]
pub use ps2_float::{F, Vf};

pub mod aimview;
pub mod atmosphere;
pub mod attack;
pub mod attackmgr;
pub mod autogoal;
pub mod camera;
pub mod campaign;
pub mod chain;
pub mod climb;
pub mod cloak;
pub mod ledge;
pub mod block;
pub mod book;
pub mod burrows;
pub mod charlight;
pub mod charm;
pub mod clip;
pub mod cloudbeast;
pub mod combat;
pub mod contact;
pub mod cutscene;
pub mod eye_pass;
pub mod credits;
pub mod effect;
pub mod cues;
pub mod death;
pub mod emote;
pub mod gesture;
pub mod darkest;
pub mod debris;
pub mod difficulty;
pub mod draik;
pub mod dummy;
pub mod enemy;
pub mod entityctl;
pub mod foliage;
pub mod fuse;
pub mod ghost;
pub mod hero;
pub mod lock;
pub mod lock_on;
pub mod look;
pub mod movie;
pub mod hud;
pub mod inventory;
pub mod items;
pub mod kit;
pub mod ladder;
pub mod ixi;
pub mod fyora;
pub mod gnarfas;
pub mod grab;
pub mod juppie;
pub mod gelert;
pub mod knight;
pub mod sisters;
pub mod stairs;
pub mod summon;
pub mod werelupe;
pub mod memcard;
pub mod miamouse;
pub mod level;
pub mod land_script;
pub mod level_edit;
pub mod level_balance;
pub mod level_solve;
pub mod level_ops;
pub mod level_place;
pub mod level_layout;
pub mod level_house;
pub mod level_style;
pub mod quest_outline;
pub mod quest_span;
pub mod quest_map;
pub mod story_notes;
pub mod talk_outline;
pub mod mappage;
pub mod game_quests;
pub mod mortog;
pub mod mote;
pub mod motion;
pub mod music;
pub mod names;
pub mod nav;
pub mod navbuild;
pub mod terrain;
pub mod projectile;
pub mod quick;
pub mod npc;
pub mod object;
pub mod options;
pub mod petpet;
pub mod playbot;
pub mod prefab;
pub mod puzzle;
pub mod race;
pub mod gallery;
pub mod reverb;
pub mod rng;
pub mod rumble;
pub mod roberta;
pub mod ride;
pub mod rope;
pub mod save;
pub mod scene;
pub mod sound;
pub mod spawned;
pub mod touch;
pub mod sequencer;
pub mod serpent;
pub mod shadow;
pub mod shake;
pub mod shop;
pub mod synth;
pub mod template;
pub mod thorn;
pub mod status;
pub mod swap;
mod step;
pub mod textbox;
pub mod timer;
pub mod travel;
pub mod trail;
pub mod trigger;
pub mod walker;
pub mod wheel;
pub mod whinny;
pub mod zone;
pub mod proposal;
pub use step::FixedStep;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerInput {
    pub buttons: u32,
    pub move_x: i16,
    pub move_y: i16,
}

/// Recovered systems will own their state here; input/time arrive from the app.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Simulation {
    pub tick: u64,
}

impl Simulation {
    /// Scaffold clock only. This is not Neopets movement, physics, or game timing proof.
    pub fn advance(&mut self, _input: PlayerInput) {
        self.tick = self.tick.wrapping_add(1);
    }

    /// Run as many fixed ticks as `elapsed_ns` of host time allows, all with the same input.
    /// Returns the number of ticks run.
    pub fn run_for(&mut self, clock: &mut FixedStep, elapsed_ns: u64, input: PlayerInput) -> u32 {
        let ticks = clock.advance(elapsed_ns);
        for _ in 0..ticks {
            self.advance(input);
        }
        ticks
    }
}
